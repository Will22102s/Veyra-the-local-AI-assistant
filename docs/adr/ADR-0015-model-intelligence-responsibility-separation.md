# ADR-0015 — Separated Model Intelligence Responsibilities and Target-Scoped Selection

- **Status:** Accepted (Phase 0 addendum architecture decision; implementation details remain
  Proposed until Phase 1/2)
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect
- **Related:** [MODEL_SELECTION_AND_ONBOARDING.md](../MODEL_SELECTION_AND_ONBOARDING.md), [ARCHITECTURE.md](../ARCHITECTURE.md), [SYSTEM_COMPONENTS.md](../SYSTEM_COMPONENTS.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [ADR-0001](ADR-0001-modular-monolith-workspace.md), [ADR-0002](ADR-0002-runtime-agnostic-inference-port.md)

## Context

The addendum requires model selection and onboarding without conflating discovery, hardware
profiling, recommendation, selection, resource estimation, downloading, verification, model
management and inference runtime. Recommendations must target the centralized host now, and
future distributed deployments must allow device-specific recommendations. Model roles
(LLM, STT, TTS, embeddings) and assistant profiles also need clean ownership.

## Decision

1. Keep the following **logically separate responsibilities** with explicit interfaces
   (ports/data contracts), even where modules share `veyra-models`:
   - **Model discovery** (`ModelSource`) — returns normalized metadata/provenance, never ranks.
   - **Hardware profiling** (`HardwareProbe` in `veyra-hardware`) — returns facts/provenance.
   - **Resource estimation** (`ResourceEstimator`) — pure, deterministic, versioned; takes
     candidate metadata, hardware profile, runtime capabilities, calibration store, policy.
   - **Recommendation** (`RecommendationEngine`) — pure policy; hard filters then scoring;
     produces explainable ratings; never downloads or installs.
   - **Selection/onboarding** (`SelectionService`) — owns user intent/state and is the only
     producer of a confirmed `InstallPlan`; never bypasses validation.
   - **Downloading** (`DownloadManager`) — executes only a confirmed plan; progress,
     pause/cancel/resume, staging.
   - **Verification** (`VerificationService`) — mandatory before registration; format
     allowlist, hash/size, bounded metadata, provenance/license checks.
   - **Model management** (`ModelManager`/registry) — identities, installations, display
     names, role bindings, license acceptances, storage accounting, removal.
   - **Inference runtime** (`InferenceRuntime`/`RuntimeManager` in `veyra-inference`) —
     capability probing, loading, generation, benchmark execution; no selection/storage policy.
2. **Target-device scoping:** estimation, recommendation and selection requests carry a
   `TargetDeviceRef` (`device_id`, `hardware_profile_id`, `hardware_fingerprint`). In
   Phase 1–2 the target is always the centralized host; future distributed deployments pass
   another registered device's profile through the same pure components and protocol shape.
3. **Model roles:** `ModelIdentity` carries `role` (`llm`, `stt`, `tts`, `embedding`,
   future `vision_projector`); STT, LLM and TTS are separate components with separate
   installations and runtime adapters. Assistant profiles bind roles to installations.
4. **Crate placement:** these modules live in `veyra-models` (with `veyra-hardware`,
   `veyra-inference`, `veyra-storage`, `veyra-host` at their existing boundaries). No new
   crates are created for each responsibility; separation is enforced by module/port
   boundaries and tests.

## Alternatives considered

- One "model service" that discovers, ranks, downloads and installs in one flow — rejected:
  untestable, bypasses validation, cannot support target-device scoping or reuse.
- Separate crate per responsibility — rejected: excessive modularization; responsibilities
  are cohesive within `veyra-models` and share metadata types.
- Recommendations reading the local machine implicitly — rejected: blocks future
  device-specific recommendations and complicates testing.

## Consequences

- Positive: each responsibility is independently testable and replaceable; no path can
  download without a confirmed plan or register without verification; future distributed
  recommendations reuse the same estimator/recommender.
- Negative: more interfaces and state (selection session, install plan, preflight) to
  implement; Phase 1 must establish contracts before the Phase 2 UI/downloader.
- Specific policies (thresholds, calibration, catalog, voice engines) remain open
  (D-16…D-20) and are not decided by this ADR.

## Compliance

Contract tests must cover: discovery never ranks; manual selection uses the same validation;
no download without confirmed `InstallPlan`; no registration before verification; estimator
deterministic per version; target device passed explicitly; profile/voice independence.
