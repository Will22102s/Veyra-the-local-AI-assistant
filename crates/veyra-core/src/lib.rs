//! Core domain types, ports and error taxonomy for Veyra.
//!
//! `veyra-core` is the dependency-light foundation of the workspace: it must not depend
//! on any other Veyra crate and must not perform I/O. It owns canonical identifiers,
//! model identity, installations, assistant profiles, conversations/turns/messages,
//! permissions, capabilities, normalized inference types, model selection/estimate/card
//! contracts, the canonical ports (`ports`) and the `VeyraError` taxonomy.
//!
//! Authoritative contracts: `docs/INTERFACE_CONTRACTS.md` §1–4 and §6;
//! `docs/STORAGE_DESIGN.md`; `docs/ARCHITECTURE.md` §8.
//! Architecture rules: `docs/RUST_WORKSPACE_DESIGN.md` §3.

pub mod capabilities;
pub mod conversation;
pub mod error;
pub mod export;
pub mod ids;
pub mod inference;
pub mod installation;
pub mod memory;
pub mod model;
pub mod permissions;
pub mod ports;
pub mod profile;
pub mod selection;
pub mod time;

/// Deterministic test utilities, in-memory port fakes and fixture builders.
///
/// Available in unit tests and behind the non-default `test-util` feature for other
/// test crates; never enable this feature in production builds.
#[cfg(any(test, feature = "test-util"))]
pub mod testing;

#[cfg(test)]
mod contract_tests;
