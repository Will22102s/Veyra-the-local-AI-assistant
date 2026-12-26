//! Public-surface integration tests for the non-gated M1-06 platform foundations.

use std::ffi::OsString;
use std::path::Path;

use veyra_core::capabilities::PlatformCapabilityStatus;
use veyra_core::ports::SecretStore;
use veyra_platform::capabilities::{
    PlatformCapabilities, PlatformCapability, detect_platform_capabilities,
};
use veyra_platform::os_info::{OsFamily, detect_os_family, detect_os_info};
use veyra_platform::paths::Paths;
use veyra_platform::secret_store::{
    SECURE_STORAGE_GATED_REASON, SecretStoreCapability, UnavailableSecretStore,
};
use veyra_platform::secure_random::SecureRandom;

#[test]
fn paths_from_root_and_injected_environment_are_relative_to_data() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    let paths = Paths::from_root(root).expect("absolute root");
    assert!(paths.config_dir().is_absolute());
    assert!(paths.data_dir().is_absolute());
    assert!(paths.cache_dir().is_absolute());
    assert!(paths.state_dir().is_absolute());
    assert!(paths.logs_dir().is_absolute());
    assert!(paths.models_dir().is_absolute());
    assert_eq!(paths.models_dir(), paths.data_dir().join("models"));
    assert!(paths.config_dir().starts_with(root));

    let base = root.join("injected");
    let env = |key: &str| -> Option<OsString> {
        let value = match (detect_os_family(), key) {
            (OsFamily::Linux | OsFamily::MacOs, "HOME") => base.join("home"),
            (OsFamily::Linux, "XDG_CONFIG_HOME") => base.join("config"),
            (OsFamily::Linux, "XDG_DATA_HOME") => base.join("data"),
            (OsFamily::Linux, "XDG_CACHE_HOME") => base.join("cache"),
            (OsFamily::Linux, "XDG_STATE_HOME") => base.join("state"),
            (OsFamily::Windows, "APPDATA") => base.join("roaming"),
            (OsFamily::Windows, "LOCALAPPDATA") => base.join("local"),
            _ => return None,
        };
        Some(value.into_os_string())
    };
    match detect_os_family() {
        OsFamily::Linux | OsFamily::Windows | OsFamily::MacOs => {
            let resolved = Paths::resolve_with_env(env).expect("resolve with injected env");
            assert!(resolved.config_dir().is_absolute());
            assert!(resolved.data_dir().is_absolute());
            assert_eq!(resolved.models_dir(), resolved.data_dir().join("models"));
            assert!(resolved.models_dir().starts_with(resolved.data_dir()));
        }
        _ => {
            assert!(matches!(
                Paths::resolve_with_env(env),
                Err(veyra_core::error::PlatformError::Unsupported(_))
            ));
        }
    }

    assert!(matches!(
        Paths::from_root(Path::new("relative")),
        Err(veyra_core::error::PlatformError::Invalid(_))
    ));
}

#[test]
fn os_info_reports_family_arch_and_converts_to_core() {
    let info = detect_os_info();
    assert_ne!(info.family.as_str(), "");
    assert_eq!(info.family, detect_os_family());
    assert_ne!(info.arch, "");
    assert_eq!(info.arch, std::env::consts::ARCH);
    assert!(info.virtualization.is_none());

    let core = info.to_core_os_info();
    assert_eq!(core.family, info.family.as_str());
    assert_eq!(core.arch, info.arch);
    assert_eq!(core.version, info.version);
    assert_eq!(core.kernel, info.kernel);
    assert_eq!(core.virtualization, info.virtualization);
    if !cfg!(target_os = "linux") {
        assert!(info.version.is_none());
        assert!(info.kernel.is_none());
    }
}

#[test]
fn secure_random_contract_holds() {
    let random = SecureRandom::new();
    let first = random.bytes(32).expect("32 random bytes");
    let second = random.bytes(32).expect("32 random bytes");
    assert_eq!(first.len(), 32);
    assert_eq!(second.len(), 32);
    assert!(first.iter().any(|byte| *byte != 0));
    assert_ne!(first, second);
    assert_eq!(random.bytes(0).expect("zero bytes"), Vec::<u8>::new());
    assert!(matches!(
        random.bytes(veyra_platform::secure_random::MAX_RANDOM_BYTES + 1),
        Err(veyra_core::error::PlatformError::Invalid(_))
    ));
}

#[test]
fn linux_headless_capability_path_reports_secure_storage_unsupported() {
    let report = detect_platform_capabilities();
    assert_eq!(report, PlatformCapabilities::detect());
    assert_eq!(report.capabilities.len(), 9);
    assert_eq!(
        report.status_of(PlatformCapability::SecureStorage),
        Some(&PlatformCapabilityStatus::Unsupported {
            reason: SECURE_STORAGE_GATED_REASON.to_owned()
        })
    );
    let secure = report
        .capabilities
        .iter()
        .find(|item| item.capability == PlatformCapability::SecureStorage)
        .expect("secure storage report");
    assert_eq!(
        secure.status,
        PlatformCapabilityStatus::Unsupported {
            reason: "OS secure storage is gated by D-15 and not implemented".to_owned()
        }
    );
    assert!(
        report
            .capabilities
            .iter()
            .all(|item| item.status != PlatformCapabilityStatus::Supported)
    );
}

#[test]
fn unavailable_secret_store_fails_closed() {
    let store = UnavailableSecretStore::new();
    assert_eq!(store.capability(), SecretStoreCapability::None);
    let key = veyra_core::ports::SecretKey::parse("device_key").expect("valid key");
    let secret = veyra_core::ports::SecretBytes::new(b"secret-value".to_vec());
    let error = store.get(&key).expect_err("get must fail");
    assert_eq!(
        error,
        veyra_core::error::PlatformError::Unsupported(SECURE_STORAGE_GATED_REASON.to_owned())
    );
    assert!(store.set(&key, &secret).is_err());
    assert!(store.delete(&key).is_err());
    assert_eq!(format!("{secret:?}"), "SecretBytes([redacted])");
    assert_eq!(format!("{secret}"), "[redacted]");
}
