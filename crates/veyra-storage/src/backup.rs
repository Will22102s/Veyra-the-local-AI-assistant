//! Passphrase-encrypted backup/export archive baseline (`M1-05`).
//!
//! This archive format is **independent of database at-rest encryption**: the live `SQLite`
//! database, its WAL and the transient `VACUUM INTO` snapshot remain plaintext until D-07
//! conditions are closed and ADR-0011 is accepted. The archive protects only the exported
//! archive file with a user-supplied passphrase.
//!
//! A backup is a full database snapshot: inside the ciphertext it includes sensitive
//! memory, conversations, settings and ephemeral tables (sessions/pairing metadata,
//! caches, idempotency records); private keys and data keys are not stored in `SQLite`
//! and are excluded. Removing the temporary snapshot is best-effort (no secure-erase
//! guarantee); archive plaintext buffers are zeroized where wrapped.
//!
//! Format v1 (`VYRARCH1`): fixed header (magic, format version, kind, KDF profile id,
//! 16-byte random salt, 24-byte random nonce, plaintext length) bound as AEAD AAD; the
//! ciphertext is a single XChaCha20-Poly1305 payload whose plaintext is a length-prefixed
//! manifest JSON followed by the payload bytes (`SQLite` snapshot for backups or export JSON
//! for exports). The manifest records the schema version, application version, creation
//! time, payload SHA-256/size and known model identities. Payloads are bounded to 256 MiB;
//! chunked streaming and restore/rotation are deferred to M7-02.

use std::fs::{self, OpenOptions};
use std::io::{Read as _, Write as _};
use std::path::Path;

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use veyra_core::error::VeyraError;
use veyra_core::ids::ModelIdentityId;
use veyra_core::model::{ModelIdentity, validate_sha256};
use veyra_core::time::Timestamp;
use zeroize::Zeroizing;

use crate::error::{map_io, map_sqlite};
use crate::models::list_identities_sync;
use crate::storage::SqliteStorage;

const MAGIC: &[u8; 8] = b"VYRARCH1";
const FORMAT_VERSION: u8 = 1;
/// Archive kind: consistent `SQLite` database backup snapshot.
pub(crate) const KIND_BACKUP: u8 = 1;
/// Archive kind: encrypted canonical export JSON.
pub(crate) const KIND_EXPORT_JSON: u8 = 2;
const KDF_PROFILE_ARGON2ID_V1: u8 = 1;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const TAG_LEN: usize = 16;
const HEADER_LEN: usize = 8 + 1 + 1 + 1 + SALT_LEN + NONCE_LEN + 8;
const AAD_DOMAIN: &[u8] = b"veyra-archive-v1";
const MAX_PLAINTEXT_BYTES: u64 = 256 * 1024 * 1024;
const MAX_ARCHIVE_BYTES: u64 = HEADER_LEN as u64 + MAX_PLAINTEXT_BYTES + TAG_LEN as u64;
const MAX_MANIFEST_BYTES: usize = 64 * 1024;
const ARGON2_M_COST_KIB: u32 = 65_536;
const ARGON2_T_COST: u32 = 3;
const ARGON2_P_COST: u32 = 1;
const MAX_PASSPHRASE_BYTES: usize = 1_024;

/// Manifest authenticated inside an encrypted archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveManifest {
    /// Schema version recorded for the database snapshot (provisional schema v1 = 1).
    pub schema_version: u32,
    /// Application version that produced the archive.
    pub app_version: String,
    /// When the archive was produced.
    pub created_at: Timestamp,
    /// Plaintext payload size in bytes.
    pub payload_size_bytes: u64,
    /// Lowercase hex SHA-256 of the payload bytes.
    pub payload_sha256: String,
    /// Model identities known at backup time so restore can report missing models.
    #[serde(default)]
    pub model_identities: Vec<ArchiveModelIdentity>,
}

