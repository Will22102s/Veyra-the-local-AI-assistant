# Veyra — Roadmap

- **Status:** Phase 0 baseline; **Proposed** for owner approval (phase order and platform priority)
- **Date:** 2026-12-24
- **Related:** [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [PHASE_0_READINESS.md](PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [NON_GOALS.md](NON_GOALS.md)

The roadmap is a dependency-ordered plan, not a schedule commitment. A phase starts only when
its entry conditions are met and ends only when its exit criteria are verified.

## Phase overview

| Phase | Name | Primary outcome | Status |
|---|---|---|---|
| 0 | Foundation, Research & Architectural Blueprint | Implementation-ready docs, research, ADRs, readiness gate | **Complete / finalized (2026-12-24)** |
| 1 | Headless Assistant Core, Host & CLI | Workspace, domain, storage, hardware profile, inference adapters, engine, permissions, host service, pairing, CLI client | **In progress** — M0 COMPLETE (2026-12-24; CI closure 2026-12-25); M1 core/M2/spikes authorized; gated milestones/Wave 1B pending |
| 2 | Desktop Client, Model Selection/Onboarding, Recommendation & Memory | Tauri desktop shell, HF model intelligence, explainable recommendations, benchmarks, memory v1, verified downloader | Not started |
| 3 | Mobile Clients & Cross-Device Polish | Android + iOS/iPadOS clients, offline cache, packaging/signing, accessibility | Not started |
| 4 | Quick Invoke | Shortcuts, platform assistant integrations, Quick Panel, optional wake word | Not started |
| 5 | Veyra Companions | Optional characters, animations, states, productivity actions | Not started |
| 6+ | Distributed / Hybrid Inference and Optional Pro | Multi-host workers, placement, hybrid fallback; optional commercial layer | Not started |

## Phase 0 — Foundation, Research & Architectural Blueprint (complete)

**Goal:** make Phase 1 startable without rediscovering requirements or guessing at architecture.

Delivered:

- Product foundation: brief, requirements, scope, non-goals, roadmap.
- Architecture: system, components, Cargo workspace, interfaces, data flow, storage.
- Research: inference runtimes, model intelligence, model selection/onboarding addendum
  (profiles, independent optional voice STT/LLM/TTS, selection modes, model cards, resource
  estimation, installation/verification), hardware profiling, cross-platform, security,
  licensing — all dated 2026-12-24 with sources.
- Governance: threat model, risk register, assumptions, open decisions (D-01…D-24), ADR
  index and 20 ADR files (14 accepted, 6 proposed); owner approvals D-01/D-02/D-03/D-23
  recorded 2026-12-24.
- Project instructions: `AGENTS.md`, engineering conventions, Obsidian vault, Graphify config.
- Readiness assessment, Phase 1 backlog, closure review and owner decision brief.

**Exit:** verified document set; owner approvals recorded; Phase 0 finalized with verdict
**PHASE 0 FINALIZED — PHASE 1 PARTIALLY AUTHORIZED** (see
[PHASE_0_READINESS.md](PHASE_0_READINESS.md) and
[reviews/PHASE_0_FINALIZATION_REPORT.md](reviews/PHASE_0_FINALIZATION_REPORT.md)).

## Phase 1 — Headless Assistant Core, Host & CLI

**Current status (2026-12-25):** **M0 COMPLETE** — workspace, skeleton crates/binaries,
toolchain/lints, architecture guard tests, CI/release workflows and `LICENSE`/`NOTICE`
exist; local Linux checks passed on Rust 1.95.0 and 1.100.1; remote GitHub Actions `CI`
run #1 on commit `8ffe06c` concluded `success` (attempt 4; six executed jobs succeeded,
two skipped by design). `windows-2025` is a Windows Server 2025 proxy, not Windows 11
verification; real Windows 11 and macOS 14+ Apple Silicon evidence remains required in M7.
See [reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md) and
[reviews/PHASE_1_M0_CLOSURE_UPDATE.md](reviews/PHASE_1_M0_CLOSURE_UPDATE.md). M1 core/M2/
spikes are authorized to begin according to their existing dependencies but not started;
Wave 1B/M3 and M4–M7 remain gated.

**Entry conditions / authorization (as of 2026-12-24):**

- **Owner approvals recorded 2026-12-24:** D-01 (Apache-2.0 core), D-02 (platform priorities),
  D-03 (Phase 1 scope with conditions), D-23 (execution waves 1A/1B).
- **M0 is complete; M1 core/M2 and spikes S-1/S-2/S-3 are authorized to begin according to
  their existing dependencies.** Technical spikes S-1 (llama.cpp sidecar), S-2 (pairing +
  TLS + local-admin auth) and S-3 (encryption at rest) are scheduled/time-boxed and must
  complete before their dependent milestones: **S-1 before M4; S-2 before M6; S-3 before the
  M1-04 schema v1 freeze and M7**. S-1/S-2 may run alongside suitable M1/M2 work.
- **Wave 1B is not yet authorized to begin:** it starts after M2 mock/contract suite and the
  M1 schema freeze (S-3 complete; D-07 conditionally approved 2026-12-25 but NOT closed —
  mandatory conditions and ADR-0011 acceptance remain); M3-08 also requires D-18 provisional
  constants.
- D-05/D-06 remain open at their milestone gates (M4/M6); **D-07 is conditionally approved
  2026-12-25 (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; mandatory
  conditions outstanding before schema v1 freeze/M7)**; **D-15/D-22 approved 2026-12-25 with
  implementation pending**; D-08 (desktop UI stack) is a Phase 2 decision. D-09 before M5-07;
  D-21 before M6-02/M6-04; D-16…D-20 are Phase 2 gates; D-24 is Phase 3. See
  [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md).
- Rust toolchain confirmed on CI runners for Windows/Linux/macOS (pinned runner images:
  Ubuntu 24.04 primary, Ubuntu 22.04 compatibility where practical, Windows 11 x64,
  macOS 14+ Apple Silicon primary).

**Scope (D-03 approved with conditions; authoritative reference: `PHASE_1_BACKLOG.md`):**
headless host, CLI, core Rust libraries, workspace/CI foundations, domain models and
interface contracts, SQLite foundations, hardware profiling foundations, model identity and
metadata, inference abstractions, model selection and installation contracts, local GGUF
import workflow, resource estimator v0, General Assistant and Coding Assistant profiles,
independent voice settings default off, host service, tools and permission foundations.
**Mandatory exclusions:** no graphical UI, no complete recommendation engine v1, no online
model downloader, no voice pipeline implementation, no Quick Invoke, no Veyra Companions, no
distributed inference. Technical gates: S-1 before production llama.cpp sidecar integration;
schema v1 not frozen before S-3/D-07; preserve ADR-0018; do not implement future-phase
functionality prematurely.

**Exit criteria:**

1. Host runs on Windows, Linux and macOS with loopback default and opt-in LAN.
2. Hardware profile and backend probing produce honest, sourced data.
3. Managed llama.cpp adapter streams text, tool calls and usage from a GGUF model; mock
   runtime passes the same contract suite.
4. Model import verifies SHA-256; model identity and display name are separate; rename
   never alters identity.
5. Engine runs streaming, cancellable turns with assistant profiles (General/Coding) and a
   permission-gated tool loop; audit log records decisions.
6. Pairing, per-device keys/scopes, TLS transport, resumable SSE and revocation work and are
   covered by security tests.
7. SQLite storage with tested migrations, export/delete, and the approved at-rest
   encryption design.
8. CLI client supports pair, chat, devices, models (list/inspect/estimate/import/rename/
   remove), profiles, hardware, status, export and delete.
9. Resource estimator v0 produces download/disk/RAM/VRAM ranges and performance ranges or
   explicit `Unknown` with provenance and confidence for GGUF LLMs, and preflight/
   confirmation/verification/license recording work for local import through the
   selection-session/`InstallPlan` flow; discovery/hardware/estimation/recommendation/
   selection/download/verification/management/runtime interfaces are separated and
   contract-tested (the no-plan-no-download invariant is tested with fakes; real downloader
   is Phase 2).
10. CI is green on all three desktop OSes with fmt, clippy, tests, dependency and license checks.
11. Security review of the Phase 1 trust boundaries is recorded; threat model updated.

## Phase 2 — Desktop Client, Model Selection/Onboarding, Recommendation & Memory

**Entry:** Phase 1 exit criteria met; owner approves D-08 (desktop UI stack), confirms
recommendation/benchmark scope and resolves D-16 (voice engines/phase), D-17 (auto-selection
policy), D-18 (calibration thresholds), D-19 (voice runtime/audio retention), D-20 (candidate
catalog) as needed.

**Scope:** Tauri v2 desktop client (Windows 11 x64, Linux x64 Ubuntu 24.04 primary/22.04
where practical, macOS 14+ Apple Silicon primary); model selection and onboarding workflow
(General and Coding Assistant profiles; independent optional voice input/output toggles;
hardware-based automatic recommendation or manual pick from recommended candidates; manual
HF search/filter with mandatory validation); model-card UI (detail, comparison,
keyboard/arrow navigation, accessible list view); explainable per-task/profile
recommendations with relative ratings; resource estimation calibrated by the local benchmark
harness; verified resumable downloader with preflight, explicit confirmation, cancel/recovery,
license acceptance and storage management; memory v1 (local embeddings/keyword, provenance,
edit/delete); optional STT/TTS model selection and independent voice settings (voice
pipeline/adapters per D-16). Quick Panel and Quick Invoke remain Phase 4.

**Exit:** desktop client builds and runs on all three OSes (developer builds; signing,
notarization and distribution packaging are Phase 3); onboarding/selection flow works with
both selection modes and never bypasses validation or confirmation; cards expose all required
fields with ranges/confidence/measured-vs-estimated labels; downloader verifies pinned
revisions and hashes and recovers from interruption; recommendations validated against real
benchmark runs when available and labelled estimates otherwise; memory user-visible/
editable/deletable; voice input/output independently configurable with clear blocked states
when models are missing; accessibility baseline (WCAG 2.2 AA) on selection surfaces;
security review updated.

## Phase 3 — Mobile Clients & Cross-Device Polish

**Entry:** Phase 2 exit; mobile design review of OS restrictions and store policies; signing
identities available; mobile platform boundary (native services vs `veyra-platform`,
`veyra-ffi`, native discovery adapters) resolved.

**Scope:** Android client (Kotlin shell + Rust via UniFFI), iOS/iPadOS client (Swift shell +
Rust via UniFFI), App Intents/Shortcuts/Action Button entry points, swipeable model cards
with accessible list-view alternative and onboarding/selection/download progress, optional
voice input/output where platform permissions allow (no background wake word; audio transport
per D-19), offline reading cache, reconnect/resume polish, packaging/signing/notarization,
WCAG 2.2 AA pass. Mobile notifications are local/foreground only in the initial product (no
FCM/APNs/cloud push).

**Exit:** both mobile clients pair, chat, stream, resume and manage devices; onboarding/
selection works with accessible alternatives; voice input/output independently usable where
permitted; offline behavior documented and tested; platform capability matrix verified on
real devices; store-compliance review recorded.

## Phase 4 — Quick Invoke

**Entry:** Phase 2/3 client foundation stable; owner prioritizes invocation methods per platform.

**Scope:** desktop global shortcuts (with Wayland portal research), Android assistant
integration where supported, Apple App Intents/Shortcuts/Action Button, optional wake-word
detection **only on desktop/eligible hosts** (local only, explicit opt-in, visible
indicator, microphone permission) reusing the optional voice input (STT) capability and its
independent profile setting, custom activation phrases, compact Quick Panel, per-method
settings and disable switches. Mobile activation is limited to OS assistant/App Intents/
foreground push-to-talk; no background wake word on iOS or background-restricted Android.

**Exit:** every invocation method is optional, feature-detected, permission-gated and tested
on real hardware where available; no wake-word claim on unsupported platforms; battery and
privacy impact documented.

## Phase 5 — Veyra Companions

**Entry:** assistant core and client event APIs stable; owner approves character/presentation
scope and asset licensing.

**Scope:** optional companion module with multiple selectable characters, custom names and
appearance, idle/interactive animations, happy/bored/curious/thinking/working states, text
processing, grammar correction, clipboard assistance, cross-device content transfers and
other permission-controlled productivity actions.

**Exit:** companions can be fully disabled without affecting core functionality; companion
has no privileged engine access; all productivity actions flow through the permission model;
assets have documented licenses.

## Phase 6+ — Distributed / Hybrid Inference and Optional Pro

**Entry:** explicit owner decision after centralized architecture has proven stable; separate
design documents and ADRs.

**Candidates:** multiple hosts/workers, model placement and routing, client-local fallback,
hybrid operation, device-specific recommendations using `TargetDeviceRef` and each device's
hardware profile; optional Pro capabilities as separate components without paywalling
privacy, security or core local inference.

## Cross-phase gates

Every phase must pass the completion checklist in [AGENTS.md](../AGENTS.md) and the
engineering gates in [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md):
tests/verification evidence, documentation sync, ADR updates, Obsidian sync, Graphify refresh
when code exists, status update and an honest completion report.
