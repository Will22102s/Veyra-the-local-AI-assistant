//! Honest platform capability reporting for the non-gated M1-06 foundation.
//!
//! Core [`PlatformCapability`] and [`PlatformCapabilityStatus`] are re-exported, not
//! duplicated. The report shape matches the protocol `PlatformCapabilitiesDto` shape:
//! `capabilities: [{ capability, status }]`.
//!
//! **D-15 gate:** [`PlatformCapability::SecureStorage`] is always reported
//! `Unsupported` with [`crate::secret_store::SECURE_STORAGE_GATED_REASON`] because the OS
//! keychain integration and the headless fallback await D-15. No OS keychain, secret
//! service or network probe is performed. Other platform integrations (global shortcuts,
//! notifications, assistant role, background host, and so on) are not implemented in
//! this milestone and are reported `Unknown` rather than fabricated `Supported`. Report
//! order follows the core `PlatformCapability` declaration order.

pub use veyra_core::capabilities::{PlatformCapability, PlatformCapabilityStatus};

use serde::{Deserialize, Serialize};
use veyra_core::ports::SecretStoreCapability;

use crate::secret_store::capability_report;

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
    /// Builds the honest capability report without probing keychains, networks or native
    /// OS integrations.
    ///
    /// In this milestone `secure_storage` is `Unsupported` with the D-15 gating reason,
    /// every other capability is `Unknown`, and no capability is reported `Supported`.
    #[must_use]
    pub fn detect() -> Self {
        let capabilities = CAPABILITY_ORDER
            .iter()
            .map(|capability| PlatformCapabilityReport {
                capability: *capability,
                status: detect_status(*capability),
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

fn detect_status(capability: PlatformCapability) -> PlatformCapabilityStatus {
    match capability {
        PlatformCapability::SecureStorage => capability_report(&SecretStoreCapability::None),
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

    use super::{PlatformCapabilities, PlatformCapability, detect_platform_capabilities};
    use crate::secret_store::SECURE_STORAGE_GATED_REASON;

    #[test]
    fn detection_is_honest_and_stable_on_all_platforms() {
        let report = detect_platform_capabilities();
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
            assert_ne!(
                item.status,
                PlatformCapabilityStatus::Supported,
                "no capability may claim Supported in this milestone"
            );
            if item.capability == PlatformCapability::SecureStorage {
                assert_eq!(
                    item.status,
                    PlatformCapabilityStatus::Unsupported {
                        reason: SECURE_STORAGE_GATED_REASON.to_owned()
                    }
                );
            } else {
                assert_eq!(item.status, PlatformCapabilityStatus::Unknown);
            }
        }
        assert_eq!(
            report.status_of(PlatformCapability::SecureStorage),
            Some(&PlatformCapabilityStatus::Unsupported {
                reason: SECURE_STORAGE_GATED_REASON.to_owned()
            })
        );
        assert_eq!(report, PlatformCapabilities::detect());
    }

    #[test]
    fn serializes_in_protocol_dto_shape() {
        let report = PlatformCapabilities::detect();
        let value = serde_json::to_value(&report).expect("serialize");
        let items = value["capabilities"].as_array().expect("array");
        assert_eq!(items.len(), 9);
        let secure = items
            .iter()
            .find(|item| item["capability"] == "secure_storage")
            .expect("secure_storage report");
        assert_eq!(secure["status"]["status"], "unsupported");
        assert_eq!(secure["status"]["reason"], SECURE_STORAGE_GATED_REASON);
        let roundtrip: PlatformCapabilities = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, report);
    }
}
