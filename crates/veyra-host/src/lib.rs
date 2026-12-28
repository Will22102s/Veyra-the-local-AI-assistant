//! Host composition root: API server, pairing, authz, sessions and turn orchestration.
//!
//! M0 skeleton only for host behavior. The host is implemented in M6; `veyra-host` is
//! the only crate allowed to compose all capability crates and must not depend on
//! `veyra-client`. Binding defaults are loopback-only and LAN exposure is opt-in
//! (ADR-0003/0007).
//!
//! WP-R7 adds only the typed platform-capability reconciliation helper needed to keep
//! `veyra-platform` reports and the `veyra-protocol` wire DTO aligned; it does not
//! implement M6 host behavior.

use veyra_platform::capabilities::PlatformCapabilities;
use veyra_protocol::dto::{
    PlatformCapabilitiesDto, PlatformCapabilityReport as ProtocolPlatformCapabilityReport,
};

/// Converts a platform capability report into the protocol `PlatformCapabilitiesDto`.
///
/// The mapping is explicit and typed through the shared core `PlatformCapability` and
/// `PlatformCapabilityStatus` enums (no JSON round-trip). Report order is preserved so
/// the platform layer's stable capability order is kept on the wire; sparse protocol
/// reports (for example a two-capability fixture) remain valid DTO values but are not
/// fabricated from a full platform report.
#[must_use]
pub fn platform_capabilities_dto(report: &PlatformCapabilities) -> PlatformCapabilitiesDto {
    PlatformCapabilitiesDto::new(
        report
            .capabilities
            .iter()
            .map(|item| ProtocolPlatformCapabilityReport {
                capability: item.capability,
                status: item.status.clone(),
            })
            .collect(),
    )
}