/// Minimal model identity reference recorded in an archive manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveModelIdentity {
    /// Model identity identifier.
    pub id: ModelIdentityId,
    /// Primary artifact path.
    pub artifact_path: String,
    /// Primary artifact SHA-256.
    pub artifact_sha256: String,
    /// Primary artifact size in bytes.
    pub artifact_size_bytes: u64,
}

impl ArchiveModelIdentity {
    fn from_identity(identity: &ModelIdentity) -> Self {
        Self {
            id: identity.id.clone(),
            artifact_path: identity.artifact_path.clone(),
            artifact_sha256: identity.artifact_sha256.clone(),
            artifact_size_bytes: identity.artifact_size_bytes,
        }
    }
}

struct ArchiveHeader {
    kind: u8,
    kdf_profile: u8,
    salt: [u8; SALT_LEN],
    nonce: [u8; NONCE_LEN],
    plaintext_len: u64,
}

impl ArchiveHeader {
    fn encode(&self) -> [u8; HEADER_LEN] {
        let mut bytes = [0u8; HEADER_LEN];
        bytes[0..8].copy_from_slice(MAGIC);
        bytes[8] = FORMAT_VERSION;
        bytes[9] = self.kind;
        bytes[10] = self.kdf_profile;
        bytes[11..27].copy_from_slice(&self.salt);
        bytes[27..51].copy_from_slice(&self.nonce);
        bytes[51..59].copy_from_slice(&self.plaintext_len.to_be_bytes());
        bytes
    }

    fn parse(bytes: &[u8]) -> Result<Self, VeyraError> {
        if bytes.len() != HEADER_LEN || &bytes[0..8] != MAGIC || bytes[8] != FORMAT_VERSION {
            return Err(archive_error());
        }
        let mut plaintext_len_bytes = [0u8; 8];
        plaintext_len_bytes.copy_from_slice(&bytes[51..59]);
        let mut salt = [0u8; SALT_LEN];
        salt.copy_from_slice(&bytes[11..27]);
        let mut nonce = [0u8; NONCE_LEN];
        nonce.copy_from_slice(&bytes[27..51]);
        Ok(Self {
            kind: bytes[9],
            kdf_profile: bytes[10],
            salt,
            nonce,
            plaintext_len: u64::from_be_bytes(plaintext_len_bytes),
        })
    }
}

fn archive_error() -> VeyraError {
    VeyraError::Storage("backup archive failed: invalid passphrase or corrupt archive".to_owned())
}

