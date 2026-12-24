//! Host composition root: API server, pairing, authz, sessions and turn orchestration.
//!
//! M0 skeleton only. The host is implemented in M6; `veyra-host` is the only crate
//! allowed to compose all capability crates and must not depend on `veyra-client`.
//! Binding defaults are loopback-only and LAN exposure is opt-in (ADR-0003/0007).
