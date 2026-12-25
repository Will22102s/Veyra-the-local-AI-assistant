//! Export bundle assembly and JSON serialization (`M1-05`).
//!
//! Default exports exclude sensitive memory items, device keys, pairing/session data,
//! audit logs, idempotency/caches, tokens, data keys, raw audio and host-local model
//! paths. Plaintext JSON is returned to the caller (the host/CLI owns file permissions and
//! warnings); passphrase-encrypted export archives use the same archive format as backups.

use rusqlite::{Connection, TransactionBehavior};
use veyra_core::conversation::ConversationFilter;
use veyra_core::error::VeyraError;
use veyra_core::export::{
    EXPORT_VERSION, ExportBundle, ExportConversation, ExportHostInfo, ExportInstallation,
};
use veyra_core::model::ModelIdentity;
use veyra_core::time::Timestamp;
use zeroize::Zeroizing;

use crate::backup::{
    ArchiveManifest, KIND_EXPORT_JSON, model_identities_for_conn, open_archive, seal_archive,
    sha256_hex,
};
use crate::conversations::{
    list_conversations_sync, list_messages_for_conversation, list_turns_for_conversation,
};
use crate::error::{json_encode_failed, map_sqlite};
use crate::memory_store::list_memory_sync;
use crate::models::{
    license_acceptances_sync, list_installations_sync, list_profiles_sync, load_identity,
};
use crate::operations::{get_host_identity_sync, list_settings_sync};
use crate::storage::SqliteStorage;

/// Options controlling what an export includes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExportOptions {
    /// Include memory items marked `sensitive` (default `false`; they are omitted from
    /// default exports per `STORAGE_DESIGN` §9).
    pub include_sensitive_memory: bool,
}

fn bundle_from_conn(
    conn: &Connection,
    now: Timestamp,
    options: ExportOptions,
) -> Result<ExportBundle, VeyraError> {
    let conversations = list_conversations_sync(conn, &ConversationFilter::default())?;
    let mut exported_conversations = Vec::with_capacity(conversations.len());
    for conversation in conversations {
        let turns = list_turns_for_conversation(conn, &conversation.id)?;
        let messages = list_messages_for_conversation(conn, &conversation.id)?;
        exported_conversations.push(ExportConversation {
            conversation,
            turns,
            messages,
        });
    }
    let memory = list_memory_sync(conn, options.include_sensitive_memory)?;
    let profiles = list_profiles_sync(conn)?;
    let installations = list_installations_sync(conn)?
        .into_iter()
        .map(|installation| {
            let identity: ModelIdentity = load_identity(conn, &installation.identity_id)?
                .ok_or_else(|| {
                    VeyraError::Storage(
                        "installation references a missing model identity".to_owned(),
                    )
                })?;
            Ok(ExportInstallation {
                id: installation.id,
                identity_id: installation.identity_id,
                display_name: installation.display_name,
                enabled: installation.enabled,
                default_for: installation.default_for,
                verification: installation.verification,
                identity,
            })
        })
        .collect::<Result<Vec<_>, VeyraError>>()?;
    let settings = list_settings_sync(conn)?;
    let license_acceptances = license_acceptances_sync(conn)?;
    let host_info = get_host_identity_sync(conn)?.map(|host| ExportHostInfo {
        host_id: host.host_id,
        public_key: host.public_key,
        key_fingerprint: host.key_fingerprint,
        created_at: host.created_at,
        key_storage: host.key_storage.as_str().to_owned(),
    });
    Ok(ExportBundle {
        export_version: EXPORT_VERSION,
        exported_at: now,
        host_info,
        conversations: exported_conversations,
        memory,
        profiles,
        installations,
        settings,
        license_acceptances,
        benchmark_results: Vec::new(),
    })
}

