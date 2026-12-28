//! Typed reconciliation between `veyra-platform` capability reports and the
//! `veyra-protocol` `PlatformCapabilitiesDto` wire shape (WP-R4 I-09 / G-13).

use std::path::PathBuf;

use veyra_core::capabilities::{PlatformCapability, PlatformCapabilityStatus};
use veyra_core::ports::SecretStoreCapability;
use veyra_host::platform_capabilities_dto;
use veyra_platform::capabilities::PlatformCapabilities;
use veyra_protocol::dto::PlatformCapabilitiesDto;

#[allow(clippy::expect_used)]
fn protocol_fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("veyra-protocol")
        .join("tests")
        .join("fixtures")
        .join(name);
    std::fs::read_to_string(&path).expect("read protocol fixture")
}

#[test]
fn platform_report_converts_typed_and_serializes_identically() {
    let platform =
        PlatformCapabilities::detect_with_secret_capability(&SecretStoreCapability::OsKeychain);
    let dto = platform_capabilities_dto(&platform);

    assert_eq!(dto.capabilities.len(), 9);
    assert_eq!(platform.capabilities.len(), 9);
    let expected_order = [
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
    assert_eq!(
        dto.capabilities
            .iter()
            .map(|item| item.capability)
            .collect::<Vec<_>>(),
        expected_order
    );
    for (platform_item, dto_item) in platform.capabilities.iter().zip(&dto.capabilities) {
        assert_eq!(dto_item.capability, platform_item.capability);
        assert_eq!(dto_item.status, platform_item.status);
        assert_eq!(
            dto.status_of(platform_item.capability),
            platform.status_of(platform_item.capability)
        );
    }
    assert_eq!(
        dto.status_of(PlatformCapability::SecureStorage),
        Some(&PlatformCapabilityStatus::Supported)
    );
    assert_eq!(
        dto.status_of(PlatformCapability::LocalNetworkDiscovery),
        Some(&PlatformCapabilityStatus::Unknown)
    );

    let platform_json = serde_json::to_value(&platform).expect("serialize platform");
    let dto_json = serde_json::to_value(&dto).expect("serialize dto");
    assert_eq!(
        dto_json, platform_json,
        "typed conversion must not change the serialized capability shape"
    );
    let roundtrip: PlatformCapabilitiesDto =
        serde_json::from_value(dto_json).expect("deserialize dto");
    assert_eq!(roundtrip, dto);
}

#[test]
fn fallback_and_none_capability_reasons_survive_conversion() {
    for capability in [
        SecretStoreCapability::FileFallback,
        SecretStoreCapability::None,
    ] {
        let platform = PlatformCapabilities::detect_with_secret_capability(&capability);
        let dto = platform_capabilities_dto(&platform);
        assert_eq!(dto.capabilities.len(), 9);
        let status = dto
            .status_of(PlatformCapability::SecureStorage)
            .expect("secure_storage status");
        assert!(matches!(
            status,
            PlatformCapabilityStatus::Unsupported { reason } if !reason.is_empty()
        ));
        assert_eq!(
            status,
            platform
                .status_of(PlatformCapability::SecureStorage)
                .expect("platform status")
        );
        assert_eq!(
            serde_json::to_value(&dto).expect("serialize dto"),
            serde_json::to_value(&platform).expect("serialize platform")
        );
    }
}

#[test]
fn sparse_protocol_fixture_remains_a_valid_dto_without_fabrication() {
    let fixture = protocol_fixture("platform_capabilities.json");
    let sparse: PlatformCapabilitiesDto =
        serde_json::from_str(&fixture).expect("parse protocol fixture");
    assert_eq!(sparse.capabilities.len(), 2);
    assert_eq!(
        sparse.status_of(PlatformCapability::LocalNetworkDiscovery),
        Some(&PlatformCapabilityStatus::Supported)
    );
    assert_eq!(
        sparse.status_of(PlatformCapability::SecureStorage),
        Some(&PlatformCapabilityStatus::Unknown)
    );

    let platform =
        PlatformCapabilities::detect_with_secret_capability(&SecretStoreCapability::None);
    let dto = platform_capabilities_dto(&platform);
    assert_eq!(
        dto.capabilities.len(),
        9,
        "platform detection reports the full ordered capability set"
    );
    let serialized = serde_json::to_value(&dto).expect("serialize dto");
    let serialized_capabilities = serialized["capabilities"].as_array().expect("array");
    assert_eq!(serialized_capabilities.len(), 9);
    assert_eq!(serialized_capabilities[0]["capability"], "global_shortcut");
    assert_eq!(
        dto.status_of(PlatformCapability::SecureStorage),
        platform.status_of(PlatformCapability::SecureStorage)
    );
    assert_eq!(
        sparse.status_of(PlatformCapability::LocalNetworkDiscovery),
        Some(&PlatformCapabilityStatus::Supported)
    );
}
