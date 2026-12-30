//! Passphrase-protected D-15 fallback file store.
//!
//! Format v1 uses two authenticated artifacts in a dedicated owner-only directory
//! (outside the `SQLite` database):
//!
//! - `store.meta` (`VYRSMET1`): an Argon2id (64 MiB, t=3, p=1, Argon2id v0x13)
//!   wrapped metadata blob containing a random 16-byte store identifier and a
//!   random 32-byte store master key. The passphrase-derived key is used only to
//!   wrap/unwrap this metadata; it is not used directly for secret values.
//! - `key-<sha256(key-name)>.vkey` (`VYRKEY01`): an envelope-encrypted secret.
//!   Each write generates a fresh 32-byte data-encryption key (DEK) and fresh
//!   24-byte XChaCha20-Poly1305 nonces. The DEK is wrapped by the store master key;
//!   the secret is encrypted by the DEK. AAD binds the fixed format domain, the
//!   store identifier, the key name and the complete authenticated header so files
//!   cannot be swapped between keys or stores.
//!
//! `create` and `open` are separate: creation requires an empty owner-only
//! directory and initializes authenticated metadata; opening requires existing
//! authenticated metadata and a correct passphrase. Wrong passphrases, corrupt
//! metadata/files, unsupported versions/profiles and invalid KDF parameters all
//! produce one generic authentication/format error. A missing metadata file while
//! other entries exist fails closed rather than silently bootstrapping a new store.
//!
//! On Linux and macOS, permissions are enforced through directory-relative
//! `rustix` file descriptors (`O_NOFOLLOW`, `O_NONBLOCK`, exact owner UID, exact
//! `0700` directory / `0600` file modes), bounded reads and same-directory
//! temp-file publication. New metadata is published with `linkat(2)` so concurrent
//! `create` calls cannot clobber each other; per-key updates use `renameat(2)` and
//! are last-writer-wins. On macOS, an audited `acl_get_fd_np` check rejects any
//! extended ACL on the root directory and every opened/created file, failing closed
//! when ACL state cannot be verified. Callers must supply a root path whose ancestor
//! directories are owner-controlled (the store verifies the final directory and
//! every file it opens/creates, but does not audit ancestor ACLs or symlinks).
//!
//! On Windows, the passphrase-wrapped fallback is compiled only with the non-default
//! `windows-file-fallback` feature and remains fail-closed (`Unsupported`) by default
//! until native Windows 11 runtime verification is recorded. The feature-gated
//! implementation requires a local fixed NTFS volume, rejects reparse points and
//! unsafe path forms, bounds the root path so fixed store file names fit within
//! `MAX_PATH`, requires an existing parent directory on `create` (missing ancestors
//! are not created), creates objects with a protected owner-only DACL, verifies
//! owner/DACL on every opened/created handle, and uses handle-based renames/deletes.
//! Other non-Linux/macOS/Windows targets remain fail-closed. Windows Credential
//! Manager is the primary Windows mechanism. Native Windows/macOS runtime evidence
//! remains an explicit D-15/M1-06/M7 condition.
//!
//! Rollback of a previously valid ciphertext file is not cryptographically
//! prevented; D-22 host identity checks/M6 flows must detect identity mismatches.
//! Secret-store directories must be excluded from data exports and standard
//! backups (D-22 identity restoration is distinct from data restoration).

use std::fmt;
#[cfg(not(all(target_os = "windows", feature = "windows-file-fallback")))]
use std::path::Path;

use veyra_core::error::PlatformError;
use veyra_core::ports::{SecretBytes, SecretKey, SecretStore, SecretStoreCapability};

use super::SecretPassphrase;

#[cfg(all(target_os = "windows", feature = "windows-file-fallback"))]
mod windows;
#[cfg(any(test, all(target_os = "windows", feature = "windows-file-fallback")))]
mod windows_path;

#[cfg(all(target_os = "windows", feature = "windows-file-fallback"))]
use std::fs::File;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::fs::{DirBuilder, File};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::io::{Read as _, Write as _};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
use argon2::{Algorithm, Argon2, Params, Version};
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
use chacha20poly1305::aead::{Aead, Payload};
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use rustix::fs::{AtFlags, Dir, Mode, OFlags};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use rustix::io::Errno;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
use sha2::{Digest as _, Sha256};
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
use zeroize::{Zeroize as _, Zeroizing};

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
use super::MAX_SECRET_BYTES;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
use crate::secure_random::SecureRandom;

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const META_MAGIC: &[u8; 8] = b"VYRSMET1";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FILE_MAGIC: &[u8; 8] = b"VYRKEY01";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FORMAT_VERSION: u8 = 1;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const CIPHER_XCHACHA20_POLY1305: u8 = 1;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const KDF_ARGON2ID_V13: u8 = 1;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const KDF_PROFILE_BASELINE_V1: u8 = 1;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const ARGON2_M_COST_KIB: u32 = 65_536;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const ARGON2_T_COST: u32 = 3;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const ARGON2_P_COST: u32 = 1;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const SALT_LEN: usize = 16;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const NONCE_LEN: usize = 24;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const STORE_ID_LEN: usize = 16;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const MASTER_KEY_LEN: usize = 32;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const DEK_LEN: usize = 32;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const TAG_LEN: usize = 16;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const META_HEADER_LEN: usize = 8 + 1 + 1 + 1 + 1 + 1 + 4 + 4 + 4 + SALT_LEN + NONCE_LEN + 4;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const META_PLAINTEXT_LEN: usize = STORE_ID_LEN + MASTER_KEY_LEN;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const META_FILE_LEN: usize = META_HEADER_LEN + META_PLAINTEXT_LEN + TAG_LEN;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FILE_PREFIX_LEN: usize = 8 + 1 + 1 + 1 + 4 + NONCE_LEN;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FILE_HEADER_LEN: usize = FILE_PREFIX_LEN + DEK_LEN + TAG_LEN + NONCE_LEN;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FILE_OVERHEAD: usize = FILE_HEADER_LEN + TAG_LEN;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const MAX_FILE_LEN: usize = FILE_OVERHEAD + MAX_SECRET_BYTES;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const META_FILE_NAME: &str = "store.meta";
#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
)))]
const UNSUPPORTED_PLATFORM_REASON: &str =
    "passphrase-wrapped file fallback is not enabled on this platform";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const AUTH_FAILED_REASON: &str = "secret store file is invalid or authentication failed";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const UNSAFE_PATH_REASON: &str = "secret store path is unsafe";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const UNSAFE_PERMISSIONS_REASON: &str = "secret store permissions are not owner-only";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FILE_READ_FAILED_REASON: &str = "secret store file read failed";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FILE_WRITE_FAILED_REASON: &str = "secret store file operation failed";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const NOT_INITIALIZED_REASON: &str = "secret store is not initialized";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const NOT_EMPTY_REASON: &str = "secret store directory is not empty";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const ENTRY_EXISTS_REASON: &str = "secret store entry already exists";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const CRYPTO_FAILED_REASON: &str = "secret store cryptographic operation failed";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const SECURE_RANDOM_REASON: &str = "secure random is unavailable";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const META_AAD_DOMAIN: &[u8] = b"veyra-secret-store-meta-v1\0";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FILE_DEK_AAD_DOMAIN: &[u8] = b"veyra-secret-store-dek-v1\0";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const FILE_VALUE_AAD_DOMAIN: &[u8] = b"veyra-secret-store-value-v1\0";
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
const HEX: &[u8; 16] = b"0123456789abcdef";

