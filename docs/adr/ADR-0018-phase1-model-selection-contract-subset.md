# ADR-0018 — Phase 1 Model-Selection and Voice-Profile Contract Subset

- **Status:** Accepted (Phase 0 closure review; technical contract subset required by the
  addendum and implemented in Phase 1)
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect
- **Related:** [MODEL_SELECTION_AND_ONBOARDING.md](../MODEL_SELECTION_AND_ONBOARDING.md), [PRODUCT_REQUIREMENTS.md](../PRODUCT_REQUIREMENTS.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [ADR-0015](ADR-0015-model-intelligence-responsibility-separation.md), [ADR-0016](ADR-0016-model-selection-onboarding-workflow.md), [ADR-0017](ADR-0017-independent-optional-voice-components.md)

## Context

ADR-0016 (selection modes/onboarding workflow) and ADR-0017 (independent optional voice
components) are **Proposed** because policy thresholds, catalog, calibration and voice
engine/phase decisions (D-16…D-20) require owner approval. However Phase 1 backlog
(P1-M1-07/08, P1-M3-09, P1-M5-09) depends on the contract subset: model roles, General/Coding
profile kinds with independent voice settings defaulting off, explicit confirmation before
download/import, preflight, and verification before registration. Readiness condition #6
asserted this scope was approved without resolving the ADR status.

## Decision

The following **contract subset is accepted** as Phase 1 architecture and may be implemented
without waiting for D-16…D-20:

1. **Model roles:** `ModelRole` = `llm | stt | tts | embedding` (future `vision_projector`);
   STT, LLM and TTS are separate components with separate installations/runtime adapters.
2. **Profiles:** `AssistantProfile.kind` supports `general` and `coding`; profiles bind
   `llm`/`embedding` installations; voice input (`stt`) and voice output (`tts`) settings
   are independent, default **off**, and missing/corrupt voice models block only that voice
   capability (text chat unaffected, no cloud fallback).
3. **Selection/install invariants:** selection sessions produce a confirmed `InstallPlan`
   only after `InstallPreflight` and explicit user confirmation; no download/import is
   started without a confirmed plan; no installation is registered before
   `VerificationService` succeeds; manual and recommended selection use the same validation
   (format allowlist, pinned revision, hash policy, bounded metadata, license recording);
   automatic selection never auto-downloads.
4. **Candidate vs identity:** pre-download estimates/cards use `CandidateRef`; a verified
   `ModelIdentity` is created only after verification (with `hash_source` recorded).
5. **Target scoping:** estimation/recommendation/selection requests carry a `TargetDeviceRef`
   (`HostId` for the centralized host in Phase 1–2; `DeviceId` for future devices).
6. **Host-level events:** a host-level SSE endpoint (`GET /v1/events`) delivers selection,
   download/verification/install and device/model events; turn streams remain per-turn.
7. **Phase 1 scope limits:** Phase 1 implements local import, estimator v0, selection
   interfaces/state machine and profile/voice schema; the downloader, recommendation engine
   v1, model-card UI, benchmark calibration and voice capture/playback pipeline remain
   Phase 2+.

The policy/engine decisions remain **Proposed** and are not accepted by this ADR:
D-16 (voice engines/phase), D-17 (automatic-selection thresholds), D-18 (calibration/
uncertainty thresholds), D-19 (voice runtime packaging/audio retention), D-20 (candidate
catalog). ADR-0016 and ADR-0017 remain Proposed for those parts.

## Alternatives considered

- Wait for owner approval of all of ADR-0016/0017 before Phase 1: blocks M1/M3/M5 on
  Phase 2 policy decisions that are not needed for the contract subset.
- Implement Phase 1 without an accepted ADR: violates governance (implementation on
  Proposed decisions).
- Accept ADR-0016/0017 wholesale: would improperly accept policy/engine decisions on behalf
  of the owner.

## Consequences

- Phase 1 M1/M3/M5 can proceed once D-01/D-02/D-03 are approved, using this contract subset.
- ADR-0016/0017 remain Proposed for thresholds, catalog, calibration, UI and voice engines.
- If Phase 1 implementation shows a contract subset change is needed, amend this ADR.

## Compliance

Contract tests: voice toggles independent/default off; missing voice model blocks only voice;
no download without confirmed `InstallPlan`; no registration before verification; manual
validation parity; `CandidateRef` vs `ModelIdentity` separation; `TargetDeviceRef` typing;
host-level event endpoint fixtures.
