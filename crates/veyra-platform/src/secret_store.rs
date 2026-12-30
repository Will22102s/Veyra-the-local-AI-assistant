//! Secure secret storage implementations for the D-15 policy.
//!
//! The platform provides two approved secret-storage mechanisms behind the
//! [`SecretStore`] port:
//!
//! - [`OsKeychainSecretStore`]: operating-system secure storage (Windows Credential
//!   Manager, macOS Keychain, Linux Secret Service) through `keyring-core` and the
//!   platform-native keyring store crates.
//! - [`FileFallbackSecretStore`]: a passphrase-protected, versioned file store for
//!   environments where OS secure storage is unavailable, locked, or unsuitable
//!   (for example headless Linux). It uses Argon2id and XChaCha20-Poly1305, stores
//!   secrets in owner-only files outside the `SQLite` database, and requires an
//!   explicit passphrase and explicit create/open lifecycle.
//!
//! Production callers use [`select_platform_secret_store`] (or
//! [`select_secret_store_with_probe`]) to select the OS store when it is available,
//! otherwise an explicitly configured fallback, otherwise the fail-closed
//! [`UnavailableSecretStore`]. There is no automatic plaintext fallback and no
//! development-only unencrypted mode.
//!
//! Pairing secrets remain memory-only and must not be stored in this module.
//! D-22 host-identity reset/recovery flows remain M6/M7 work; this module supplies
//! the storage foundation and key-purpose separation boundary (callers use
//! distinct [`SecretKey`] names and must not reuse keys across purposes).

use std::fmt;

use veyra_core::capabilities::PlatformCapabilityStatus;
use zeroize::Zeroizing;

pub use veyra_core::error::PlatformError;
pub use veyra_core::ports::{SecretBytes, SecretKey, SecretStore, SecretStoreCapability};

mod file_fallback;
mod keyring_store;

pub use file_fallback::FileFallbackSecretStore;
pub use keyring_store::OsKeychainSecretStore;

/// Maximum secret value size accepted across OS and fallback stores.
///
/// This stays below the Windows Credential Manager generic-credential blob
/// limit (2560 bytes) so every provider accepts the same values; Veyra's keys
/// and tokens are far smaller.
pub const MAX_SECRET_BYTES: usize = 2_048;

/// Maximum passphrase length accepted by the D-15 fallback.
pub const MAX_PASSPHRASE_BYTES: usize = 1_024;

/// Default keyring service namespace for Veyra host secrets.
pub const DEFAULT_KEYCHAIN_SERVICE: &str = "com.veyra.host";

/// Static reason when OS secure storage is unavailable and no explicit fallback
/// was configured.
pub const OS_SECURE_STORAGE_UNAVAILABLE_REASON: &str = "OS secure storage is unavailable; approved D-15 passphrase-wrapped fallback requires explicit configuration";

/// Static reason when the D-15 passphrase-wrapped file fallback is active.
pub const FILE_FALLBACK_ACTIVE_REASON: &str =
    "OS secure storage is unavailable; approved D-15 passphrase-wrapped file fallback is active";

/// Opaque passphrase wrapper for the D-15 fallback.
///
/// The value is redacted in `Debug`/`Display`, cannot be cloned or serialized, and
/// is zeroized on drop. Passphrases must be supplied explicitly (for example by a
/// future unlock prompt); they must never be placed in command-line arguments,
/// environment variables, configuration files or logs. Passphrase-strength
/// guidance and retry policy remain M6-02 UX work.
pub struct SecretPassphrase(
    #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
    Zeroizing<String>,
);

impl SecretPassphrase {
    /// Wraps a non-empty passphrase of at most [`MAX_PASSPHRASE_BYTES`] bytes.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Invalid`] for an empty or oversized passphrase.
    pub fn new(passphrase: impl Into<String>) -> Result<Self, PlatformError> {
        let passphrase = Zeroizing::new(passphrase.into());
        if passphrase.is_empty() || passphrase.len() > MAX_PASSPHRASE_BYTES {
            return Err(PlatformError::Invalid(format!(
                "secret-store passphrase must be 1..={MAX_PASSPHRASE_BYTES} bytes"
            )));
        }
        Ok(Self(passphrase))
    }

