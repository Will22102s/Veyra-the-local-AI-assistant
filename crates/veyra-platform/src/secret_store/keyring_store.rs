//! Operating-system secure-storage adapter (`keyring-core` + native stores).
//!
//! Platform selection:
//! - Windows: `windows-native-keyring-store` (Windows Credential Manager generic
//!   credentials) with explicit `persistence = "local"` so host identity material is
//!   not stored with enterprise/roaming persistence, and a `/` target delimiter
//!   (not permitted in service or key names) to avoid name collisions.
//! - macOS: `apple-native-keyring-store` Keychain Services (login/User keychain).
//!   Extended ACLs and Keychain synchronization/access-control policy remain
//!   OS/user-configured; native macOS verification is an M7 requirement.
//! - Linux/other Unix: `zbus-secret-service-keyring-store` (Secret Service via
//!   D-Bus). Secrets are stored as bounded UTF-8 `veyra-hex-v1:<hex>` password
//!   strings so backends limited to UTF-8 (for example KDE Wallet's Secret
//!   Service bridge) can round-trip arbitrary binary secrets; GNOME Keyring and
//!   other Secret Service providers accept the same encoding. The Linux
//!   Secret Service boundary is the unlocked user session/keyring, not per-app
//!   isolation; headless/locked/WSL environments may have no default collection.
//!
//! This module maps native failures to stable [`PlatformError`] categories without
//! exposing raw backend messages, secret bytes or key names. It stores no
//! passphrases and performs no plaintext/file fallback; selecting the D-15 file
//! fallback is an explicit caller decision.

use std::fmt;

use veyra_core::error::PlatformError;
use veyra_core::ports::{SecretBytes, SecretKey, SecretStore, SecretStoreCapability};
#[cfg(feature = "keychain")]
use zeroize::Zeroize as _;

#[cfg(feature = "keychain")]
use std::sync::Arc;

use super::DEFAULT_KEYCHAIN_SERVICE;
#[cfg(feature = "keychain")]
use super::MAX_SECRET_BYTES;

const INVALID_SERVICE_REASON: &str =
    "OS secure storage service name must be 1..=128 ASCII letters, digits, '.', '_', '-' or ':'";
#[cfg(not(feature = "keychain"))]
const DISABLED_REASON: &str = "OS secure storage support is disabled at build time";
#[cfg(feature = "keychain")]
const LIMIT_EXCEEDED_REASON: &str = "secret exceeds the maximum supported length";
#[cfg(feature = "keychain")]
const RETURNED_TOO_LARGE_REASON: &str =
    "OS secure storage returned a secret exceeding the supported limit";
#[cfg(feature = "keychain")]
const LOCKED_REASON: &str = "OS secure storage is locked or access was denied";
#[cfg(feature = "keychain")]
const OPERATION_FAILED_REASON: &str = "OS secure storage operation failed";
#[cfg(feature = "keychain")]
const ENTRY_MISSING_REASON: &str = "OS secure storage entry is missing";
#[cfg(feature = "keychain")]
const NO_DEFAULT_STORE_REASON: &str = "OS secure storage is unavailable";
#[cfg(feature = "keychain")]
const NOT_SUPPORTED_REASON: &str = "OS secure storage does not support this operation";
#[cfg(feature = "keychain")]
const LIMIT_REASON: &str = "secret key or value exceeds OS secure storage limits";
#[cfg(feature = "keychain")]
const INVALID_INPUT_REASON: &str = "OS secure storage rejected the secret key or value";
#[cfg(feature = "keychain")]
const AMBIGUOUS_REASON: &str = "OS secure storage returned ambiguous entries";
#[cfg(feature = "keychain")]
const MALFORMED_DATA_REASON: &str = "OS secure storage returned malformed secret data";
#[cfg(feature = "keychain")]
const MALFORMED_STORE_REASON: &str = "OS secure storage returned malformed store data";
#[cfg(all(feature = "keychain", target_os = "windows"))]
const WINDOWS_TARGET_DIVIDER: &str = "/";
#[cfg(all(feature = "keychain", target_os = "windows"))]
const WINDOWS_LOCAL_PERSISTENCE: &str = "local";
#[cfg(all(feature = "keychain", target_os = "windows"))]
const WINDOWS_PERSISTENCE_MODIFIER: &str = "persistence";
#[cfg(feature = "keychain")]
const PROBE_SERVICE: &str = "com.veyra.host.probe";
#[cfg(feature = "keychain")]
const PROBE_KEY: &str = "probe";
#[cfg(all(
    feature = "keychain",
    unix,
    not(any(target_os = "macos", target_os = "ios", target_os = "android"))
))]
const LINUX_SECRET_PREFIX: &str = "veyra-hex-v1:";

