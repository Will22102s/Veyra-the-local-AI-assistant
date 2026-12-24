# ADR-0019 — Phase 1 Scope and Execution Waves (Owner-Approved)

- **Status:** Accepted — owner-approved 2026-12-24 (D-03 with conditions, D-23)
- **Date:** 2026-12-24
- **Deciders:** Project owner
- **Related:** [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [ROADMAP.md](../ROADMAP.md), [PRODUCT_SCOPE.md](../PRODUCT_SCOPE.md), [ADR-0018](ADR-0018-phase1-model-selection-contract-subset.md), [PHASE_0_FINALIZATION_REPORT.md](../reviews/PHASE_0_FINALIZATION_REPORT.md)

## Context

Phase 1 is the headless assistant core, host and CLI foundation. The Phase 0 closure review
recommended a headless scope plus the ADR-0018 contract subset and a possible split into
two execution waves. The project owner approved D-03 (Phase 1 scope) with conditions and
D-23 (execution waves) on 2026-12-24.

## Decision

### Phase 1 targets (approved D-03)

- Headless host; CLI; core Rust libraries; workspace and CI foundations.
- Domain models and interface contracts; SQLite foundations; hardware profiling foundations.
- Model identity and metadata; inference abstractions; model selection and installation
  contracts; local GGUF import workflow; resource estimator v0.
- General Assistant and Coding Assistant profiles; independent voice settings, default off.
- Host service; tools and permission foundations.

### Mandatory exclusions (approved D-03)

- No graphical UI.
- No complete recommendation engine v1.
- No online model downloader.
- No voice pipeline implementation.
- No Quick Invoke implementation.
- No Veyra Companions implementation.
- No distributed inference implementation.

### Technical gates (approved D-03)

- Production `llama.cpp` sidecar integration must follow successful **S-1** investigation.
- Schema v1 must not be frozen before **S-3** and **D-07** are resolved.
- Preserve the **ADR-0018** Phase 1 contract subset.
- Do not implement future-phase functionality prematurely.
- The approved [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) is the authoritative scope reference.

### Execution waves (approved D-23)

- **Wave 1A — Core Host and CLI Foundation:** M0, M1 core, M2 runtime abstraction + spikes,
  M4 inference adapters, M5 engine/permissions/tools, M6 host/pairing/CLI, M7 core
  hardening/encryption/security/cross-platform evidence.
- **Wave 1B — Model Intelligence and Selection Foundations:** M3 hardware profile, model
  import, estimator v0, selection/preflight/verification/license, General/Coding profile CLI,
  `ModelCardData` data and HF metadata lookup.
- **Both waves are required for Phase 1 completion.** Wave 1B may run in parallel after M2
  where dependencies allow; it does not start before its prerequisites.
- **Execution requirements:** M0 before dependent implementation; **S-3 before M1-04 schema
  freeze**; **S-1 before M4**; **S-2 before M6**; S-1 and S-2 investigations may run alongside
  suitable M1/M2 work. All milestone dependencies and security gates are preserved; technical
  spikes must not be bypassed.

## Alternatives considered

- **Minimal core only** — rejected by the owner-approved scope: it would drop the already
  accepted ADR-0018 contract subset and require later protocol/storage changes.
- **Include Phase 2 features now** — rejected: GUI, downloader, recommendation engine v1,
  voice pipeline, Quick Invoke, Companions and distributed inference are excluded from Phase 1.
- **Single-phase execution** — permitted as an alternative under D-23, but the owner approved
  the two-wave split; both waves remain required for Phase 1 completion.

## Consequences

- Phase 1 scope and exclusions are now owner-approved and traceable to D-03/D-23.
- Phase 1 is **not** fully unblocked: M0 and the start of Wave 1A are authorized; gated
  milestones remain dependent on S-1/S-2/S-3 and D-05/D-06/D-07/D-09/D-15/D-21/D-18 as
  recorded in `PHASE_0_READINESS.md` and `PHASE_1_BACKLOG.md`.
- Unresolved Phase 2 decisions (D-16…D-20, D-24) and other gates (D-04, D-08, D-10, D-11,
  D-12, D-13, D-14, D-22) are unchanged.
- Scope changes require an amendment or a superseding ADR.

## Compliance

Phase 1 work must remain within the approved scope and exclusions; each gated milestone must
satisfy its listed spike/decision before implementation; the final Phase 1 exit review must
verify the approved scope, security review, real Windows/macOS evidence and all backlog exit
criteria.
