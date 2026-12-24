//! Assistant orchestration: turn pipeline, tool loop, permissions and streaming events.
//!
//! M0 skeleton only. The engine is implemented in M5 and must depend only on
//! `veyra-core` ports, never on concrete storage, inference, hardware, models or host
//! crates (`docs/RUST_WORKSPACE_DESIGN.md` §3; ADR-0001).