/// Passphrase-protected file fallback for the approved D-15 policy.
///
/// The store is explicitly created (`create`) or unlocked (`open`) with a
/// [`SecretPassphrase`]; the passphrase is consumed and zeroized during metadata
/// unwrap/wrap and is not retained inside the store. The unlocked in-memory store
/// holds only the wrapped-metadata-derived master key and store identifier.
pub struct FileFallbackSecretStore {
    #[cfg(any(
        target_os = "linux",
        target_os = "macos",
        all(target_os = "windows", feature = "windows-file-fallback")
    ))]
    root_dir: File,
    #[cfg(all(target_os = "windows", feature = "windows-file-fallback"))]
    root_path: std::path::PathBuf,
    #[cfg(any(
        target_os = "linux",
        target_os = "macos",
        all(target_os = "windows", feature = "windows-file-fallback")
    ))]
    store_id: [u8; STORE_ID_LEN],
    #[cfg(any(
        target_os = "linux",
        target_os = "macos",
        all(target_os = "windows", feature = "windows-file-fallback")
    ))]
    master_key: Zeroizing<[u8; MASTER_KEY_LEN]>,
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        all(target_os = "windows", feature = "windows-file-fallback")
    )))]
    _private: (),
}

impl fmt::Debug for FileFallbackSecretStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("FileFallbackSecretStore([redacted])")
    }
}

