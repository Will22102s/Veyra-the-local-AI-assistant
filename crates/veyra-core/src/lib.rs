//! Core domain types, ports and error taxonomy for Veyra.
//!
//! `veyra-core` is the dependency-light foundation of the workspace: it must not depend
//! on any other Veyra crate and must not perform I/O. Phase 1 M0 provides the crate
//! skeleton, the `VeyraError` taxonomy skeleton and deterministic test utilities; domain
//! entities and canonical ports are implemented in M1-01/M1-02.
//!
//! Authoritative contracts: `docs/INTERFACE_CONTRACTS.md` §1–2 and §4.
//! Architecture rules: `docs/RUST_WORKSPACE_DESIGN.md` §3.

pub mod error;

/// Deterministic test utilities (clock and ID fakes).
///
/// Available in unit tests and behind the non-default `test-util` feature for other
/// test crates; never enable this feature in production builds.
#[cfg(any(test, feature = "test-util"))]
pub mod testing;