    #[cfg(any(
        target_os = "linux",
        target_os = "macos",
        all(target_os = "windows", feature = "windows-file-fallback"),
        test
    ))]
    pub(crate) fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl fmt::Debug for SecretPassphrase {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretPassphrase([redacted])")
    }
}

impl fmt::Display for SecretPassphrase {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("[redacted]")
    }
}

/// Secret store that never persists secrets and reports no storage capability.
///
/// Used when OS secure storage is unavailable and no explicit D-15 fallback was
/// configured. All operations fail closed with [`PlatformError::Unsupported`].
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
            OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned(),
        ))
    }

    fn set(&self, _key: &SecretKey, _value: &SecretBytes) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported(
            OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned(),
        ))
    }

    fn delete(&self, _key: &SecretKey) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported(
            OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned(),
        ))
    }

    fn capability(&self) -> SecretStoreCapability {
        SecretStoreCapability::None
    }
}

/// Maps a reported [`SecretStoreCapability`] to a platform capability status.
///
/// Only [`SecretStoreCapability::OsKeychain`] maps to `Supported`. The approved
/// D-15 file fallback is reported as `Unsupported` for the OS-keychain capability
/// with a reason that explicitly identifies the active fallback; `None` reports
/// that no key source is configured. Callers that have selected a fallback store
/// must use the returned [`SecretStore`] rather than gating on this status alone.
#[must_use]
pub fn capability_report(capability: &SecretStoreCapability) -> PlatformCapabilityStatus {
    match capability {
        SecretStoreCapability::OsKeychain => PlatformCapabilityStatus::Supported,
        SecretStoreCapability::FileFallback => PlatformCapabilityStatus::Unsupported {
            reason: FILE_FALLBACK_ACTIVE_REASON.to_owned(),
        },
        SecretStoreCapability::None => PlatformCapabilityStatus::Unsupported {
            reason: OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned(),
        },
    }
}

/// Probes whether OS secure storage is available on this host.
///
/// The probe initializes the native backend and performs a read-only lookup of a
/// reserved non-secret probe entry (`NoEntry` is healthy; no credential is created
/// or modified and no keychain unlock is requested). It does not prove that every
/// later read/write will succeed; a locked or access-denied store may still return
/// [`PlatformError::Unavailable`] from individual operations. The call may block
/// on D-Bus session negotiation, Keychain lookup or Credential Manager access and
/// should be invoked off async executors/UI threads. When the `keychain` feature is
/// disabled or the native store cannot be reached, it returns
/// [`SecretStoreCapability::None`].
#[must_use]
pub fn probe_os_keychain_capability() -> SecretStoreCapability {
    keyring_store::probe()
}

/// Selects a secret store: OS keychain when available, otherwise an explicit
/// fallback supplied by `fallback`, otherwise fail-closed
/// [`UnavailableSecretStore`].
///
/// The `fallback` closure is invoked only when OS secure storage is unavailable;
/// callers should use it to prompt for a passphrase or open an explicitly
/// configured fallback store. Returning `Ok(None)` yields the fail-closed store.
/// A failure from the closure or from constructing the selected OS store is
/// propagated; there is no automatic silent fallback or plaintext mode.
///
/// # Errors
///
/// Returns an error when OS keychain construction or the fallback closure fails.
pub fn select_platform_secret_store<F>(fallback: F) -> Result<Box<dyn SecretStore>, PlatformError>
where
    F: FnOnce() -> Result<Option<Box<dyn SecretStore>>, PlatformError>,
{
    select_secret_store_with_probe(probe_os_keychain_capability, fallback)
}

