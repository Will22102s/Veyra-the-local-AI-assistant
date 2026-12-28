//! Inference runtime adapters and runtime management.
//!
//! M2-01 scope: this crate provides the crate-internal [`RuntimeBackend`] adapter trait,
//! the minimal [`RuntimeManager`] that implements the engine-facing
//! [`veyra_core::ports::InferenceRuntime`] port by delegation, the reusable
//! [`contract_suite`] for adapter rules R1–R6, and — behind the default-on testing-only
//! `mock` feature — the deterministic `MockBackend` with scripted
//! replay/cancellation/malformed-JSON handling (no real inference; reports
//! `RuntimeKind::Mock`).
//!
//! The `mock` feature is additive and defaults on for workspace tests; it can be
//! disabled with `--no-default-features` for a mock-free library build. A mock
//! descriptor must report [`veyra_core::capabilities::RuntimeKind::Mock`] and must not be
//! used as a production runtime. Future production dependencies on this crate should use
//! `default-features = false` (or the workspace should make `mock` non-default) before
//! M4/M6 composition so the testing-only mock cannot enter a production binary by default.
//!
//! Future production adapters (managed `llama.cpp` sidecar and OpenAI-compatible HTTP)
//! require successful spike S-1 and owner approval of ADR-0009/D-05 and are not
//! implemented here. Runtime-management features such as memory reservation, a
//! per-model single-writer queue, lazy restart with backoff and health loops are
//! deferred to M4-04; [`RuntimeManager`] is deliberately a pass-through in M2-01.
//! This crate depends only on `veyra-core`.

pub mod backend;
pub mod contract_suite;
pub mod manager;
#[cfg(feature = "mock")]
pub mod mock;

pub use backend::RuntimeBackend;
pub use contract_suite::{
    ContractCase, ContractCaseResult, ContractErrorTarget, ContractFixture, ContractHooks,
    ContractReport, ContractScenario, run_contract_suite, scenario_script, stream_error_expected,
};
pub use manager::RuntimeManager;
#[cfg(feature = "mock")]
pub use mock::{
    MALFORMED_TOOL_ARGUMENTS_MESSAGE, MockBackend, MockLoadBehavior, MockScript, mock_descriptor,
    validate_script,
};
