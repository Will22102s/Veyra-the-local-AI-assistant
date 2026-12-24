//! OS services and platform abstractions: paths, secure storage, OS identity and logging.
//!
//! M0 provides the logging initialization scaffold (`logging::init_logging`). Paths,
//! `SecretStore`, OS capability reporting and platform probes are implemented in
//! M1-06/M3. This crate is the single place for `cfg(target_os)` OS APIs.

pub mod logging;
