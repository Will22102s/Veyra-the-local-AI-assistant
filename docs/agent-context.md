# Agent Context — Veyra

> Persistent brief for AI agents working in this repository. Loaded via `opencode.json`.
> Keep this file current at the end of every phase and after major decisions.
> Instructions are model-independent; do not assume a particular coding model.

## 0. Resume snapshot (2026-12-24)

- **Phase 0 finalized (2026-12-24); Phase 1 not started — PARTIALLY AUTHORIZED.** No Cargo
  workspace, crate, binary, test or UI exists. The repository contains research,
  specifications, architecture, governance, review and finalization docs.
- **Owner approvals recorded 2026-12-24:** D-01 Apache-2.0 core license (ADR-0013);
  D-02 platform priorities — Windows 11 x64, Linux x64 Ubuntu 24.04 primary/22.04 where
  practical, macOS 14+ Apple Silicon primary/Intel best-effort; future clients Android then
  iOS/iPadOS (ADR-0014); D-03 Phase 1 scope with conditions (ADR-0019); D-23 execution waves
  1A/1B (ADR-0019). See [reviews/PHASE_0_FINALIZATION_REPORT.md](reviews/PHASE_0_FINALIZATION_REPORT.md).
- **Authorization now:** **M0 and Wave 1A start are AUTHORIZED** (M0, M1 core, M2 runtime
  abstraction + spikes S-1/S-2/S-3 may begin). **Wave 1B (M3) is NOT YET authorized** — starts
  after M2 and M1 schema freeze (S-3 + D-07), with D-18 provisional constants before M3-08.
  **Phase 1 completion is NOT YET authorized.** See [PHASE_0_READINESS.md](PHASE_0_READINESS.md) §5
  for the milestone matrix. Verdict: **PHASE 0 FINALIZED — PHASE 1 PARTIALLY AUTHORIZED**.
- **Remaining gates:** S-3 + D-07 before M1-04 schema v1 freeze / M7; S-1 + D-05 before M4
  (+ D-04 packaging); S-2 + D-06 + D-21 before M6; D-15 before M1-06/M6-02; D-09 before
  M5-07; D-18 before M3-08; D-22 at S-2/M6/M7. Phase 2 decisions D-08, D-10, D-12,
  D-16…D-20, D-24 remain open. See [OPEN_DECISIONS.md](OPEN_DECISIONS.md) (D-01…D-24).
- **Addendum + closure review + owner approvals complete (2026-12-24):** [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md)
  specifies General/Coding Assistant profiles, independent optional voice input (STT) and
  voice output (TTS) as separate components, hardware-based and manual HF selection modes,
  model-card contract, resource estimation with ranges/confidence, installation/verification
  workflow, separated model-intelligence responsibilities and target-device scoping.
  Accepted ADRs: 0001–0008, 0005 Amendment 1, 0013 (Apache-2.0), 0014 (platforms), 0015,
  0018, 0019 (Phase 1 scope/waves); remaining Proposed: 0009–0012, 0016, 0017.
- **Spikes required before dependent milestones:** S-1 llama.cpp sidecar (before M4), S-2
  pairing/TLS crypto + local-admin auth prototype (before M6), S-3 SQLCipher vs AEAD
  (**before M1-04 schema v1 freeze** / M7 / real user data).
- **Phase 1 task list:** [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md) (M0–M7).
- **Environment observed:** Linux x86_64, 8 logical CPUs, 18 GiB RAM, NVIDIA GeForce MX250
  (2 GiB VRAM), Rust 1.100.1 at `~/.cargo/bin` (not on non-interactive `PATH`), `graphify`
  0.9.115, Obsidian vault config present. Global OpenCode config and the Python Desktop
  Release Auditor project were not modified.

## 1. What Veyra is

Cross-platform personal AI assistant: local inference, user-controlled data,
hardware-aware model recommendations, cross-OS interoperability. Rust-first. Free/open-source
core with optional future Pro. Initial architecture: centralized **host** (owns data and
inference) + **clients** (CLI, desktop, mobile). Slogan: "Private by design. Local by
default."

Three product components: **Veyra Assistant** (core), **Veyra Quick Invoke** (optional
invocation; Phase 4), **Veyra Companions** (optional characters/productivity; Phase 5).
Quick Invoke and Companions are not Phase 1 targets.

## 2. Architecture at a glance

- **Workspace:** modular monolith in one Cargo workspace. Crates: `veyra-core`,
  `veyra-protocol`, `veyra-engine`, `veyra-inference`, `veyra-hardware`, `veyra-models`,
  `veyra-storage`, `veyra-platform`, `veyra-host`, `veyra-client`; binaries
  `apps/veyra-hostd`, `apps/veyra-cli`; Phase 2 `apps/veyra-desktop` (Tauri v2 proposed).
- **Engine depends only on `veyra-core` ports.** Runtime adapters live in `veyra-inference`.
- **Initial inference (proposed, ADR-0009):** managed `llama-server` (llama.cpp) sidecar over
  loopback HTTP with per-launch token and built-in tools/UI/MCP disabled; generic
  OpenAI-compatible adapter for external local servers (Ollama/LM Studio/mistral.rs/vLLM);
  mock runtime for tests. No FFI linkage to llama.cpp.
- **Host–client (proposed, ADR-0010):** TLS 1.3 (rustls) + pinned host cert, Ed25519 device
  keys, QR high-entropy secret or SPAKE2 short code, per-device scopes, SSE streaming with
  `Last-Event-ID` resume, mDNS discovery + manual fallback, loopback default / LAN opt-in,
  no remote exposure by default.