/// OS secure-storage implementation of [`SecretStore`].
///
/// Missing entries are reported as `Ok(None)` on `get` and idempotent success on
/// `delete`. Locked, unavailable or access-denied native stores return
/// [`PlatformError::Unavailable`]; unsupported/disabled backends return
/// [`PlatformError::Unsupported`]. The reported [`SecretStoreCapability::OsKeychain`]
/// means the backend initialized and passed the read-only availability probe, not
/// that every read/write is guaranteed or that the OS keychain granting a prompt
/// will succeed; callers must handle `Unavailable` and may then ask the user to
/// unlock or explicitly open the D-15 fallback.
///
/// Native keychain calls can block on OS unlock/access prompts and D-Bus session
/// negotiation and should be run off async executors and UI threads by the host.
pub struct OsKeychainSecretStore {
    service: String,
    #[cfg(feature = "keychain")]
    store: Arc<keyring_core::CredentialStore>,
    #[cfg(all(feature = "keychain", target_os = "windows"))]
    use_local_persistence: bool,
}

impl fmt::Debug for OsKeychainSecretStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OsKeychainSecretStore")
            .field("service", &self.service)
            .finish_non_exhaustive()
    }
}

impl OsKeychainSecretStore {
    /// Creates an OS secure-storage adapter using [`DEFAULT_KEYCHAIN_SERVICE`].
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Unsupported`] when the `keychain` feature is
    /// disabled or the platform is unsupported, or [`PlatformError::Unavailable`]
    /// when the native backend cannot be initialized.
    pub fn new() -> Result<Self, PlatformError> {
        Self::with_service(DEFAULT_KEYCHAIN_SERVICE)
    }

    /// Creates an OS secure-storage adapter with an explicit service namespace.
    ///
    /// A distinct service name is useful for isolated integration tests; production
    /// hosts should use [`Self::new`]. Service and key names cannot contain `/`,
    /// so the Windows target-name delimiter remains unambiguous.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Invalid`] for an invalid service name, or the same
    /// initialization errors as [`Self::new`].
    pub fn with_service(service: impl Into<String>) -> Result<Self, PlatformError> {
        let service = service.into();
        validate_service(&service)?;
        #[cfg(feature = "keychain")]
        {
            let store = platform_store()?;
            #[cfg(target_os = "windows")]
            {
                Ok(Self {
                    service,
                    store,
                    use_local_persistence: true,
                })
            }
            #[cfg(not(target_os = "windows"))]
            {
                Ok(Self { service, store })
            }
        }
        #[cfg(not(feature = "keychain"))]
        {
            let _ = service;
            Err(PlatformError::Unsupported(DISABLED_REASON.to_owned()))
        }
    }

    #[cfg(all(test, feature = "keychain"))]
    fn from_store(
        service: impl Into<String>,
        store: Arc<keyring_core::CredentialStore>,
    ) -> Result<Self, PlatformError> {
        let service = service.into();
        validate_service(&service)?;
        #[cfg(target_os = "windows")]
        {
            Ok(Self {
                service,
                store,
                use_local_persistence: false,
            })
        }
        #[cfg(not(target_os = "windows"))]
        {
            Ok(Self { service, store })
        }
    }

    #[cfg(all(feature = "keychain", target_os = "windows"))]
    fn build_entry(&self, service: &str, user: &str) -> keyring_core::Result<keyring_core::Entry> {
        if self.use_local_persistence {
            let modifiers = std::collections::HashMap::from([(
                WINDOWS_PERSISTENCE_MODIFIER,
                WINDOWS_LOCAL_PERSISTENCE,
            )]);
            keyring_core::api::CredentialStoreApi::build(
                self.store.as_ref(),
                service,
                user,
                Some(&modifiers),
            )
        } else {
            keyring_core::api::CredentialStoreApi::build(self.store.as_ref(), service, user, None)
        }
    }

    #[cfg(feature = "keychain")]
    fn entry(&self, key: &SecretKey) -> Result<keyring_core::Entry, PlatformError> {
        #[cfg(target_os = "windows")]
        let built = self.build_entry(&self.service, key.as_str());
        #[cfg(not(target_os = "windows"))]
        let built = keyring_core::api::CredentialStoreApi::build(
            self.store.as_ref(),
            &self.service,
            key.as_str(),
            None,
        );
        built.map_err(map_keyring_error)
    }

    #[cfg(feature = "keychain")]
    fn get_inner(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError> {
        let entry = self.entry(key)?;
        #[cfg(all(
            unix,
            not(any(target_os = "macos", target_os = "ios", target_os = "android"))
        ))]
        {
            match entry.get_password() {
                Ok(mut password) => {
                    let decoded = decode_linux_secret(&password);
                    password.zeroize();
                    decoded.map(Some)
                }
                Err(keyring_core::Error::NoEntry) => Ok(None),
                Err(error) => Err(map_keyring_error(error)),
            }
        }
        #[cfg(not(all(
            unix,
            not(any(target_os = "macos", target_os = "ios", target_os = "android"))
        )))]
        {
            match entry.get_secret() {
                Ok(bytes) => {
                    if bytes.len() > MAX_SECRET_BYTES {
                        let mut bytes = bytes;
                        bytes.zeroize();
                        return Err(PlatformError::Io(RETURNED_TOO_LARGE_REASON.to_owned()));
                    }
                    Ok(Some(SecretBytes::new(bytes)))
                }
                Err(keyring_core::Error::NoEntry) => Ok(None),
                Err(error) => Err(map_keyring_error(error)),
            }
        }
    }

    #[cfg(feature = "keychain")]
    fn set_inner(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError> {
        if value.expose_secret().len() > MAX_SECRET_BYTES {
            return Err(PlatformError::Invalid(LIMIT_EXCEEDED_REASON.to_owned()));
        }
        let entry = self.entry(key)?;
        #[cfg(all(
            unix,
            not(any(target_os = "macos", target_os = "ios", target_os = "android"))
        ))]
        {
            let mut encoded = encode_linux_secret(value.expose_secret());
            let result = entry.set_password(&encoded).map_err(map_keyring_error);
            encoded.zeroize();
            result
        }
        #[cfg(not(all(
            unix,
            not(any(target_os = "macos", target_os = "ios", target_os = "android"))
        )))]
        {
            entry
                .set_secret(value.expose_secret())
                .map_err(map_keyring_error)
        }
    }

    #[cfg(feature = "keychain")]
    fn delete_inner(&self, key: &SecretKey) -> Result<(), PlatformError> {
        let entry = self.entry(key)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(error) => Err(map_keyring_error(error)),
        }
    }
}

