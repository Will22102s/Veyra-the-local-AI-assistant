# Phase 0 — Foundation, Research & Architectural Blueprint

- **Status:** Complete (2026-12-24)
- **Verdict:** READY WITH CONDITIONS for Phase 1
- **Canonical gate:** [PHASE_0_READINESS.md](../PHASE_0_READINESS.md)
- **Related:** [AGENTS.md](../../AGENTS.md), [Home.md](../Home.md), [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md)

## Objective

Establish Veyra's technical and architectural foundation before implementation: product
requirements, scope, research, architecture, interfaces, storage, security, governance and
project instructions — without implementing the application.

## Deliverables (all present)

Project foundation:

- `docs/PROJECT_BRIEF.md`
- `docs/PRODUCT_REQUIREMENTS.md`
- `docs/PRODUCT_SCOPE.md`
- `docs/NON_GOALS.md`
- `docs/ROADMAP.md`

Architecture:

- `docs/ARCHITECTURE.md`
- `docs/SYSTEM_COMPONENTS.md`
- `docs/RUST_WORKSPACE_DESIGN.md`
- `docs/INTERFACE_CONTRACTS.md`
- `docs/DATA_FLOW.md`
- `docs/STORAGE_DESIGN.md`

Research (all dated 2026-12-24, sources cited):

- `docs/INFERENCE_RUNTIME_RESEARCH.md`
- `docs/MODEL_INTELLIGENCE_RESEARCH.md`
- `docs/MODEL_SELECTION_AND_ONBOARDING.md` (Phase 0 addendum: profiles, voice components, selection modes, model cards, resource estimation, installation/verification, interfaces, accessibility)
- `docs/HARDWARE_PROFILING_RESEARCH.md`
- `docs/CROSS_PLATFORM_RESEARCH.md`
- `docs/SECURITY_RESEARCH.md`
- `docs/LICENSING_RESEARCH.md`

Governance:

- `docs/THREAT_MODEL.md`
- `docs/RISK_REGISTER.md`
- `docs/ASSUMPTIONS.md`
- `docs/OPEN_DECISIONS.md` (D-01…D-20)
- `docs/ADR_INDEX.md`
- `docs/adr/ADR-0001` … `ADR-0017` (9 accepted, 8 proposed)

Planning and instructions:

- `docs/PHASE_0_READINESS.md`
- `docs/PHASE_1_BACKLOG.md`
- `docs/ENGINEERING_CONVENTIONS.md`
- `docs/agent-context.md`
- `docs/Home.md`
- `docs/status/CURRENT_STATUS.md`
- `AGENTS.md`, `opencode.json`, `.gitignore`, `.graphifyignore`, `.obsidian/*.json`

## Key outcomes

1. **Architecture:** modular monolith Cargo workspace (10 crates + 2 thin binaries),
   centralized host–client, runtime-agnostic inference port, SQLite system of record,
   deny-by-default permissions, loopback-first networking.
2. **Inference:** recommend managed llama.cpp (`llama-server`) sidecar over loopback +
   OpenAI-compatible adapter + mock; defer Candle/mistral.rs adapters; spike S-1 required
   before ADR-0009 is accepted.
3. **Hardware:** detection separated from performance; backend probing via runtime;
   conservative memory-fit estimates; benchmarks validate recommendations.
4. **Models:** immutable model identity vs installation/display name vs assistant profile;
   HF API facts verified live; allowlisted formats (no pickle); pinned revisions + SHA-256;
   explainable per-task recommendations validated by benchmarks.
5. **Security:** threat model with trust boundaries TB1–TB7 and 50 threats; deny-by-default
   tools; sidecar hardening; model supply-chain controls; honest privacy wording.
6. **Licensing:** recommend Apache-2.0 core (proposed) with free-core commitment; models
   separately licensed; dependency allowlist and CI enforcement planned.
7. **Cross-platform:** shared Rust core + native shells; platform capability matrix;
   Android/iOS background limits documented; Tauri v2 proposed for desktop only.
8. **Readiness:** READY WITH CONDITIONS — owner approvals D-01/D-02/D-03 and spikes
   S-1/S-2/S-3 required before dependent milestones.
9. **Addendum — model intelligence & selection:** General Assistant and Coding Assistant
   profiles; STT/LLM/TTS as separate components with independent optional voice input/output
   (default off); hardware-based automatic/manual-candidate selection and validated manual
   Hugging Face search; model-card contract with ranges/confidence/EstimateSource labels;
   resource estimation (download/disk/RAM/VRAM/performance + profile plan); preflight →
   confirmation → resumable download → verification → registration; separated model-
   intelligence responsibilities with `TargetDeviceRef`; voice engine research (whisper.cpp
   MIT, sherpa-onnx Apache-2.0, Kokoro Apache-2.0; Piper active successor GPL-3.0 caution);
   D-16…D-20 remain open; ADR-0015 accepted, ADR-0016/0017 proposed. No UI/downloader/voice
   pipeline implemented.

## Verification

Phase 0 has no build or test suite. The following documentation checks were run on
2026-12-24 (actual results recorded in §Verification results below):

1. Required file list exists.
2. Every ADR referenced in `ADR_INDEX.md` exists.
3. Relative Markdown links in `docs/**/*.md` and `AGENTS.md` resolve to existing files.
4. No Cargo/application code or dependency files were created.
5. All research documents include a research date and sources section.

### Verification results

- Required files: **31/31 present** (30 original + `docs/MODEL_SELECTION_AND_ONBOARDING.md`),
  0 missing (see deliverables list).
- ADR index references: **17/17 ADR files present**; ADR status headers match `ADR_INDEX.md`.
- Internal relative links in `docs/**/*.md`: **0 broken** (script check, 2026-12-24).
- Obsidian wikilinks (vault-root aware): **0 broken** (script check, 2026-12-24).
- Application code: **none** (`Cargo.toml`, `crates/`, `apps/` absent).
- Research dates/sources: **present in all research/addendum documents**.
- Graphify: `graphify update . --no-cluster` succeeded on 2026-12-24 (after the addendum);
  follow-up query resolved the expected notes. Output lives in gitignored `graphify-out/`.
- External environment: no changes outside `Project_Veyra` (and scratch research files in
  `/tmp/opencode/research`).

## Out of scope (not done, by design)

- No UI, animations, character system, voice activation, Quick Invoke or Companions.
- No model downloader, recommendation engine, model-card UI, STT/TTS pipeline, inference
  runtime, assistant engine, host service or CLI.
- No distributed inference, payments or subscriptions.
- No benchmarks run; no unverified technology committed as accepted where marked Proposed.

## Limitations and honest notes

- Research reflects the state of projects and docs on 2026-12-24; re-verify versions and
  activity before adopting.
- Some OS behavior details (permission prompts, background rules, local-network changes)
  must be re-verified per target OS version and on real devices.
- Licensing research is not legal advice.
- The six Proposed ADRs and D-01…D-15 remain unresolved by design; Phase 1 is conditioned on
  the listed approvals and spikes.

## Next phase

Phase 1 starts only after owner approval of D-01, D-02, D-03. Begin with M0 (workspace, CI,
quality gates) and M1 (domain, protocol, storage skeleton), and schedule spikes S-1/S-2/S-3.
See [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md).
