# Veyra — Current Status

- **Last updated:** 2026-12-24
- **Phase:** Phase 0 finalized; Phase 1 not started — **partially authorized** (M0 and Wave 1A start authorized; gated milestones/Wave 1B/Phase 1 completion not yet)
- **Related:** [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [phases/PHASE_0_FOUNDATION.md](../phases/PHASE_0_FOUNDATION.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [reviews/PHASE_0_FINALIZATION_REPORT.md](../reviews/PHASE_0_FINALIZATION_REPORT.md)

## 1. What exists today

| Area | State | Evidence |
|---|---|---|
| Application code | **None** | No `Cargo.toml`, `crates/`, `apps/`, tests or binaries exist |
| Cargo workspace | **Not created** (design only) | [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), ADR-0001 |
| Product foundation | Complete; Phase 1 scope/platforms/license approved 2026-12-24 | PROJECT_BRIEF, PRODUCT_REQUIREMENTS, PRODUCT_SCOPE, NON_GOALS, ROADMAP |
| Architecture | Complete (blueprint; proposed interfaces) | ARCHITECTURE, SYSTEM_COMPONENTS, RUST_WORKSPACE_DESIGN, INTERFACE_CONTRACTS, DATA_FLOW, STORAGE_DESIGN |
| Research | Complete, dated 2026-12-24, sources cited | Six research documents in `docs/` + voice/selection notes in MODEL_SELECTION_AND_ONBOARDING |
| Model selection & onboarding addendum | Complete (design; Proposed) | MODEL_SELECTION_AND_ONBOARDING; updated requirements/scope/roadmap/contracts/storage; ADR-0015…0017 |
| Governance | Complete | THREAT_MODEL, RISK_REGISTER, ASSUMPTIONS, OPEN_DECISIONS (D-01…D-24; D-01/D-02/D-03/D-23 approved 2026-12-24), ADR_INDEX, 20 ADR files (14 accepted, 6 proposed) |
| Phase 0 closure review | Complete (2026-12-24) | `docs/reviews/PHASE_0_CLOSURE_REVIEW.md` — five independent subagent reviews integrated; corrections applied; verdict READY WITH CONDITIONS (pre-approval) |
| Owner decision brief | Prepared (2026-12-24) | `docs/reviews/PHASE_0_OWNER_DECISION_BRIEF.md` — D-01, D-02, D-03, D-23 options/recommendations |
| Owner approvals / finalization | Complete (2026-12-24) | D-01 Apache-2.0; D-02 platform priorities; D-03 Phase 1 scope with conditions; D-23 waves 1A/1B. See `docs/reviews/PHASE_0_FINALIZATION_REPORT.md`; verdict **PHASE 0 FINALIZED — PHASE 1 PARTIALLY AUTHORIZED** |
| Agent/project instructions | Complete | AGENTS.md, ENGINEERING_CONVENTIONS.md, agent-context.md, opencode.json, .obsidian config, .graphifyignore |
| Readiness/planning | Complete | PHASE_0_READINESS.md, PHASE_1_BACKLOG.md, phases/PHASE_0_FOUNDATION.md |
| Implementation verification | Not applicable | No build/test suite exists yet |

## 2. Decisions in force

- **Accepted (14 files):** ADR-0001 modular monolith workspace; ADR-0002 runtime-agnostic
  inference port; ADR-0003 centralized host–client architecture; ADR-0004 local-first/no cloud
  core; ADR-0005 model identity/display name/profile separation + Amendment 1 (role +
  artifact manifest in identity); ADR-0006 SQLite system of record; ADR-0007 deny-by-default
  permissions; ADR-0008 documentation/knowledge governance; ADR-0013 Apache-2.0 core
  (owner-approved 2026-12-24); ADR-0014 platform priorities (owner-approved 2026-12-24);
  ADR-0015 separated model-intelligence responsibilities and target-scoped selection;
  ADR-0018 Phase 1 model-selection/voice-profile contract subset; ADR-0019 Phase 1 scope and
  execution waves (owner-approved 2026-12-24).
- **Proposed (6, not in force):** ADR-0009 llama.cpp sidecar (S-1/D-05); ADR-0010 transport,
  discovery, pairing (S-2/D-06); ADR-0011 encryption at rest (S-3/D-07); ADR-0012 Tauri v2
  desktop UI (D-08); ADR-0016 model selection modes and onboarding workflow (D-17/D-18/D-20);
  ADR-0017 independent optional voice components (D-16/D-19).

## 3. Decisions and remaining gates

**Approved 2026-12-24:** D-01 (Apache-2.0 core license, ADR-0013), D-02 (platform priorities, ADR-0014), D-03 (Phase 1 scope with conditions, ADR-0019), D-23 (waves 1A/1B, ADR-0019).

**Open decisions/gates still shaping Phase 1:**

| ID | Decision | Owner | Needed by |
|---|---|---|---|
| D-04 | Runtime binary distribution | Owner + architect | M4 packaging / Phase 2 |
| D-05 | Accept ADR-0009 after spike S-1 | Owner | Before M4 |
| D-06 | Finalize transport/pairing crypto (S-2) | Architect | Before M6 pairing |
| D-07 | Encryption at rest (S-3) | Owner + architect | **Before M1-04 schema v1 freeze** / M7 |
| D-09 | Memory scope per phase | Owner | Before M5-07 |
| D-15 | Headless secure-storage fallback UX | Architect + owner | Before M1-06 / M6-02 |
| D-18 | Estimator provisional constants | Architect + owner | Before M3-08 (Wave 1B) / Phase 2 |
| D-21 | Local-admin authentication mechanism | Architect + owner | Before M6-02 / M6-04 |
| D-22 | Host key recovery/rotation/cert repair | Owner + architect | S-2 / M6 / M7 |
| D-08, D-10, D-12, D-13, D-14, D-16, D-17, D-19, D-20, D-24 | Phase 2/3/future gates | Owner + architect | Their respective phases (see OPEN_DECISIONS.md) |

Full list: [OPEN_DECISIONS.md](../OPEN_DECISIONS.md).

## 4. Verification performed in Phase 0

| Check | Result |
|---|---|
| Required document set exists | Passed — 34/34 required files present (incl. addendum, closure review, owner decision brief, finalization report) |
| ADR files referenced by `ADR_INDEX.md` exist | Passed — 20/20 present; status headers match the index |
| Internal Markdown links resolve | Passed — 0 broken relative links; 0 broken wikilinks (vault-root aware) |
| No application code / dependencies created | Confirmed — no Cargo files, `crates/` or `apps/`; no packages installed |
| Global OpenCode config and Python Desktop Release Auditor untouched | Confirmed — Phase 0 wrote only inside `Project_Veyra` and `/tmp/opencode/research` |
| Research sources and dates recorded | Confirmed in the research documents and MODEL_SELECTION_AND_ONBOARDING (2026-12-24) |
| Graphify refresh | Passed — 707 nodes / 1035 edges after Phase 0 finalization; follow-up query resolved expected notes; output in gitignored `graphify-out/`. Graphify MCP repo connected; durable notes saved with `remember` (pending review/consolidation) |
| Closure review | Complete — five independent read-only subagent reviews executed (A1–A5), reports reconciled, corrections applied; pre-approval verdict READY WITH CONDITIONS; see `docs/reviews/PHASE_0_CLOSURE_REVIEW.md` |
| Owner approvals / finalization | Complete 2026-12-24 — D-01/D-02/D-03/D-23 recorded; Phase 0 finalized; Phase 1 partially authorized (M0/Wave 1A start); see `docs/reviews/PHASE_0_FINALIZATION_REPORT.md` |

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

1. **Start Phase 1 M0** and the authorized Wave 1A start (M1 core, M2 runtime abstraction; schedule S-3 first before M1-04 schema freeze, plus S-1 and S-2) — see [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) and [PHASE_0_READINESS.md](../PHASE_0_READINESS.md) §5.
2. Resolve D-05/D-06/D-07 after S-1/S-2/S-3; D-15 before M1-06/M6-02; D-21 before M6-02/M6-04; D-18 provisional constants before M3-08 (Wave 1B); D-09 before M5-07; D-22 at S-2/M6/M7.
3. Wave 1B (M3) begins only after M2 and M1 schema freeze (S-3/D-07); M4 after S-1/D-05; M6 after S-2/D-06/D-21; M7 after S-3/D-07 and security review; Phase 1 completion requires all gates, real Windows/macOS evidence and exit criteria.
4. Phase 2 remains gated on Phase 1 exit criteria, D-08/D-10/D-12 and decisions D-16…D-20/D-24.