impl SecretStore for OsKeychainSecretStore {
    fn get(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError> {
        #[cfg(feature = "keychain")]
        {
            self.get_inner(key)
        }
        #[cfg(not(feature = "keychain"))]
        {
            let _ = key;
            Err(PlatformError::Unsupported(DISABLED_REASON.to_owned()))
        }
    }

    fn set(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError> {
        #[cfg(feature = "keychain")]
        {
            self.set_inner(key, value)
        }
        #[cfg(not(feature = "keychain"))]
        {
            let _ = (key, value);
            Err(PlatformError::Unsupported(DISABLED_REASON.to_owned()))
        }
    }

    fn delete(&self, key: &SecretKey) -> Result<(), PlatformError> {
        #[cfg(feature = "keychain")]
        {
            self.delete_inner(key)
        }
        #[cfg(not(feature = "keychain"))]
        {
            let _ = key;
            Err(PlatformError::Unsupported(DISABLED_REASON.to_owned()))
        }
    }

    fn capability(&self) -> SecretStoreCapability {
        #[cfg(feature = "keychain")]
        {
            SecretStoreCapability::OsKeychain
        }
        #[cfg(not(feature = "keychain"))]
        {
            SecretStoreCapability::None
        }
    }
}

fn validate_service(service: &str) -> Result<(), PlatformError> {
    if service.is_empty()
        || service.len() > 128
        || !service
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b':'))
    {
        return Err(PlatformError::Invalid(INVALID_SERVICE_REASON.to_owned()));
    }
    Ok(())
}