impl FileFallbackSecretStore {
    /// Explicitly initializes a new fallback store in an empty owner-only
    /// directory.
    ///
    /// The directory must be absolute. It is created with mode `0700` if absent;
    /// an existing insecure or non-empty directory is rejected. The passphrase is
    /// used only to wrap the random store master key and is zeroized when this
    /// function returns.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Invalid`] for an invalid/non-absolute path or
    /// non-empty directory, [`PlatformError::Unsupported`] on platforms where the
    /// fallback is not enabled, or an I/O/cryptographic error when initialization
    /// fails.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub fn create(
        root: impl AsRef<Path>,
        passphrase: SecretPassphrase,
    ) -> Result<Self, PlatformError> {
        let root = root.as_ref();
        validate_root_path(root)?;
        let root_dir = open_or_create_root(root)?;
        if !directory_is_empty(&root_dir)? {
            return Err(PlatformError::Invalid(NOT_EMPTY_REASON.to_owned()));
        }
        let store_id = random_array::<STORE_ID_LEN>()?;
        let mut master_key = Zeroizing::new([0_u8; MASTER_KEY_LEN]);
        fill_random(master_key.as_mut_slice())?;
        let metadata = wrap_metadata(&passphrase, &store_id, &master_key)?;
        drop(passphrase);
        write_new_atomic(&root_dir, META_FILE_NAME, &metadata)?;
        Ok(Self {
            root_dir,
            store_id,
            master_key,
        })
    }

    /// Explicitly initializes a new fallback store (unsupported on this platform).
    ///
    /// # Errors
    ///
    /// Always returns [`PlatformError::Unsupported`] on platforms where the
    /// owner-only file fallback is not enabled.
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        all(target_os = "windows", feature = "windows-file-fallback")
    )))]
    pub fn create(
        _root: impl AsRef<Path>,
        _passphrase: SecretPassphrase,
    ) -> Result<Self, PlatformError> {
        Err(PlatformError::Unsupported(
            UNSUPPORTED_PLATFORM_REASON.to_owned(),
        ))
    }

    /// Unlocks an existing fallback store with its passphrase.
    ///
    /// Metadata must exist and authenticate; a missing metadata file with a
    /// non-empty directory, a wrong passphrase, corrupt metadata, unsupported
    /// format/version/KDF parameters or unsafe paths/permissions fail closed with
    /// a generic authentication failure. The passphrase is zeroized when this
    /// function returns.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Unavailable`] when the store is not initialized,
    /// [`PlatformError::Invalid`] for unsafe paths/permissions, or the uniform
    /// authentication/format error when the passphrase or metadata is invalid.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub fn open(
        root: impl AsRef<Path>,
        passphrase: SecretPassphrase,
    ) -> Result<Self, PlatformError> {
        let root = root.as_ref();
        validate_root_path(root)?;
        let root_dir = open_existing_root(root)?;
        let metadata = match read_file_at(&root_dir, META_FILE_NAME, META_FILE_LEN) {
            Ok(bytes) => bytes,
            Err(ReadFailure::NotFound) => {
                if directory_is_empty(&root_dir)? {
                    return Err(PlatformError::Unavailable(
                        NOT_INITIALIZED_REASON.to_owned(),
                    ));
                }
                return Err(auth_error());
            }
            Err(failure) => return Err(failure.into_platform()),
        };
        let (store_id, master_key) = unwrap_metadata(&metadata, &passphrase)?;
        drop(passphrase);
        Ok(Self {
            root_dir,
            store_id,
            master_key,
        })
    }

    /// Unlocks an existing fallback store (unsupported on this platform).
    ///
    /// # Errors
    ///
    /// Always returns [`PlatformError::Unsupported`] on platforms where the
    /// owner-only file fallback is not enabled.
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        all(target_os = "windows", feature = "windows-file-fallback")
    )))]
    pub fn open(
        _root: impl AsRef<Path>,
        _passphrase: SecretPassphrase,
    ) -> Result<Self, PlatformError> {
        Err(PlatformError::Unsupported(
            UNSUPPORTED_PLATFORM_REASON.to_owned(),
        ))
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn verify_root(&self) -> Result<(), PlatformError> {
        validate_root_file(&self.root_dir).map_err(ReadFailure::into_platform)
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn get_inner(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError> {
        self.verify_root()?;
        let file_name = secret_file_name(key);
        let bytes = match read_file_at(&self.root_dir, &file_name, MAX_FILE_LEN) {
            Ok(bytes) => bytes,
            Err(ReadFailure::NotFound) => return Ok(None),
            Err(failure) => return Err(failure.into_platform()),
        };
        unwrap_secret(&self.store_id, &self.master_key, key, &bytes).map(Some)
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn set_inner(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError> {
        self.verify_root()?;
        if value.expose_secret().len() > MAX_SECRET_BYTES {
            return Err(PlatformError::Invalid(format!(
                "secret exceeds maximum supported length of {MAX_SECRET_BYTES} bytes"
            )));
        }
        let file_name = secret_file_name(key);
        match read_file_at(&self.root_dir, &file_name, MAX_FILE_LEN) {
            Ok(existing) => {
                let _ = unwrap_secret(&self.store_id, &self.master_key, key, &existing)?;
            }
            Err(ReadFailure::NotFound) => {}
            Err(failure) => return Err(failure.into_platform()),
        }
        let wrapped = wrap_secret(&self.store_id, &self.master_key, key, value.expose_secret())?;
        write_atomic(&self.root_dir, &file_name, &wrapped)
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn delete_inner(&self, key: &SecretKey) -> Result<(), PlatformError> {
        self.verify_root()?;
        let file_name = secret_file_name(key);
        match rustix::fs::openat(
            &self.root_dir,
            &file_name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
        ) {
            Ok(file) => {
                let file = File::from(file);
                validate_regular_file(&file).map_err(ReadFailure::into_platform)?;
            }
            Err(Errno::NOENT) => return Ok(()),
            Err(Errno::LOOP) => {
                return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
            }
            Err(_) => return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned())),
        }
        match rustix::fs::unlinkat(&self.root_dir, &file_name, AtFlags::empty()) {
            Ok(()) | Err(Errno::NOENT) => {
                let _ = rustix::fs::fsync(&self.root_dir);
                Ok(())
            }
            Err(_) => Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned())),
        }
    }
}

impl SecretStore for FileFallbackSecretStore {
    fn get(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError> {
        #[cfg(any(
            target_os = "linux",
            target_os = "macos",
            all(target_os = "windows", feature = "windows-file-fallback")
        ))]
        {
            self.get_inner(key)
        }
        #[cfg(not(any(
            target_os = "linux",
            target_os = "macos",
            all(target_os = "windows", feature = "windows-file-fallback")
        )))]
        {
            let _ = key;
            Err(PlatformError::Unsupported(
                UNSUPPORTED_PLATFORM_REASON.to_owned(),
            ))
        }
    }

    fn set(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError> {
        #[cfg(any(
            target_os = "linux",
            target_os = "macos",
            all(target_os = "windows", feature = "windows-file-fallback")
        ))]
        {
            self.set_inner(key, value)
        }
        #[cfg(not(any(
            target_os = "linux",
            target_os = "macos",
            all(target_os = "windows", feature = "windows-file-fallback")
        )))]
        {
            let _ = (key, value);
            Err(PlatformError::Unsupported(
                UNSUPPORTED_PLATFORM_REASON.to_owned(),
            ))
        }
    }

    fn delete(&self, key: &SecretKey) -> Result<(), PlatformError> {
        #[cfg(any(
            target_os = "linux",
            target_os = "macos",
            all(target_os = "windows", feature = "windows-file-fallback")
        ))]
        {
            self.delete_inner(key)
        }
        #[cfg(not(any(
            target_os = "linux",
            target_os = "macos",
            all(target_os = "windows", feature = "windows-file-fallback")
        )))]
        {
            let _ = key;
            Err(PlatformError::Unsupported(
                UNSUPPORTED_PLATFORM_REASON.to_owned(),
            ))
        }
    }

    fn capability(&self) -> SecretStoreCapability {
        #[cfg(any(
            target_os = "linux",
            target_os = "macos",
            all(target_os = "windows", feature = "windows-file-fallback")
        ))]
        {
            SecretStoreCapability::FileFallback
        }
        #[cfg(not(any(
            target_os = "linux",
            target_os = "macos",
            all(target_os = "windows", feature = "windows-file-fallback")
        )))]
        {
            SecretStoreCapability::None
        }
    }
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
enum ReadFailure {
    NotFound,
    UnsafePath,
    UnsafePermissions,
    Invalid,
    Io,
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
impl ReadFailure {
    fn into_platform(self) -> PlatformError {
        match self {
            Self::UnsafePath => PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()),
            Self::UnsafePermissions => PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON.to_owned()),
            Self::Invalid => auth_error(),
            Self::NotFound | Self::Io => PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()),
        }
    }
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn auth_error() -> PlatformError {
    PlatformError::Io(AUTH_FAILED_REASON.to_owned())
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn crypto_error() -> PlatformError {
    PlatformError::Io(CRYPTO_FAILED_REASON.to_owned())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn validate_root_path(root: &Path) -> Result<(), PlatformError> {
    if !root.is_absolute() || root.file_name().is_none() {
        return Err(PlatformError::Invalid(
            "secret store root must be an absolute directory path".to_owned(),
        ));
    }
    if root
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn verify_no_extended_acl(file: &File) -> Result<(), ReadFailure> {
    use std::ffi::{c_int, c_void};
    use std::os::fd::AsRawFd as _;

    unsafe extern "C" {
        fn acl_get_fd_np(fd: c_int, acl_type: c_int) -> *mut c_void;
        fn acl_free(acl: *mut c_void) -> c_int;
    }
    // From Apple's <sys/acl.h>: the only ACL type macOS supports for files.
    const ACL_TYPE_EXTENDED: c_int = 0x0000_0100;

    // SAFETY: `file.as_raw_fd()` is a valid open descriptor for the duration of
    // the call. `acl_get_fd_np` returns either null (with errno) or an allocated
    // ACL handle; no borrowed pointers escape this block.
    let acl = unsafe { acl_get_fd_np(file.as_raw_fd(), ACL_TYPE_EXTENDED) };
    if acl.is_null() {
        let error = std::io::Error::last_os_error();
        // Apple documents ENOENT when the object has no extended ACL. Every
        // other failure is treated as "cannot verify" and fails closed.
        if error.kind() == std::io::ErrorKind::NotFound {
            return Ok(());
        }
        return Err(ReadFailure::Io);
    }
    // SAFETY: `acl` is a non-null handle returned by `acl_get_fd_np`; it is
    // freed exactly once and its return value is ignored.
    let _ = unsafe { acl_free(acl) };
    Err(ReadFailure::UnsafePermissions)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn validate_root_file(file: &File) -> Result<(), ReadFailure> {
    let metadata = file.metadata().map_err(|_| ReadFailure::Io)?;
    if !metadata.is_dir() {
        return Err(ReadFailure::UnsafePath);
    }
    if metadata.uid() != rustix::process::geteuid().as_raw() {
        return Err(ReadFailure::UnsafePermissions);
    }
    if metadata.mode() & 0o7777 != 0o700 {
        return Err(ReadFailure::UnsafePermissions);
    }
    #[cfg(target_os = "macos")]
    verify_no_extended_acl(file)?;
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn validate_regular_file(file: &File) -> Result<(), ReadFailure> {
    let metadata = file.metadata().map_err(|_| ReadFailure::Io)?;
    if !metadata.is_file() {
        return Err(ReadFailure::UnsafePath);
    }
    if metadata.uid() != rustix::process::geteuid().as_raw() {
        return Err(ReadFailure::UnsafePermissions);
    }
    if metadata.mode() & 0o7777 != 0o600 {
        return Err(ReadFailure::UnsafePermissions);
    }
    #[cfg(target_os = "macos")]
    verify_no_extended_acl(file)?;
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn open_existing_root(root: &Path) -> Result<File, PlatformError> {
    match rustix::fs::open(
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    ) {
        Ok(fd) => {
            let file = File::from(fd);
            validate_root_file(&file).map_err(ReadFailure::into_platform)?;
            Ok(file)
        }
        Err(Errno::NOENT) => Err(PlatformError::Unavailable(
            NOT_INITIALIZED_REASON.to_owned(),
        )),
        Err(error) if error == Errno::LOOP || error == Errno::NOTDIR => {
            Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()))
        }
        Err(Errno::ACCESS) => Err(PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON.to_owned())),
        Err(_) => Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned())),
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn open_or_create_root(root: &Path) -> Result<File, PlatformError> {
    match open_existing_root(root) {
        Ok(file) => return Ok(file),
        Err(PlatformError::Unavailable(_)) => {}
        Err(error) => return Err(error),
    }
    let mut builder = DirBuilder::new();
    builder.recursive(true).mode(0o700);
    match builder.create(root) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned())),
    }
    open_existing_root(root)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn directory_is_empty(root: &File) -> Result<bool, PlatformError> {
    let mut directory =
        Dir::read_from(root).map_err(|_| PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()))?;
    for entry in &mut directory {
        let entry = entry.map_err(|_| PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()))?;
        let name = entry.file_name().to_bytes();
        if name != b"." && name != b".." {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn read_file_at(root: &File, name: &str, max_len: usize) -> Result<Vec<u8>, ReadFailure> {
    let fd = match rustix::fs::openat(
        root,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    ) {
        Ok(fd) => fd,
        Err(Errno::NOENT) => return Err(ReadFailure::NotFound),
        Err(Errno::LOOP) => return Err(ReadFailure::UnsafePath),
        Err(_) => return Err(ReadFailure::Io),
    };
    let file = File::from(fd);
    validate_regular_file(&file)?;
    let length = usize::try_from(file.metadata().map_err(|_| ReadFailure::Io)?.len())
        .map_err(|_| ReadFailure::Invalid)?;
    if length > max_len {
        return Err(ReadFailure::Invalid);
    }
    let mut bytes = Vec::with_capacity(length);
    let mut limited = file.take(
        u64::try_from(max_len)
            .map_err(|_| ReadFailure::Io)?
            .saturating_add(1),
    );
    limited
        .read_to_end(&mut bytes)
        .map_err(|_| ReadFailure::Io)?;
    if bytes.len() != length || bytes.len() > max_len {
        return Err(ReadFailure::Invalid);
    }
    Ok(bytes)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn write_atomic(root: &File, target: &str, bytes: &[u8]) -> Result<(), PlatformError> {
    match rustix::fs::openat(
        root,
        target,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    ) {
        Ok(fd) => {
            let file = File::from(fd);
            validate_regular_file(&file).map_err(ReadFailure::into_platform)?;
        }
        Err(Errno::NOENT) => {}
        Err(Errno::LOOP) => {
            return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
        }
        Err(_) => return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned())),
    }

    let (temp_name, mut file) = create_temp_file(root)?;
    let write_result = file.write_all(bytes).and_then(|()| file.sync_all());
    if write_result.is_err() {
        drop(file);
        let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
        return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
    }
    #[cfg(target_os = "macos")]
    if verify_no_extended_acl(&file).is_err() {
        drop(file);
        let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
        return Err(PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON.to_owned()));
    }
    drop(file);
    if rustix::fs::renameat(root, &temp_name, root, target).is_err() {
        let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
        return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
    }
    let _ = rustix::fs::fsync(root);
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn write_new_atomic(root: &File, target: &str, bytes: &[u8]) -> Result<(), PlatformError> {
    let (temp_name, mut file) = create_temp_file(root)?;
    let write_result = file.write_all(bytes).and_then(|()| file.sync_all());
    if write_result.is_err() {
        drop(file);
        let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
        return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
    }
    #[cfg(target_os = "macos")]
    if verify_no_extended_acl(&file).is_err() {
        drop(file);
        let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
        return Err(PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON.to_owned()));
    }
    drop(file);
    match rustix::fs::linkat(root, &temp_name, root, target, AtFlags::empty()) {
        Ok(()) => {
            let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
            let _ = rustix::fs::fsync(root);
            Ok(())
        }
        Err(Errno::EXIST) => {
            let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
            Err(PlatformError::Invalid(ENTRY_EXISTS_REASON.to_owned()))
        }
        Err(error) if error == Errno::LOOP || error == Errno::NOTDIR => {
            let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
            Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()))
        }
        Err(_) => {
            let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
            Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()))
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn create_temp_file(root: &File) -> Result<(String, File), PlatformError> {
    for _ in 0..4 {
        let random = random_array::<16>()?;
        let temp_name = format!(".tmp-{}", hex_encode(&random));
        match rustix::fs::openat(
            root,
            &temp_name,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::from_raw_mode(0o600),
        ) {
            Ok(fd) => {
                let file = File::from(fd);
                let Ok(metadata) = file.metadata() else {
                    drop(file);
                    let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
                    return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
                };
                if !metadata.is_file()
                    || metadata.uid() != rustix::process::geteuid().as_raw()
                    || metadata.mode() & 0o7777 != 0o600
                {
                    drop(file);
                    let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
                    return Err(PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON.to_owned()));
                }
                #[cfg(target_os = "macos")]
                if verify_no_extended_acl(&file).is_err() {
                    drop(file);
                    let _ = rustix::fs::unlinkat(root, &temp_name, AtFlags::empty());
                    return Err(PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON.to_owned()));
                }
                return Ok((temp_name, file));
            }
            Err(Errno::EXIST) => {}
            Err(Errno::LOOP) => {
                return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
            }
            Err(_) => return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned())),
        }
    }
    Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()))
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn fill_random(destination: &mut [u8]) -> Result<(), PlatformError> {
    SecureRandom::new()
        .fill(destination)
        .map_err(|_| PlatformError::Unavailable(SECURE_RANDOM_REASON.to_owned()))
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn random_array<const N: usize>() -> Result<[u8; N], PlatformError> {
    let mut bytes = [0_u8; N];
    fill_random(&mut bytes)?;
    Ok(bytes)
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn hex_encode(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn secret_file_name(key: &SecretKey) -> String {
    let digest = Sha256::digest(key.as_str().as_bytes());
    let mut name = String::with_capacity(4 + digest.len() * 2 + 5);
    name.push_str("key-");
    name.push_str(&hex_encode(digest.as_slice()));
    name.push_str(".vkey");
    name
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn derive_kek(
    passphrase: &SecretPassphrase,
    salt: &[u8; SALT_LEN],
) -> Result<Zeroizing<[u8; 32]>, PlatformError> {
    let params = Params::new(ARGON2_M_COST_KIB, ARGON2_T_COST, ARGON2_P_COST, Some(32))
        .map_err(|_| crypto_error())?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0_u8; 32]);
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, key.as_mut_slice())
        .map_err(|_| crypto_error())?;
    Ok(key)
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn build_file_aad(
    domain: &[u8],
    store_id: &[u8; STORE_ID_LEN],
    key: &SecretKey,
    header: &[u8],
) -> Vec<u8> {
    let mut aad =
        Vec::with_capacity(domain.len() + STORE_ID_LEN + key.as_str().len() + 1 + header.len());
    aad.extend_from_slice(domain);
    aad.extend_from_slice(store_id);
    aad.extend_from_slice(key.as_str().as_bytes());
    aad.push(0);
    aad.extend_from_slice(header);
    aad
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
struct MetaHeader {
    salt: [u8; SALT_LEN],
    nonce: [u8; NONCE_LEN],
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
impl MetaHeader {
    fn encode(&self) -> [u8; META_HEADER_LEN] {
        let mut bytes = [0_u8; META_HEADER_LEN];
        bytes[0..8].copy_from_slice(META_MAGIC);
        bytes[8] = FORMAT_VERSION;
        bytes[9] = KDF_ARGON2ID_V13;
        bytes[10] = KDF_PROFILE_BASELINE_V1;
        bytes[11] = CIPHER_XCHACHA20_POLY1305;
        bytes[12] = 0;
        bytes[13..17].copy_from_slice(&ARGON2_M_COST_KIB.to_be_bytes());
        bytes[17..21].copy_from_slice(&ARGON2_T_COST.to_be_bytes());
        bytes[21..25].copy_from_slice(&ARGON2_P_COST.to_be_bytes());
        bytes[25..41].copy_from_slice(&self.salt);
        bytes[41..65].copy_from_slice(&self.nonce);
        bytes[65..69].copy_from_slice(
            &u32::try_from(META_PLAINTEXT_LEN)
                .unwrap_or(u32::MAX)
                .to_be_bytes(),
        );
        bytes
    }

    fn parse(bytes: &[u8; META_HEADER_LEN]) -> Result<Self, PlatformError> {
        if &bytes[0..8] != META_MAGIC
            || bytes[8] != FORMAT_VERSION
            || bytes[9] != KDF_ARGON2ID_V13
            || bytes[10] != KDF_PROFILE_BASELINE_V1
            || bytes[11] != CIPHER_XCHACHA20_POLY1305
            || bytes[12] != 0
        {
            return Err(auth_error());
        }
        let m_cost = u32::from_be_bytes([bytes[13], bytes[14], bytes[15], bytes[16]]);
        let t_cost = u32::from_be_bytes([bytes[17], bytes[18], bytes[19], bytes[20]]);
        let p_cost = u32::from_be_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
        let plaintext_len = u32::from_be_bytes([bytes[65], bytes[66], bytes[67], bytes[68]]);
        if m_cost != ARGON2_M_COST_KIB
            || t_cost != ARGON2_T_COST
            || p_cost != ARGON2_P_COST
            || usize::try_from(plaintext_len).ok() != Some(META_PLAINTEXT_LEN)
        {
            return Err(auth_error());
        }
        let mut salt = [0_u8; SALT_LEN];
        salt.copy_from_slice(&bytes[25..41]);
        let mut nonce = [0_u8; NONCE_LEN];
        nonce.copy_from_slice(&bytes[41..65]);
        Ok(Self { salt, nonce })
    }
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn wrap_metadata(
    passphrase: &SecretPassphrase,
    store_id: &[u8; STORE_ID_LEN],
    master_key: &[u8; MASTER_KEY_LEN],
) -> Result<Vec<u8>, PlatformError> {
    let header = MetaHeader {
        salt: random_array::<SALT_LEN>()?,
        nonce: random_array::<NONCE_LEN>()?,
    }
    .encode();
    let mut aad = Vec::with_capacity(META_AAD_DOMAIN.len() + META_HEADER_LEN);
    aad.extend_from_slice(META_AAD_DOMAIN);
    aad.extend_from_slice(&header);
    let key = derive_kek(
        passphrase,
        &header[25..41].try_into().map_err(|_| crypto_error())?,
    )?;
    let cipher = XChaCha20Poly1305::new_from_slice(key.as_slice()).map_err(|_| crypto_error())?;
    let mut plaintext = Zeroizing::new([0_u8; META_PLAINTEXT_LEN]);
    plaintext[..STORE_ID_LEN].copy_from_slice(store_id);
    plaintext[STORE_ID_LEN..].copy_from_slice(master_key);
    let mut nonce = [0_u8; NONCE_LEN];
    nonce.copy_from_slice(&header[41..65]);
    let ciphertext = cipher
        .encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: plaintext.as_slice(),
                aad: &aad,
            },
        )
        .map_err(|_| crypto_error())?;
    let mut output = Vec::with_capacity(META_FILE_LEN);
    output.extend_from_slice(&header);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn unwrap_metadata(
    bytes: &[u8],
    passphrase: &SecretPassphrase,
) -> Result<([u8; STORE_ID_LEN], Zeroizing<[u8; MASTER_KEY_LEN]>), PlatformError> {
    if bytes.len() != META_FILE_LEN {
        return Err(auth_error());
    }
    let header_bytes: &[u8; META_HEADER_LEN] = bytes[..META_HEADER_LEN]
        .try_into()
        .map_err(|_| auth_error())?;
    let header = MetaHeader::parse(header_bytes)?;
    let mut aad = Vec::with_capacity(META_AAD_DOMAIN.len() + META_HEADER_LEN);
    aad.extend_from_slice(META_AAD_DOMAIN);
    aad.extend_from_slice(bytes[..META_HEADER_LEN].as_ref());
    let key = derive_kek(passphrase, &header.salt)?;
    let cipher = XChaCha20Poly1305::new_from_slice(key.as_slice()).map_err(|_| auth_error())?;
    let plaintext = Zeroizing::new(
        cipher
            .decrypt(
                &XNonce::from(header.nonce),
                Payload {
                    msg: &bytes[META_HEADER_LEN..],
                    aad: &aad,
                },
            )
            .map_err(|_| auth_error())?,
    );
    if plaintext.len() != META_PLAINTEXT_LEN {
        return Err(auth_error());
    }
    let mut store_id = [0_u8; STORE_ID_LEN];
    store_id.copy_from_slice(&plaintext[..STORE_ID_LEN]);
    let mut master_key = Zeroizing::new([0_u8; MASTER_KEY_LEN]);
    master_key.copy_from_slice(&plaintext[STORE_ID_LEN..]);
    Ok((store_id, master_key))
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
struct FilePrefix {
    secret_len: usize,
    wrap_nonce: [u8; NONCE_LEN],
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
impl FilePrefix {
    fn encode(&self) -> [u8; FILE_PREFIX_LEN] {
        let mut bytes = [0_u8; FILE_PREFIX_LEN];
        bytes[0..8].copy_from_slice(FILE_MAGIC);
        bytes[8] = FORMAT_VERSION;
        bytes[9] = CIPHER_XCHACHA20_POLY1305;
        bytes[10] = 0;
        bytes[11..15].copy_from_slice(
            &u32::try_from(self.secret_len)
                .unwrap_or(u32::MAX)
                .to_be_bytes(),
        );
        bytes[15..39].copy_from_slice(&self.wrap_nonce);
        bytes
    }

    fn parse(bytes: &[u8; FILE_PREFIX_LEN]) -> Result<Self, PlatformError> {
        if &bytes[0..8] != FILE_MAGIC
            || bytes[8] != FORMAT_VERSION
            || bytes[9] != CIPHER_XCHACHA20_POLY1305
            || bytes[10] != 0
        {
            return Err(auth_error());
        }
        let secret_len = usize::try_from(u32::from_be_bytes([
            bytes[11], bytes[12], bytes[13], bytes[14],
        ]))
        .map_err(|_| auth_error())?;
        if secret_len > MAX_SECRET_BYTES {
            return Err(auth_error());
        }
        let mut wrap_nonce = [0_u8; NONCE_LEN];
        wrap_nonce.copy_from_slice(&bytes[15..39]);
        Ok(Self {
            secret_len,
            wrap_nonce,
        })
    }
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn wrap_secret(
    store_id: &[u8; STORE_ID_LEN],
    master_key: &[u8; MASTER_KEY_LEN],
    key: &SecretKey,
    secret: &[u8],
) -> Result<Vec<u8>, PlatformError> {
    let wrap_nonce = random_array::<NONCE_LEN>()?;
    let prefix = FilePrefix {
        secret_len: secret.len(),
        wrap_nonce,
    }
    .encode();
    let value_nonce = random_array::<NONCE_LEN>()?;
    let mut dek = Zeroizing::new([0_u8; DEK_LEN]);
    fill_random(dek.as_mut_slice())?;
    let dek_aad = build_file_aad(FILE_DEK_AAD_DOMAIN, store_id, key, &prefix);
    let master_cipher =
        XChaCha20Poly1305::new_from_slice(master_key).map_err(|_| crypto_error())?;
    let wrapped_dek = master_cipher
        .encrypt(
            &XNonce::from(wrap_nonce),
            Payload {
                msg: dek.as_slice(),
                aad: &dek_aad,
            },
        )
        .map_err(|_| crypto_error())?;
    if wrapped_dek.len() != DEK_LEN + TAG_LEN {
        return Err(crypto_error());
    }
    let mut header = [0_u8; FILE_HEADER_LEN];
    header[..FILE_PREFIX_LEN].copy_from_slice(&prefix);
    header[FILE_PREFIX_LEN..FILE_PREFIX_LEN + DEK_LEN + TAG_LEN].copy_from_slice(&wrapped_dek);
    header[FILE_PREFIX_LEN + DEK_LEN + TAG_LEN..].copy_from_slice(&value_nonce);
    let value_aad = build_file_aad(FILE_VALUE_AAD_DOMAIN, store_id, key, &header);
    let value_cipher =
        XChaCha20Poly1305::new_from_slice(dek.as_slice()).map_err(|_| crypto_error())?;
    let ciphertext = value_cipher
        .encrypt(
            &XNonce::from(value_nonce),
            Payload {
                msg: secret,
                aad: &value_aad,
            },
        )
        .map_err(|_| crypto_error())?;
    let mut output = Vec::with_capacity(FILE_HEADER_LEN + ciphertext.len());
    output.extend_from_slice(&header);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
))]
fn unwrap_secret(
    store_id: &[u8; STORE_ID_LEN],
    master_key: &[u8; MASTER_KEY_LEN],
    key: &SecretKey,
    bytes: &[u8],
) -> Result<SecretBytes, PlatformError> {
    if bytes.len() < FILE_OVERHEAD || bytes.len() > MAX_FILE_LEN {
        return Err(auth_error());
    }
    let prefix_bytes: &[u8; FILE_PREFIX_LEN] = bytes[..FILE_PREFIX_LEN]
        .try_into()
        .map_err(|_| auth_error())?;
    let prefix = FilePrefix::parse(prefix_bytes)?;
    let expected_len = FILE_OVERHEAD
        .checked_add(prefix.secret_len)
        .ok_or_else(auth_error)?;
    if bytes.len() != expected_len {
        return Err(auth_error());
    }
    let wrapped_dek = &bytes[FILE_PREFIX_LEN..FILE_PREFIX_LEN + DEK_LEN + TAG_LEN];
    let dek_aad = build_file_aad(
        FILE_DEK_AAD_DOMAIN,
        store_id,
        key,
        &bytes[..FILE_PREFIX_LEN],
    );
    let master_cipher = XChaCha20Poly1305::new_from_slice(master_key).map_err(|_| auth_error())?;
    let dek = Zeroizing::new(
        master_cipher
            .decrypt(
                &XNonce::from(prefix.wrap_nonce),
                Payload {
                    msg: wrapped_dek,
                    aad: &dek_aad,
                },
            )
            .map_err(|_| auth_error())?,
    );
    if dek.len() != DEK_LEN {
        return Err(auth_error());
    }
    let mut header = [0_u8; FILE_HEADER_LEN];
    header.copy_from_slice(&bytes[..FILE_HEADER_LEN]);
    let value_aad = build_file_aad(FILE_VALUE_AAD_DOMAIN, store_id, key, &header);
    let value_nonce: [u8; NONCE_LEN] = bytes[FILE_PREFIX_LEN + DEK_LEN + TAG_LEN..FILE_HEADER_LEN]
        .try_into()
        .map_err(|_| auth_error())?;
    let value_cipher =
        XChaCha20Poly1305::new_from_slice(dek.as_slice()).map_err(|_| auth_error())?;
    let mut plaintext = value_cipher
        .decrypt(
            &XNonce::from(value_nonce),
            Payload {
                msg: &bytes[FILE_HEADER_LEN..],
                aad: &value_aad,
            },
        )
        .map_err(|_| auth_error())?;
    if plaintext.len() != prefix.secret_len {
        plaintext.zeroize();
        return Err(auth_error());
    }
    Ok(SecretBytes::new(plaintext))
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use std::os::unix::fs::MetadataExt as _;

    use tempfile::tempdir;

    use super::{
        FILE_MAGIC, FILE_OVERHEAD, FileFallbackSecretStore, MAX_SECRET_BYTES, META_FILE_LEN,
        META_FILE_NAME, META_HEADER_LEN, META_MAGIC, PlatformError, SecretBytes, SecretKey,
        SecretPassphrase, SecretStore, SecretStoreCapability, open_existing_root,
        open_or_create_root, secret_file_name, unwrap_metadata, wrap_metadata, write_new_atomic,
    };

    const _: () = assert!(super::MAX_FILE_LEN > MAX_SECRET_BYTES);
    const _: () = assert!(META_HEADER_LEN < META_FILE_LEN);

    #[allow(clippy::expect_used)]
    fn passphrase(value: &str) -> SecretPassphrase {
        SecretPassphrase::new(value).expect("passphrase")
    }

    #[allow(clippy::expect_used)]
    fn root_fixture() -> tempfile::TempDir {
        tempdir().expect("temp dir")
    }

    #[allow(clippy::expect_used)]
    fn store_in(root: &std::path::Path) -> FileFallbackSecretStore {
        FileFallbackSecretStore::create(root, passphrase("correct horse battery staple"))
            .expect("create fallback store")
    }

    #[allow(clippy::expect_used)]
    fn root_entries(root: &std::path::Path) -> Vec<String> {
        std::fs::read_dir(root)
            .expect("read root")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    #[test]
    fn shared_fallback_contract_roundtrip_replace_delete_and_no_plaintext() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let store = store_in(&root);
        assert_eq!(store.capability(), SecretStoreCapability::FileFallback);
        assert_eq!(format!("{store:?}"), "FileFallbackSecretStore([redacted])");

        let key = SecretKey::parse("host_identity").expect("key");
        assert!(store.get(&key).expect("missing").is_none());
        let first = SecretBytes::new(b"FIRST_SECRET_CANARY".to_vec());
        let second = SecretBytes::new(b"SECOND_SECRET_CANARY".to_vec());
        store.set(&key, &first).expect("set first");
        assert_eq!(
            store
                .get(&key)
                .expect("get first")
                .expect("present")
                .expose_secret(),
            b"FIRST_SECRET_CANARY"
        );
        store.set(&key, &second).expect("replace");
        assert_eq!(
            store
                .get(&key)
                .expect("get second")
                .expect("present")
                .expose_secret(),
            b"SECOND_SECRET_CANARY"
        );
        assert_eq!(
            std::fs::metadata(&root).expect("root metadata").mode() & 0o7777,
            0o700
        );
        let entries = root_entries(&root);
        assert_eq!(entries.len(), 2);
        assert!(entries.contains(&META_FILE_NAME.to_owned()));
        let key_file_name = secret_file_name(&key);
        assert!(entries.contains(&key_file_name));
        assert!(!key_file_name.contains("host_identity"));
        let mut all_bytes = Vec::new();
        for entry in &entries {
            all_bytes.extend(std::fs::read(root.join(entry)).expect("read store file"));
        }
        assert!(
            !all_bytes
                .windows(b"FIRST_SECRET_CANARY".len())
                .any(|w| w == b"FIRST_SECRET_CANARY")
        );
        assert!(
            !all_bytes
                .windows(b"SECOND_SECRET_CANARY".len())
                .any(|w| w == b"SECOND_SECRET_CANARY")
        );
        let meta = std::fs::read(root.join(META_FILE_NAME)).expect("meta");
        assert_eq!(&meta[..8], META_MAGIC);
        assert_eq!(meta.len(), META_FILE_LEN);
        let key_file = std::fs::read(root.join(&key_file_name)).expect("key file");
        assert_eq!(&key_file[..8], FILE_MAGIC);
        assert_eq!(
            key_file.len(),
            FILE_OVERHEAD + b"SECOND_SECRET_CANARY".len()
        );
        assert_eq!(
            std::fs::metadata(root.join(&key_file_name))
                .expect("metadata")
                .mode()
                & 0o7777,
            0o600
        );

        store.delete(&key).expect("delete");
        store.delete(&key).expect("delete missing idempotent");
        assert!(store.get(&key).expect("get after delete").is_none());
        assert_eq!(root_entries(&root), vec![META_FILE_NAME.to_owned()]);
    }

    #[test]
    fn wrong_passphrase_and_corrupted_metadata_are_uniform_failures() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let store = store_in(&root);
        let key = SecretKey::parse("hf_token").expect("key");
        store
            .set(&key, &SecretBytes::new(b"token-value".to_vec()))
            .expect("set");
        drop(store);

        let wrong = FileFallbackSecretStore::open(&root, passphrase("wrong passphrase"))
            .expect_err("wrong passphrase");
        assert_eq!(
            wrong,
            PlatformError::Io("secret store file is invalid or authentication failed".to_owned())
        );
        assert!(!wrong.to_string().contains("token-value"));

        let meta_path = root.join(META_FILE_NAME);
        let original_meta = std::fs::read(&meta_path).expect("meta");
        let corruptions: &[(usize, u8)] = &[
            (0, original_meta[0] ^ 0x01),
            (8, original_meta[8] ^ 0x01),
            (9, original_meta[9] ^ 0x01),
            (10, original_meta[10] ^ 0x01),
            (11, original_meta[11] ^ 0x01),
            (12, original_meta[12] ^ 0x01),
            (13, original_meta[13] ^ 0x01),
            (17, original_meta[17] ^ 0x01),
            (21, original_meta[21] ^ 0x01),
            (25, original_meta[25] ^ 0x01),
            (40, original_meta[40] ^ 0x01),
            (41, original_meta[41] ^ 0x01),
            (64, original_meta[64] ^ 0x01),
            (65, original_meta[65] ^ 0x01),
            (META_HEADER_LEN, original_meta[META_HEADER_LEN] ^ 0x01),
            (100, original_meta[100] ^ 0x01),
        ];
        for (offset, value) in corruptions {
            let mut tampered = original_meta.clone();
            tampered[*offset] = *value;
            std::fs::write(&meta_path, &tampered).expect("write tampered metadata");
            let error =
                FileFallbackSecretStore::open(&root, passphrase("correct horse battery staple"))
                    .expect_err("tampered metadata");
            assert_eq!(
                error,
                PlatformError::Io(
                    "secret store file is invalid or authentication failed".to_owned()
                )
            );
        }
        for tampered in [
            original_meta[..META_FILE_LEN - 1].to_vec(),
            [original_meta.clone(), vec![0]].concat(),
        ] {
            std::fs::write(&meta_path, &tampered).expect("write truncated/extended metadata");
            assert!(
                FileFallbackSecretStore::open(&root, passphrase("correct horse battery staple"))
                    .is_err()
            );
        }

        std::fs::write(&meta_path, &original_meta).expect("restore metadata");
        let reopened =
            FileFallbackSecretStore::open(&root, passphrase("correct horse battery staple"))
                .expect("reopen");
        assert_eq!(
            reopened
                .get(&key)
                .expect("get")
                .expect("present")
                .expose_secret(),
            b"token-value"
        );
    }

    #[test]
    fn missing_metadata_with_entries_fails_closed_and_create_distinguishes_setup() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let store = store_in(&root);
        let key = SecretKey::parse("host_identity").expect("key");
        store
            .set(&key, &SecretBytes::new(b"secret".to_vec()))
            .expect("set");
        drop(store);
        std::fs::remove_file(root.join(META_FILE_NAME)).expect("remove metadata");
        let error =
            FileFallbackSecretStore::open(&root, passphrase("correct horse battery staple"))
                .expect_err("missing metadata with secret must fail");
        assert_eq!(
            error,
            PlatformError::Io("secret store file is invalid or authentication failed".to_owned())
        );
        assert!(FileFallbackSecretStore::create(&root, passphrase("new passphrase")).is_err());
        let empty = dir.path().join("empty");
        std::fs::create_dir(&empty).expect("empty dir");
        std::fs::set_permissions(&empty, std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .expect("empty dir mode");
        let error =
            FileFallbackSecretStore::open(&empty, passphrase("correct horse battery staple"))
                .expect_err("uninitialized store");
        assert_eq!(
            error,
            PlatformError::Unavailable("secret store is not initialized".to_owned())
        );
    }

    #[test]
    fn key_file_tampering_key_swap_and_cross_store_copy_are_rejected() {
        let dir_a = root_fixture();
        let root_a = dir_a.path().join("secrets");
        let store_a = store_in(&root_a);
        let key_a = SecretKey::parse("host_identity").expect("a");
        let key_b = SecretKey::parse("data_key").expect("b");
        store_a
            .set(&key_a, &SecretBytes::new(b"secret-a".to_vec()))
            .expect("set a");
        store_a
            .set(&key_b, &SecretBytes::new(b"secret-b".to_vec()))
            .expect("set b");
        drop(store_a);

        let store =
            FileFallbackSecretStore::open(&root_a, passphrase("correct horse battery staple"))
                .expect("open store");
        let file_a = root_a.join(secret_file_name(&key_a));
        let original_a = std::fs::read(&file_a).expect("file a");
        let length = original_a.len();
        for offset in [
            0,
            8,
            9,
            10,
            11,
            14,
            15,
            25,
            39,
            40,
            70,
            71,
            86,
            87,
            100,
            length - 1,
        ] {
            let mut tampered = original_a.clone();
            tampered[offset] ^= 0x01;
            std::fs::write(&file_a, &tampered).expect("tamper");
            let error = store.get(&key_a).expect_err("tampered file must fail");
            assert_eq!(
                error,
                PlatformError::Io(
                    "secret store file is invalid or authentication failed".to_owned()
                )
            );
        }
        for tampered in [
            original_a[..length - 1].to_vec(),
            [original_a.clone(), vec![0]].concat(),
        ] {
            std::fs::write(&file_a, &tampered).expect("truncate/extend");
            assert!(store.get(&key_a).is_err());
        }
        std::fs::write(&file_a, &original_a).expect("restore a");
        std::fs::copy(&file_a, root_a.join(secret_file_name(&key_b))).expect("swap files");
        let error = store.get(&key_b).expect_err("key swap must fail");
        assert_eq!(
            error,
            PlatformError::Io("secret store file is invalid or authentication failed".to_owned())
        );
        drop(store);

        let dir_b = root_fixture();
        let root_b = dir_b.path().join("secrets");
        let store_b = store_in(&root_b);
        store_b
            .set(&key_a, &SecretBytes::new(b"other".to_vec()))
            .expect("set other");
        drop(store_b);
        std::fs::copy(&file_a, root_b.join(secret_file_name(&key_a))).expect("cross-store copy");
        let store_b =
            FileFallbackSecretStore::open(&root_b, passphrase("correct horse battery staple"))
                .expect("open b");
        let error = store_b
            .get(&key_a)
            .expect_err("cross-store transplant must fail");
        assert_eq!(
            error,
            PlatformError::Io("secret store file is invalid or authentication failed".to_owned())
        );
    }

    #[test]
    fn corrupt_existing_file_is_not_overwritten_by_set() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let store = store_in(&root);
        let key = SecretKey::parse("host_identity").expect("key");
        store
            .set(&key, &SecretBytes::new(b"original".to_vec()))
            .expect("set");
        let file_path = root.join(secret_file_name(&key));
        let mut bytes = std::fs::read(&file_path).expect("read");
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        std::fs::write(&file_path, &bytes).expect("corrupt");
        let error = store
            .set(&key, &SecretBytes::new(b"replacement".to_vec()))
            .expect_err("must not overwrite corrupt file");
        assert_eq!(
            error,
            PlatformError::Io("secret store file is invalid or authentication failed".to_owned())
        );
        assert_eq!(std::fs::read(&file_path).expect("read after"), bytes);
    }

    #[test]
    fn permissions_symlinks_and_unsafe_file_types_are_rejected() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let store = store_in(&root);
        let key = SecretKey::parse("host_identity").expect("key");
        store
            .set(&key, &SecretBytes::new(b"secret".to_vec()))
            .expect("set");
        let key_path = root.join(secret_file_name(&key));

        std::fs::set_permissions(
            &key_path,
            std::os::unix::fs::PermissionsExt::from_mode(0o644),
        )
        .expect("chmod file");
        assert!(matches!(store.get(&key), Err(PlatformError::Invalid(_))));
        assert!(matches!(
            store.set(&key, &SecretBytes::new(b"other".to_vec())),
            Err(PlatformError::Invalid(_))
        ));
        std::fs::set_permissions(
            &key_path,
            std::os::unix::fs::PermissionsExt::from_mode(0o600),
        )
        .expect("restore file mode");

        std::fs::set_permissions(&root, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .expect("chmod root");
        assert!(matches!(store.get(&key), Err(PlatformError::Invalid(_))));
        std::fs::set_permissions(&root, std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .expect("restore root");

        let symlink_root = dir.path().join("symlink-root");
        std::os::unix::fs::symlink(&root, &symlink_root).expect("symlink root");
        assert!(matches!(
            FileFallbackSecretStore::open(
                &symlink_root,
                passphrase("correct horse battery staple")
            ),
            Err(PlatformError::Invalid(_))
        ));

        let dir_root = dir.path().join("dir-root");
        let dir_store = store_in(&dir_root);
        let symlink_path = dir_root.join(secret_file_name(&key));
        std::os::unix::fs::symlink(&key_path, &symlink_path).expect("symlink key file");
        assert!(matches!(
            dir_store.get(&key),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(
            dir_store.set(&key, &SecretBytes::new(b"x".to_vec())),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(
            dir_store.delete(&key),
            Err(PlatformError::Invalid(_))
        ));

        let directory_root = dir.path().join("directory-root");
        let directory_store = store_in(&directory_root);
        std::fs::create_dir(directory_root.join(secret_file_name(&key))).expect("key as directory");
        assert!(directory_store.get(&key).is_err());
        assert!(
            directory_store
                .set(&key, &SecretBytes::new(b"x".to_vec()))
                .is_err()
        );

        let insecure = dir.path().join("insecure");
        std::fs::create_dir(&insecure).expect("insecure dir");
        std::fs::set_permissions(
            &insecure,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .expect("chmod insecure");
        assert!(matches!(
            FileFallbackSecretStore::create(&insecure, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(
            FileFallbackSecretStore::open(&insecure, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));
    }

    #[test]
    fn oversize_values_and_failed_updates_preserve_existing_secret_and_cleanup() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let store = store_in(&root);
        let key = SecretKey::parse("host_identity").expect("key");
        store
            .set(&key, &SecretBytes::new(b"original".to_vec()))
            .expect("set");
        let too_large = SecretBytes::new(vec![0x55; MAX_SECRET_BYTES + 1]);
        assert!(matches!(
            store.set(&key, &too_large),
            Err(PlatformError::Invalid(_))
        ));
        assert_eq!(
            store
                .get(&key)
                .expect("get")
                .expect("present")
                .expose_secret(),
            b"original"
        );
        let entries = root_entries(&root);
        assert_eq!(entries.len(), 2);
        assert!(!entries.iter().any(|name| name.starts_with(".tmp-")));
        let exact = SecretBytes::new(vec![0x42; MAX_SECRET_BYTES]);
        store.set(&key, &exact).expect("max size set");
        assert_eq!(
            store
                .get(&key)
                .expect("get")
                .expect("present")
                .expose_secret()
                .len(),
            MAX_SECRET_BYTES
        );
    }

    #[test]
    fn metadata_format_validation_rejects_every_header_field() {
        let store_id = [0x11_u8; super::STORE_ID_LEN];
        let master_key = [0x22_u8; super::MASTER_KEY_LEN];
        let pass = passphrase("correct horse battery staple");
        let valid = wrap_metadata(&pass, &store_id, &master_key).expect("metadata");
        assert_eq!(valid.len(), META_FILE_LEN);
        assert_eq!(&valid[..8], META_MAGIC);
        let (parsed_id, parsed_key) = unwrap_metadata(&valid, &pass).expect("unwrap");
        assert_eq!(parsed_id, store_id);
        assert_eq!(*parsed_key, master_key);

        for offset in [
            0_usize, 8, 9, 10, 11, 12, 13, 16, 17, 20, 21, 24, 25, 40, 41, 64, 65, 68, 69, 100,
        ] {
            let mut tampered = valid.clone();
            tampered[offset] ^= 0x01;
            assert!(unwrap_metadata(&tampered, &pass).is_err());
        }
        assert!(unwrap_metadata(&valid[..META_FILE_LEN - 1], &pass).is_err());
        assert!(unwrap_metadata(&[valid.clone(), vec![0]].concat(), &pass).is_err());
        assert_eq!(
            META_HEADER_LEN + super::META_PLAINTEXT_LEN + super::TAG_LEN,
            META_FILE_LEN
        );
    }

    #[test]
    fn missing_root_is_not_created_by_open_and_create_requires_empty_directory() {
        let dir = root_fixture();
        let missing = dir.path().join("missing");
        assert_eq!(
            FileFallbackSecretStore::open(&missing, passphrase("correct horse battery staple"))
                .expect_err("missing root"),
            PlatformError::Unavailable("secret store is not initialized".to_owned())
        );
        assert!(!missing.exists());
        let non_empty = dir.path().join("non-empty");
        std::fs::create_dir(&non_empty).expect("dir");
        std::fs::write(non_empty.join("unrelated"), b"x").expect("file");
        std::fs::set_permissions(
            &non_empty,
            std::os::unix::fs::PermissionsExt::from_mode(0o700),
        )
        .expect("mode");
        let error =
            FileFallbackSecretStore::create(&non_empty, passphrase("correct horse battery staple"))
                .expect_err("non-empty root");
        assert_eq!(
            error,
            PlatformError::Invalid("secret store directory is not empty".to_owned())
        );
    }

    #[test]
    fn debug_and_errors_never_contain_passphrase_key_or_secret() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let phrase = "PASSPHRASE_REDaction_CANARY";
        let store = FileFallbackSecretStore::create(&root, passphrase(phrase)).expect("create");
        let key = SecretKey::parse("host_identity").expect("key");
        store
            .set(&key, &SecretBytes::new(b"SECRET_REDaction_CANARY".to_vec()))
            .expect("set");
        let debug = format!("{store:?}");
        assert!(!debug.contains(phrase));
        assert!(!debug.contains("SECRET_REDaction_CANARY"));
        assert!(!debug.contains("host_identity"));
        let wrong = FileFallbackSecretStore::open(&root, passphrase("wrong")).expect_err("wrong");
        let message = wrong.to_string();
        assert!(!message.contains(phrase));
        assert!(!message.contains("SECRET_REDaction_CANARY"));
        assert!(!message.contains("host_identity"));
    }

    #[test]
    fn relative_roots_and_oversized_files_are_rejected() {
        let relative = std::path::Path::new("relative-secrets");
        assert!(matches!(
            FileFallbackSecretStore::create(relative, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(
            FileFallbackSecretStore::open(relative, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let store = store_in(&root);
        let key = SecretKey::parse("host_identity").expect("key");
        let file_path = root.join(secret_file_name(&key));
        std::fs::write(&file_path, vec![0_u8; super::MAX_FILE_LEN + 1]).expect("oversized");
        std::fs::set_permissions(
            &file_path,
            std::os::unix::fs::PermissionsExt::from_mode(0o600),
        )
        .expect("mode");
        let error = store.get(&key).expect_err("oversized file");
        assert_eq!(
            error,
            PlatformError::Io("secret store file is invalid or authentication failed".to_owned())
        );
    }

    #[test]
    fn new_metadata_publication_does_not_clobber_existing_target() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let root_dir = open_or_create_root(&root).expect("root");
        write_new_atomic(&root_dir, "target.meta", b"first").expect("first");
        let error = write_new_atomic(&root_dir, "target.meta", b"second")
            .expect_err("second must not clobber");
        assert_eq!(
            error,
            PlatformError::Invalid("secret store entry already exists".to_owned())
        );
        assert_eq!(
            std::fs::read(root.join("target.meta")).expect("read"),
            b"first"
        );
        assert_eq!(root_entries(&root), vec!["target.meta".to_owned()]);
    }

    #[test]
    fn fifo_and_metadata_symlink_are_rejected_without_blocking() {
        let dir = root_fixture();
        let root = dir.path().join("secrets");
        let store = store_in(&root);
        let key = SecretKey::parse("host_identity").expect("key");
        let root_dir = open_existing_root(&root).expect("root handle");
        let fifo_name = secret_file_name(&key);
        rustix::fs::mkfifoat(
            &root_dir,
            &fifo_name,
            rustix::fs::Mode::from_raw_mode(0o600),
        )
        .expect("mkfifo");
        assert!(matches!(store.get(&key), Err(PlatformError::Invalid(_))));
        assert!(matches!(
            store.set(&key, &SecretBytes::new(b"x".to_vec())),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(store.delete(&key), Err(PlatformError::Invalid(_))));

        let meta_copy = dir.path().join("meta-copy");
        std::fs::copy(root.join(META_FILE_NAME), &meta_copy).expect("copy metadata");
        std::fs::set_permissions(
            &meta_copy,
            std::os::unix::fs::PermissionsExt::from_mode(0o600),
        )
        .expect("mode");
        std::fs::remove_file(root.join(META_FILE_NAME)).expect("remove metadata");
        std::os::unix::fs::symlink(&meta_copy, root.join(META_FILE_NAME))
            .expect("symlink metadata");
        assert!(matches!(
            FileFallbackSecretStore::open(&root, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));
        assert!(meta_copy.exists());
    }

    #[test]
    fn file_layout_bounds_are_consistent() {
        assert_eq!(FILE_OVERHEAD, super::FILE_HEADER_LEN + super::TAG_LEN);
        let key = SecretKey::parse("host_identity").expect("key");
        let first = secret_file_name(&key);
        let second = secret_file_name(&key);
        assert_eq!(first, second);
        assert!(first.starts_with("key-"));
        assert!(
            std::path::Path::new(&first)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("vkey"))
        );
        assert_eq!(first.len(), 4 + 64 + 5);
    }
}
