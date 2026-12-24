# Veyra — Current Status

- **Last updated:** 2026-12-24
- **Phase:** Phase 0 complete; Phase 1 not started
- **Related:** [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [phases/PHASE_0_FOUNDATION.md](../phases/PHASE_0_FOUNDATION.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md)

## 1. What exists today

| Area | State | Evidence |
|---|---|---|
| Application code | **None** | No `Cargo.toml`, `crates/`, `apps/`, tests or binaries exist |
| Cargo workspace | **Not created** (design only) | [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), ADR-0001 |
| Product foundation | Complete (Proposed for owner sign-off) | PROJECT_BRIEF, PRODUCT_REQUIREMENTS, PRODUCT_SCOPE, NON_GOALS, ROADMAP |
| Architecture | Complete (blueprint; proposed interfaces) | ARCHITECTURE, SYSTEM_COMPONENTS, RUST_WORKSPACE_DESIGN, INTERFACE_CONTRACTS, DATA_FLOW, STORAGE_DESIGN |
| Research | Complete, dated 2026-12-24, sources cited | Six research documents in `docs/` + voice/selection notes in MODEL_SELECTION_AND_ONBOARDING |
| Model selection & onboarding addendum | Complete (design; Proposed) | MODEL_SELECTION_AND_ONBOARDING; updated requirements/scope/roadmap/contracts/storage; ADR-0015…0017 |
| Governance | Complete | THREAT_MODEL, RISK_REGISTER, ASSUMPTIONS, OPEN_DECISIONS (D-01…D-24), ADR_INDEX, 19 ADR files (11 accepted, 8 proposed) |
| Phase 0 closure review | Complete (2026-12-24) | `docs/reviews/PHASE_0_CLOSURE_REVIEW.md` — five independent subagent reviews integrated; corrections applied; verdict READY WITH CONDITIONS |
| Owner decision brief | Prepared (2026-12-24); decisions still Open | `docs/reviews/PHASE_0_OWNER_DECISION_BRIEF.md` — D-01, D-02, D-03, D-23 options/recommendations; no status changed |
| Agent/project instructions | Complete | AGENTS.md, ENGINEERING_CONVENTIONS.md, agent-context.md, opencode.json, .obsidian config, .graphifyignore |
| Readiness/planning | Complete | PHASE_0_READINESS.md, PHASE_1_BACKLOG.md, phases/PHASE_0_FOUNDATION.md |
| Implementation verification | Not applicable | No build/test suite exists yet |

## 2. Decisions in force

- **Accepted (11 files):** ADR-0001 modular monolith workspace; ADR-0002 runtime-agnostic
  inference port; ADR-0003 centralized host–client architecture; ADR-0004 local-first/no cloud
  core; ADR-0005 model identity/display name/profile separation + Amendment 1 (role +
  artifact manifest in identity); ADR-0006 SQLite system of record; ADR-0007 deny-by-default
  permissions; ADR-0008 documentation/knowledge governance; ADR-0015 separated
  model-intelligence responsibilities and target-scoped selection; ADR-0018 Phase 1
  model-selection/voice-profile contract subset.
- **Proposed (8, not in force):** ADR-0009 llama.cpp sidecar (S-1/D-05); ADR-0010 transport,
  discovery, pairing (S-2/D-06); ADR-0011 encryption at rest (S-3/D-07); ADR-0012 Tauri v2
  desktop UI (D-08); ADR-0013 Apache-2.0 (D-01); ADR-0014 platform priorities (D-02);
  ADR-0016 model selection modes and onboarding workflow (D-17/D-18/D-20);
  ADR-0017 independent optional voice components (D-16/D-19).

## 3. Open decisions blocking or shaping Phase 1

| ID | Decision | Owner | Needed by |
|---|---|---|---|
| D-01 | Core license (Apache-2.0 recommended) | Owner | M0 / public release |
| D-02 | Platform priorities and minimum targets | Owner | M0 CI matrix |
| D-03 | Phase 1 scope approval | Owner | Phase 1 start |
| D-04 | Runtime binary distribution | Owner + architect | M4 / packaging |
| D-05 | Accept ADR-0009 after spike S-1 | Owner | Before M4 |
| D-06 | Finalize transport/pairing crypto (S-2) | Architect | Before M6 pairing |
| D-07 | Encryption at rest (S-3) | Owner + architect | Before storing real user data (M7) |
| D-08 | Desktop UI stack (Phase 2) | Owner | Before Phase 2 |
| D-09 | Memory scope per phase | Owner | M5 |
| D-13 | Contribution policy/trademark | Owner | Before public contributions |
| D-15 | Headless secure-storage fallback UX | Architect + owner | M7 / secret store |
| D-16 | Voice engine selection and phase (STT/TTS) | Architect + owner | Phase 2 voice work |
| D-17 | Automatic selection policy and profile defaults | Owner + architect | Phase 2 onboarding |
| D-18 | Estimator calibration and uncertainty thresholds | Architect | Phase 2 |
| D-19 | Voice runtime packaging and audio retention | Architect + owner | Phase 2/3 |
| D-20 | Candidate catalog / pool | Owner + architect | Phase 2 |

Full list: [OPEN_DECISIONS.md](../OPEN_DECISIONS.md).

## 4. Verification performed in Phase 0

| Check | Result |
|---|---|
| Required document set exists | Passed — 32/32 required files present (incl. addendum + closure review) |
| ADR files referenced by `ADR_INDEX.md` exist | Passed — 19/19 present; status headers match the index |
| Internal Markdown links resolve | Passed — 0 broken relative links; 0 broken wikilinks (vault-root aware) |
| No application code / dependencies created | Confirmed — no Cargo files, `crates/` or `apps/`; no packages installed |
| Global OpenCode config and Python Desktop Release Auditor untouched | Confirmed — Phase 0 wrote only inside `Project_Veyra` and `/tmp/opencode/research` |
| Research sources and dates recorded | Confirmed in the research documents and MODEL_SELECTION_AND_ONBOARDING (2026-12-24) |
| Graphify refresh | Passed — 630 nodes / 922 edges from 35 Markdown files after closure review; follow-up query resolved expected notes; output in gitignored `graphify-out/`. Graphify MCP repo connected; durable notes saved with `remember` (pending review/consolidation) |
| Closure review | Complete — five independent read-only subagent reviews executed (A1–A5), reports reconciled, corrections applied; verdict READY WITH CONDITIONS; see `docs/reviews/PHASE_0_CLOSURE_REVIEW.md` |

No Rust build, test, lint or security scan was run because no code exists. The Rust
toolchain was observed as available (`~/.cargo/bin/rustc` 1.100.1) but not exercised.

## 5. Environment observed

- OS: Linux x86_64 (Ubuntu-derived kernel 7.0.0), 8 logical CPUs, 18 GiB RAM, NVIDIA GeForce
  MX250 with 2 GiB VRAM.
- Rust: 1.100.1 (`rustc`/`cargo` at `~/.cargo/bin`, not on the non-interactive `PATH`).
- Tooling: `graphify` 0.9.115; git 2.53.0; node 22.22.1.
- Knowledge tooling: Obsidian vault config created under `.obsidian/`; `.graphifyignore`
  created; no global configuration modified.

## 6. Next steps

1. Owner reviews [PHASE_0_READINESS.md](../PHASE_0_READINESS.md) and
   [reviews/PHASE_0_CLOSURE_REVIEW.md](../reviews/PHASE_0_CLOSURE_REVIEW.md); decides D-01,
   D-02, D-03 (incl. ADR-0018 subset) and D-23 (execution waves).
2. If approved, start Phase 1 at M0/M1 and schedule spikes S-3 (before M1-04 schema freeze),
   S-1 and S-2 ([PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md)); Phase 1 includes M2 runtime
   abstraction/mock/contract suite, model roles, General/Coding profile schema, estimator v0
   (performance may be `Unknown`), selection interfaces, local-import selection/preflight/
   verification/license recording, host `/v1/events`, idempotency and local-admin auth (D-21).
3. Resolve D-05, D-06, D-07, D-15, D-21, D-22 as spikes complete; update ADRs and this status page.
4. Phase 2 remains gated on Phase 1 exit criteria, D-08/D-10/D-12 and addendum decisions
   D-16…D-20/D-24 (voice engines, auto-selection policy, calibration thresholds, voice
   packaging/audio retention, candidate catalog, mobile platform boundary).
