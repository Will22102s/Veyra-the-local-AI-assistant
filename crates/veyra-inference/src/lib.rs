//! Inference runtime adapters and runtime management.
//!
//! M0 skeleton only. Runtime adapters (mock, managed `llama.cpp` sidecar, OpenAI-compatible
//! HTTP) and the runtime manager are implemented in M2/M4. Production `llama.cpp` sidecar
//! integration requires successful spike S-1 and owner approval of ADR-0009/D-05. This
//! crate depends only on `veyra-core`.