- **Storage (accepted, ADR-0006):** SQLite via `rusqlite`, WAL, forward-only migrations;
  model identity (`mid_<sha256>`, immutable) vs installation/display name vs assistant
  profile; secrets in OS secure storage; encryption at rest open (ADR-0011/D-07).
- **Security (accepted, ADR-0007):** deny-by-default tools/permissions, model output and
  model files untrusted, format allowlist (no pickle), pinned revisions + SHA-256/hash-source
  provenance, redacted logs, no telemetry by default. Closure review added: local-admin
  authentication (D-21, loopback is not auth), origin-device binding for permission/cancel,
  host-level `/v1/events`, idempotency storage, encrypted backups, HF token redirect strip,
  local-path import restricted to local admin/configured dir, sidecar token never in argv.
- **Key contract corrections (closure review):** canonical selection order choose → estimate
  → preflight → confirm → persisted `InstallPlan` (by `ConfirmationId`) → download/import →
  verify → register; `CandidateRef` vs `ModelIdentity` (manifest + `hash_source`); tagged
  `TargetDeviceRef` (Host/Device + profile snapshot); single `ModelSource`; `RuntimeManager`
  implements engine-facing `InferenceRuntime`; `veyra-models` depends only on `veyra-core`.
- **Model selection/onboarding (addendum, proposed):** `ModelRole` (`llm`, `stt`, `tts`,
  `embedding`); General/Coding assistant profiles with independent voice toggles default off;
  hardware-based auto/manual candidates + manual HF search with the same mandatory
  validation; model-card contract with ranges/confidence/EstimateSource labels; explicit
  confirmation before download; resumable download → verification → registration; pure
  versioned `ResourceEstimator` and `RecommendationEngine` taking a `TargetDeviceRef`;
  discovery/estimation/recommendation/selection/download/verification/management/runtime
  kept logically separate (ADR-0015). No UI/downloader/voice pipeline implemented in Phase 0.

## 3. Canonical documents (quick map)

- Product: [PROJECT_BRIEF.md](PROJECT_BRIEF.md), [PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md),
  [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [NON_GOALS.md](NON_GOALS.md), [ROADMAP.md](ROADMAP.md)
- Architecture: [ARCHITECTURE.md](ARCHITECTURE.md), [SYSTEM_COMPONENTS.md](SYSTEM_COMPONENTS.md),
  [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md),
  [DATA_FLOW.md](DATA_FLOW.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md)
- Research: [INFERENCE_RUNTIME_RESEARCH.md](INFERENCE_RUNTIME_RESEARCH.md),
  [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md),
  [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md),
  [HARDWARE_PROFILING_RESEARCH.md](HARDWARE_PROFILING_RESEARCH.md),
  [CROSS_PLATFORM_RESEARCH.md](CROSS_PLATFORM_RESEARCH.md),
  [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md), [LICENSING_RESEARCH.md](LICENSING_RESEARCH.md)
- Governance: [THREAT_MODEL.md](THREAT_MODEL.md), [RISK_REGISTER.md](RISK_REGISTER.md),
  [ASSUMPTIONS.md](ASSUMPTIONS.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md),
  [ADR_INDEX.md](ADR_INDEX.md) + `adr/`
- Planning/review: [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [PHASE_0_READINESS.md](PHASE_0_READINESS.md),
  [reviews/PHASE_0_CLOSURE_REVIEW.md](reviews/PHASE_0_CLOSURE_REVIEW.md),
  [reviews/PHASE_0_OWNER_DECISION_BRIEF.md](reviews/PHASE_0_OWNER_DECISION_BRIEF.md),
  [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md), [phases/PHASE_0_FOUNDATION.md](phases/PHASE_0_FOUNDATION.md)
- Process: [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md), [Home.md](Home.md)

## 4. Non-negotiables for any agent session

1. Do not implement beyond the authorized phase. Phase 1 requires owner approval of D-01,
   D-02, D-03 first.
2. Do not claim privacy/security guarantees the architecture cannot enforce; follow
   SECURITY_RESEARCH §7.1 wording guidance.
3. Never silently turn an assumption or open decision into a decision. Use ADRs and the
   registers.
4. No cloud dependency in essential functionality; no telemetry by default; loopback default.
5. Deny-by-default tools/permissions; no shell/destructive tools in Phase 1 without design
   and security review.
6. Keep model identity immutable and separate from display names and assistant profiles;
   STT, LLM and TTS are separate optional components; voice input/output are independent and
   default off; never auto-download or bypass validation in manual selection.
7. Update authoritative docs, ADRs, status, Obsidian links in the same change; refresh
   Graphify when code exists.
8. Do not modify global OpenCode configuration or the Python Desktop Release Auditor project.

## 5. Next action

Owner approvals are recorded; **start Phase 1 at M0** and the authorized Wave 1A start
(M1 core, M2 runtime abstraction/mock/contract suite; schedule S-3 first before M1-04 schema
v1 freeze, plus S-1 and S-2). Wave 1B/M3 waits for M2 + M1 schema freeze (S-3/D-07) and
D-18 provisional constants; M4 waits for S-1/D-05; M6 waits for S-2/D-06/D-21 and D-15;
M5-07 waits for D-09; M7 waits for S-3/D-07, security review and real Windows 11/macOS 14+
Apple Silicon evidence. Read [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md),
[reviews/PHASE_0_FINALIZATION_REPORT.md](reviews/PHASE_0_FINALIZATION_REPORT.md),
[PHASE_0_READINESS.md](PHASE_0_READINESS.md) §5,
[MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md) and
[ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md) before writing code. Never start
dependent implementation on an unresolved decision or before its spike evidence.
