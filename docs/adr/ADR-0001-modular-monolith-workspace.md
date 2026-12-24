# ADR-0001 — Modular Monolith Cargo Workspace

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect (delegated technical authority)
- **Related:** [ARCHITECTURE.md](../ARCHITECTURE.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), [SYSTEM_COMPONENTS.md](../SYSTEM_COMPONENTS.md)

## Context

Veyra has several distinct responsibilities (domain model, protocol, orchestration, inference
adapters, hardware probing, model intelligence, storage, OS services, host service, client
SDK). It must be testable, cross-platform, local-first, and avoid premature microservices or
per-feature crate sprawl. The engine must compile and test without any concrete runtime.

## Decision

Use **one Cargo workspace** with a modular monolith and explicit crate boundaries:

- `veyra-core` (domain + ports), `veyra-protocol` (wire contract), `veyra-engine`
  (orchestration), `veyra-inference` (adapters + runtime manager), `veyra-hardware`,
  `veyra-models`, `veyra-storage`, `veyra-platform`, `veyra-host`, `veyra-client`.
- Thin binaries: `apps/veyra-hostd`, `apps/veyra-cli`.
- Later apps: `apps/veyra-desktop` (Tauri v2), mobile shells + `veyra-ffi` (UniFFI).
- Dependency rules: `veyra-core` has no Veyra dependencies; `veyra-engine` depends only on
  `veyra-core`; `veyra-host` is the only composition root; `veyra-client` never depends on
  host/storage/inference.
- OS-specific probes, tools, profiles, settings and memory are **modules**, not crates.
- Heavy/optional runtimes (e.g. an in-process Candle adapter) may become their own crate when
  dependency weight justifies it; the llama.cpp sidecar does not require one because it is an
  external process reached over HTTP.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Single monolithic crate | Poor compile isolation; engine tests would pull storage/runtime/OS deps; unclear boundaries. |
| Microservices per capability | Premature operational complexity; violates local-first single-host design; IPC/auth/versioning overhead. |
| One crate per feature/platform | Excessive modularization; slower builds and dependency churn without isolation benefit. |
| Dynamic plugin architecture | Untrusted code loading; not needed; violates permission model. |

## Consequences

- Positive: clear seams, engine testable with fakes, platform code contained, one CI pipeline.
- Negative: interface discipline required; moving code between crates is a visible change;
  workspace-level versioning.
- A new crate requires an ADR or an explicit amendment to this list.

## Compliance

CI should verify the dependency graph (no cycles; engine depends only on core; client does
not depend on host/storage/inference). `docs/RUST_WORKSPACE_DESIGN.md` is authoritative for
the layout.
