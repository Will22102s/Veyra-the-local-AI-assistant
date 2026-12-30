# Veyra — Product Scope

- **Status:** Phase 0 finalized (2026-12-24); Phase 1 scope **Approved with conditions** (D-03, ADR-0019); Phase 0 baseline otherwise **Proposed**; WP-R9A (2026-12-30) adds a proposed product-wide security assessment quality requirement (planning artifact; no assessment completed; proposed gates await owner approval; no scope/authorization change)
- **Date:** 2026-12-24 (updated 2026-12-30)
- **Related:** [PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md), [NON_GOALS.md](NON_GOALS.md), [ROADMAP.md](ROADMAP.md), [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md)

## 1. Scope model

Veyra is delivered in phases. Each phase has a narrow, testable product surface. Nothing in a
later phase is started early. The scope below is the **initial product** (through Phase 3)
and the **reserved future surface** (Phase 4+).

## 2. Initial product (Phases 1–3)

### 2.1 Phase 1 — Headless assistant core, host and CLI client

The first runnable product is deliberately headless: a host service, a CLI client and the
libraries behind them. It proves the architecture before any UI exists.

In scope:

- Cargo workspace with the crate boundaries in [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md).
- Domain model, ports, protocol v1, SQLite storage with migrations.
- Hardware profile v1 on Windows 11 x64, Linux x64 (Ubuntu 24.04 primary validation, 22.04
  compatibility where practical) and macOS 14+ (Apple Silicon primary, Intel best-effort):
  CPU, RAM, GPU identity, memory, disk, OS, and runtime backend probing.
- Inference adapter layer plus a managed **llama.cpp** (`llama-server`) adapter over
  loopback HTTP (production integration only after successful S-1 investigation), and an
  OpenAI-compatible HTTP adapter for externally managed local servers.
- Local GGUF model import with hash verification; immutable identity; user-editable display
  name; basic Hugging Face metadata lookup (search/inspect only).
- Model roles (`llm`, `stt`, `tts`, `embedding`) and the **General Assistant** / **Coding
  Assistant** profile schema, with independent voice input/output settings defaulting to off
  (no voice pipeline or voice models required in Phase 1).
- Resource estimator v0 for GGUF LLMs (download, installed disk, RAM, VRAM/shared memory,
  expected-performance ranges with provenance/confidence) and install preflight +
  `InstallPlan` + license recording; `SelectionService` state machine and separated
  discovery/recommendation/selection/estimation/download/verification/management/runtime
  interfaces (see MODEL_SELECTION_AND_ONBOARDING §11). Recommendation engine and downloader
  are Phase 2.
- Assistant engine: streaming conversation turns, cancellation, assistant profiles, a
  bounded tool loop with a permission gate and one or two safe tools, minimal explicit memory
  if D-09 confirms (save/list/delete facts; no embeddings required).
- Host service: loopback by default, opt-in LAN, mDNS advertisement, QR/code pairing,
  per-device keys and scopes, HTTPS/TLS 1.3 + SSE streaming, resumable events, device
  management, conversation sync.
- CLI client (`veyra`): pair, chat, list devices, list/inspect/estimate/card/import/rename/
  remove models, manage General/Coding profiles and independent voice toggles (voice remains
  blocked/`voice_model_missing` without models), show hardware, show status, export/delete
  data.
- Verification: unit, contract, protocol, storage-migration and integration tests; CI on
  Windows/Linux/macOS; dependency/license checks.

**Mandatory exclusions for Phase 1 (owner-approved D-03):** no graphical UI; no complete
recommendation engine v1; no online model downloader; no voice pipeline implementation; no
Quick Invoke implementation; no Veyra Companions implementation; no distributed inference
implementation. Also out of scope: model-card UI, embeddings/memory retrieval, mobile apps,
payments. Technical gates: production llama.cpp sidecar integration after successful S-1;
schema v1 not frozen before S-3/D-07; preserve ADR-0018; do not implement future-phase
functionality prematurely. The approved [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md) is the
authoritative scope reference.

### 2.2 Phase 2 — Desktop client, model selection/onboarding, recommendation, memory and benchmarks