/// Deterministic selection seam for tests and composition; see
/// [`select_platform_secret_store`].
///
/// # Errors
///
/// Returns an error when OS keychain construction or the fallback closure fails.
pub fn select_secret_store_with_probe<P, F>(
    probe: P,
    fallback: F,
) -> Result<Box<dyn SecretStore>, PlatformError>
where
    P: FnOnce() -> SecretStoreCapability,
    F: FnOnce() -> Result<Option<Box<dyn SecretStore>>, PlatformError>,
{
    let capability = probe();
    #[cfg(feature = "keychain")]
    if capability == SecretStoreCapability::OsKeychain {
        return Ok(Box::new(OsKeychainSecretStore::new()?));
    }
    #[cfg(not(feature = "keychain"))]
    let _ = capability;

    match fallback()? {
        Some(store) => Ok(store),
        None => Ok(Box::new(UnavailableSecretStore::new())),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use veyra_core::capabilities::PlatformCapabilityStatus;
    use veyra_core::ports::SecretStoreCapability;

    use super::{
        FILE_FALLBACK_ACTIVE_REASON, MAX_PASSPHRASE_BYTES, OS_SECURE_STORAGE_UNAVAILABLE_REASON,
        PlatformError, SecretBytes, SecretKey, SecretPassphrase, SecretStore,
        UnavailableSecretStore, capability_report, select_secret_store_with_probe,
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
                PlatformError::Unsupported(OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned())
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
        assert_eq!(store.capability(), SecretStoreCapability::OsKeychain);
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
                reason: FILE_FALLBACK_ACTIVE_REASON.to_owned()
            }
        );
        assert_eq!(
            capability_report(&SecretStoreCapability::None),
            PlatformCapabilityStatus::Unsupported {
                reason: OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned()
            }
        );
    }

    #[test]
    fn passphrase_is_validated_and_redacted() {
        assert!(matches!(
            SecretPassphrase::new(""),
            Err(PlatformError::Invalid(_))
        ));
        let too_long = "x".repeat(MAX_PASSPHRASE_BYTES + 1);
        assert!(matches!(
            SecretPassphrase::new(too_long),
            Err(PlatformError::Invalid(_))
        ));
        let passphrase = SecretPassphrase::new("correct horse battery staple").expect("valid");
        assert_eq!(format!("{passphrase:?}"), "SecretPassphrase([redacted])");
        assert_eq!(format!("{passphrase}"), "[redacted]");
        assert_eq!(passphrase.as_bytes(), b"correct horse battery staple");
    }

    #[test]
    fn selector_fails_closed_without_keychain_or_explicit_fallback() {
        let store = select_secret_store_with_probe(|| SecretStoreCapability::None, || Ok(None))
            .expect("fail-closed selector");
        assert_eq!(store.capability(), SecretStoreCapability::None);
        let key = SecretKey::parse("host_identity").expect("valid key");
        let secret = SecretBytes::new(b"secret".to_vec());
        let error = store.get(&key).expect_err("must fail closed");
        assert!(matches!(error, PlatformError::Unsupported(_)));
        assert!(store.set(&key, &secret).is_err());
        assert!(store.delete(&key).is_err());
    }

    #[test]
    fn selector_uses_explicit_fallback_when_os_store_unavailable() {
        let fallback = FakeSecretStore::new(SecretStoreCapability::FileFallback);
        let store = select_secret_store_with_probe(
            || SecretStoreCapability::None,
            || Ok(Some(Box::new(fallback))),
        )
        .expect("fallback selection");
        assert_eq!(store.capability(), SecretStoreCapability::FileFallback);
        let key = SecretKey::parse("hf_token").expect("valid key");
        let secret = SecretBytes::new(b"token".to_vec());
        store.set(&key, &secret).expect("set");
        assert_eq!(
            store
                .get(&key)
                .expect("get")
                .expect("present")
                .expose_secret(),
            b"token"
        );
        store.delete(&key).expect("delete");
    }

    #[test]
    fn selector_propagates_fallback_errors_instead_of_silently_degrading() {
        let Err(error) = select_secret_store_with_probe(
            || SecretStoreCapability::None,
            || {
                Err(PlatformError::Unavailable(
                    "fallback unavailable".to_owned(),
                ))
            },
        ) else {
            panic!("fallback error must propagate");
        };
        assert_eq!(
            error,
            PlatformError::Unavailable("fallback unavailable".to_owned())
        );
    }
}
