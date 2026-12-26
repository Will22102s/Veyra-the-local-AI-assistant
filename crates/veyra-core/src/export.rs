//! Canonical export model (`ExportBundle`, M1-05).
//!
//! `docs/STORAGE_DESIGN.md` §8 defines the export fields. The bundle lives in `veyra-core`
//! so `veyra-storage` depends only on `veyra-core`; the host/CLI maps it to JSON/JSONL
//! later. The bundle deliberately excludes device keys, pairing sessions, tokens, data
//! keys, logs, raw audio and host-local model paths. Sensitive memory items are omitted
//! by default (see `ExportOptions` in `veyra-storage`).

use serde::{Deserialize, Serialize};

use crate::conversation::{Conversation, Message, Turn};
use crate::ids::{HostId, InstallationId, ModelIdentityId};
use crate::installation::{TaskProfile, VerificationState};
use crate::memory::MemoryItem;
use crate::model::ModelIdentity;
use crate::profile::AssistantProfile;
use crate::selection::LicenseAcceptance;
use crate::time::Timestamp;

/// Version of the canonical export bundle format.
pub const EXPORT_VERSION: u32 = 1;

/// Public host identity information included in an export.
///
/// Private key material is never stored in `SQLite` and is never exported. No absolute
/// paths, hostnames or OS usernames are included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportHostInfo {
    /// Host identifier (`host_<32 hex>`).
    pub host_id: HostId,
    /// Host public key (public material only).
    pub public_key: String,
    /// Host key fingerprint (SPKI SHA-256 when applicable).
    pub key_fingerprint: String,
    /// When the host identity record was created.
    pub created_at: Timestamp,
    /// Storage label for the host private key (`os_keychain` or `file_fallback`).
    pub key_storage: String,
}

/// One conversation together with its turns and messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportConversation {
    /// Conversation record.
    pub conversation: Conversation,
    /// Turns ordered by `seq`.
    pub turns: Vec<Turn>,
    /// Messages ordered by `seq`.
    pub messages: Vec<Message>,
}

/// Installation and immutable model identity included in an export.
///
/// The host-local `Installation.local_path` is intentionally omitted
/// (`INTERFACE_CONTRACTS` §2.2: never sent on the wire).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportInstallation {
    /// Installation identifier.
    pub id: InstallationId,
    /// Immutable model identity reference.
    pub identity_id: ModelIdentityId,
    /// User-editable display name (presentation only).
    pub display_name: String,
    /// Whether the installation is enabled for selection.
    pub enabled: bool,
    /// Task profiles this installation is a default for.
    pub default_for: Vec<TaskProfile>,
    /// Current verification state (including verified hash/timestamp when present).
    pub verification: VerificationState,
    /// Immutable model identity record.
    pub identity: ModelIdentity,
}

/// Non-secret setting entry included in an export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportSetting {
    /// Validated setting key.
    pub key: String,
    /// Setting value as JSON.
    pub value: serde_json::Value,
    /// When the setting was last updated.
    pub updated_at: Timestamp,
}

/// Finalized license acceptance included in an export (`STORAGE_DESIGN` §3.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportLicenseAcceptance {
    /// Model identity the acceptance belongs to.
    pub identity_id: ModelIdentityId,
    /// License acceptance record.
    pub acceptance: LicenseAcceptance,
}

/// Canonical export bundle (`STORAGE_DESIGN` §8).
///
/// `benchmark_results` is a reserved field: schema v1 has no benchmark table (Phase 2),
/// so it is always empty in Phase 1 exports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportBundle {
    /// Export format version ([`EXPORT_VERSION`]).
    pub export_version: u32,
    /// When the export was produced.
    pub exported_at: Timestamp,
    /// Public host identity summary, if a host identity record exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_info: Option<ExportHostInfo>,
    /// Conversations with turns and messages.
    pub conversations: Vec<ExportConversation>,
    /// Memory items (sensitive items omitted unless explicitly requested).
    pub memory: Vec<MemoryItem>,
    /// Assistant profiles.
    pub profiles: Vec<AssistantProfile>,
    /// Installations with their immutable identities.
    pub installations: Vec<ExportInstallation>,
    /// Non-secret settings.
    pub settings: Vec<ExportSetting>,
    /// Finalized license acceptances.
    #[serde(default)]
    pub license_acceptances: Vec<ExportLicenseAcceptance>,
    /// Reserved benchmark results (always empty in schema v1; Phase 2 table).
    #[serde(default)]
    pub benchmark_results: Vec<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::{EXPORT_VERSION, ExportBundle};
    use crate::time::Timestamp;
    use serde_json::json;

    #[test]
    fn empty_bundle_roundtrips_with_defaults() {
        let bundle = ExportBundle {
            export_version: EXPORT_VERSION,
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
        let value = serde_json::to_value(&bundle).expect("serialize");
        assert_eq!(value["export_version"], json!(1));
        assert!(value.get("host_info").is_none());
        let roundtrip: ExportBundle = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, bundle);
        let from_minimal: ExportBundle = serde_json::from_value(json!({
            "export_version": 1,
            "exported_at": "2026-01-01T00:00:00.000Z",
            "conversations": [],
            "memory": [],
            "profiles": [],
            "installations": [],
            "settings": []
        }))
        .expect("minimal bundle with additive defaults");
        assert_eq!(from_minimal.license_acceptances, Vec::new());
        assert_eq!(
            from_minimal.benchmark_results,
            Vec::<serde_json::Value>::new()
        );
    }
}