- Desktop client shell (proposed: Tauri v2) for Windows, Linux and macOS using the same
  client library: conversation UI, model manager with display names, hardware dashboard,
  device/pairing management, permission prompts, settings/export/delete.
- **Model selection and onboarding workflow** (MODEL_SELECTION_AND_ONBOARDING.md):
  - General Assistant and Coding Assistant profile setup; independent optional voice input
    (STT) and voice output (TTS) toggles defaulting to off.
  - Hardware-based recommendations: automatic selection or manual pick from recommended
    candidates, with explicit confirmation before download.
  - Manual Hugging Face search/filter with mandatory compatibility, license and security
    validation; unsupported model detection with reasons.
  - Model-card UI: name, repository/revision, purpose, rating, capabilities, download size,
    installed footprint, estimated RAM/VRAM, context, runtime compatibility, quantization,
    license, provenance, uncertainty labels; detail view, comparison, desktop arrow/keyboard
    navigation and a first-class accessible list view (swipeable cards on mobile in Phase 3).
  - Resource estimation with ranges/confidence/assumptions, calibration via the local
    benchmark harness, and profile resource plans including optional STT/TTS.
  - Verified resumable downloader: preflight → explicit confirmation → progress/pause/cancel/
    resume → integrity verification → registration; license recording; storage management
    and removal.
  - Optional STT/TTS model selection and independent voice settings; voice capture/playback
    pipeline and STT/TTS runtime adapters if D-16 approves them for Phase 2 (otherwise the
    pipeline moves to Phase 3 while selection/install remains).
- Hugging Face model intelligence v1: normalized metadata, license surfacing, format and
  runtime compatibility filtering.
- Recommendation engine v1 with per-task/profile weights, explainable scoring, relative
  ratings and explicit estimate vs measured labels.
- Local benchmark harness (llama.cpp first) and calibration records tied to hardware profiles.
- Memory v1 with local embeddings and/or keyword retrieval, provenance, edit/delete, opt-out.
- Quick Panel and Quick Invoke platform integrations remain Phase 4 (not Phase 2).

### 2.3 Phase 3 — Mobile clients and cross-device polish

- Android client (native shell + Rust client via UniFFI; platform boundary per D-24): pairing,
  chat, streaming, device management, local/foreground notifications (no FCM/cloud push),
  native local network discovery; swipeable model cards with accessible list-view alternative
  and arrow/button equivalents; onboarding/selection and download progress/resume; optional
  voice input/output where platform permissions allow (no background wake word).
- iOS/iPadOS client (Swift shell + Rust client via UniFFI; platform boundary per D-24):
  pairing, chat, streaming, App Intents/Shortcuts/Action Button entry points where supported;
  swipeable model cards with accessible list view; local/foreground notifications (no
  APNs/cloud push); optional voice input/output where permitted (no background wake word).
- Offline reading cache, reconnect/resume, conversation sync polish.
- Platform packaging/signing/notarization pipeline for desktop and mobile (developer builds
  are Phase 2; signed/notarized distribution artifacts are Phase 3).
- Accessibility pass (WCAG 2.2 AA) for all client UIs, including selection cards, comparison
  and list views.

## 3. Reserved future surface (Phase 4+, not implemented now)

| Area | Product surface | Architectural preparation only |
|---|---|---|
| Quick Invoke | Desktop global shortcuts, Android assistant role where supported, Apple App Intents/Shortcuts/Action Button, optional wake word, custom phrases, compact Quick Panel | Client API accepts invocation intents; platform capability model; no engine changes required |
| Companions | Selectable characters, names, appearance, idle/interactive animations, states, text/grammar/clipboard/cross-device productivity actions | Companions are a separate optional client module subscribing to assistant events; no privileged engine access |
| Distributed / hybrid inference | Multiple hosts/workers, placement of models, fallback, device-specific recommendations | `InferenceRuntime` port, host/worker identifiers, versioned protocol, UUIDv7 IDs, `TargetDeviceRef` on estimation/recommendation/selection; no distributed scheduler now |
| Model marketplace / discovery extensions | Additional model sources, curated collections, new model roles (e.g. end-to-end speech, reranker) | `ModelSource` trait; role-aware cards/estimator; recommendation input is source-agnostic |
| Optional Pro | Commercial capabilities sold separately | Core APIs and license boundary; no payment code now |

