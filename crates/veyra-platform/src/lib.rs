//! OS services and platform abstractions: paths, OS identity, secure random, platform
//! capability reporting, secret-storage port support and logging.
//!
//! M0 provides the logging initialization scaffold ([`logging::init_logging`]). The
//! non-gated M1-06 platform foundations live in [`paths`], [`os_info`],
//! [`secure_random`], [`capabilities`] and [`secret_store`].
//!
//! **D-15 gate:** OS keychain/Secret Service integration, file-based fallback storage and
//! the headless secure-storage fallback UX are not implemented. [`secret_store`] ships
//! only the fail-closed [`secret_store::UnavailableSecretStore`], and
//! [`capabilities::PlatformCapabilities::detect`] honestly reports `SecureStorage` as
//! `Unsupported` on every OS in this milestone. No keyring or secret-service dependency
//! is added and no plaintext key files are created.
//!
//! This crate is the single place for `cfg(target_os)` OS APIs and contains no `unsafe`.

pub mod capabilities;
pub mod logging;
pub mod os_info;
pub mod paths;
pub mod secret_store;
pub mod secure_random;