#[cfg(feature = "keychain")]
fn platform_store() -> Result<Arc<keyring_core::CredentialStore>, PlatformError> {
    #[cfg(target_os = "windows")]
    {
        let configuration = std::collections::HashMap::from([("divider", WINDOWS_TARGET_DIVIDER)]);
        let store: Arc<keyring_core::CredentialStore> =
            windows_native_keyring_store::Store::new_with_configuration(&configuration)
                .map_err(map_keyring_error)?;
        Ok(store)
    }
    #[cfg(target_os = "macos")]
    {
        let store: Arc<keyring_core::CredentialStore> =
            apple_native_keyring_store::keychain::Store::new().map_err(map_keyring_error)?;
        Ok(store)
    }
    #[cfg(all(
        unix,
        not(any(target_os = "macos", target_os = "ios", target_os = "android"))
    ))]
    {
        let store: Arc<keyring_core::CredentialStore> =
            zbus_secret_service_keyring_store::Store::new().map_err(map_keyring_error)?;
        Ok(store)
    }
    #[cfg(not(any(
        target_os = "windows",
        target_os = "macos",
        all(
            unix,
            not(any(target_os = "macos", target_os = "ios", target_os = "android"))
        )
    )))]
    {
        Err(PlatformError::Unsupported(
            "OS secure storage is not supported on this platform".to_owned(),
        ))
    }
}

#[cfg(all(
    feature = "keychain",
    unix,
    not(any(target_os = "macos", target_os = "ios", target_os = "android"))
))]
fn encode_linux_secret(secret: &[u8]) -> String {
    format!("{LINUX_SECRET_PREFIX}{}", hex::encode(secret))
}

#[cfg(all(
    feature = "keychain",
    unix,
    not(any(target_os = "macos", target_os = "ios", target_os = "android"))
))]
fn decode_linux_secret(password: &str) -> Result<SecretBytes, PlatformError> {
    let Some(encoded) = password.strip_prefix(LINUX_SECRET_PREFIX) else {
        return Err(PlatformError::Io(MALFORMED_DATA_REASON.to_owned()));
    };
    let max_encoded = MAX_SECRET_BYTES.saturating_mul(2);
    if encoded.len() > max_encoded {
        return Err(PlatformError::Io(RETURNED_TOO_LARGE_REASON.to_owned()));
    }
    let bytes =
        hex::decode(encoded).map_err(|_| PlatformError::Io(MALFORMED_DATA_REASON.to_owned()))?;
    if bytes.len() > MAX_SECRET_BYTES {
        let mut bytes = bytes;
        bytes.zeroize();
        return Err(PlatformError::Io(RETURNED_TOO_LARGE_REASON.to_owned()));
    }
    Ok(SecretBytes::new(bytes))
}

