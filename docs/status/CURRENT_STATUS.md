# Veyra — Current Status

- **Last updated:** 2026-12-25
- **Phase:** Phase 1 in progress — **M0 COMPLETE** (2026-12-24; external CI closure 2026-12-25); **owner decisions recorded 2026-12-25: D-15 approved, D-22 approved, D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed)**; **Wave 1A in progress:** M1 core/protocol/selection interfaces complete, **M1-04/M1-05 provisional storage baseline COMPLETE (WP-R2)** with schema v1 **provisional/unfrozen** and plaintext at rest (D-07 conditionally approved but not closed; no encryption implementation), M1-06 partial (D-15 approved 2026-12-25; implementation pending), **M2-01 complete (WP-R1)**, M2 partial, S-1/S-3 reports complete, S-2 partial. Wave 1B/M3, gated milestones M4–M7 and Phase 1 completion not authorized.
- **CI remediation:** GitHub Actions run #2 (`51824249881`, head `d3385aa`) failed four Rust 1.100.1 Clippy quality jobs (Rust 1.95.0 and cargo-deny passed); local remediation commit prepared and verified, **owner push pending — remote CI not yet fixed**; see [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md).
- **Related:** [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [reviews/PHASE_0_FINALIZATION_REPORT.md](../reviews/PHASE_0_FINALIZATION_REPORT.md), [reviews/PHASE_1_M0_COMPLETION_REPORT.md](../reviews/PHASE_1_M0_COMPLETION_REPORT.md), [reviews/PHASE_1_M0_CLOSURE_UPDATE.md](../reviews/PHASE_1_M0_CLOSURE_UPDATE.md), [reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](../reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md), [reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](../reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md), [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](../reviews/PHASE_1_WP_R2_STORAGE_REPORT.md), [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md), [reviews/SECURITY_OWNER_DECISION_BRIEF.md](../reviews/SECURITY_OWNER_DECISION_BRIEF.md), [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md), [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md)

## 1. What exists today

| Area | State | Evidence |
|---|---|---|
| Phase 0 foundation | Complete / finalized 2026-12-24 | Requirements, research, architecture, governance, 20 ADR files (14 accepted, 6 proposed), owner approvals D-01/D-02/D-03/D-23 |
| Cargo workspace | **Created (M0)** — 10 library crates + 2 skeleton binaries | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` (1.95.0), `deny.toml`, `clippy.toml`; ADR-0001 layout |
| Application logic | **Wave 1A implemented subset** | `veyra-core`: domain IDs/identity/installation/profile/conversation/memory/permission/capability/selection types, ports, `VeyraError`, `ExportBundle`, deterministic fakes; `veyra-protocol`: v1 DTOs/events/SSE/errors/pairing shapes; `veyra-platform`: non-gated paths/OS info/secure random/secret-store trait/logging; `veyra-inference`: `RuntimeManager`, contract suite, testing-only mock; `veyra-storage`: provisional unfrozen SQLite schema v1/migrations/repositories/export/passphrase archive (plaintext at rest). Engine, hardware, models, host, client, CLI and UI remain skeletons |
| Architecture guard tests | Implemented (M0-04) | `crates/veyra-core/tests/architecture.rs` — engine→core only, client excludes host/storage/inference, models excludes hardware/inference, core no Veyra/heavy deps, no cycles, conditional `veyra-ffi` boundary, exact ADR-0001 member set, synthetic violation tests |
| CI / supply chain | **Run #1 passed (M0); run #2 failed; local Clippy remediation prepared** | `.github/workflows/ci.yml` (quality matrix, cargo-deny, dependency review, optional SQLCipher), `.github/workflows/release.yml` (CycloneDX SBOM), `.github/dependabot.yml`; actions pinned by full SHA; checkouts `persist-credentials: false`. Run #1 (`51626324679`) on `8ffe06c` succeeded (attempt 4; six executed jobs). Run #2 (`51824249881`) on `d3385aa` concluded `failure`: four Rust 1.100.1 quality jobs failed on Clippy, while Rust 1.95.0 and `Supply chain (cargo-deny)` passed. Local remediation (commit prepared, not pushed) passes fmt/Clippy/tests/docs/cargo-deny on Rust 1.100.1 and 1.95.0 — remote CI is NOT fixed until the owner pushes and the new run succeeds; see [CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md) |
| Licensing and notices | **M0 baseline + 2026-12-25 governance update** | `LICENSE` (Apache-2.0), `NOTICE`, `THIRD_PARTY_NOTICES.md`, verbatim `licenses/` texts, Cargo SPDX metadata (`Apache-2.0`), `deny.toml` allowlist + narrowly scoped `sqlcipher-src =421.0.0` exception (`blessing`/`WTFPL` only); SQLCipher not yet activated; see [SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md) |
| M0 completion report | Complete (2026-12-24; CI closure 2026-12-25) | `docs/reviews/PHASE_1_M0_COMPLETION_REPORT.md` — verdict **M0 COMPLETE**; `docs/reviews/PHASE_1_M0_CLOSURE_UPDATE.md` records verified remote CI results |
| Product/architecture/research docs | Complete (Phase 0 baseline; M0/Wave 1A updates applied) | PROJECT_BRIEF, PRODUCT_REQUIREMENTS, PRODUCT_SCOPE, NON_GOALS, ROADMAP, ARCHITECTURE, SYSTEM_COMPONENTS, RUST_WORKSPACE_DESIGN, INTERFACE_CONTRACTS, DATA_FLOW, STORAGE_DESIGN, research docs, THREAT_MODEL, RISK_REGISTER, ASSUMPTIONS, OPEN_DECISIONS, THIRD_PARTY_NOTICES |
| Wave 1A reports | Complete | [reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](../reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md); [reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](../reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md) (**WP-R1 COMPLETE**); [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](../reviews/PHASE_1_WP_R2_STORAGE_REPORT.md) (**WP-R2 COMPLETE** — M1-04/M1-05 complete; M1 not complete); [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md) (**local Clippy remediation; owner push/remote CI pending**); [reviews/SECURITY_OWNER_DECISION_BRIEF.md](../reviews/SECURITY_OWNER_DECISION_BRIEF.md); [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md) (**owner decisions recorded 2026-12-25**) |
| Wave 1A / M1 / M2 implementation | **Partial — Wave 1A in progress** | M1-01/02/03/07/08 implemented; **M1-04/M1-05 complete (WP-R2)** — schema v1 provisional/unfrozen, plaintext at rest, no `StorageCipher`/SQLCipher; **M1-06 partial (D-15 approved 2026-12-25; OS backends/fallback implementation pending)**; M2-01 complete (WP-R1), **M2 not complete**; S-1/S-3 complete, S-2 partial. No hardware probes, model-management pipeline, production runtime adapter, engine, host service, pairing, CLI commands or UI yet |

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
  discovery, pairing (S-2/D-06); ADR-0011 encryption at rest (**owner conditionally approved
  the Option A SQLCipher direction for D-07 on 2026-12-25, but the ADR remains Proposed and
  the mandatory conditions are outstanding**); ADR-0012 Tauri v2 desktop UI (D-08); ADR-0016
  model selection modes and onboarding workflow (D-17/D-18/D-20); ADR-0017 independent
  optional voice components (D-16/D-19).
- **M0 implementation decisions (recorded in `RUST_WORKSPACE_DESIGN.md`, not new ADRs):**
  P1-DEC-04 resolved — edition 2024, MSRV 1.95, `rust-toolchain.toml` 1.95.0, stable 1.100.1
  tested in CI, PATH guidance; dependency allowlist and supply-chain policy in `deny.toml`;
  explicit runner baseline mapping (Ubuntu 24.04 primary/22.04 best-effort, `windows-2025`
  proxy, `macos-15` arm64).

## 3. Decisions and remaining gates

**Approved 2026-12-24:** D-01 (Apache-2.0 core license, ADR-0013), D-02 (platform priorities, ADR-0014), D-03 (Phase 1 scope with conditions, ADR-0019), D-23 (waves 1A/1B, ADR-0019).

**Owner decisions recorded 2026-12-25** ([SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)):

- **D-15 — approved:** OS secure storage primary (Windows appropriate native secure storage,
  macOS Keychain, Linux Secret Service); fallback = versioned Argon2id + XChaCha20-Poly1305
  passphrase-wrapped key in owner-only file outside the database; pairing secrets remain
  memory-only; production storage fails closed with no approved key source; plaintext
  storage is not an ordinary production fallback; any development-only unencrypted mode
  must be explicitly configured and clearly separated from production builds. Implementation
  pending (M1-06/M6-02).
- **D-22 — approved:** no central escrow or undocumented recovery backdoors; host key
  mismatch fails closed; explicit local-admin reset creates a new key, HostId and SPKI;
  previously paired devices are revoked and must re-pair; optional user-controlled encrypted
  identity backup is a future capability; keep database encryption keys, host identity keys,
  device identity keys and backup encryption keys separate; distinguish data restoration from
  host identity restoration. Implementation pending (M6/M7).
- **D-07 — conditionally approved (NOT closed):** Option A SQLCipher Community Edition via
  `rusqlite` `bundled-sqlcipher`; XChaCha20-Poly1305 for future retained audio/attachments;
  existing `VYRARCH1` archive separate. Mandatory licensing/notice/`cargo-deny`/pin,
  key-check/hardening and Windows/macOS/M7 conditions remain; the D-15/D-22 decision
  prerequisite is satisfied 2026-12-25 (their implementation/tests remain pending); ADR-0011
  remains Proposed; schema v1 remains unfrozen; no encryption implementation exists.

**Open/conditional decisions and gates still shaping Phase 1:**

| ID | Decision | Owner | Needed by |
|---|---|---|---|
| D-04 | Runtime binary distribution | Owner + architect | M4 packaging / Phase 2 |
| D-05 | Accept ADR-0009 after spike S-1 | Owner | Before M4 |
| D-06 | Finalize transport/pairing crypto (S-2) | Architect | Before M6 pairing |
| D-07 | Encryption at rest — **conditionally approved Option A direction; NOT closed; mandatory conditions outstanding; ADR-0011 Proposed** | Owner + architect | **Before M1-04 schema v1 freeze** / M7 |
| D-09 | Memory scope per phase | Owner | Before M5-07 |
| D-18 | Estimator provisional constants | Architect + owner | Before M3-08 (Wave 1B) / Phase 2 |
| D-21 | Local-admin authentication mechanism | Architect + owner | Before M6-02 / M6-04 |
| D-08, D-10, D-12, D-13, D-14, D-16, D-17, D-19, D-20, D-24 | Phase 2/3/future gates | Owner + architect | Their respective phases (see OPEN_DECISIONS.md) |

D-15 and D-22 were approved on 2026-12-25 and are implementation gates, not open decisions;
their implementation/verification remains required at M1-06/M6/M7. Full list:
[OPEN_DECISIONS.md](../OPEN_DECISIONS.md). P1-DEC-04 is resolved (see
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
| `cargo deny check` | Passed at M0 (`advisories ok, bans ok, licenses ok, sources ok`) with cargo-deny 0.22.3; unused-allowance warnings only. **Predates the 2026-12-25 `deny.toml` `sqlcipher-src =421.0.0` license exception; must be re-run in CI.** |
| Architecture guard tests | Passed — real workspace obeys rules; synthetic violations (engine→storage, client→host/storage/inference, models→hardware/inference, core→Veyra/tokio, cycle, ffi→host, unknown/missing member) fail as expected |
| Workflow static validation | Passed — both YAML files parse; all 9 `uses:` entries pinned to 40-hex SHAs; no `*-latest` runners; no `--all-features` in default quality matrix; optional SQLCipher job manual-only |
| SBOM command | Passed locally — `cargo cyclonedx --format json` generated 12 CycloneDX JSON SBOMs (`apps/*/*.cdx.json`, `crates/*/*.cdx.json`; 26 components for `veyra-hostd`); generated files removed from the working tree |
| Cargo.lock | Present and not ignored; CI uses `--locked` |
| Remote CI (Ubuntu/Windows/macOS) | **Passed** — GitHub Actions `CI` run #1 (`51626324679`), run number 1, push to `main`, head `8ffe06c`, status `completed`, conclusion `success`, run attempt 4. Executed jobs: Quality ubuntu-24.04 Rust 1.100.1, Quality ubuntu-24.04 Rust 1.95.0, Quality ubuntu-22.04 Rust 1.100.1, Quality windows-2025 Rust 1.100.1, Quality macos-15 Rust 1.100.1, Supply chain (cargo-deny) — all `success`. Attempt 1 failed because the macOS job was cancelled; attempts 2–4 concluded `success`. Job logs/artifacts not downloaded (metadata verified only) |
| Dependency review / release SBOM workflow | **Skipped by design in push run #1** — dependency-review is PR-only; release SBOM requires a `v*` tag or manual dispatch (local SBOM command verified) |
| Windows/macOS native runtime evidence | **Not available** — M7 requirement. `windows-2025` is a Windows Server 2025 proxy, not Windows 11 verification; `macos-15` arm64 CI is not M7 native macOS evidence |

### Phase 1 Wave 1A (2026-12-25)

Environment: Linux x86_64 (Ubuntu 26.04.1), Rust 1.95.0 (pinned MSRV); `cargo-deny` unavailable locally (`no such command: deny`).

| Check | Result |
|---|---|
| WP-R1 (M2-01) | Complete (`aa8b489`): 135 workspace tests passed; fmt/clippy/rustdoc passed; independent code review no blockers; cargo-deny unavailable |
| WP-R2 — `cargo fmt --all -- --check` | Passed |
| WP-R2 — `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed (0 warnings) |
| WP-R2 — `cargo test --workspace --locked` | Passed — 193 tests, 0 failed (core 52+14 architecture guard; protocol 14+7; platform 25+5; inference 6+6+7; storage 57: 19 unit + conversations 8, export/backup 6, memory 3, migrations 12, models/profiles 3, operations 5, selection 1) |
| WP-R2 — `cargo test --workspace --locked --no-default-features` | Passed — 193 tests, 0 failed |
| WP-R2 — `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | Passed |
| WP-R2 — `cargo deny check` | **Not run** — cargo-deny not installed (`no such command: deny`); run in CI/supply-chain job |
| WP-R2 — independent reviews | Pre-implementation architecture + security reviews completed; post-implementation code review (no blocking issue; Medium/Low findings addressed) and security review (conditional PASS; Medium/Low findings addressed) completed; see [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](../reviews/PHASE_1_WP_R2_STORAGE_REPORT.md) §7–§8 |
| WP-R2 — Windows/macOS evidence | Not available (Linux only); remains M7 |

### CI Clippy remediation — Rust 1.100.1 (2026-12-25)

Environment: Linux x86_64 (Ubuntu 26.04.1); Rust 1.100.1 (`stable`, rustc `20ddd0171`, Clippy `0.1.100`) and Rust 1.95.0 (MSRV); cargo-deny 0.22.2. See [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md).

| Check | Result |
|---|---|
| Root cause | GitHub Actions run #2 (`51824249881`, head `d3385aa`) failed four Rust 1.100.1 quality jobs on Clippy `useless_borrows_in_formatting` (`crates/veyra-core/src/testing.rs:1422`, `format!("sha256/{}", &session.id)`); Rust 1.100.1 also flagged `assert_is_empty` in tests (27 sites flagged; one custom-message assertion converted for consistency). Rust 1.95.0 and `Supply chain (cargo-deny)` passed in that run |
| Fix | 13 Rust files: removed the redundant borrow and converted 28 empty assertions to equality/inequality assertions; no lint suppression, no Clippy/toolchain/CI/workflow changes, no Cargo.toml/Cargo.lock changes |
| Local verification — Rust 1.100.1 | `cargo fmt --all -- --check` passed; `cargo clippy --workspace --all-targets --locked -- -D warnings` passed (0 warnings); `cargo test --workspace --locked` passed (193 tests, 0 failed); `--no-default-features` passed (193, 0 failed); `cargo doc` with `-D warnings` passed; `cargo deny check` passed (`advisories ok, bans ok, licenses ok, sources ok`; expected informational warnings only) |
| Local verification — Rust 1.95.0 | fmt passed; Clippy passed (0 warnings); default and no-default-features tests passed (193 each, 0 failed); docs passed |
| Independent review | `code-reviewer` inline-diff review returned PASS after a prompt transcription false-positive was verified against the actual file and withdrawn; independent repo-access read-only child `bg-19-b01ca3ee` reproduced the 28 violations on `HEAD`, verified zero on the working tree, and returned **PASS** with no blocking/major findings (minor style nits accepted) |
| SQLCipher / D-07 preservation | `deny.toml` unchanged; exact-version `sqlcipher-src@421.0.0` exception intact; `blessing`/`WTFPL` remain non-global; SQLCipher inactive; D-07 conditionally approved but NOT closed; ADR-0011 Proposed; schema v1 unfrozen |
| Remote CI | **NOT fixed yet** — commit prepared locally but not pushed (owner handles pushes); run `51824249881` remains failed until owner pushes and a new `CI` run succeeds |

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
- Tooling used locally: `cargo-deny` 0.22.2 (CI-aligned, `~/.cargo/bin`), `cargo-cyclonedx`
  0.5.10 in `/tmp/opencode` (not project dependencies); `graphify` 0.9.115; git 2.53.0.
- Knowledge tooling: Obsidian vault config under `.obsidian/`; `.graphifyignore` present;
  no global configuration modified.

## 6. Next steps

1. **M0 is complete** — remote CI run #1 passed on all executed jobs; no M0 condition remains.
   Preserve the distinction: `windows-2025` CI is a Windows Server 2025 proxy, not Windows 11
   verification, and `macos-15` CI is not M7 native evidence.
2. **Wave 1A is in progress; WP-R1 and WP-R2 are complete; owner decisions recorded
   2026-12-25 (D-15/D-22 approved; D-07 conditionally approved, NOT closed).** **M1 and M2
   are not complete:** M1-06 implementation is pending (D-15 approved; OS backends/fallback
   not implemented); M2 still has S-2 partial and gated M4 adapters. The `veyra-storage`
   schema v1 is **provisional/unfrozen** and the live database is **plaintext at rest** — no
   real user data may be stored until D-07 mandatory conditions are closed and ADR-0011 is
   accepted; no `StorageCipher` implementation or SQLCipher dependency/feature exists.
3. **Recommended next implementation work package (not started; requires a separate
   authorized prompt): M1-06 secure-storage implementation under the approved D-15 policy**
   (OS `SecretStore` backends, capability reporting, versioned Argon2id + XChaCha20-Poly1305
   passphrase-wrapped owner-only file fallback, fail-closed behavior, tests). This defers
   (does not replace) the prior WP-R3 S-2 evidence recommendation; S-2 executed evidence
   remains required before M6/D-06/D-21. Before any SQLCipher/M7-01 activation, complete
   D-07 condition 7 (key-check/hardening design), activate/pin the dependency, run
   `cargo-deny` (local 0.22.2 check passes; remote CI verification still required), verify
   the resolved lockfile/default-feature graph do not include `sqlcipher-src 422.0.0`, and
   complete Windows/macOS builds plus M7-06 native evidence. Do not start Wave 1B/M4–M7.
   The pending Clippy remediation commit must be pushed by the owner and its CI run
   verified before claiming remote CI is fixed; this task does not authorize M1-06.
4. Remaining gates: D-07 conditionally approved but NOT closed — mandatory conditions +
   ADR-0011 acceptance before M1-04 schema v1 freeze / real user data / M7; D-05 before M4;
   D-06 + D-21 before M6; D-15/D-22 approved 2026-12-25 with implementation at M1-06/M6/M7;
   D-18 provisional constants before M3-08 (Wave 1B); D-09 before M5-07.
5. Wave 1B (M3) begins only after M2 and M1 schema freeze (D-07 conditions closed/ADR-0011
   accepted); M4 after S-1/D-05; M6 after S-2/D-06/D-21; M7 after D-07 conditions + security
   review; Phase 1 completion requires all gates, real Windows 11/macOS 14+ Apple Silicon
   evidence and exit criteria.
6. Phase 2 remains gated on Phase 1 exit criteria, D-08/D-10/D-12 and decisions D-16…D-20/D-24.
