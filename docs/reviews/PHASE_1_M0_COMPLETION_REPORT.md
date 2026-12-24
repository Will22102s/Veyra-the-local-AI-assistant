# Veyra — Phase 1 M0 Completion Report

- **Status:** **M0 COMPLETE** (2026-12-24; external CI closure 2026-12-25)
- **Date:** 2026-12-24 (external CI closure update 2026-12-25)
- **Prepared by:** Primary agent (Principal Rust Engineer / Implementation Lead)
- **Milestone:** Phase 1 M0 — Workspace, toolchain and quality gates
- **Related:** [PHASE_1_M0_CLOSURE_UPDATE.md](PHASE_1_M0_CLOSURE_UPDATE.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [reviews/PHASE_0_FINALIZATION_REPORT.md](PHASE_0_FINALIZATION_REPORT.md), [ADR-0001](../adr/ADR-0001-modular-monolith-workspace.md), [ADR-0013](../adr/ADR-0013-apache-2-core-license.md), [ADR-0014](../adr/ADR-0014-platform-priorities-and-minimum-targets.md), [ADR-0019](../adr/ADR-0019-phase1-scope-and-execution-waves.md), [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md)

# Verdict: M0 COMPLETE

M0 delivers the Phase 1 engineering foundation: a Cargo workspace with the ten library
crates and two binaries fixed by ADR-0001, a pinned MSRV/toolchain decision, shared lints
and profiles, a committed lockfile, core error/testing and platform logging scaffolds,
architecture guard tests that fail on dependency violations, `LICENSE`/`NOTICE`, a
license/supply-chain policy in `deny.toml`, pinned GitHub Actions and CI/SBOM workflows, and
updated verification commands in `AGENTS.md`. All local Linux checks passed on Rust 1.95.0
(MSRV) and 1.100.1 (current stable), and `cargo deny check` passed with cargo-deny 0.22.3
(and 0.22.2, matching the CI action).

**External CI closure (2026-12-25):** the owner confirmed all jobs in GitHub Actions workflow
run #1 for commit `8ffe06cc6c021ee54612cbc884917a4fbb32d87b` passed. Independently verified
via the GitHub API: `CI` run #1 (`51626324679`), push to `main`, head SHA `8ffe06c`,
`completed` / `success` at run attempt 4; all six executed jobs succeeded (Ubuntu 24.04 with
Rust 1.100.1 and 1.95.0, Ubuntu 22.04, Windows 2025, macOS 15, cargo-deny); dependency
review and the manual SQLCipher job were skipped by design for a push event. The former
remote-CI condition is **cleared**. See
[PHASE_1_M0_CLOSURE_UPDATE.md](PHASE_1_M0_CLOSURE_UPDATE.md) for the verified run metadata
and attempt history.

**Preserved distinctions:** `windows-2025` is a Windows Server 2025 proxy runner, **not**
Windows 11 desktop verification; `macos-15` is an arm64 runner matching the macOS 14+
baseline, **not** M7 native evidence. Real Windows 11 and macOS 14+ Apple Silicon evidence
remains an **M7** requirement (`P1-M7-06`). No platform capability claims are extended beyond
the CI test evidence.

No M1/M2 implementation, schema freeze, sidecar, GUI, downloader, voice pipeline, Quick
Invoke, Companions or distributed inference work was performed.

## 1. Executive summary

Phase 0 finalized Veyra's architecture and governance; M0 turns that blueprint into a
buildable, linted, testable workspace without starting M1 or M2 logic.

- **Delivered:** root `Cargo.toml`/`Cargo.lock`, `rust-toolchain.toml` (1.95.0), `deny.toml`,
  `clippy.toml`, `LICENSE` (Apache-2.0), `NOTICE`, `.gitattributes`; ten skeleton crates and
  two skeleton binaries; `veyra-core` `VeyraError` taxonomy skeleton and deterministic
  `FakeClock`/`FakeIdGenerator`; `veyra-platform` `logging::init_logging`; architecture guard
  tests with synthetic violation tests; `.github/workflows/ci.yml` and `release.yml`.
- **Local verification:** `cargo fmt`, `cargo clippy --workspace --all-targets --locked -- -D
  warnings`, `cargo test --workspace --locked` (24 tests), `cargo test --workspace --locked
  --no-default-features` (24 tests), `RUSTDOCFLAGS="-D warnings" cargo doc --workspace
  --no-deps --locked`, and `cargo deny check` all passed on Linux with Rust 1.95.0 and
  1.100.1 (where applicable).
- **Supply chain:** actions are pinned by full 40-hex commit SHA; CI uses least-privilege
  permissions; `deny.toml` enforces the license/advisory/source policy; dependency review
  and release SBOM workflows are defined; SBOM generation was verified locally.
- **Independent reviews:** A1 (architect, pre-implementation scope/architecture review), A2
  (code-reviewer, post-implementation review), and A3 (security-reviewer, supply-chain/CI/
  security review) were executed as real subagent sessions. See §6.
- **Remote CI closure (2026-12-25):** GitHub Actions `CI` run #1 on commit `8ffe06c`
  completed with conclusion `success` (run attempt 4); all six executed jobs passed, two
  skipped by design. The former remote-CI condition is cleared; see §7–§8 and the
  [closure update](PHASE_1_M0_CLOSURE_UPDATE.md).

## 2. M0 scope

Canonical scope: `docs/PHASE_1_BACKLOG.md` §M0 (`P1-M0-01`…`P1-M0-08`) and `P1-DEC-04`.
The milestone is the workspace/toolchain/quality-gate foundation only.

| Task | Delivered | Status |
|---|---|---|
| P1-M0-01 | Cargo workspace (`Cargo.toml`, `rust-toolchain.toml`, `deny.toml`) with ADR-0001 crates/binaries; MSRV 1.95 | Done (local Linux + remote CI builds on Ubuntu 24.04/22.04, Windows Server 2025 proxy, macOS 15 arm64; real Windows 11/macOS evidence remains M7) |
| P1-M0-02 | Shared lints (`unsafe_code = "deny"`, clippy all/pedantic, `unwrap_used`/`expect_used`/`panic`), profiles, committed `Cargo.lock`; fmt/clippy clean | Done |
| P1-M0-03 | CI workflow with explicit pinned runner labels, fmt, clippy, tests, `--no-default-features`, doc, cargo-deny; no `--all-features` in default matrix | **Done — remote CI run #1 (`51626324679`) success on all executed jobs** (Ubuntu 24.04/22.04, Windows 2025 proxy, macOS 15 arm64, MSRV, cargo-deny); dependency-review/SQLCipher skipped by design |
| P1-M0-04 | Architecture guard tests: engine→core only; client excludes host/storage/inference; models excludes hardware/inference; no cycles; conditional `veyra-ffi` boundary; exact member set; synthetic violations fail | Done |
| P1-M0-05 | Common scaffolding: `VeyraError` taxonomy skeleton, tracing/logging setup, clock/ID test fakes, `LICENSE`/`NOTICE`, documented skeleton crates | Done (M0 scaffold scope; see §10) |
| P1-M0-06 | MSRV/edition decision, per-OS build prerequisites, dependency shortlist versions, `cargo deny` license allowlist incl. TLS provider verification; `RUST_WORKSPACE_DESIGN.md` updated | Done |
| P1-M0-07 | Supply chain: Actions pinned by full SHA, dependency review, release SBOM workflow, cargo-deny/license checks, optional SQLCipher job with OpenSSL prerequisites, policy documented | Done — cargo-deny job passed in remote CI run #1; dependency-review is PR-only and release SBOM runs on tags/manual dispatch (not exercised by push run #1) |
| P1-M0-08 | Phase 1 Rust verification commands added to `AGENTS.md`; skeleton checks run | Done |
| P1-DEC-04 | Edition 2024, MSRV 1.95, `rust-toolchain.toml` 1.95.0, stable 1.100.1 in CI, PATH guidance | Resolved 2026-12-24 |

**Explicitly out of scope and not done:** M1 domain/ports/protocol/storage logic; M2 runtime
adapters/mock/contract suite; hardware probes; model import/estimator/selection; engine;
permissions/tools; host service; pairing/TLS; CLI commands; GUI; model downloader; voice
pipeline; Quick Invoke; Companions; distributed inference; schema v1 freeze; production
`llama.cpp` sidecar. Only `veyra-core`'s non-default `test-util` feature is declared at M0
(product features enter with consuming code); `sqlcipher` remains gated by S-3/D-07.

## 3. Implemented components

### 3.1 Workspace and toolchain

- `Cargo.toml`: virtual workspace, resolver 3, `members = ["crates/*", "apps/veyra-hostd",
  "apps/veyra-cli"]`; shared package metadata (`version = "0.1.0"`, `edition = "2024"`,
  `rust-version = "1.95"`, `license = "Apache-2.0"`, repository URL, `publish = false`);
  workspace dependencies `thiserror 2.0.24`, `tracing 0.1.45`, `tracing-subscriber 0.3.24`
  (`env-filter`), plus `veyra-platform` path dependency used by `veyra-hostd`; workspace
  lints and dev/release profiles.
- `rust-toolchain.toml`: channel `1.95.0`, minimal profile, `rustfmt` + `clippy`.
- `Cargo.lock`: committed; CI uses `--locked`.
- `clippy.toml`: test-only allowances for unwrap/expect/panic; production code keeps the
  workspace warnings.
- `deny.toml`: cargo-deny policy (licenses allowlist, advisories, bans/wildcards, crates.io
  sources); verified with cargo-deny 0.22.3 and 0.22.2.
- `LICENSE`: canonical Apache-2.0 text (202 lines; downloaded from apache.org, SHA-256
  `cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30`).
- `NOTICE`: project copyright/licence notice and third-party notice policy (no bundled
  third-party components at M0).
- `.gitattributes`: LF line endings by default, CRLF for Windows scripts.

### 3.2 Skeleton members (10 crates + 2 binaries)

| Member | Kind | M0 content | Current direct dependencies |
|---|---|---|---|
| `crates/veyra-core` | library | Crate docs; `error` (`VeyraError` 16-variant skeleton with `code()`/`retryable()` + tests); `testing` (`FakeClock`, `FakeIdGenerator` + tests; gated by `cfg(test)` or non-default `test-util` feature); `tests/architecture.rs` | `thiserror` |
| `crates/veyra-protocol` | library | Documented skeleton only (M1-03) | none |
| `crates/veyra-engine` | library | Documented skeleton only (M5) | none |
| `crates/veyra-inference` | library | Documented skeleton only (M2/M4; S-1 gate noted) | none |
| `crates/veyra-hardware` | library | Documented skeleton only (M3, Wave 1B) | none |
| `crates/veyra-models` | library | Documented skeleton only (M1/M3, Wave 1B; core-only boundary noted) | none |
| `crates/veyra-storage` | library | Documented skeleton only (M1-04/M1-05; schema-freeze gate noted) | none |
| `crates/veyra-platform` | library | Crate docs; `logging::init_logging` (stderr + `RUST_LOG`/`EnvFilter`, error type, tests) | `thiserror`, `tracing`, `tracing-subscriber` |
| `crates/veyra-host` | library | Documented skeleton only (M6; composition-root/loopback notes) | none |
| `crates/veyra-client` | library | Documented skeleton only (M6-08; forbidden-dependency notes) | none |
| `apps/veyra-hostd` | binary | Honest M0 skeleton entry point: initializes platform logging, prints not-implemented message, exits failure | `veyra-platform` |
| `apps/veyra-cli` (`veyra`) | binary | Honest M0 skeleton entry point: prints not-implemented message, exits failure | none |

All members inherit workspace metadata/lints (`[lints] workspace = true`). Skeleton crates do
not declare unused design dependency edges yet; Cargo 1.100 warns on unused dependencies and
workspace entries. The architecture guard permits the target graph when edges are added with
consuming code.

### 3.3 Core error taxonomy and test utilities

- `VeyraError` variants follow `ARCHITECTURE.md` §8: `Validation`, `NotFound`, `Conflict`,
  `PermissionDenied`, `Unauthenticated`, `RuntimeUnavailable`, `ModelIncompatible`,
  `ModelNotFound`, `ResourceExhausted`, `Cancelled`, `Timeout`, `Storage`, `Transport`,
  `Protocol`, `Unsupported`, `Internal`. Each maps to a stable wire code (`code()`) and an
  explicit `retryable()` policy; tests assert unique snake_case codes, retryability, and
  display. Marked as the M0 skeleton; payloads/structured details and protocol DTO mapping
  are completed in M1-01/M1-03.
- `FakeClock`: thread-safe deterministic time via `AtomicU64` milliseconds since epoch, with
  clamping of pre-epoch times and saturation at a platform-safe maximum
  (`9999-12-31T23:59:59.999Z`, below the Windows `FILETIME` range); `now()` cannot panic on
  overflow (A2 Medium 1 fixed).
- `FakeIdGenerator`: thread-safe sequential prefixed IDs for tests; documented as test-only
  (not UUIDs/production IDs). Canonical `Clock`/`IdGenerator` ports land in M1-02.
- The `testing` module is compiled only for unit tests (`cfg(test)`) or when a test crate
  explicitly enables the non-default `test-util` feature, so production builds cannot
  accidentally use deterministic time/IDs (A3 F-1).
- MSRV compatibility: avoided `AtomicU64::fetch_update` because Rust 1.100 deprecates it in
  favour of `try_update` (not available on 1.95); used a `compare_exchange_weak` CAS loop
  that compiles cleanly on both 1.95.0 and 1.100.1.

### 3.4 Platform logging scaffold

- `veyra_platform::logging::init_logging()` builds a `tracing_subscriber::fmt` subscriber
  writing to stderr with `EnvFilter` from `RUST_LOG` (default `info`) and installs it via
  `tracing::subscriber::set_global_default`; returns `LoggingError::InvalidFilter` or
  `LoggingError::AlreadyInitialized`; unit tests cover valid/invalid filters and display.
- No file appender, rotation, redaction layer or diagnostics bundle yet (M7-03); no message
  content or secrets are logged by the scaffold.

### 3.5 Architecture guard tests

`crates/veyra-core/tests/architecture.rs` reads workspace manifests directly (zero external
dependencies, no nested Cargo invocation) and exposes a pure rule checker:

- `veyra-core` has no Veyra dependencies and no heavy dependencies (`tokio`, `axum`, `hyper`,
  `reqwest`, `rusqlite`, `wgpu`, `sysinfo`).
- `veyra-engine` and `veyra-models` may depend only on `veyra-core`; `veyra-protocol`,
  `veyra-inference`, `veyra-hardware`, `veyra-storage`, `veyra-platform` may depend only on
  `veyra-core`.
- `veyra-client` may depend only on `veyra-protocol` and `veyra-platform` (never host,
  storage, inference, engine, hardware or models).
- `veyra-host` may compose the capability crates but not `veyra-client`; `veyra-hostd` may
  depend on host + platform; `veyra-cli` may depend on client and (only for the optional
  `host-admin` feature, M6-10) host; no other cli edges are allowed.
- Exact ADR-0001 member set (12 members); unknown members or missing members fail; root
  workspace `members` patterns are asserted (section-aware parsing, comment/multiline safe)
  and `[patch]`/`[replace]`/`[source]` override sections are rejected.
- No dependency cycles (DFS cycle detection).
- Conditional Phase 3 `veyra-ffi` boundary: if present, deps must be a subset of
  `{veyra-client, veyra-core, veyra-protocol}`; `veyra-ffi` is asserted absent in M0.
- Dependency renames via `package = "..."` (inline, table, dotted `.package`), standalone
  `package` continuation lines, and root `[workspace.dependencies]` aliases (inline and
  table forms, resolved recursively) are resolved to the real package name, so a renamed
  forbidden edge is still caught (A3 F-3/A2 Low 3).
- Synthetic tests prove failures for engine→storage, client→host/storage/inference,
  models→hardware/inference, core→Veyra/tokio, cycles, ffi→host, unknown/missing members,
  package aliases, root overrides and unexpected workspace members; manifest-parser tests
  cover target/dev/build/dotted dependency sections and dependency table headers.

### 3.6 CI, supply chain and release SBOM

`.github/workflows/ci.yml`:

- `quality` matrix: `ubuntu-24.04` (primary), `windows-2025` (Windows 11-compatible proxy),
  `macos-15` (arm64; macOS 14+ baseline), `ubuntu-24.04` with `1.95.0` (MSRV), and
  `ubuntu-22.04` best-effort (`continue-on-error: true`). Primary OS jobs use `1.100.1`.
  Runs rustup install using `"$RUSTUP_TOOLCHAIN"`, pinned `Swatinem/rust-cache`, fmt
  (primary Ubuntu), clippy `--locked -- -D warnings`, tests, `--no-default-features` tests,
  and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`. Uses
  `RUSTUP_TOOLCHAIN` to override the pinned `rust-toolchain.toml` for the matrix; checkouts
  use `persist-credentials: false`.
- `deny`: pinned `EmbarkStudios/cargo-deny-action` v2.1.5 with `arguments: --workspace`
  (overrides the action's default `--all-features`; default matrix never uses
  `--all-features`).
- `dependency-review`: pull-request only, pinned `actions/dependency-review-action` v5.0.1,
  `fail-on-severity: moderate`, job permissions `contents: read` + `pull-requests: read`;
  no checkout step (the action reads the PR diff via the API).
- `sqlcipher-optional`: `workflow_dispatch` only, `continue-on-error: true`, installs
  OpenSSL prerequisites (`pkg-config`, `libssl-dev`) and runs clippy `--all-features`;
  documented placeholder until `veyra-storage` defines `sqlcipher` after S-3/D-07.
- `.github/dependabot.yml`: weekly individual Cargo and GitHub Actions update PRs (A3 F-8;
  grouping removed after A2's policy-consistency note).

`.github/workflows/release.yml`: triggered by `v*` tags or manual dispatch; installs pinned
`cargo-cyclonedx` 0.5.10 with Rust 1.95.0, runs `cargo cyclonedx --format json`, and uploads
`apps/*/*.cdx.json` + `crates/*/*.cdx.json` via pinned `actions/upload-artifact` v7.0.2
(`if-no-files-found: error`). Workflow permissions: `contents: read`.

Pinned actions (full commit SHA): `actions/checkout` `3d3c42e5aac5ba805825da76410c181273ba90b1`
(v7.0.1), `Swatinem/rust-cache` `d1527c8f67ef9af357290475d4af4b0fab8f12e0` (v2.9.3),
`EmbarkStudios/cargo-deny-action` `bb119f768ea239e765aeaef5769558d4f21213aa` (v2.1.5),
`actions/dependency-review-action` `bbc44d14a204704ccc493733616cd1e93a0321ec` (v5.0.1),
`actions/upload-artifact` `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (v7.0.2).

## 4. Workspace and repository structure

```
Project_Veyra/
├── Cargo.toml / Cargo.lock / rust-toolchain.toml / deny.toml / clippy.toml
├── LICENSE / NOTICE / .gitattributes
├── .github/workflows/ci.yml / release.yml
├── crates/
│   ├── veyra-core/ (Cargo.toml, src/lib.rs, src/error.rs, src/testing.rs, tests/architecture.rs)
│   ├── veyra-protocol/ … veyra-client/ (Cargo.toml, src/lib.rs each; platform adds src/logging.rs)
├── apps/
│   ├── veyra-hostd/ (Cargo.toml, src/main.rs)
│   └── veyra-cli/ (Cargo.toml, src/main.rs; binary name `veyra`)
├── docs/ (canonical documentation / Obsidian vault; M0 report added)
├── AGENTS.md, opencode.json, .obsidian/, .graphifyignore
└── target/ (gitignored build output)
```

Member set is exactly the ADR-0001 ten crates + two binaries; no new crates (no
`veyra-ffi`, no test-kit crate, no xtask) were added. `target/` is gitignored; `Cargo.lock`
is tracked. The pre-existing `.opencode/agent-state/active-task.md` checkpoint (Phase 0
closure review) was preserved untouched; the M0 checkpoint is the separate gitignored file
`.opencode/agent-state/active-task-m0.md`.

## 5. Architecture decisions followed

- **ADR-0001 (modular monolith workspace):** exact crate/binary layout, dependency rules,
  no new crates, no microservices/plugin loading; guard tests enforce the rules.
- **ADR-0013 (Apache-2.0 core, owner D-01):** root `LICENSE`, Cargo SPDX metadata
  (`Apache-2.0`), `NOTICE`, dependency license checks via `deny.toml`; model weights remain
  under publisher licenses (no models bundled).
- **ADR-0014 (platform priorities, owner D-02):** CI baseline maps to Ubuntu 24.04 primary
  validation / Ubuntu 22.04 best-effort, Windows 11 x64 (Windows Server 2025 proxy runner),
  macOS 14+ Apple Silicon primary (`macos-15` arm64). The `macos-14` example label in the
  Phase 0 design sketch is no longer listed in current `actions/runner-images` labels as of
  2026-12-24; `macos-15` (arm64) satisfies the macOS 14+ baseline. `windows-2025` is not
  Windows 11 evidence; real-OS evidence remains M7.
- **ADR-0019 / D-03 / D-23 (scope and waves):** only M0 was implemented. No M1/M2 code,
  schema v1 freeze (S-3 + D-07 gate), production sidecar (S-1 + D-05 gate), GUI, downloader,
  voice pipeline, Quick Invoke, Companions or distributed inference.
- **ADR-0018:** Phase 1 contract subset preserved untouched; no contract implementation yet.
- **ADR-0006 / ADR-0011 / ADR-0007:** SQLite is the planned system of record but no schema or
  encryption code exists; `sqlcipher` feature is not declared; `unsafe_code = "deny"` and no
  placeholder security/auth/crypto implementations.
- **P1-DEC-04 (resolved by M0-06):** edition 2024, MSRV 1.95, pinned 1.95.0 toolchain,
  stable 1.100.1 tested, PATH guidance. No new ADR was required for routine toolchain/lint/
  CI decisions; they are recorded in `RUST_WORKSPACE_DESIGN.md`.
- **Dependency policy:** minimal M0 dependencies (`thiserror`, `tracing`,
  `tracing-subscriber`); versions/licenses/MSRV verified from crates.io on 2026-12-24;
  TLS provider license expressions verified and covered by the allowlist even though no TLS
  crate is added yet.

## 6. Subagent execution manifest

Runtime: OpenCode Rune 2.6.6 `subagent` tool (`agent`, `description`, `prompt`, `sessionID`);
parent session `ses_d57989420ffdZEUfmvdOwmUBJG`. All agents were read-only; no subagent
edited files or the checkpoint. Ledger is maintained in the gitignored M0 checkpoint
`.opencode/agent-state/active-task-m0.md`.

| Assignment | Agent | Session ID | Scope | Status |
|---|---|---|---|---|
| A1 | `architect` | `ses_d5736ccc4ffe0me8MShlTzX6Iz` | Independent pre-implementation M0 scope/architecture review (read-only) | COMPLETED |
| A2 | `code-reviewer` | `ses_d5726c748ffe1V96mH0rfSVnzV` | Independent post-implementation review of code/workspace/tests/CI (read-only) | COMPLETED |
| A3 | `security-reviewer` | `ses_d5726c740ffejULdLZAM5JQOkd` | Independent supply-chain/CI/security review (read-only) | COMPLETED |

### A1 — Independent M0 scope and architecture review (before implementation)

- **Objective:** assess M0 scope/acceptance criteria, ambiguities, contradictions, minimal
  design, dependencies, verification plan and risks against canonical docs.
- **Result:** 15 findings (F1–F15): CI unverifiable locally without credentials; runner
  baseline contradiction (`ubuntu-22.04`/`windows-2022`/`macos-14` vs owner-approved ADR-0014
  and current labels); P1-DEC-04 unresolved; M0-05 overlap with M1/M6/M7; `veyra-ffi` is
  Phase 3 only; pedantic/missing_docs/test-unwrap lint friction; cargo-deny not installed and
  TLS allowlist timing; cargo-machete vs unused skeleton edges; feature flags/SQLCipher job
  vacuous; MSRV toolchain not installed; license/NOTICE scope; documentation sync breadth;
  lockfile/`--locked`; dependency-review/SBOM unexecutable locally; repository URL
  placeholder. Recommended verdict at review time: **M0 COMPLETE WITH CONDITIONS** (the
  remote-CI condition was cleared by workflow run #1 on 2026-12-24/25; final verdict **M0
  COMPLETE**).
- **Reconciliation (main agent):** resolved P1-DEC-04; chose Ubuntu 24.04 primary + 22.04
  best-effort, `windows-2025` proxy, `macos-15` arm64; installed Rust 1.95.0 and cargo-deny
  0.22.3 locally to remove environment blockers; included minimal error/testing/logging
  scaffolds with M1/M7 deferrals documented; implemented architecture guard with synthetic
  violation tests and conditional ffi rule; added `clippy.toml` test allowances; wrote
  `deny.toml` for cargo-deny 0.22.x and verified with 0.22.3 and 0.22.2; declared only the
  non-default `test-util` feature (no product features);
  removed unused skeleton dependency edges to keep Cargo 1.100 warning-free; authored and
  statically validated CI/release workflows; updated all canonical docs.

### A2 — Independent implementation review (after implementation)

- **Objective:** review M0 implementation against P1-M0-01..08 and authoritative docs,
  checking correctness, scope discipline, architecture guard robustness, CI workflow
  validity, and over-scope.
- **Result:** no blocking defect; ready for **M0 COMPLETE WITH CONDITIONS** at review time
  (remote-CI condition since cleared; final verdict **M0 COMPLETE**). Findings:
  - **Medium 1:** `FakeClock::now()` could panic on Windows after saturating to
    `u64::MAX` milliseconds (beyond Windows `FILETIME` range); the doc claimed saturation
    without panicking.
  - **Medium 2:** architecture guard rejected the documented optional
    `veyra-cli -> veyra-host` `host-admin` edge (M6-10).
  - **Low 3:** residual architecture-parser alias forms (dotted `sneaky.package`,
    multi-line inline tables, `[workspace.dependencies.alias]` table, recursive aliases).
  - **Low 4:** root-manifest guard was substring-based and did not reject `[source]`
    overrides.
  - **Low 5:** documentation/policy consistency notes: `rate_limited` wire code not in the
    16-variant skeleton (documented M1 deferral), empty TLS bans list (no TLS deps yet),
    Dependabot grouping tension with "separate reviewable PRs".
  - **Verified by A2:** all P1-M0-01..08 addressed; scope discipline clean; 22 tests passed
    at its snapshot; workflow SHAs/runners/entrypoint argument order verified; SBOM command
    verified locally; skeleton binaries honest and fail-closed.
- **Reconciliation:**
  - **Fixed in M0:** Medium 1 — `FakeClock` now clamps to a platform-safe maximum
    (`9999-12-31T23:59:59.999Z`, `MAX_FAKE_MILLIS`) in `new`/`set`/`advance` and
    `now()` cannot overflow on Windows; added `fake_clock_saturates_without_panicking`
    test. Medium 2 — architecture guard now allows `veyra-cli -> veyra-host` (optional
    `host-admin` edge) while forbidding other cli edges; added `cli_may_use_client_and_optional_host_only`
    test. Low 3 — parser now handles dotted `.package` keys, standalone `package` lines,
    `[workspace.dependencies.alias]` tables and recursive alias resolution, with tests.
    Low 4 — root-manifest member parsing is section-aware (comments/multiline safe) and
    rejects `[source...]` overrides as well as `[patch]`/`[replace]`, with tests. Low 5 —
    Dependabot grouping removed (individual weekly PRs, aligned with policy); `rate_limited`
    and TLS bans remain documented M1/M6 follow-ups.
  - Final test count after fixes: 24 tests, 0 failed on Rust 1.95.0 and 1.100.1 (see §7).
  - A2's remaining unverified item of remote CI/Windows/macOS execution was closed by
    workflow run #1 on 2026-12-24/25 (see §7–§8 and
    [PHASE_1_M0_CLOSURE_UPDATE.md](PHASE_1_M0_CLOSURE_UPDATE.md)); actual Dependabot PR
    behavior remains a hosted-service follow-up (Dependabot update runs were observed in the
    repository's Actions list but are outside M0 acceptance).

### A3 — Independent security/supply-chain review (after implementation)

- **Objective:** review supply-chain controls, GitHub Actions security, code scaffolding
  security, and scope/gate compliance.
- **Result:** no High/Medium confirmed security defect; Low findings F-1…F-8 and hypotheses
  H-1…H-3:
  - F-1: `FakeClock`/`FakeIdGenerator` were public and always compiled (production misuse
    risk).
  - F-2: error payloads are free-form `String`s; no redaction/payload contract documented.
  - F-3: architecture guard parser could miss dependency `package = "..."` renames,
    `[patch]`/`[replace]`, or workspace dependency aliases.
  - F-4: workflow interpolated `${{ matrix.toolchain }}` directly in a `run` block.
  - F-5: release SBOM job installs a crates.io tool at release time and produces an
    unsigned artifact without a CI gate (non-blocking; binary release is future).
  - F-6: checkouts persisted credentials and dependency-review checked out source
    unnecessarily.
  - F-7: `deny.toml` bans list empty / `multiple-versions = warn`; TLS provider comments
    were not verifiable from the repo (no TLS crate in M0).
  - F-8: no Dependabot/Renovate configuration.
  - Hypotheses H-1 (action SHA↔tag mapping), H-2 (`cargo-deny-action` `arguments:
    --workspace` override), H-3 (deny.toml schema under cargo-deny 0.22.2) were verified by
    the main agent (see reconciliation).
  - Also confirmed: no runtime behavior beyond stderr logging and fail-closed skeleton
    binaries; no placeholder auth/crypto; no unsafe/network/fs/process APIs; scope/gates
    respected.
- **Reconciliation:**
  - **Fixed in M0:** F-1 — `veyra_core::testing` is now gated by
    `#[cfg(any(test, feature = "test-util"))]` with a non-default `test-util` feature;
    F-2 — error payload redaction contract documented in `error.rs` (wire mapping M1-03);
    F-3 — architecture guard now resolves `package = "..."` aliases and workspace dependency
    aliases, rejects `[patch]`/`[replace]` override sections, and asserts the root workspace
    member patterns, with new tests; F-4 — install step uses `"$RUSTUP_TOOLCHAIN"` (job env)
    instead of raw expression interpolation; F-6 — all checkouts set
    `persist-credentials: false` and the dependency-review job no longer checks out source;
    F-8 — added `.github/dependabot.yml` (weekly grouped Cargo and GitHub Actions updates).
  - **Documented / deferred:** F-5 — release SBOM workflow gating on CI and
    signing/provenance attestation are tracked for M7/binary release; F-7 — TLS/HTTP stack
    bans and license re-verification happen when the first TLS dependency lands (S-2/M6);
    deny.toml comment clarified; `multiple-versions = warn` retained per policy.
  - **Verified:** H-1 — action SHAs were resolved from GitHub via `git ls-remote`/API on
    2026-12-24 (checkout v7.0.1, rust-cache v2.9.3, cargo-deny-action v2.1.5,
    dependency-review-action v5.0.1, upload-artifact v7.0.2); H-2/H-3 — the action entrypoint
    passes `arguments` before `check` and cargo-deny 0.22.2 accepted
    `--log-level warn --manifest-path ./Cargo.toml --workspace check` with
    `advisories ok, bans ok, licenses ok, sources ok`; advisories check was also run locally
    with network (0.22.3) and passed.
  - A3's conditions were remote CI, action-SHA verification, report creation/link
    resolution, and committing `Cargo.lock`/root/CI files — all addressed; remote CI was
    verified by workflow run #1 (`51626324679`) and recorded in §7–§8 and
    [PHASE_1_M0_CLOSURE_UPDATE.md](PHASE_1_M0_CLOSURE_UPDATE.md).

## 7. Testing and verification results

All commands were run from `/home/rin9111/Documents/Project_Veyra` with
`export PATH="/tmp/opencode/bin:$HOME/.cargo/bin:$PATH"`; `cargo-deny` and `cargo-cyclonedx`
were local verification tools in `/tmp/opencode` (not project dependencies). Actual results
(2026-12-24):

| # | Command | Toolchain | Result |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | 1.95.0 and 1.100.1 | **Passed** (exit 0) |
| 2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 1.95.0 and 1.100.1 | **Passed** (exit 0, no warnings) |
| 3 | `cargo test --workspace --locked` | 1.95.0 and 1.100.1 | **Passed** — 24 tests, 0 failed (7 core unit: 3 error + 4 testing, 14 architecture guard, 3 platform logging; 9 crates/binaries have 0 tests as skeletons) |
| 4 | `cargo test --workspace --locked --no-default-features` | 1.95.0 and 1.100.1 | **Passed** — 24 tests, 0 failed |
| 5 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | 1.95.0 and 1.100.1 | **Passed** (exit 0) |
| 6 | `cargo deny check` / action-style `cargo-deny --workspace check` | cargo-deny 0.22.3 and 0.22.2 | **Passed** — `advisories ok, bans ok, licenses ok, sources ok` (unused-allowance warnings only) |
| 7 | Workflow static validation (PyYAML parse; SHA pin regex; runner labels; `--all-features` scan) | Python 3 | **Passed** — 2 YAML files parse; 9 `uses:` entries all 40-hex pinned; no `*-latest`; `--all-features` only in manual `sqlcipher-optional` job |
| 8 | `cargo cyclonedx --format json` (local SBOM command test) | cargo-cyclonedx 0.5.10 / Rust 1.95.0 | **Passed** — 12 SBOMs generated; `veyra-hostd` SBOM has 26 components; generated files deleted afterwards |
| 9 | `cargo metadata --format-version 1 --no-deps` | 1.95.0 | **Passed** — 12 packages, expected names/edition/MSRV/license |
| 10 | `cargo tree -p veyra-engine --edges normal,build,dev` | 1.100.1 | **Passed** — engine → core → thiserror only |
| 11 | `git check-ignore Cargo.lock` | git | **Not ignored** (lockfile tracked) |
| 12 | Documentation checks (required docs, relative links, wikilinks, ADR index, decisions, requirement definitions) | Python 3 | **Passed** — see §11/§13 (counts recorded after M0 report/Graphify) |
| 13 | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | 1.95.0 | **Passed** locally (optional SQLCipher job command; no product features yet, CI job remains manual-only placeholder) |
| 14 | `cargo check -p veyra-core --features test-util --locked` | 1.95.0 | **Passed** (non-default test-util feature compiles) |
| 15 | Remote GitHub Actions `CI` run #1 (`51626324679`) on commit `8ffe06c` — independently verified via GitHub API | Ubuntu 24.04 (1.100.1 + 1.95.0), Ubuntu 22.04, Windows 2025, macOS 15 | **Success** — run `completed` / `success` at attempt 4; six executed jobs succeeded (quality matrix + cargo-deny); dependency-review and manual SQLCipher skipped by design |
| 16 | Remote CI step-level metadata for executed jobs | same | **Success** — checkout, toolchain install, cache, clippy, test, no-default-features test, doc, cargo-deny, and formatting (primary Ubuntu) all succeeded; job logs/artifact contents not downloaded |

**Remote CI details (2026-12-25 verification):** workflow `CI` (id `467084343`), run number
1, run id `51626324679`, event `push`, branch `main`, head SHA
`8ffe06cc6c021ee54612cbc884917a4fbb32d87b`, created `2026-12-24T16:37:05Z`, updated
`2026-12-24T17:02:39Z`, conclusion `success`, run attempt 4. Attempt 1 concluded `failure`
because the `macos-15` job was cancelled (other executed jobs in that attempt succeeded);
attempts 2–4 concluded `success`. Job logs, step output text and artifact contents were not
downloaded; verification is limited to GitHub API run/job/step metadata. The owner-reported
"all jobs passed" and independently verified metadata agree on the final run outcome.

**Not executed / not applicable (not passes):**

- `dependency-review` job — skipped in run #1 by design (PR-only); requires a pull request.
- `release.yml` CycloneDX SBOM workflow — requires a `v*` tag or manual dispatch; local
  command and artifact globs were verified separately (§7 row 8).
- Real Windows 11 and macOS 14+ Apple Silicon native runtime evidence — not part of M0 CI;
  required in M7 (`P1-M7-06`). CI `windows-2025` (Windows Server 2025 proxy) and `macos-15`
  (arm64) build/test evidence do not replace native Windows 11/macOS evidence.
- No cross-compilation target checks were run (not required by M0; mobile checks are Phase 3).

## 8. Platform verification

| Platform | Baseline | M0 evidence | Status |
|---|---|---|---|
| Linux x64 | Ubuntu 24.04 primary validation; Ubuntu 22.04 where practical | Local Linux x86_64 Ubuntu **26.04.1** (kernel 7.0.0): build, fmt, clippy, tests (1.95.0 + 1.100.1), doc, cargo-deny all passed. **Remote CI run #1:** Ubuntu 24.04 (Rust 1.100.1 and 1.95.0) and Ubuntu 22.04 quality jobs all succeeded (fmt on primary Ubuntu, clippy, tests, no-default-features, doc). | **Verified locally (Ubuntu 26.04.1) and on remote CI (Ubuntu 24.04 primary + 22.04 best-effort)** |
| Windows x64 | Windows 11 x64 (priority 1) | **Remote CI run #1:** `windows-2025` quality job succeeded (checkout, Rust 1.100.1, clippy, tests, no-default-features, doc). `windows-2025` is a Windows Server 2025 x64 runner used as a Windows 11-compatible proxy — **not Windows 11 desktop verification**. | **CI verified on Windows Server 2025 proxy; native Windows 11 evidence remains M7** |
| macOS | macOS 14+ Apple Silicon primary; Intel best-effort | **Remote CI run #1:** `macos-15` quality job succeeded (arm64 macOS 15 runner matching the macOS 14+ baseline; checkout, Rust 1.100.1, clippy, tests, no-default-features, doc). `macos-14` label is no longer in current runner lists. | **CI verified on macOS 15 arm64; native macOS 14+ Apple Silicon evidence remains M7** |

Honest statement: `windows-2025` CI is a Windows Server 2025 proxy, not Windows 11
verification; `macos-15` CI is an arm64 runner, not M7 native macOS evidence. Real Windows 11
and macOS 14+ Apple Silicon evidence remains required in M7 (`P1-M7-06`). The local Ubuntu
26.04.1 host differs from the approved Ubuntu 24.04 validation baseline, which is now covered
by remote CI. No platform capability claims are extended beyond build/test evidence from M0
CI.

## 9. Security considerations

- **Unsafe code:** `unsafe_code = "deny"` workspace-wide; no `unsafe` code exists in M0. The
  documented policy allows only audited local `allow` with safety comments (and ADR if
  non-trivial).
- **Supply chain (T-44):** minimal dependencies (`thiserror`, `tracing`,
  `tracing-subscriber`), committed `Cargo.lock`, `--locked` CI, `deny.toml` advisory/license/
  ban/source policy, crates.io-only sources, wildcard denial, pinned Actions by full SHA,
  least-privilege workflow permissions, checkouts with `persist-credentials: false`, PR
  dependency review, release CycloneDX SBOM, and weekly individual Dependabot updates
  through the same gates. Local `cargo deny check` (0.22.3, with advisory DB) and the
  action-style cargo-deny 0.22.2 run both passed.
- **Licensing:** Apache-2.0 core (D-01/ADR-0013) with `LICENSE`/`NOTICE`; allowlist covers
  MIT/Apache-2.0/BSD/ISC/Zlib/Unicode-3.0/CC0-1.0; GPL/AGPL/LGPL excluded by allowlist;
  MPL-2.0 requires a reviewed per-crate exception; TLS provider expressions verified
  (rustls/ring/aws-lc-rs) though no TLS crate is added yet; model weights remain publisher-
  licensed and none are bundled.
- **Code scaffolding:** error messages are caller-provided strings with a documented payload
  contract (identifiers/static reasons only; never prompts, content, secrets or user-data
  paths; redaction layer M7-03); deterministic test fakes are gated behind `cfg(test)` or
  the non-default `test-util` feature; logging writes to stderr only and does not log
  request/message content; binaries fail closed with an explicit not-implemented message
  rather than pretending to run; no authentication, pairing, encryption, sidecar, network
  listener or telemetry exists in M0; no placeholder security functionality.
- **Workflow safety:** no secrets interpolation in `run:` blocks; matrix values are static;
  `pull_request` dependency-review job has read-only permissions; release SBOM job has
  `contents: read`; optional SQLCipher job is manual-only and `continue-on-error`; no
  `--all-features` in default matrix (SQLCipher/OpenSSL gated by S-3/D-07).
- **Gates preserved:** no schema v1 freeze before S-3/D-07; no production llama.cpp sidecar
  before S-1; no M1/M2 implementation. Security review of Phase 1 trust boundaries remains
  M7-05; D-15/D-21 remain open for M1-06/M6.
- **Residual/local limitations:** same-user malware is out of scope (T-40/T-59); GitHub-
  hosted runner labels are not byte-immutable; `cargo-deny` unused-allowance warnings are
  informational; `cargo-deny` local 0.22.3 vs CI action 0.22.2 both verified against
  `deny.toml`.

## 10. Known limitations

- **Remote CI is verified; native OS evidence is not.** GitHub Actions `CI` run #1 on
  commit `8ffe06c` completed `success` (attempt 4; six executed jobs succeeded, two skipped
  by design). `windows-2025` is a Windows Server 2025 proxy, not Windows 11 verification;
  `macos-15` arm64 CI is not M7 native evidence. Real Windows 11 and macOS 14+ Apple Silicon
  evidence remains required in M7 (`P1-M7-06`). The local host is Ubuntu 26.04.1; remote CI
  covers the Ubuntu 24.04 primary and Ubuntu 22.04 best-effort baselines.
- **M0-05 is scaffolding scope:** full domain types/ports (`VeyraError` payloads, `Clock`/
  `IdGenerator` canonical ports, in-memory stores/fakes) land in M1-01/M1-02; logging file
  appender/rotation/redaction/diagnostics are M7-03; host startup/tracing wiring is M6-09.
- **Only the `test-util` feature at M0:** `veyra-core`'s non-default `test-util` gates the
  test fakes; `llamacpp`, `openai-compat`, `mock`, `huggingface`, `keychain`, `sqlcipher`
  are not declared yet; `--no-default-features` passes on the skeleton. The optional SQLCipher
  job is a documented placeholder until D-07/S-3.
- **Skeleton crates declare no unused dependency edges:** Cargo 1.100 warns on unused
  dependencies/workspace entries; the guard test allows the target graph and is proven by
  synthetic violations. `cargo-machete` is deferred to M1.
- **Architecture guard parser:** a focused TOML scanner for member manifests (supports
  dependency sections, target sections, dotted keys and dependency table headers), not a
  general TOML parser; adequate for current manifests and tested, but future complex manifest
  syntax should be revisited or moved to `cargo metadata`.
- **Tooling used locally lives outside the repo:** `cargo-deny` 0.22.3 and `cargo-cyclonedx`
  0.5.10 in `/tmp/opencode`; not project dependencies; no global OpenCode config or Python
  Desktop Release Auditor changes.
- **Workflows not exercised by push run #1:** `dependency-review` is PR-only and the
  `release.yml` SBOM workflow requires a `v*` tag or manual dispatch; local command/SBOM
  generation and YAML/pin validation were performed. Release SBOM signing/provenance and
  gating on a successful CI run are tracked follow-ups for binary release (M7); the SBOM job
  currently uploads an unsigned artifact.
- **TLS/HTTP bans and license re-verification:** `deny.toml` has no TLS/HTTP stack bans yet
  because none is a dependency; add them and re-run license checks when the first provider
  is introduced (S-2/M6). TLS provider license expressions were verified from crates.io API
  metadata on 2026-12-24, not from fetched crate contents.
- **cargo-deny warnings:** unused license allowances (`BSD-2-Clause`, `BSD-3-Clause`, `ISC`,
  `Zlib`, `Unicode-3.0`, `CC0-1.0` etc.) produce warnings (not failures) at M0 because no
  dependency currently uses them; expected until M1+ dependencies land.
- **No cross-compilation/mobile checks** (not M0 scope).
- **Wire-code/taxonomy follow-ups:** `rate_limited` (and the model-selection/installation
  codes in `INTERFACE_CONTRACTS.md` §5.4) are not in the 16-variant `VeyraError` skeleton;
  M1-01/M1-03 must reconcile the taxonomy and whether `code()` remains in `veyra-core` or
  moves to `veyra-protocol` (A2 Low 5).
- **No M1+ functionality:** the binaries intentionally exit failure with a skeleton message;
  they are not runnable host/CLI services.

## 11. Documentation updates

- **Created:** `docs/reviews/PHASE_1_M0_COMPLETION_REPORT.md`; `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain.toml`, `deny.toml`, `clippy.toml`, `LICENSE`, `NOTICE`, `.gitattributes`;
  `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.github/dependabot.yml`;
  ten crate manifests/sources and two app manifests/sources;
  `crates/veyra-core/tests/architecture.rs`.
- **Updated canonical docs:** `docs/RUST_WORKSPACE_DESIGN.md` (actual layout, manifest/lint/
  toolchain decisions, dependency shortlist with verified versions/licenses/MSRV, supply-
  chain policy, CI matrix/runner mapping, prerequisites, P1-DEC-04 resolved);
  `docs/PHASE_1_BACKLOG.md` (M0 status, P1-DEC-04 resolution, report link);
  `docs/status/CURRENT_STATUS.md` (M0 state, verification results, environment, next steps);
  `docs/agent-context.md` (resume snapshot, workspace/authorization, next action);
  `docs/Home.md` (M0 report link and current status); `docs/ROADMAP.md` (Phase 1 status);
  `docs/ENGINEERING_CONVENTIONS.md` (verification commands and architecture enforcement);
  `AGENTS.md` (current phase, doc map, Phase 1 verification commands, status, environment).
- **Preserved:** all Phase 0 docs/history and accepted ADRs unchanged except the status/
  roadmap/backlog updates above; no new ADR required; no accepted decision contradicted; no
  unresolved decision silently resolved. `docs/OPEN_DECISIONS.md` unchanged (D-04…D-22,
  D-24 remain open); P1-DEC-04 is an architect backlog item recorded as resolved in
  `PHASE_1_BACKLOG.md`/`RUST_WORKSPACE_DESIGN.md`.
- **Obsidian:** new report linked from `docs/Home.md`; wikilinks/relative links validated.
- **External CI closure update (2026-12-25):** created `docs/reviews/PHASE_1_M0_CLOSURE_UPDATE.md`
  and updated this report, `CURRENT_STATUS.md`, `PHASE_1_BACKLOG.md`, `agent-context.md`,
  `AGENTS.md`, `Home.md`, and `ROADMAP.md` to record remote CI run #1 success and the
  verdict change to **M0 COMPLETE**; all milestone gates preserved.

## 12. Git commit information

- Base commit: `705db0864a8b9bc43884eee7d7754d439acd99c3` (`docs: finalize Phase 0 and
  record owner approvals`). Prior commits `97c5152`, `408ed9b`, `bddd061` are preserved.
- M0 implementation commit (verified by CI): **`8ffe06cc6c021ee54612cbc884917a4fbb32d87b`**
  — `chore(m0): establish Phase 1 M0 workspace and quality gates`; it is on remote `main`
  (`HEAD` verified at 2026-12-25).
- External CI closure documentation commit: created after this report with the documentation
  changes only; exact hash reported in the final response and available via `git log -1`.
- Local GitHub push credentials remain unavailable; the M0 commit is already on remote `main`
  and the closure documentation commit remains local with no authentication workaround.

## 13. Graphify and Obsidian synchronization

- **Graphify local graph:** refreshed after M0 closure documentation updates — **966 nodes /
  1391 edges**; output in gitignored `graphify-out/`; follow-up query resolved the M0 closure
  update, completion report, `Verdict: M0 COMPLETE`, `VeyraError` and the M0 backlog section.
- **Graphify MCP memory:** repository `Will22102s/Veyra-the-local-AI-assistant` (ID
  `02d91c47-635a-456a-8b63-a5f2cdc963dd`) connected/queryable; M0 milestone and closure notes
  saved with `remember` (publication_policy review_required; pending review).
- **Obsidian:** canonical notes updated (`Home.md`, `agent-context.md`,
  `status/CURRENT_STATUS.md`, `RUST_WORKSPACE_DESIGN.md`, `PHASE_1_BACKLOG.md`,
  `ROADMAP.md`, `ENGINEERING_CONVENTIONS.md`, `AGENTS.md`, M0 report, M0 closure update);
  relative links and wikilinks validated; vault configuration preserved; no generated
  Graphify output copied into `docs/`.
- **Global configuration:** unchanged; Python Desktop Release Auditor untouched.

## 14. Remaining dependencies

- **M0 external CI closure:** complete — GitHub Actions `CI` run #1 on commit `8ffe06c`
  completed `success` (attempt 4; six executed jobs succeeded, two skipped by design). No M0
  condition remains.
- **Next recommended milestone:** **M1 core** (domain, protocol and storage skeleton) plus
  **M2** runtime abstraction/mock/contract suite, both authorized under Wave 1A. Schedule
  **S-3 (encryption at rest)** first because **M1-04 schema v1 must not be frozen before
  S-3 + D-07**; run **S-1** and **S-2** alongside suitable M1/M2 work.
- **Authorization unchanged:** M1 core, M2 and spikes S-1/S-2/S-3 remain authorized to begin
  according to their existing dependencies; **Wave 1B/M3 is not yet authorized** until M2 +
  M1 schema freeze (S-3/D-07) and D-18 provisional constants.
- **Prerequisites/gates unchanged:** S-1 + D-05 before M4 (+ D-04 packaging); S-2 + D-06 +
  D-21 before M6; D-15 before M1-06/M6-02; D-09 before M5-07; D-18 provisional constants
  before M3-08 (Wave 1B); D-22 at S-2/M6/M7. M4–M7 and Phase 1 completion remain gated;
  real Windows 11 and macOS 14+ Apple Silicon evidence remains required in M7.
- **No M1/M2 implementation was started.** Read [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md),
  [PHASE_0_READINESS.md](../PHASE_0_READINESS.md) §5 and
  [ENGINEERING_CONVENTIONS.md](../ENGINEERING_CONVENTIONS.md) before writing code.
