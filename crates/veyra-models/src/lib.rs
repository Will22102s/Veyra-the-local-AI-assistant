//! Model intelligence, import, estimation, selection and management.
//!
//! M0 skeleton only. Discovery, model identity/import, estimator v0, selection/preflight/
//! verification and model management are implemented in M1/M3 (Wave 1B; gated). This
//! crate depends only on `veyra-core` and never on `veyra-hardware` or
//! `veyra-inference`; hardware budgets and runtime capabilities are passed in as core
//! types (`docs/RUST_WORKSPACE_DESIGN.md` §3; ADR-0015/0018).