/// Read-only OS keychain availability probe.
///
/// Constructs the platform store and performs a read-only lookup of a reserved
/// non-secret probe entry (`NoEntry` is the expected healthy result). It never
/// creates or modifies a credential and does not unlock the keychain; locked or
/// inaccessible stores return [`SecretStoreCapability::None`]. This may initialize
/// a D-Bus connection, keychain lookup or Credential Manager handle and can block;
/// call it off async executors/UI threads and do not call it in tight loops.
pub(crate) fn probe() -> SecretStoreCapability {
    #[cfg(not(feature = "keychain"))]
    {
        SecretStoreCapability::None
    }
    #[cfg(feature = "keychain")]
    {
        let Ok(store) = platform_store() else {
            return SecretStoreCapability::None;
        };
        #[cfg(target_os = "windows")]
        {
            let built = keyring_core::api::CredentialStoreApi::build(
                store.as_ref(),
                PROBE_SERVICE,
                PROBE_KEY,
                None,
            );
            match built {
                Ok(entry) => match entry.get_secret() {
                    Ok(_) | Err(keyring_core::Error::NoEntry) => SecretStoreCapability::OsKeychain,
                    Err(_) => SecretStoreCapability::None,
                },
                Err(_) => SecretStoreCapability::None,
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let Ok(entry) = keyring_core::api::CredentialStoreApi::build(
                store.as_ref(),
                PROBE_SERVICE,
                PROBE_KEY,
                None,
            ) else {
                return SecretStoreCapability::None;
            };
            match entry.get_secret() {
                Ok(_) | Err(keyring_core::Error::NoEntry) => SecretStoreCapability::OsKeychain,
                Err(_) => SecretStoreCapability::None,
            }
        }
    }
}

#[cfg(feature = "keychain")]
fn map_keyring_error(error: keyring_core::Error) -> PlatformError {
    use keyring_core::Error as KeyringError;

    match error {
        KeyringError::NoEntry => PlatformError::Io(ENTRY_MISSING_REASON.to_owned()),
        KeyringError::NoStorageAccess(_) => PlatformError::Unavailable(LOCKED_REASON.to_owned()),
        KeyringError::PlatformFailure(_) => {
            PlatformError::Unavailable(OPERATION_FAILED_REASON.to_owned())
        }
        KeyringError::NoDefaultStore => {
            PlatformError::Unsupported(NO_DEFAULT_STORE_REASON.to_owned())
        }
        KeyringError::NotSupportedByStore(_) => {
            PlatformError::Unsupported(NOT_SUPPORTED_REASON.to_owned())
        }
        KeyringError::TooLong(_, _) => PlatformError::Invalid(LIMIT_REASON.to_owned()),
        KeyringError::Invalid(_, _) => PlatformError::Invalid(INVALID_INPUT_REASON.to_owned()),
        KeyringError::Ambiguous(_) => PlatformError::Io(AMBIGUOUS_REASON.to_owned()),
        KeyringError::BadEncoding(mut data) | KeyringError::BadDataFormat(mut data, _) => {
            data.zeroize();
            PlatformError::Io(MALFORMED_DATA_REASON.to_owned())
        }
        KeyringError::BadStoreFormat(_) => PlatformError::Io(MALFORMED_STORE_REASON.to_owned()),
        _ => PlatformError::Io(OPERATION_FAILED_REASON.to_owned()),
    }
}

#[cfg(all(test, feature = "keychain"))]
mod tests {
    use std::fmt as std_fmt;

    use veyra_core::error::PlatformError;
    use veyra_core::ports::{SecretBytes, SecretKey, SecretStore, SecretStoreCapability};

    use super::OsKeychainSecretStore;
    use super::map_keyring_error;

    #[derive(Debug)]
    struct TestPlatformError(&'static str);

    impl std_fmt::Display for TestPlatformError {
        fn fmt(&self, formatter: &mut std_fmt::Formatter<'_>) -> std_fmt::Result {
            formatter.write_str(self.0)
        }
    }

    impl std::error::Error for TestPlatformError {}

    fn platform_error() -> keyring_core::error::PlatformError {
        Box::new(TestPlatformError("RAW_PLATFORM_DETAIL_CANARY"))
    }

    #[test]
    fn keyring_errors_map_to_safe_static_categories() {
        let cases = [
            (
                keyring_core::Error::NoEntry,
                PlatformError::Io("OS secure storage entry is missing".to_owned()),
            ),
            (
                keyring_core::Error::NoStorageAccess(platform_error()),
                PlatformError::Unavailable(
                    "OS secure storage is locked or access was denied".to_owned(),
                ),
            ),
            (
                keyring_core::Error::PlatformFailure(platform_error()),
                PlatformError::Unavailable("OS secure storage operation failed".to_owned()),
            ),
            (
                keyring_core::Error::NoDefaultStore,
                PlatformError::Unsupported("OS secure storage is unavailable".to_owned()),
            ),
            (
                keyring_core::Error::NotSupportedByStore("raw detail".to_owned()),
                PlatformError::Unsupported(
                    "OS secure storage does not support this operation".to_owned(),
                ),
            ),
            (
                keyring_core::Error::TooLong("raw detail".to_owned(), 5),
                PlatformError::Invalid(
                    "secret key or value exceeds OS secure storage limits".to_owned(),
                ),
            ),
            (
                keyring_core::Error::Invalid("raw".to_owned(), "detail".to_owned()),
                PlatformError::Invalid(
                    "OS secure storage rejected the secret key or value".to_owned(),
                ),
            ),
            (
                keyring_core::Error::Ambiguous(Vec::new()),
                PlatformError::Io("OS secure storage returned ambiguous entries".to_owned()),
            ),
            (
                keyring_core::Error::BadEncoding(b"SECRET_BYTES_CANARY".to_vec()),
                PlatformError::Io("OS secure storage returned malformed secret data".to_owned()),
            ),
            (
                keyring_core::Error::BadDataFormat(
                    b"SECRET_BYTES_CANARY".to_vec(),
                    platform_error(),
                ),
                PlatformError::Io("OS secure storage returned malformed secret data".to_owned()),
            ),
            (
                keyring_core::Error::BadStoreFormat("raw detail".to_owned()),
                PlatformError::Io("OS secure storage returned malformed store data".to_owned()),
            ),
        ];

        for (input, expected) in cases {
            let mapped = map_keyring_error(input);
            assert_eq!(mapped, expected);
            let message = mapped.to_string();
            assert!(!message.contains("RAW_PLATFORM_DETAIL_CANARY"));
            assert!(!message.contains("SECRET_BYTES_CANARY"));
            assert!(!message.contains("raw detail"));
        }
    }

    #[cfg(feature = "keychain")]
    #[test]
    fn service_name_validation_rejects_invalid_names() {
        let too_long = "x".repeat(129);
        for service in ["", "bad service", "bad/service", too_long.as_str()] {
            assert!(matches!(
                OsKeychainSecretStore::with_service(service),
                Err(PlatformError::Invalid(_))
            ));
        }
    }

    #[cfg(feature = "keychain")]
    #[test]
    fn mock_native_store_contract_and_redaction() {
        let mock = keyring_core::mock::Store::new().expect("mock store");
        let mock_handle: std::sync::Arc<keyring_core::CredentialStore> = mock.clone();
        let store =
            OsKeychainSecretStore::from_store("com.veyra.host.test", mock).expect("injected store");
        assert_eq!(store.capability(), SecretStoreCapability::OsKeychain);
        assert!(format!("{store:?}").contains("com.veyra.host.test"));

        let key = SecretKey::parse("host_identity").expect("valid key");
        assert!(store.get(&key).expect("initial get").is_none());
        let first = SecretBytes::new(b"first-secret".to_vec());
        let second = SecretBytes::new(b"second-secret".to_vec());
        store.set(&key, &first).expect("set first");
        assert_eq!(
            store
                .get(&key)
                .expect("get first")
                .expect("present")
                .expose_secret(),
            b"first-secret"
        );
        #[cfg(all(
            unix,
            not(any(target_os = "macos", target_os = "ios", target_os = "android"))
        ))]
        {
            let raw_entry = keyring_core::api::CredentialStoreApi::build(
                mock_handle.as_ref(),
                "com.veyra.host.test",
                key.as_str(),
                None,
            )
            .expect("raw mock entry");
            let raw = raw_entry.get_secret().expect("raw secret");
            assert!(raw.starts_with(b"veyra-hex-v1:"));
            assert!(
                !raw.windows(b"first-secret".len())
                    .any(|window| window == b"first-secret")
            );
        }
        {
            let raw_entry = keyring_core::api::CredentialStoreApi::build(
                mock_handle.as_ref(),
                "com.veyra.host.test",
                key.as_str(),
                None,
            )
            .expect("mock entry for error injection");
            let mock_cred = raw_entry
                .as_any()
                .downcast_ref::<keyring_core::mock::Cred>()
                .expect("mock credential");
            mock_cred.set_error(keyring_core::Error::NoStorageAccess(platform_error()));
            let error = store.get(&key).expect_err("injected locked error");
            assert_eq!(
                error,
                PlatformError::Unavailable(
                    "OS secure storage is locked or access was denied".to_owned()
                )
            );
        }
        assert_eq!(
            store
                .get(&key)
                .expect("get after injected error")
                .expect("present")
                .expose_secret(),
            b"first-secret"
        );
        store.set(&key, &second).expect("replace");
        assert_eq!(
            store
                .get(&key)
                .expect("get second")
                .expect("present")
                .expose_secret(),
            b"second-secret"
        );
        store.delete(&key).expect("delete");
        store.delete(&key).expect("delete missing idempotent");
        assert!(store.get(&key).expect("get after delete").is_none());

        let oversized = SecretBytes::new(vec![1_u8; super::MAX_SECRET_BYTES + 1]);
        assert!(matches!(
            store.set(&key, &oversized),
            Err(PlatformError::Invalid(_))
        ));
    }

    #[cfg(feature = "keychain")]
    #[test]
    fn mock_native_store_isolates_distinct_keys() {
        let mock = keyring_core::mock::Store::new().expect("mock store");
        let store = OsKeychainSecretStore::from_store("com.veyra.host.test.isolation", mock)
            .expect("injected store");
        let first_key = SecretKey::parse("first_key").expect("first key");
        let second_key = SecretKey::parse("second_key").expect("second key");
        store
            .set(&first_key, &SecretBytes::new(b"first-value".to_vec()))
            .expect("set first");
        assert!(store.get(&second_key).expect("get second").is_none());
        store
            .set(&second_key, &SecretBytes::new(b"second-value".to_vec()))
            .expect("set second");
        assert_eq!(
            store
                .get(&first_key)
                .expect("get first")
                .expect("first present")
                .expose_secret(),
            b"first-value"
        );
        assert_eq!(
            store
                .get(&second_key)
                .expect("get second")
                .expect("second present")
                .expose_secret(),
            b"second-value"
        );
        store.delete(&first_key).expect("delete first");
        assert!(store.get(&first_key).expect("get deleted first").is_none());
        assert_eq!(
            store
                .get(&second_key)
                .expect("get second after first delete")
                .expect("second remains")
                .expose_secret(),
            b"second-value"
        );
        store.delete(&second_key).expect("delete second");
        assert!(
            store
                .get(&second_key)
                .expect("get deleted second")
                .is_none()
        );
    }
}

#[cfg(all(test, not(feature = "keychain")))]
mod disabled_tests {
    use veyra_core::error::PlatformError;
    use veyra_core::ports::SecretStoreCapability;

    use super::OsKeychainSecretStore;

    #[test]
    fn disabled_build_reports_no_capability_and_fails_closed() {
        assert_eq!(super::probe(), SecretStoreCapability::None);
        let Err(error) = OsKeychainSecretStore::new() else {
            panic!("disabled build must not construct OS store");
        };
        assert_eq!(
            error,
            PlatformError::Unsupported(
                "OS secure storage support is disabled at build time".to_owned()
            )
        );
    }
}