impl SqliteStorage {
    /// Builds the canonical [`ExportBundle`] from a consistent read snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored rows are invalid or an installation
    /// references a missing identity.
    pub fn export_bundle(&self, options: &ExportOptions) -> Result<ExportBundle, VeyraError> {
        let mut conn = self.lock();
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(|error| map_sqlite(&error, "begin export snapshot"))?;
        let bundle = bundle_from_conn(&transaction, self.clock.now(), *options)?;
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "end export snapshot"))?;
        Ok(bundle)
    }

    /// Serializes an export bundle as pretty JSON.
    ///
    /// Plaintext JSON is sensitive data; callers writing it to disk are responsible for
    /// explicit opt-in/warnings and restrictive permissions (or use
    /// [`Self::create_encrypted_export`]).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Internal`] if serialization fails or [`VeyraError::Storage`]
    /// for invalid database state.
    pub fn export_bundle_json(&self, options: &ExportOptions) -> Result<String, VeyraError> {
        let bundle = self.export_bundle(options)?;
        serde_json::to_string_pretty(&bundle).map_err(|_| json_encode_failed("export bundle"))
    }

    /// Produces a passphrase-encrypted export archive using the M1-05 archive format.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for an empty passphrase,
    /// [`VeyraError::ResourceExhausted`] for oversized payloads, or storage errors.
    pub fn create_encrypted_export(
        &self,
        options: &ExportOptions,
        passphrase: &str,
    ) -> Result<Vec<u8>, VeyraError> {
        let (bundle, schema_version, model_identities) = {
            let mut conn = self.lock();
            let transaction = conn
                .transaction_with_behavior(TransactionBehavior::Deferred)
                .map_err(|error| map_sqlite(&error, "begin export snapshot"))?;
            let bundle = bundle_from_conn(&transaction, self.clock.now(), *options)?;
            let schema_version = SqliteStorage::schema_version(&transaction)?;
            let model_identities = model_identities_for_conn(&transaction)?;
            transaction
                .commit()
                .map_err(|error| map_sqlite(&error, "end export snapshot"))?;
            (bundle, schema_version, model_identities)
        };
        let payload =
            serde_json::to_vec_pretty(&bundle).map_err(|_| json_encode_failed("export bundle"))?;
        let manifest = ArchiveManifest {
            schema_version,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            created_at: self.clock.now(),
            payload_size_bytes: u64::try_from(payload.len()).map_err(|_| {
                VeyraError::ResourceExhausted("export payload too large".to_owned())
            })?,
            payload_sha256: sha256_hex(&payload),
            model_identities,
        };
        seal_archive(KIND_EXPORT_JSON, passphrase, &manifest, &payload)
    }
}

/// Decrypts and validates a passphrase-encrypted export archive into an [`ExportBundle`].
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] for an empty passphrase, a single generic
/// [`VeyraError::Storage`] error for wrong passphrase/corrupt archive,
/// [`VeyraError::Storage`] when the decrypted payload is not a valid export bundle, or
/// [`VeyraError::Unsupported`] for an unsupported export format version.
pub fn decrypt_export_archive(
    archive: &[u8],
    passphrase: &str,
) -> Result<ExportBundle, VeyraError> {
    let (_manifest, payload) = open_archive(archive, passphrase, KIND_EXPORT_JSON)?;
    let payload = Zeroizing::new(payload);
    let bundle: ExportBundle = serde_json::from_slice(&payload)
        .map_err(|_| VeyraError::Storage("export archive payload is invalid".to_owned()))?;
    if bundle.export_version != EXPORT_VERSION {
        return Err(VeyraError::Unsupported(format!(
            "unsupported export version {}",
            bundle.export_version
        )));
    }
    Ok(bundle)
}

#[cfg(test)]
mod tests {
    use super::{ExportOptions, decrypt_export_archive};
    use crate::backup::{ArchiveManifest, KIND_EXPORT_JSON, seal_archive, sha256_hex};
    use veyra_core::error::VeyraError;
    use veyra_core::export::{EXPORT_VERSION, ExportBundle};
    use veyra_core::time::Timestamp;

    #[test]
    fn decrypt_export_archive_rejects_unsupported_version() {
        let bundle = ExportBundle {
            export_version: EXPORT_VERSION + 1,
            exported_at: Timestamp::from_unix_millis(1_767_225_600_000),
            host_info: None,
            conversations: Vec::new(),
            memory: Vec::new(),
            profiles: Vec::new(),
            installations: Vec::new(),
            settings: Vec::new(),
            license_acceptances: Vec::new(),
            benchmark_results: Vec::new(),
        };
        let payload = serde_json::to_vec(&bundle).expect("serialize");
        let manifest = ArchiveManifest {
            schema_version: 1,
            app_version: "0.1.0".to_owned(),
            created_at: Timestamp::from_unix_millis(1_767_225_600_000),
            payload_size_bytes: u64::try_from(payload.len()).expect("size"),
            payload_sha256: sha256_hex(&payload),
            model_identities: Vec::new(),
        };
        let archive =
            seal_archive(KIND_EXPORT_JSON, "passphrase", &manifest, &payload).expect("seal");
        let error = decrypt_export_archive(&archive, "passphrase").expect_err("unsupported");
        assert!(matches!(error, VeyraError::Unsupported(_)));
    }

    #[test]
    fn export_options_default_excludes_sensitive_memory() {
        assert!(!ExportOptions::default().include_sensitive_memory);
    }
}
