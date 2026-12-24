# ADR-0016 — Model Selection Modes and Onboarding Workflow

- **Status:** Proposed — requires owner approval (D-17, D-18, D-20) and Phase 2 validation
- **Date:** 2026-12-24
- **Deciders:** Project owner + Phase 0 architect
- **Related:** [MODEL_SELECTION_AND_ONBOARDING.md](../MODEL_SELECTION_AND_ONBOARDING.md), [PRODUCT_REQUIREMENTS.md](../PRODUCT_REQUIREMENTS.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [MODEL_INTELLIGENCE_RESEARCH.md](../MODEL_INTELLIGENCE_RESEARCH.md), [ADR-0015](ADR-0015-model-intelligence-responsibility-separation.md), [ADR-0018](ADR-0018-phase1-model-selection-contract-subset.md)
- **Note:** The Phase 1 contract subset (selection/confirmation/preflight/verification invariants, roles, profiles) is accepted separately in ADR-0018; this ADR remains Proposed for policy thresholds, catalog, calibration and UI scope.

## Context

Users need a safe, explainable way to choose local models for the centralized host. The
addendum requires two primary approaches: hardware-based recommendations (automatic
selection or manual pick from recommended candidates) and manual Hugging Face search for
advanced users. Automatic selection must consider hardware compatibility, capabilities,
resource consumption, performance, runtime support and licensing. The selected model and
estimated resources must be shown before download, with explicit confirmation. Manual
selection must not bypass compatibility or security validation. Candidate cards must expose
a defined field set with honest uncertainty and accessible alternatives.

## Proposed decision

1. **Mode A — Hardware-based recommendations:**
   - Candidate pool for a role/profile → hard filters → `ResourceEstimate` → profile/role
     scoring → ranked `RecommendationSet` with relative rating tier, reasons, warnings,
     confidence, fit class.
   - **Automatic selection** picks the top candidate only if policy thresholds pass
     (rating/confidence/fit/license); otherwise it presents the ranked list with an
     explanation. Automatic selection **never downloads**.
   - **Manual pick from recommended candidates** is always available and shows trade-offs.
2. **Mode B — Manual Hugging Face selection:**
   - Search/filter by role/pipeline, format, architecture, quantization, license, size,
     gating, language, publisher; inspect repo metadata/tree/card/provenance.
   - The same hard filters, resource estimation, compatibility checks, license policy and
     verification apply. Unsupported models are rejected with explicit reasons.
   - Manual mode may override *preference* filters with explicit warnings/acceptance but
     must never skip hash verification, format allowlisting, metadata validation, license
     recording or confirmation.
3. **Explicit confirmation:** every download/import requires a confirmed `InstallPlan`
   produced by `SelectionService` after showing model name, repository/revision, license,
   download/installed sizes, RAM/VRAM/shared-memory ranges, fit class, confidence, expected
   performance source and runtime compatibility. Preflight (disk, memory, runtime, license,
   network) must pass before confirmation.
4. **Model-card contract:** `ModelCardData` exposes the fields in
   MODEL_SELECTION_AND_ONBOARDING §6.1. Values are ranges with `EstimateSource`
   (`MeasuredThisDevice`, `MeasuredSimilarHardware`, `EstimatedClass`, `Unknown`),
   confidence and assumptions. Ratings are relative to profile/role + target hardware.
   No fabricated exact memory requirements or benchmark results.
5. **Presentation requirements (data contract now, UI Phase 2/3):** swipeable cards on
   mobile, arrow/keyboard navigation on desktop, detail view, comparison and a first-class
   accessible list view; WCAG 2.2 AA including SC 2.5.7 (no drag/swipe-only action), 4.1.3
   (status messages for progress), 3.3.4 (review/confirm before download).
6. **Installation workflow:** preflight → confirmation → resumable download with progress,
   pause/cancel/resume → integrity verification (pinned revision, size, SHA-256, allowlist,
   bounded metadata, no repository code execution) → registration (identity, installation,
   display name, license acceptance) → optional load smoke test/benchmark; storage management
   and removal with explicit keep/delete-file behavior.
7. **Profile defaults:** General Assistant and Coding Assistant; one LLM may serve both;
   voice input/output independent and default off (see ADR-0017).

## Alternatives considered

- Auto-download the top recommendation during onboarding — rejected: violates explicit
  confirmation and surprise-free local-first behavior.
- Separate, laxer validation for manual selection — rejected: security/supply-chain risk.
- Exact single-number memory estimates — rejected: false precision; ranges + confidence +
  measured-vs-estimated labels are required.
- Popularity/parameter-count ranking — rejected (see MODEL_INTELLIGENCE_RESEARCH).
- Swipe-only mobile card deck — rejected: accessibility and discoverability risk.

## Consequences

- Positive: safe, explainable selection; consistent validation across modes; honest
  uncertainty; accessible and testable data contract; clear install/verification flow.
- Negative: more UI states (selection session, preflight, download states, stale estimate
  handling); requires recommendation/estimator calibration before ratings are trustworthy.
- Thresholds (D-17), calibration/confidence policy (D-18) and candidate catalog (D-20)
  remain open and must be resolved before Phase 2 implementation.

## Compliance

Acceptance requires: owner approval of D-17/D-18/D-20; Phase 2 tests proving no download
without confirmation, manual validation parity, stale-estimate reconfirmation, accessible
list-view parity, and measured-vs-estimated labelling. Phase 0 implements no UI or
downloader.