fn validate_passphrase(passphrase: &str) -> Result<(), VeyraError> {
    if passphrase.is_empty() {
        return Err(VeyraError::Validation(
            "archive passphrase must not be empty".to_owned(),
        ));
    }
    if passphrase.len() > MAX_PASSPHRASE_BYTES {
        return Err(VeyraError::Validation(
            "archive passphrase exceeds maximum length".to_owned(),
        ));
    }
    Ok(())
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub(crate) fn model_identities_for_conn(
    conn: &Connection,
) -> Result<Vec<ArchiveModelIdentity>, VeyraError> {
    Ok(list_identities_sync(conn)?
        .iter()
        .map(ArchiveModelIdentity::from_identity)
        .collect())
}

fn derive_key(passphrase: &str, salt: &[u8; SALT_LEN]) -> Result<Zeroizing<[u8; 32]>, VeyraError> {
    let params = Params::new(ARGON2_M_COST_KIB, ARGON2_T_COST, ARGON2_P_COST, Some(32))
        .map_err(|_| VeyraError::Internal("backup KDF parameters invalid".to_owned()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let passphrase_bytes = Zeroizing::new(passphrase.as_bytes().to_vec());
    let mut key = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(passphrase_bytes.as_slice(), salt, key.as_mut_slice())
        .map_err(|_| archive_error())?;
    Ok(key)
}

fn aad_for_header(header_bytes: &[u8; HEADER_LEN]) -> Vec<u8> {
    let mut aad = Vec::with_capacity(AAD_DOMAIN.len() + HEADER_LEN);
    aad.extend_from_slice(AAD_DOMAIN);
    aad.extend_from_slice(header_bytes);
    aad
}

pub(crate) fn seal_archive(
    kind: u8,
    passphrase: &str,
    manifest: &ArchiveManifest,
    payload: &[u8],
) -> Result<Vec<u8>, VeyraError> {
    if kind != KIND_BACKUP && kind != KIND_EXPORT_JSON {
        return Err(VeyraError::Internal("invalid archive kind".to_owned()));
    }
    validate_passphrase(passphrase)?;
    let manifest_json = serde_json::to_vec(manifest)
        .map_err(|_| VeyraError::Internal("archive manifest serialization failed".to_owned()))?;
    if manifest_json.is_empty() || manifest_json.len() > MAX_MANIFEST_BYTES {
        return Err(VeyraError::ResourceExhausted(
            "archive manifest exceeds maximum size".to_owned(),
        ));
    }
    let manifest_len = u32::try_from(manifest_json.len())
        .map_err(|_| VeyraError::ResourceExhausted("archive manifest too large".to_owned()))?;
    let plaintext_len = 4usize
        .checked_add(manifest_json.len())
        .and_then(|value| value.checked_add(payload.len()))
        .ok_or_else(|| VeyraError::ResourceExhausted("archive payload too large".to_owned()))?;
    if u64::try_from(plaintext_len).unwrap_or(u64::MAX) > MAX_PLAINTEXT_BYTES {
        return Err(VeyraError::ResourceExhausted(
            "archive payload exceeds maximum supported size".to_owned(),
        ));
    }
    let mut plaintext = Zeroizing::new(Vec::with_capacity(plaintext_len));
    plaintext.extend_from_slice(&manifest_len.to_be_bytes());
    plaintext.extend_from_slice(&manifest_json);
    plaintext.extend_from_slice(payload);

    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut salt)
        .map_err(|_| VeyraError::Storage("secure random unavailable".to_owned()))?;
    getrandom::fill(&mut nonce)
        .map_err(|_| VeyraError::Storage("secure random unavailable".to_owned()))?;

    let header = ArchiveHeader {
        kind,
        kdf_profile: KDF_PROFILE_ARGON2ID_V1,
        salt,
        nonce,
        plaintext_len: u64::try_from(plaintext_len)
            .map_err(|_| VeyraError::ResourceExhausted("archive payload too large".to_owned()))?,
    };
    let header_bytes = header.encode();
    let aad = aad_for_header(&header_bytes);
    let key = derive_key(passphrase, &salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(key.as_slice())
        .map_err(|_| VeyraError::Internal("archive cipher init failed".to_owned()))?;
    let nonce_array = XNonce::from(nonce);
    let ciphertext = cipher
        .encrypt(
            &nonce_array,
            Payload {
                msg: plaintext.as_slice(),
                aad: &aad,
            },
        )
        .map_err(|_| VeyraError::Internal("archive encryption failed".to_owned()))?;
    let mut archive = Vec::with_capacity(HEADER_LEN + ciphertext.len());
    archive.extend_from_slice(&header_bytes);
    archive.extend_from_slice(&ciphertext);
    Ok(archive)
}

fn parse_plaintext(plaintext: &[u8]) -> Result<(ArchiveManifest, Vec<u8>), VeyraError> {
    if plaintext.len() < 4 {
        return Err(archive_error());
    }
    let mut manifest_len_bytes = [0u8; 4];
    manifest_len_bytes.copy_from_slice(&plaintext[0..4]);
    let manifest_len =
        usize::try_from(u32::from_be_bytes(manifest_len_bytes)).map_err(|_| archive_error())?;
    if manifest_len == 0 || manifest_len > MAX_MANIFEST_BYTES {
        return Err(archive_error());
    }
    let manifest_end = 4usize
        .checked_add(manifest_len)
        .filter(|end| *end <= plaintext.len())
        .ok_or_else(archive_error)?;
    let manifest: ArchiveManifest =
        serde_json::from_slice(&plaintext[4..manifest_end]).map_err(|_| archive_error())?;
    validate_sha256(&manifest.payload_sha256).map_err(|_| archive_error())?;
    if manifest.schema_version == 0 || manifest.app_version.is_empty() {
        return Err(archive_error());
    }
    let payload = plaintext[manifest_end..].to_vec();
    if manifest.payload_size_bytes != u64::try_from(payload.len()).map_err(|_| archive_error())?
        || sha256_hex(&payload) != manifest.payload_sha256
    {
        return Err(archive_error());
    }
    Ok((manifest, payload))
}

pub(crate) fn open_archive(
    archive: &[u8],
    passphrase: &str,
    expected_kind: u8,
) -> Result<(ArchiveManifest, Vec<u8>), VeyraError> {
    validate_passphrase(passphrase)?;
    if archive.len() < HEADER_LEN {
        return Err(archive_error());
    }
    let header = ArchiveHeader::parse(&archive[..HEADER_LEN])?;
    if header.kind != expected_kind || header.kdf_profile != KDF_PROFILE_ARGON2ID_V1 {
        return Err(archive_error());
    }
    if header.plaintext_len > MAX_PLAINTEXT_BYTES {
        return Err(archive_error());
    }
    let expected_len = u64::try_from(HEADER_LEN)
        .ok()
        .and_then(|len| len.checked_add(header.plaintext_len))
        .and_then(|len| len.checked_add(u64::try_from(TAG_LEN).ok()?))
        .ok_or_else(archive_error)?;
    if u64::try_from(archive.len()).map_err(|_| archive_error())? != expected_len {
        return Err(archive_error());
    }
    let header_bytes = header.encode();
    let aad = aad_for_header(&header_bytes);
    let key = derive_key(passphrase, &header.salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(key.as_slice()).map_err(|_| archive_error())?;
    let nonce_array = XNonce::from(header.nonce);
    let plaintext = Zeroizing::new(
        cipher
            .decrypt(
                &nonce_array,
                Payload {
                    msg: &archive[HEADER_LEN..],
                    aad: &aad,
                },
            )
            .map_err(|_| archive_error())?,
    );
    parse_plaintext(&plaintext)
}

fn read_archive_file(path: &Path) -> Result<Vec<u8>, VeyraError> {
    let metadata = fs::metadata(path).map_err(|error| map_io(&error, "read backup archive"))?;
    if metadata.len() > MAX_ARCHIVE_BYTES {
        return Err(VeyraError::ResourceExhausted(
            "backup archive exceeds maximum supported size".to_owned(),
        ));
    }
    let file = fs::File::open(path).map_err(|error| map_io(&error, "read backup archive"))?;
    let mut archive = Vec::new();
    file.take(MAX_ARCHIVE_BYTES.saturating_add(1))
        .read_to_end(&mut archive)
        .map_err(|error| map_io(&error, "read backup archive"))?;
    if u64::try_from(archive.len()).unwrap_or(u64::MAX) > MAX_ARCHIVE_BYTES {
        return Err(VeyraError::ResourceExhausted(
            "backup archive exceeds maximum supported size".to_owned(),
        ));
    }
    Ok(archive)
}

fn write_archive_file(destination: &Path, bytes: &[u8]) -> Result<(), VeyraError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let mut file = options
        .open(destination)
        .map_err(|error| map_io(&error, "write backup archive"))?;
    if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(destination);
        return Err(map_io(&error, "write backup archive"));
    }
    Ok(())
}

impl SqliteStorage {
    /// Creates a passphrase-encrypted archive containing a consistent `SQLite` snapshot
    /// (`VACUUM INTO`) and an authenticated manifest.
    ///
    /// The live database itself is **not** encrypted; this protects only the archive file.
    /// The destination must not already exist and is created with owner-only permissions on
    /// Unix. A temporary plaintext snapshot exists briefly in a private staging directory
    /// and is removed on success and error; secure erase is not guaranteed.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for an empty passphrase,
    /// [`VeyraError::Conflict`] when the destination exists, or
    /// [`VeyraError::Storage`]/[`VeyraError::ResourceExhausted`] on snapshot/IO/size failure.
    pub fn create_encrypted_backup(
        &self,
        destination: &Path,
        passphrase: &str,
    ) -> Result<ArchiveManifest, VeyraError> {
        validate_passphrase(passphrase)?;
        if destination.exists() {
            return Err(VeyraError::Conflict(
                "backup destination already exists".to_owned(),
            ));
        }
        let staging = tempfile::Builder::new()
            .prefix("veyra-backup-")
            .tempdir()
            .map_err(|error| map_io(&error, "create backup staging directory"))?;
        let snapshot_path = staging.path().join("snapshot.sqlite");
        let snapshot_str = snapshot_path
            .to_str()
            .ok_or_else(|| VeyraError::Storage("snapshot path is not valid UTF-8".to_owned()))?;
        let (schema_version, model_identities) = {
            let conn = self.lock();
            conn.execute("VACUUM INTO ?1", params![snapshot_str])
                .map_err(|error| map_sqlite(&error, "create backup snapshot"))?;
            let schema_version = SqliteStorage::schema_version(&conn)?;
            let model_identities = model_identities_for_conn(&conn)?;
            (schema_version, model_identities)
        };
        let snapshot_len = fs::metadata(&snapshot_path)
            .map_err(|error| map_io(&error, "read backup snapshot metadata"))?
            .len();
        let max_snapshot_bytes = MAX_PLAINTEXT_BYTES
            .saturating_sub(4)
            .saturating_sub(u64::try_from(MAX_MANIFEST_BYTES).unwrap_or(u64::MAX));
        if snapshot_len > max_snapshot_bytes {
            return Err(VeyraError::ResourceExhausted(
                "backup snapshot exceeds maximum supported size".to_owned(),
            ));
        }
        let snapshot = Zeroizing::new(
            fs::read(&snapshot_path).map_err(|error| map_io(&error, "read backup snapshot"))?,
        );
        let payload_size_bytes = u64::try_from(snapshot.len())
            .map_err(|_| VeyraError::ResourceExhausted("backup snapshot too large".to_owned()))?;
        let manifest = ArchiveManifest {
            schema_version,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            created_at: self.clock.now(),
            payload_size_bytes,
            payload_sha256: sha256_hex(snapshot.as_slice()),
            model_identities,
        };
        let archive = seal_archive(KIND_BACKUP, passphrase, &manifest, snapshot.as_slice())?;
        write_archive_file(destination, &archive)?;
        Ok(manifest)
    }
}

/// Verifies a passphrase-encrypted backup archive (decrypts, validates the manifest and
/// payload checksum) without exposing a plaintext file API.
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] for an empty passphrase, or a single generic
/// [`VeyraError::Storage`] error for a wrong passphrase, corrupt/tampered archive or IO
/// failure to read it.
pub fn verify_encrypted_backup(
    path: &Path,
    passphrase: &str,
) -> Result<ArchiveManifest, VeyraError> {
    validate_passphrase(passphrase)?;
    let archive = read_archive_file(path)?;
    let (manifest, payload) = open_archive(&archive, passphrase, KIND_BACKUP)?;
    let _zeroized_payload = Zeroizing::new(payload);
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::{
        ArchiveHeader, ArchiveManifest, ArchiveModelIdentity, HEADER_LEN, KIND_BACKUP,
        KIND_EXPORT_JSON, MAX_PLAINTEXT_BYTES, archive_error, open_archive, seal_archive,
        sha256_hex,
    };
    use veyra_core::ids::ModelIdentityId;
    use veyra_core::time::Timestamp;

    fn manifest(payload: &[u8]) -> ArchiveManifest {
        ArchiveManifest {
            schema_version: 1,
            app_version: "0.1.0".to_owned(),
            created_at: Timestamp::from_unix_millis(1_767_225_600_000),
            payload_size_bytes: u64::try_from(payload.len()).expect("size"),
            payload_sha256: sha256_hex(payload),
            model_identities: vec![ArchiveModelIdentity {
                id: ModelIdentityId::parse(format!("mid_{}", "a".repeat(64))).expect("id"),
                artifact_path: "model.gguf".to_owned(),
                artifact_sha256: "a".repeat(64),
                artifact_size_bytes: 1024,
            }],
        }
    }

    #[test]
    fn seal_and_open_roundtrip() {
        let payload = b"snapshot-bytes";
        let manifest = manifest(payload);
        let archive = seal_archive(KIND_BACKUP, "correct horse", &manifest, payload).expect("seal");
        let (opened, bytes) = open_archive(&archive, "correct horse", KIND_BACKUP).expect("open");
        assert_eq!(opened, manifest);
        assert_eq!(bytes, payload);
    }

    #[test]
    fn wrong_passphrase_and_tampering_are_indistinguishable_errors() {
        let payload = b"snapshot-bytes";
        let manifest = manifest(payload);
        let archive = seal_archive(KIND_BACKUP, "correct horse", &manifest, payload).expect("seal");

        let wrong =
            open_archive(&archive, "wrong passphrase", KIND_BACKUP).expect_err("wrong passphrase");
        assert_eq!(wrong, archive_error());

        let mut header_tampered = archive.clone();
        header_tampered[10] ^= 1;
        assert_eq!(
            open_archive(&header_tampered, "correct horse", KIND_BACKUP).expect_err("aad"),
            archive_error()
        );

        let mut ciphertext_tampered = archive.clone();
        let last = ciphertext_tampered.len() - 1;
        ciphertext_tampered[last] ^= 1;
        assert_eq!(
            open_archive(&ciphertext_tampered, "correct horse", KIND_BACKUP).expect_err("tag"),
            archive_error()
        );

        let truncated = &archive[..archive.len() - 1];
        assert_eq!(
            open_archive(truncated, "correct horse", KIND_BACKUP).expect_err("truncated"),
            archive_error()
        );

        let mut extended = archive.clone();
        extended.push(0);
        assert_eq!(
            open_archive(&extended, "correct horse", KIND_BACKUP).expect_err("trailing"),
            archive_error()
        );

        assert_eq!(
            open_archive(&archive, "correct horse", KIND_EXPORT_JSON).expect_err("kind"),
            archive_error()
        );
    }

    #[test]
    fn bad_magic_and_oversized_length_are_rejected_before_kdf() {
        let payload = b"snapshot-bytes";
        let manifest = manifest(payload);
        let archive = seal_archive(KIND_BACKUP, "correct horse", &manifest, payload).expect("seal");

        let mut bad_magic = archive.clone();
        bad_magic[0] = b'X';
        assert_eq!(
            open_archive(&bad_magic, "correct horse", KIND_BACKUP).expect_err("magic"),
            archive_error()
        );

        let header = ArchiveHeader {
            kind: KIND_BACKUP,
            kdf_profile: 1,
            salt: [0u8; 16],
            nonce: [0u8; 24],
            plaintext_len: MAX_PLAINTEXT_BYTES + 1,
        };
        let mut oversized = header.encode().to_vec();
        oversized.extend_from_slice(&[0u8; 32]);
        assert_eq!(
            open_archive(&oversized, "correct horse", KIND_BACKUP).expect_err("oversized"),
            archive_error()
        );

        let mut unknown_kdf = archive.clone();
        unknown_kdf[10] = 99;
        assert_eq!(
            open_archive(&unknown_kdf, "correct horse", KIND_BACKUP).expect_err("kdf"),
            archive_error()
        );
        assert!(open_archive(&archive[..HEADER_LEN - 1], "correct horse", KIND_BACKUP).is_err());
    }

    #[test]
    fn header_salt_and_nonce_tampering_is_rejected() {
        let payload = b"snapshot-bytes";
        let manifest = manifest(payload);
        let archive = seal_archive(KIND_BACKUP, "correct horse", &manifest, payload).expect("seal");
        for offset in [11usize, 27usize] {
            let mut tampered = archive.clone();
            tampered[offset] ^= 1;
            assert_eq!(
                open_archive(&tampered, "correct horse", KIND_BACKUP)
                    .expect_err("tampered header must fail"),
                archive_error()
            );
        }
    }

    #[test]
    fn manifest_size_mismatch_is_rejected() {
        let payload = b"snapshot-bytes";
        let mut bad_manifest = manifest(payload);
        bad_manifest.payload_size_bytes += 1;
        let archive =
            seal_archive(KIND_BACKUP, "correct horse", &bad_manifest, payload).expect("seal");
        assert_eq!(
            open_archive(&archive, "correct horse", KIND_BACKUP).expect_err("size"),
            archive_error()
        );
    }

    #[test]
    fn backup_snapshot_contains_database_contents() {
        use crate::storage::SqliteStorage;
        use std::sync::Arc;
        use veyra_core::testing::{FakeClock, FakeIdGenerator};

        let dir = tempfile::tempdir().expect("tempdir");
        let clock = Arc::new(FakeClock::new(
            std::time::UNIX_EPOCH + std::time::Duration::from_hours(490_896),
        ));
        let ids = Arc::new(FakeIdGenerator::new("test"));
        let storage = SqliteStorage::open_in_memory(clock, ids).expect("storage");
        storage
            .set_setting("ui.theme", &serde_json::json!("dark"))
            .expect("setting");
        let archive_path = dir.path().join("backup.veyra");
        let manifest = storage
            .create_encrypted_backup(&archive_path, "passphrase")
            .expect("backup");
        let archive = std::fs::read(&archive_path).expect("read archive");
        let (opened, payload) = open_archive(&archive, "passphrase", KIND_BACKUP).expect("open");
        assert_eq!(opened, manifest);
        let snapshot_path = dir.path().join("snapshot.sqlite");
        std::fs::write(&snapshot_path, payload).expect("write snapshot");
        let conn = rusqlite::Connection::open(&snapshot_path).expect("open snapshot");
        let value: String = conn
            .query_row(
                "SELECT value_json FROM setting WHERE key = 'ui.theme'",
                [],
                |row| row.get(0),
            )
            .expect("setting row");
        assert_eq!(value, "\"dark\"");
        let version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("schema version");
        assert_eq!(version, 1);
    }

    #[test]
    fn manifest_checksum_mismatch_is_rejected() {
        let payload = b"snapshot-bytes";
        let mut bad_manifest = manifest(payload);
        bad_manifest.payload_sha256 = "b".repeat(64);
        let archive =
            seal_archive(KIND_BACKUP, "correct horse", &bad_manifest, payload).expect("seal");
        assert_eq!(
            open_archive(&archive, "correct horse", KIND_BACKUP).expect_err("checksum"),
            archive_error()
        );
    }

    #[test]
    fn empty_passphrase_is_validation_error_and_salts_differ() {
        let payload = b"snapshot-bytes";
        let manifest = manifest(payload);
        let error = seal_archive(KIND_BACKUP, "", &manifest, payload).expect_err("empty");
        assert_eq!(error.code(), "validation_failed");
        let first = seal_archive(KIND_BACKUP, "passphrase", &manifest, payload).expect("seal");
        let second = seal_archive(KIND_BACKUP, "passphrase", &manifest, payload).expect("seal");
        assert_ne!(first[11..27], second[11..27], "salts must differ");
        assert_ne!(first[27..51], second[27..51], "nonces must differ");
    }
}
