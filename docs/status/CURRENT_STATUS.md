# Veyra — Current Status

- **Last updated:** 2026-12-25
- **Phase:** Phase 1 in progress — **M0 COMPLETE** (2026-12-24; external CI closure 2026-12-25); M1 core/M2/spikes authorized to begin (not started); Wave 1B/M3, gated milestones and Phase 1 completion not yet authorized
- **Related:** [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [reviews/PHASE_0_FINALIZATION_REPORT.md](../reviews/PHASE_0_FINALIZATION_REPORT.md), [reviews/PHASE_1_M0_COMPLETION_REPORT.md](../reviews/PHASE_1_M0_COMPLETION_REPORT.md), [reviews/PHASE_1_M0_CLOSURE_UPDATE.md](../reviews/PHASE_1_M0_CLOSURE_UPDATE.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md)

## 1. What exists today

| Area | State | Evidence |
|---|---|---|
| Phase 0 foundation | Complete / finalized 2026-12-24 | Requirements, research, architecture, governance, 20 ADR files (14 accepted, 6 proposed), owner approvals D-01/D-02/D-03/D-23 |
| Cargo workspace | **Created (M0)** — 10 library crates + 2 skeleton binaries | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` (1.95.0), `deny.toml`, `clippy.toml`; ADR-0001 layout |
| Application logic | **M0 scaffolding only** | `veyra-core`: `VeyraError` taxonomy skeleton + `FakeClock`/`FakeIdGenerator`; `veyra-platform`: `logging::init_logging` scaffold; all other crates/binaries are documented skeletons that fail closed with an honest not-implemented message |
| Architecture guard tests | Implemented (M0-04) | `crates/veyra-core/tests/architecture.rs` — engine→core only, client excludes host/storage/inference, models excludes hardware/inference, core no Veyra/heavy deps, no cycles, conditional `veyra-ffi` boundary, exact ADR-0001 member set, synthetic violation tests |
| CI / supply chain | **Remote CI run #1 passed** (M0-03/07) | `.github/workflows/ci.yml` (quality matrix, cargo-deny, dependency review, optional SQLCipher), `.github/workflows/release.yml` (CycloneDX SBOM), `.github/dependabot.yml`; actions pinned by full SHA; checkouts `persist-credentials: false`. GitHub Actions `CI` run #1 (`51626324679`) on commit `8ffe06c` concluded `success` (attempt 4): six executed jobs succeeded, dependency-review and manual SQLCipher skipped by design |
| Licensing files | Created (M0-05) | `LICENSE` (Apache-2.0), `NOTICE`, Cargo SPDX metadata (`Apache-2.0`), `deny.toml` allowlist |
| M0 completion report | Complete (2026-12-24; CI closure 2026-12-25) | `docs/reviews/PHASE_1_M0_COMPLETION_REPORT.md` — verdict **M0 COMPLETE**; `docs/reviews/PHASE_1_M0_CLOSURE_UPDATE.md` records verified remote CI results |
| Product/architecture/research docs | Complete (Phase 0 baseline; M0 updates applied) | PROJECT_BRIEF, PRODUCT_REQUIREMENTS, PRODUCT_SCOPE, NON_GOALS, ROADMAP, ARCHITECTURE, SYSTEM_COMPONENTS, RUST_WORKSPACE_DESIGN, INTERFACE_CONTRACTS, DATA_FLOW, STORAGE_DESIGN, research docs, THREAT_MODEL, RISK_REGISTER, ASSUMPTIONS, OPEN_DECISIONS |
| M1–M7 implementation | **Not started** | No domain types/ports, protocol DTOs, storage schema, hardware probes, inference adapters, engine, host service, CLI commands or UI yet |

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
- **M0 implementation decisions (recorded in `RUST_WORKSPACE_DESIGN.md`, not new ADRs):**
  P1-DEC-04 resolved — edition 2024, MSRV 1.95, `rust-toolchain.toml` 1.95.0, stable 1.100.1
  tested in CI, PATH guidance; dependency allowlist and supply-chain policy in `deny.toml`;
  explicit runner baseline mapping (Ubuntu 24.04 primary/22.04 best-effort, `windows-2025`
  proxy, `macos-15` arm64).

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

Full list: [OPEN_DECISIONS.md](../OPEN_DECISIONS.md). P1-DEC-04 is resolved (see
[PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) §0).

## 4. Verification performed

### Phase 1 M0 (2026-12-24; external CI closure 2026-12-25)

Environment: Linux x86_64, Ubuntu 26.04.1 (local; CI baseline is Ubuntu 24.04), Rust 1.95.0
(pinned MSRV) and 1.100.1 (current stable), cargo-deny 0.22.3 (local binary from
`/tmp/opencode/bin`), cargo-cyclonedx 0.5.10 (local test install). Remote CI was verified via
the public GitHub API on 2026-12-25.

| Check | Result |
|---|---|
| Workspace build | Passed — 12 members (10 crates + 2 binaries) build on Linux with Rust 1.95.0 and 1.100.1 |
| `cargo fmt --all -- --check` | Passed on Rust 1.95.0 and 1.100.1 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed with no warnings on Rust 1.95.0 and 1.100.1 |
| `cargo test --workspace --locked` | Passed — 24 tests, 0 failed (7 core unit: 3 error + 4 testing; 14 architecture guard; 3 platform logging tests; remaining crates have 0 tests as skeletons) |
| `cargo test --workspace --locked --no-default-features` | Passed — 24 tests, 0 failed on Rust 1.95.0 and 1.100.1 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | Passed on Rust 1.95.0 and 1.100.1 |
| `cargo deny check` | Passed (`advisories ok, bans ok, licenses ok, sources ok`) with cargo-deny 0.22.3; unused-allowance warnings only |
| Architecture guard tests | Passed — real workspace obeys rules; synthetic violations (engine→storage, client→host/storage/inference, models→hardware/inference, core→Veyra/tokio, cycle, ffi→host, unknown/missing member) fail as expected |
| Workflow static validation | Passed — both YAML files parse; all 9 `uses:` entries pinned to 40-hex SHAs; no `*-latest` runners; no `--all-features` in default quality matrix; optional SQLCipher job manual-only |
| SBOM command | Passed locally — `cargo cyclonedx --format json` generated 12 CycloneDX JSON SBOMs (`apps/*/*.cdx.json`, `crates/*/*.cdx.json`; 26 components for `veyra-hostd`); generated files removed from the working tree |
| Cargo.lock | Present and not ignored; CI uses `--locked` |
| Remote CI (Ubuntu/Windows/macOS) | **Passed** — GitHub Actions `CI` run #1 (`51626324679`), run number 1, push to `main`, head `8ffe06c`, status `completed`, conclusion `success`, run attempt 4. Executed jobs: Quality ubuntu-24.04 Rust 1.100.1, Quality ubuntu-24.04 Rust 1.95.0, Quality ubuntu-22.04 Rust 1.100.1, Quality windows-2025 Rust 1.100.1, Quality macos-15 Rust 1.100.1, Supply chain (cargo-deny) — all `success`. Attempt 1 failed because the macOS job was cancelled; attempts 2–4 concluded `success`. Job logs/artifacts not downloaded (metadata verified only) |
| Dependency review / release SBOM workflow | **Skipped by design in push run #1** — dependency-review is PR-only; release SBOM requires a `v*` tag or manual dispatch (local SBOM command verified) |
| Windows/macOS native runtime evidence | **Not available** — M7 requirement. `windows-2025` is a Windows Server 2025 proxy, not Windows 11 verification; `macos-15` arm64 CI is not M7 native macOS evidence |

### Phase 0 (historical, 2026-12-24)

| Check | Result |
|---|---|
| Required document set exists | Passed — 34/34 Phase 0 required files present (plus M0 report and M0 closure update = 36 current required files) |
| ADR files referenced by `ADR_INDEX.md` exist | Passed — 20/20 present; status headers match the index |
| Internal Markdown links resolve | Passed at Phase 0 — 0 broken relative links; 0 broken wikilinks (re-checked at M0) |
| No application code at Phase 0 | Confirmed at Phase 0; M0 now adds the workspace skeleton |
| Global OpenCode config and Python Desktop Release Auditor untouched | Confirmed — M0 wrote only inside `Project_Veyra` and `/tmp/opencode` |
| Graphify refresh | Phase 0 finalization: 707 nodes / 1035 edges; M0: 959 nodes / 1373 edges; **M0 closure refresh: 966 nodes / 1391 edges**; follow-up query resolved the closure update, completion report, `Verdict: M0 COMPLETE`, `VeyraError` and M0 backlog; output in gitignored `graphify-out/` |

## 5. Environment observed

- OS: Linux x86_64 (Ubuntu 26.04.1; kernel 7.0.0), 8 logical CPUs, 18 GiB RAM, NVIDIA GeForce
  MX250 with 2 GiB VRAM.
- Rust: 1.95.0 (MSRV, pinned by `rust-toolchain.toml`) and stable 1.100.1, installed via
  rustup at `~/.cargo/bin` (not on the non-interactive `PATH`); rustfmt and clippy components
  installed for both.
- Tooling used locally: `cargo-deny` 0.22.3 and `cargo-cyclonedx` 0.5.10 in `/tmp/opencode`
  (not project dependencies); `graphify` 0.9.115; git 2.53.0.
- Knowledge tooling: Obsidian vault config under `.obsidian/`; `.graphifyignore` present;
  no global configuration modified.

## 6. Next steps

1. **M0 is complete** — remote CI run #1 passed on all executed jobs; no M0 condition remains.
   Preserve the distinction: `windows-2025` CI is a Windows Server 2025 proxy, not Windows 11
   verification, and `macos-15` CI is not M7 native evidence.
2. **Start authorized Wave 1A work:** M1 core (domain/protocol/storage skeleton; **schema v1
   not frozen before S-3 + D-07**), M2 runtime abstraction/mock/contract suite, and schedule
   **S-3 first** (critical path for M1-04 schema freeze), plus S-1 and S-2. Authorization is
   unchanged according to existing dependencies.
3. Resolve D-05/D-06/D-07 after S-1/S-2/S-3; D-15 before M1-06/M6-02; D-21 before M6-02/M6-04;
   D-18 provisional constants before M3-08 (Wave 1B); D-09 before M5-07; D-22 at S-2/M6/M7.
4. Wave 1B (M3) begins only after M2 and M1 schema freeze (S-3/D-07); M4 after S-1/D-05;
   M6 after S-2/D-06/D-21; M7 after S-3/D-07 and security review; Phase 1 completion requires
   all gates, real Windows 11/macOS 14+ Apple Silicon evidence and exit criteria.
5. Phase 2 remains gated on Phase 1 exit criteria, D-08/D-10/D-12 and decisions D-16…D-20/D-24.
