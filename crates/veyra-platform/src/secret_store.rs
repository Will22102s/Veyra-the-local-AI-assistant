//! Secure secret storage port support, explicit unavailable implementation and
//! capability status mapping (non-gated M1-06 foundation).
//!
//! **D-15 gate:** production OS keychain/Secret Service integration and the headless
//! secure-storage fallback UX are gated by owner decision D-15 and are not implemented
//! in this milestone. This module deliberately provides no OS keychain integration, no
//! file-based fallback storage and no plaintext key files, and adds no keyring or
//! secret-service dependency. Until D-15 is resolved and an approved implementation
//! exists, callers receive [`UnavailableSecretStore`], which reports
//! [`SecretStoreCapability::None`] and fails closed with [`PlatformError::Unsupported`].

pub use veyra_core::error::PlatformError;
pub use veyra_core::ports::{SecretBytes, SecretKey, SecretStore, SecretStoreCapability};

use veyra_core::capabilities::PlatformCapabilityStatus;

/// Static reason used when OS secure storage is unavailable in this milestone.
pub const SECURE_STORAGE_GATED_REASON: &str =
    "OS secure storage is gated by D-15 and not implemented";

/// Static reason used for the gated file-based fallback capability.
pub const FILE_FALLBACK_GATED_REASON: &str =
    "file-based secure-storage fallback is gated by D-15 and not implemented";

/// Secret store that never persists secrets and reports no secure-storage capability.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnavailableSecretStore;

impl UnavailableSecretStore {
    /// Creates the unavailable secret store.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SecretStore for UnavailableSecretStore {
    fn get(&self, _key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError> {
        Err(PlatformError::Unsupported(
            SECURE_STORAGE_GATED_REASON.to_owned(),
        ))
    }

    fn set(&self, _key: &SecretKey, _value: &SecretBytes) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported(
            SECURE_STORAGE_GATED_REASON.to_owned(),
        ))
    }

    fn delete(&self, _key: &SecretKey) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported(
            SECURE_STORAGE_GATED_REASON.to_owned(),
        ))
    }

    fn capability(&self) -> SecretStoreCapability {
        SecretStoreCapability::None
    }
}

/// Maps a reported [`SecretStoreCapability`] to a platform capability status.
///
/// Only [`SecretStoreCapability::OsKeychain`] maps to `Supported`; the file fallback is
/// gated by D-15 and remains `Unsupported`, and [`SecretStoreCapability::None`] is
/// `Unsupported` with the D-15 gating reason. This helper reflects what a store reports;
/// [`crate::capabilities::PlatformCapabilities::detect`] does not claim `Supported` in
/// this milestone.
#[must_use]
pub fn capability_report(capability: &SecretStoreCapability) -> PlatformCapabilityStatus {
    match capability {
        SecretStoreCapability::OsKeychain => PlatformCapabilityStatus::Supported,
        SecretStoreCapability::FileFallback => PlatformCapabilityStatus::Unsupported {
            reason: FILE_FALLBACK_GATED_REASON.to_owned(),
        },
        SecretStoreCapability::None => PlatformCapabilityStatus::Unsupported {
            reason: SECURE_STORAGE_GATED_REASON.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use veyra_core::capabilities::PlatformCapabilityStatus;

    use super::{
        FILE_FALLBACK_GATED_REASON, PlatformError, SECURE_STORAGE_GATED_REASON, SecretBytes,
        SecretKey, SecretStore, SecretStoreCapability, UnavailableSecretStore, capability_report,
    };

    struct FakeSecretStore {
        capability: SecretStoreCapability,
        entries: Mutex<HashMap<SecretKey, Vec<u8>>>,
    }

    impl FakeSecretStore {
        fn new(capability: SecretStoreCapability) -> Self {
            Self {
                capability,
                entries: Mutex::new(HashMap::new()),
            }
        }
    }

    impl SecretStore for FakeSecretStore {
        fn get(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError> {
            Ok(self
                .entries
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .get(key)
                .cloned()
                .map(SecretBytes::new))
        }

        fn set(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError> {
            self.entries
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(key.clone(), value.expose_secret().to_vec());
            Ok(())
        }

        fn delete(&self, key: &SecretKey) -> Result<(), PlatformError> {
            self.entries
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .remove(key);
            Ok(())
        }

        fn capability(&self) -> SecretStoreCapability {
            self.capability.clone()
        }
    }

    #[test]
    fn unavailable_store_fails_closed_without_leaking_secrets() {
        let store = UnavailableSecretStore::new();
        assert_eq!(store.capability(), SecretStoreCapability::None);
        let key = SecretKey::parse("host_identity").expect("valid key");
        let secret = SecretBytes::new(b"super-secret".to_vec());

        for result in [
            store.get(&key),
            store.set(&key, &secret).map(|()| None),
            store.delete(&key).map(|()| None),
        ] {
            let error = result.expect_err("unavailable store must error");
            assert_eq!(
                error,
                PlatformError::Unsupported(SECURE_STORAGE_GATED_REASON.to_owned())
            );
            let message = error.to_string();
            assert!(!message.contains("super-secret"));
            assert!(!message.contains("host_identity"));
        }
        assert_eq!(format!("{secret:?}"), "SecretBytes([redacted])");
        assert_eq!(format!("{secret}"), "[redacted]");
    }

    #[test]
    fn fake_keychain_supports_set_get_overwrite_delete_and_redaction() {
        let store = FakeSecretStore::new(SecretStoreCapability::OsKeychain);
        assert_eq!(store.capability(), SecretStoreCapability::OsKeychain);
        let key = SecretKey::parse("hf_token").expect("valid key");
        assert!(store.get(&key).expect("empty get").is_none());

        let first = SecretBytes::new(b"first-secret".to_vec());
        let second = SecretBytes::new(b"second-secret".to_vec());
        assert_eq!(format!("{first:?}"), "SecretBytes([redacted])");
        assert_eq!(format!("{first}"), "[redacted]");

        store.set(&key, &first).expect("set first");
        let retrieved = store.get(&key).expect("get first").expect("present");
        assert_eq!(retrieved.expose_secret(), b"first-secret");
        assert_eq!(format!("{retrieved:?}"), "SecretBytes([redacted])");
        assert_eq!(format!("{retrieved}"), "[redacted]");

        store.set(&key, &second).expect("overwrite");
        let overwritten = store.get(&key).expect("get second").expect("present");
        assert_eq!(overwritten.expose_secret(), b"second-secret");

        store.delete(&key).expect("delete");
        assert!(store.get(&key).expect("get after delete").is_none());
        store.delete(&key).expect("delete missing is idempotent");
    }

    #[test]
    fn capability_report_maps_every_variant_explicitly() {
        assert_eq!(
            capability_report(&SecretStoreCapability::OsKeychain),
            PlatformCapabilityStatus::Supported
        );
        assert_eq!(
            capability_report(&SecretStoreCapability::FileFallback),
            PlatformCapabilityStatus::Unsupported {
                reason: FILE_FALLBACK_GATED_REASON.to_owned()
            }
        );
        assert_eq!(
            capability_report(&SecretStoreCapability::None),
            PlatformCapabilityStatus::Unsupported {
                reason: SECURE_STORAGE_GATED_REASON.to_owned()
            }
        );
    }
}
