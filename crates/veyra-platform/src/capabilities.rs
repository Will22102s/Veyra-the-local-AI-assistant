//! Honest platform capability reporting for M1-06.
//!
//! Core [`PlatformCapability`] and [`PlatformCapabilityStatus`] are re-exported, not
//! duplicated. The report shape matches the protocol `PlatformCapabilitiesDto` shape:
//! `capabilities: [{ capability, status }]`.
//!
//! [`PlatformCapability::SecureStorage`] reflects the active D-15 secret-storage
//! capability: OS secure storage is reported `Supported` only when the platform
//! store passes its read-only availability probe; the approved passphrase-wrapped
//! file fallback is reported as `Unsupported` for the OS-keychain capability with
//! an explicit fallback-active reason; absence of both is `Unsupported` with an
//! explicit configuration-required reason. [`PlatformCapabilities::detect`]
//! reports OS-store availability; host composition that has selected an explicit
//! fallback store should call [`PlatformCapabilities::detect_for_secret_store`] (or
//! `detect_with_secret_capability`) so the active fallback is reflected honestly.
//! Other platform integrations (global shortcuts, notifications, assistant role,
//! background host, and so on) are not implemented in this milestone and are
//! reported `Unknown` rather than fabricated `Supported`. Report order follows the
//! core `PlatformCapability` declaration order.
//!
//! `detect()` performs the OS probe and may block on D-Bus session negotiation,
//! Keychain lookup or Credential Manager access; callers should avoid invoking it
//! on async executors/UI threads and should use `detect_with_secret_capability`
//! in tests and deterministic compositions.

pub use veyra_core::capabilities::{PlatformCapability, PlatformCapabilityStatus};

use serde::{Deserialize, Serialize};
use veyra_core::ports::{SecretStore, SecretStoreCapability};

use crate::secret_store::{capability_report, probe_os_keychain_capability};

const CAPABILITY_ORDER: [PlatformCapability; 9] = [
    PlatformCapability::GlobalShortcut,
    PlatformCapability::AssistantRole,
    PlatformCapability::AppIntents,
    PlatformCapability::ActionButton,
    PlatformCapability::WakeWord,
    PlatformCapability::LocalNetworkDiscovery,
    PlatformCapability::SecureStorage,
    PlatformCapability::BackgroundHost,
    PlatformCapability::Notifications,
];

/// One platform capability report matching the protocol DTO shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCapabilityReport {
    /// Capability name.
    pub capability: PlatformCapability,
    /// Feature-detected or explicitly gated status.
    pub status: PlatformCapabilityStatus,
}

/// Serializable platform capability report (`capabilities: [...]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCapabilities {
    /// Capability reports in stable order.
    #[serde(default)]
    pub capabilities: Vec<PlatformCapabilityReport>,
}

impl PlatformCapabilities {
    /// Detects platform capabilities for the current host.
    ///
    /// This probes read-only OS secure-storage availability for `secure_storage`;
    /// other integrations remain `Unknown`. The probe may block on D-Bus/Keychain/
    /// Credential Manager access. It does not know about an explicit fallback store
    /// selected elsewhere; use [`Self::detect_for_secret_store`] after selection.
    /// Tests and deterministic callers should use
    /// [`Self::detect_with_secret_capability`] with an injected capability.
    #[must_use]
    pub fn detect() -> Self {
        Self::detect_with_secret_capability(&probe_os_keychain_capability())
    }

    /// Builds a capability report for the capability reported by a selected
    /// [`SecretStore`] (for example an active D-15 file fallback).
    #[must_use]
    pub fn detect_for_secret_store(store: &dyn SecretStore) -> Self {
        Self::detect_with_secret_capability(&store.capability())
    }

    /// Builds a capability report for an explicitly supplied secret-storage
    /// capability, without probing the real OS keychain.
    #[must_use]
    pub fn detect_with_secret_capability(secret_capability: &SecretStoreCapability) -> Self {
        let capabilities = CAPABILITY_ORDER
            .iter()
            .map(|capability| PlatformCapabilityReport {
                capability: *capability,
                status: detect_status(*capability, secret_capability),
            })
            .collect();
        Self { capabilities }
    }

    /// Returns the status of `capability` if it is present in the report.
    #[must_use]
    pub fn status_of(&self, capability: PlatformCapability) -> Option<&PlatformCapabilityStatus> {
        self.capabilities
            .iter()
            .find(|report| report.capability == capability)
            .map(|report| &report.status)
    }
}

