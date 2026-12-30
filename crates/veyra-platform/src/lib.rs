//! OS services and platform abstractions: paths, OS identity, secure random, platform
//! capability reporting, secret-storage implementations and logging.
//!
//! M0 provides the logging initialization scaffold ([`logging::init_logging`]).
//! M1-06 platform services live in [`paths`], [`os_info`], [`secure_random`],
//! [`capabilities`] and [`secret_store`].
//!
//! **D-15 implementation:** [`secret_store`] provides [`secret_store::OsKeychainSecretStore`]
//! (Windows Credential Manager, macOS Keychain, Linux Secret Service through
//! `keyring-core` and platform-native store crates behind the default-on `keychain`
//! feature), the explicit passphrase-protected [`secret_store::FileFallbackSecretStore`]
//! (Argon2id + XChaCha20-Poly1305, owner-only files outside `SQLite`, Linux/macOS and
//! feature-gated Windows), and
//! fail-closed selection through [`secret_store::select_platform_secret_store`].
//! Production storage fails closed with no approved key source; there is no
//! automatic plaintext fallback or development unencrypted mode. Pairing secrets
//! remain memory-only. macOS verifies the absence of extended ACLs; Windows file
//! fallback is compiled only behind the non-default `windows-file-fallback` feature
//! and remains fail-closed pending native Windows 11 runtime verification; Windows
//! uses Credential Manager as its primary mechanism. D-07 is conditionally approved
//! (Option A `SQLCipher` direction,
//! 2026-12-25) but **NOT closed**, ADR-0011 remains Proposed, and database encryption /
//! `SQLCipher` / schema freeze remain out of scope; D-22 reset/recovery flows remain
//! M6/M7 work.
//!
//! This crate is the single place for `cfg(target_os)` OS APIs. Unsafe code is confined
//! to narrow audited modules (macOS extended-ACL lookup and the feature-gated Windows
//! Win32 ACL/reparse/file FFI) with explicit safety comments.

pub mod capabilities;
pub mod logging;
pub mod os_info;
pub mod paths;
pub mod secret_store;
pub mod secure_random;
