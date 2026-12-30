# Veyra — Roadmap

- **Status:** Phase 0 baseline; phase order/scope owner-approved via D-03/D-23 (2026-12-24); implementation status reconciled by WP-R5 (2026-12-27) and WP-R8E platform secret-storage status reconciliation (2026-12-30): M1/M2 PARTIAL/NOT COMPLETE, Wave 1A NOT READY for exit per WP-R4; WP-R8B/C/D follow-up verified (`zbus 6.10.0`, native macOS 15 ACL test; macOS Keychain integration and native Windows 11 runtime remain unverified); WP-R9A (2026-12-30) added the documentation-only cross-phase security assessment program (no assessment completed; proposed gates await owner approval; no new authorization); WP-UX1 (2026-12-30) added documentation-only cross-platform UX/UI design principles and future planning direction (no implementation, decision, framework selection or phase authorization)
- **Date:** 2026-12-24 (updated 2026-12-27; WP-R9A program added 2026-12-30; WP-R8E platform status reconciled 2026-12-30; WP-UX1 UX design principles added 2026-12-30)
- **Related:** [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [PHASE_0_READINESS.md](PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [NON_GOALS.md](NON_GOALS.md), [SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md), [UX_DESIGN_PRINCIPLES.md](UX_DESIGN_PRINCIPLES.md)

The roadmap is a dependency-ordered plan, not a schedule commitment. A phase starts only when
its entry conditions are met and ends only when its exit criteria are verified.

## Phase overview

| Phase | Name | Primary outcome | Status |
|---|---|---|---|
| 0 | Foundation, Research & Architectural Blueprint | Implementation-ready docs, research, ADRs, readiness gate | **Complete / finalized (2026-12-24)** |
| 1 | Headless Assistant Core, Host & CLI | Workspace, domain, storage, hardware profile, inference adapters, engine, permissions, host service, pairing, CLI client | **In progress** — M0 COMPLETE (2026-12-24; CI closure 2026-12-25); WP-R1/R2/M1-06/WP-R3A/WP-R3B/WP-R3C/WP-R4/WP-R5/WP-R6/WP-R6A/WP-R7/WP-R8/WP-R8B/WP-R8C/WP-R8D/WP-R8E recorded; **M1/M2 PARTIAL/NOT COMPLETE**; Wave 1A NOT READY for exit; macOS 15 ACL test verified, native macOS Keychain integration/native Windows 11 runtime/M6-02 UX remain open; M4–M7/Wave 1B gated |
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

**Current status (2026-12-30, reconciled by WP-R8E):** **M0 COMPLETE** — workspace, crates/
binaries, toolchain/lints, architecture guard tests, CI/release workflows and `LICENSE`/
`NOTICE` exist. **Wave 1A in progress:** WP-R1 (P1-M2-01) complete; WP-R2 (M1-04/M1-05
provisional, unfrozen, plaintext-at-rest storage baseline) complete; M1-06 complete with
conditions (OS secure-storage adapters, explicit D-15 wrapped fallback, fail-closed selection;
WP-R8 added Windows feature-gated owner-only ACL/reparse/path/safe-file hardening and macOS
extended-ACL verification; WP-R8B updated `zbus` to `6.10.0` and removed RUSTSEC-2026-0740;
WP-R8C diagnosed macOS root ACL EACCES; WP-R8D maps `Errno::ACCESS` to invalid permissions
and native macOS 15 CI verified `macos_extended_acl_is_rejected_on_root_and_key_files` with
platform results `6 passed; 0 failed; 1 ignored`; ignored = real Keychain round-trip, so
native macOS Keychain integration remains unverified, native Windows 11 runtime evidence
remains outstanding, Windows file fallback remains disabled by default, and M6-02 UX remains
outstanding); WP-R3A cargo-deny verification complete; WP-R3B S-2 investigation complete with
CONDITIONAL GO; WP-R3C research complete — **NO-GO for M6/production pairing on current
evidence; CONDITIONAL GO only for RFC 9382 P-256 research direction** (legacy PAKE candidates
rejected; `pakery-spake2 0.6.2` P-256 unaudited candidate only; no approved PAKE/TLS
provider; DTO/schema/local-admin gaps remain); **WP-R4 independent M1/M2 integration review
complete — M1 PARTIAL/NOT COMPLETE, M2 PARTIAL/NOT COMPLETE, integration PASS WITH CONDITIONS
for implemented foundations, Wave 1A NOT READY for exit; no new authorization**; WP-R5
governance/status reconciliation complete; **WP-R6 M1-07 acceptance closure and
D-06-independent contract hardening complete 2026-12-27** (selection/estimate/model-card
golden fixtures/tests, `ModelCardData` tests, voice-profile storage tests, repository-subset
clarification and stale comment corrections; no decision/schema/pairing/milestone changes).
M1-07 contract/storage acceptance evidence is closed; runtime voice-blocked-only behavior
remains M5-09; M1 remains PARTIAL/NOT COMPLETE due to D-07/schema freeze, schema v1
conflicts (D-15 memory-only pairing, D-22 host-identity upsert) and M1-06 conditions
(macOS Keychain integration/native Windows 11 runtime/M6-02 UX). **WP-R8E (2026-12-30)
documentation-only reconciliation** records WP-R8B/C/D and post-merge CI without changing
decisions, gates or implementation. **CI:** run #1 passed on `8ffe06c`; run #2 failed Clippy
on `d3385aa`; remediation `4c5bd3d` was pushed and run #3 (`51891443224`) succeeded on
`4c5bd3d`; historical baseline run `52205441715` succeeded on `41f201de`. **Current
baseline:** `main`/`origin/main` = merge commit `26503a8` (PR #1 integrating WP-R8D).
WP-R8D branch CI run #10 (`52695300023`) succeeded on `a3cea3a`; post-merge CI run #12
(`52723911801`) succeeded on `26503a8` (six required jobs passed; Dependency review and
Optional SQLCipher skipped by design and not claimed as passed). `windows-2025` is a Windows
Server 2025 proxy, not Windows 11 verification; real Windows 11 and macOS 14+ Apple Silicon
evidence remains required in M7. See [reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md),
[reviews/PHASE_1_M0_CLOSURE_UPDATE.md](reviews/PHASE_1_M0_CLOSURE_UPDATE.md),
[reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md),
[reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md),
[reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md),
[reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md](reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md),
[reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md)
and [reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md).
M4–M7 and Wave 1B/M3 remain gated.

**Entry conditions / authorization (as of 2026-12-30; no new authorization):**

- **Owner approvals recorded 2026-12-24:** D-01 (Apache-2.0 core), D-02 (platform priorities),
  D-03 (Phase 1 scope with conditions), D-23 (execution waves 1A/1B).
- **M0 is complete; M1 core/M2 and spikes S-1/S-2/S-3 remain authorized according to their
  existing dependencies.** Technical spikes S-1 (llama.cpp sidecar), S-2 (pairing + TLS +
  local-admin auth) and S-3 (encryption at rest) must complete before their dependent
  milestones: **S-1 before M4; S-2 before M6; S-3 before the M1-04 schema v1 freeze and M7**.
  S-1/S-2 may run alongside suitable M1/M2 work. WP-R3C (2026-12-27) records **NO-GO for
  M6/production pairing on current evidence**; no production PAKE/TLS provider is approved;
  D-06/D-21 remain open.
- **Wave 1B is not yet authorized to begin:** it starts after M2 mock/contract suite and the
  M1 schema freeze (S-3 complete; D-07 conditionally approved 2026-12-25 but NOT closed —
  mandatory conditions and ADR-0011 acceptance remain); M3-08 also requires D-18 provisional
  constants.
- D-05/D-06 remain open at their milestone gates (M4/M6); **D-07 is conditionally approved
  2026-12-25 (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; mandatory
  conditions outstanding before schema v1 freeze/M7)**; **D-15/D-22 approved 2026-12-25**
  (D-15 M1-06 conditions and M6-02 UX remain; D-22 implementation pending M6/M7); D-08
  (desktop UI stack) is a Phase 2 decision. D-09 before M5-07; D-21 before M6-02/M6-04;
  D-16…D-20 are Phase 2 gates; D-24 is Phase 3. See
  [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md) and
  [OPEN_DECISIONS.md](OPEN_DECISIONS.md).
- Rust toolchain confirmed on CI runners for Windows/Linux/macOS (pinned runner images:
  Ubuntu 24.04 primary, Ubuntu 22.04 compatibility where practical, Windows 11 x64,
  macOS 14+ Apple Silicon primary). WP-R4 verified the then-current HEAD locally on Linux
  with Rust 1.95.0 and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`); WP-R8D/native macOS 15 CI
  verified the macOS ACL rejection test, but native macOS Keychain integration and native
  Windows 11 runtime evidence have not been verified yet.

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

**Future UX planning (WP-UX1, documentation-only; not implementation authorization):**
[UX_DESIGN_PRINCIPLES.md](UX_DESIGN_PRINCIPLES.md) records cross-platform interaction
principles for the desktop experience: progressive onboarding and disclosure; clear
navigation and workspace/host context; model lifecycle states and user-visible feedback;
asynchronous task progress, cancellation and recovery; accessibility and keyboard
interaction; coherent motion and microinteraction behavior; and UX resilience testing.
D-08 remains unresolved, no UI framework is selected by this planning note, and these
expectations do not expand Phase 2 scope or authorization.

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

**Future UX planning (WP-UX1, documentation-only; not implementation authorization):**
[UX_DESIGN_PRINCIPLES.md](UX_DESIGN_PRINCIPLES.md) records cross-platform interaction
principles for mobile clients: touch ergonomics and appropriately sized targets; rotation
and foldable layouts; permission-denied and permission-revoked behavior; interruption
recovery; offline operation and reconnection; and reduced-motion and accessibility support.
These are future quality expectations, not active Phase 3 commitments or authorization.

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

**Future UX/product concepts (WP-UX1, documentation-only; not implementation
authorization):** optional floating or docked Companion presentation; contextual
quick-action palette; state-driven animation for idle, thinking, working, completion,
approval and error states; separate customization of appearance, voice identity/style and
assistant personality; user controls for visibility and animation; permission-gated
productivity actions; and preview and confirmation before consequential file or system
actions. Appearance, voice and personality must remain independently configurable.
Companions must not receive privileged access to the engine, files or operating system;
their actions must go through the host's authorization and validation mechanisms. These are
future product concepts requiring owner approval and their existing Phase 5 gates, not
active commitments; D-08 and all other decision states remain unchanged.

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

### Cross-phase UX quality requirements

[UX_DESIGN_PRINCIPLES.md](UX_DESIGN_PRINCIPLES.md) defines the documentation-only (WP-UX1,
2026-12-30) cross-platform UX/UI and frontend/backend interaction principles, including the
UX resilience test matrix. Progressive UX, accessibility, clear state feedback and
security/resilience regression testing are cross-phase quality expectations for future
client surfaces.

- **No implementation or phase authorization is created.** These are future quality
  expectations, not active milestone commitments; Phase 1 scope, status and milestone
  authorization are unchanged, no new phase is created, and Phase 2/3/5 concepts require
  owner approval and their existing gates.
- D-08 remains unresolved and no UI framework is selected; existing host/client
  architecture, ADRs, decision states (including D-06/D-07/D-21/D-11) and the Free/Pro
  boundary are unchanged.
- Host-authoritative authorization, typed contracts, workspace/device isolation and
  security/resilience review remain mandatory wherever future interfaces are implemented.

### Cross-phase security assessment program

[SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md) defines the documentation-only
(WP-R9A, 2026-12-30) security assessment program across product surfaces: continuous
verification (Layer A), automated assessment in authorized isolated staging (Layer B), and
independent review (Layer C); environment/authorization rules; vulnerability/finding
management; the Phase 1–11 assessment matrix; Phase 1 placement (incremental during M6 once
eligible surfaces exist and gates are satisfied; comprehensive during M7 hardening/Phase 1
closure — testing is not deferred entirely to M7); and proposed release gates.

- **No security assessment is claimed complete by this roadmap update.** Existing approved
  requirements, engineering rules (including security review at every trust-boundary change),
  phase exit criteria, gates, and decision states are unchanged.
- Phase 6–11 labels in the assessment matrix are assessment-planning labels for future
  surfaces; they do not define or authorize roadmap phases or Pro scope (D-11 remains open).
- Proposed release gates in [SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md) §8
  require owner approval before becoming binding and supplement, not replace, existing
  requirements.
- HexStrike MCP is an unevaluated optional candidate only: not installed, configured,
  integrated, or executed; the program works without it and any tool remains replaceable.
- Pairing/transport assessment execution remains gated by D-06/D-21/WP-R3C conditions;
  native Windows 11/macOS 14+ runtime evidence remains outstanding; WP-R8 stays COMPLETE
  WITH CONDITIONS, subsequent WP-R8B/C/D verification (including native macOS 15 ACL test)
  does not close macOS Keychain integration/native Windows 11 runtime/M6-02 UX conditions,
  M1-06 remains complete with conditions, M1 and M2 remain NOT complete, and no Wave 1B/M3 or
  M4–M7 authorization is created by this program.