fn detect_status(
    capability: PlatformCapability,
    secret_capability: &SecretStoreCapability,
) -> PlatformCapabilityStatus {
    match capability {
        PlatformCapability::SecureStorage => capability_report(secret_capability),
        _ => PlatformCapabilityStatus::Unknown,
    }
}

/// Detects platform capabilities for the current host.
#[must_use]
pub fn detect_platform_capabilities() -> PlatformCapabilities {
    PlatformCapabilities::detect()
}

#[cfg(test)]
mod tests {
    use veyra_core::capabilities::PlatformCapabilityStatus;
    use veyra_core::ports::SecretStoreCapability;

    use super::{PlatformCapabilities, PlatformCapability};
    use crate::secret_store::{FILE_FALLBACK_ACTIVE_REASON, OS_SECURE_STORAGE_UNAVAILABLE_REASON};

    fn assert_ordered_unknown_except_secure(
        report: &PlatformCapabilities,
        expected_secure: &PlatformCapabilityStatus,
    ) {
        let capabilities: Vec<PlatformCapability> = report
            .capabilities
            .iter()
            .map(|item| item.capability)
            .collect();
        assert_eq!(
            capabilities,
            vec![
                PlatformCapability::GlobalShortcut,
                PlatformCapability::AssistantRole,
                PlatformCapability::AppIntents,
                PlatformCapability::ActionButton,
                PlatformCapability::WakeWord,
                PlatformCapability::LocalNetworkDiscovery,
                PlatformCapability::SecureStorage,
                PlatformCapability::BackgroundHost,
                PlatformCapability::Notifications,
            ]
        );
        assert_eq!(report.capabilities.len(), 9);
        for item in &report.capabilities {
            if item.capability == PlatformCapability::SecureStorage {
                assert_eq!(&item.status, expected_secure);
            } else {
                assert_eq!(item.status, PlatformCapabilityStatus::Unknown);
            }
        }
    }

    #[test]
    fn detection_is_honest_and_stable_on_all_platforms() {
        let report =
            PlatformCapabilities::detect_with_secret_capability(&SecretStoreCapability::None);
        assert_ordered_unknown_except_secure(
            &report,
            &PlatformCapabilityStatus::Unsupported {
                reason: OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned(),
            },
        );
        assert_eq!(
            report.status_of(PlatformCapability::SecureStorage),
            Some(&PlatformCapabilityStatus::Unsupported {
                reason: OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned(),
            })
        );
    }

    #[test]
    fn capability_projection_reports_os_store_and_explicit_fallback_honestly() {
        let os =
            PlatformCapabilities::detect_with_secret_capability(&SecretStoreCapability::OsKeychain);
        assert_ordered_unknown_except_secure(&os, &PlatformCapabilityStatus::Supported);

        let fallback = PlatformCapabilities::detect_with_secret_capability(
            &SecretStoreCapability::FileFallback,
        );
        assert_ordered_unknown_except_secure(
            &fallback,
            &PlatformCapabilityStatus::Unsupported {
                reason: FILE_FALLBACK_ACTIVE_REASON.to_owned(),
            },
        );
    }

    #[test]
    fn selected_fallback_store_projects_fallback_active_capability() {
        let store =
            veyra_core::testing::InMemorySecretStore::new(SecretStoreCapability::FileFallback);
        let report = PlatformCapabilities::detect_for_secret_store(&store);
        assert_ordered_unknown_except_secure(
            &report,
            &PlatformCapabilityStatus::Unsupported {
                reason: FILE_FALLBACK_ACTIVE_REASON.to_owned(),
            },
        );
    }

    #[test]
    fn serializes_in_protocol_dto_shape() {
        let report =
            PlatformCapabilities::detect_with_secret_capability(&SecretStoreCapability::None);
        let value = serde_json::to_value(&report).expect("serialize");
        let items = value["capabilities"].as_array().expect("array");
        assert_eq!(items.len(), 9);
        let secure = items
            .iter()
            .find(|item| item["capability"] == "secure_storage")
            .expect("secure_storage report");
        assert_eq!(secure["status"]["status"], "unsupported");
        assert_eq!(
            secure["status"]["reason"],
            OS_SECURE_STORAGE_UNAVAILABLE_REASON
        );
        let roundtrip: PlatformCapabilities = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, report);
    }

    #[cfg(not(feature = "keychain"))]
    #[test]
    fn default_detection_without_keychain_feature_fails_closed() {
        let report = super::detect_platform_capabilities();
        assert_ordered_unknown_except_secure(
            &report,
            &PlatformCapabilityStatus::Unsupported {
                reason: OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned(),
            },
        );
    }
}