## 4. Platform scope by phase

| Platform | Phase 1 | Phase 2 | Phase 3 | Later |
|---|---|---|---|---|
| Windows 11 x64 (priority 1) | Host + CLI | Desktop client (developer build) | Signing/packaging polish | Quick Invoke, companions |
| Linux x64 — Ubuntu 24.04 primary validation, 22.04 where practical (priority 2) | Host + CLI | Desktop client (developer build) | Packaging (deb/AppImage/Flatpak research) | Quick Invoke (portal-dependent) |
| macOS 14+ — Apple Silicon primary, Intel best-effort (priority 3) | Host + CLI | Desktop client (developer build) | Signing/notarization + distribution | Quick Invoke (App Intents on macOS where supported; Swift extension design required) |
| Android (future client priority 4) | — | — | Client | Assistant role, Quick Invoke |
| iOS / iPadOS (future client priority 5) | — | — | Client | App Intents, Shortcuts, Action Button |

All five operating systems remain in the long-term product vision. Mobile implementation is
postponed, not abandoned. Mobile **hosting** (running the AI engine on a phone/tablet) is a
future, best-effort goal and is **not** part of the initial product; no initial mobile hosting
commitment is implied. It is not part of the initial product because of background execution
limits, thermal constraints and memory pressure documented in
[CROSS_PLATFORM_RESEARCH.md](CROSS_PLATFORM_RESEARCH.md).

## 5. Scope boundaries that must not drift

- The initial release is **centralized** (one host, many clients). Distributed inference is
  not implemented in Phases 1–3.
- **No cloud dependency** for conversation, memory, tools, inference or pairing.
- **No GUI before the headless path works** (Phase 1). The CLI is a real client, not a throwaway.
- **No model-runtime lock-in**: removing the llama.cpp adapter must leave the engine compiling
  and passing contract tests with the mock runtime.
- **No unrestricted tools**: tools arrive with the permission model, not before it.
- **No mobile host promise** and no wake-word background promise on iOS or Android.
- **Voice is optional and independent**: STT, LLM and TTS are separate components; voice
  input and voice output default to off; text-only profiles never depend on voice models;
  no cloud STT/TTS fallback.
- **No auto-download**: automatic recommendation may preselect a model, but download always
  requires explicit user confirmation after showing the model and its resource estimates.
- **Manual selection never bypasses validation**: format, compatibility, integrity, license
  and provenance checks apply equally to manual Hugging Face selection.
- **No GPL tools linked into the permissive core**: GPL-licensed speech tooling (e.g. active
  Piper successor, espeak-ng) requires an approved isolation/licensing decision before use.

## 6. Definition of done for the initial product

The initial product is done when the acceptance criteria in
[PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md) §3 pass on all three desktop platforms
with recorded evidence, security review has signed off on the trust boundaries, and the
licensing/contribution terms are approved.

## 7. Product-wide security assessment quality requirement

Every Veyra phase and product surface — current or future, free-core or optional Pro — must
be assessed under [SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md) before its
release gate can be claimed complete. The requirement covers continuous verification
(Layer A), isolated automated assessment (Layer B), and independent review at trust-boundary
changes and release gates (Layer C); explicit scope/authorization, synthetic data, isolated
staging, recorded evidence and cleanup; vulnerability management with Critical/High findings
blocking release unless a documented owner-approved exception exists; and honest reporting
of residual risk and untested scope.

**Free/Pro boundary:** security assessment is not a paid feature. Essential privacy,
security and core local inference capabilities remain in the free open-source core (D-01/
D-03 conditions; NFR-PRIV-03 commitment), and security fixes/assessments are not withheld
behind Pro. Optional Pro components must meet the same assessment quality requirement and
must not weaken core security boundaries, add mandatory cloud dependencies, or paywall
privacy/security. Assessment tools are optional and replaceable; no tool is mandated by this
requirement.

**Status:** This is a proposed product-quality requirement added by WP-R9A planning. It does
not mark any assessment complete, approve any proposed release gate, alter existing approved
requirements/exit criteria, or authorize any phase (D-11 Pro boundary remains open). Proposed
gates require owner approval as recorded in
[SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md) §8 and
[reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md).
