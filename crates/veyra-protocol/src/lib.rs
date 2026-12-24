//! Wire protocol v1 DTOs, event envelopes, SSE framing and error codes.
//!
//! M0 skeleton only: no DTOs are implemented yet. Wire contracts are specified in
//! `docs/INTERFACE_CONTRACTS.md` §5 and implemented in M1-03. This crate depends on
//! `veyra-core` for shared vocabulary but must never depend on engine, storage,
//! inference, host or client crates (`docs/RUST_WORKSPACE_DESIGN.md` §3).
