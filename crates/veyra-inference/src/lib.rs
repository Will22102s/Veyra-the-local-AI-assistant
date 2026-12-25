//! Inference runtime adapters and runtime management.
//!
//! M2-01 scope: this crate provides the crate-internal [`RuntimeBackend`] adapter trait,
//! the minimal [`RuntimeManager`] that implements the engine-facing
//! [`veyra_core::ports::InferenceRuntime`] port by delegation, the deterministic
//! testing-only [`MockBackend`] with scripted replay/cancellation/malformed-JSON handling
//! (no real inference; reports `RuntimeKind::Mock`), and the reusable [`contract_suite`]
//! for adapter rules R1–R6.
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
pub mod mock;

pub use backend::RuntimeBackend;
pub use contract_suite::{
    ContractCase, ContractCaseResult, ContractErrorTarget, ContractFixture, ContractHooks,
    ContractReport, ContractScenario, run_contract_suite, scenario_script,
};
pub use manager::RuntimeManager;
pub use mock::{
    MALFORMED_TOOL_ARGUMENTS_MESSAGE, MockBackend, MockLoadBehavior, MockScript, mock_descriptor,
    validate_script,
};
