# ADR-0002 — Runtime-Agnostic Inference Port

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect
- **Related:** [ARCHITECTURE.md](../ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [INFERENCE_RUNTIME_RESEARCH.md](../INFERENCE_RUNTIME_RESEARCH.md)

## Context

Local inference runtimes differ in formats, backends, tool-calling support, streaming details
and licensing, and they change quickly. Coupling the assistant engine to one runtime would
make the product fragile and block future adapters (mistral.rs, Candle, remote workers).

## Decision

Define an **`InferenceRuntime` port in `veyra-core`** with a normalized request/event model
(text/reasoning deltas, tool-call deltas/completed calls, usage, finish reason, error) and a
capability descriptor per runtime and model. All runtime-specific details (HTTP shape, flags,
process supervision, parsing) live in `veyra-inference` adapters. The engine depends only on
the port. A runtime manager owns load/unload, memory reservations, queueing and cancellation.
A mock runtime implements the same contract for tests.

The port must support future remote/worker implementations without changing the engine
(request/response types carry IDs and capability descriptors, not transport details).

## Alternatives considered

- Direct calls to llama.cpp/Ollama HTTP from the engine — rejected: lock-in, untestable engine.
- A single generic "LLM" abstraction with only text in/out — rejected: loses tool calls,
  reasoning, usage and capabilities that the product needs.
- Treating OpenAI-compatible HTTP as the port itself — rejected: tool-call formats, reasoning
  fields, cancellation and capabilities vary; the port should be normalized.

## Consequences

- Positive: engine testable with mock; adapters replaceable; capability negotiation explicit.
- Negative: adapter normalization work; some runtime-specific features may be unavailable
  until the port models them (additive changes allowed).
- Every adapter must pass a shared contract suite.

## Compliance

`veyra-engine` must not depend on `veyra-inference`, `veyra-storage` or `veyra-host`.
Removing any concrete adapter must leave engine tests passing with the mock runtime.
