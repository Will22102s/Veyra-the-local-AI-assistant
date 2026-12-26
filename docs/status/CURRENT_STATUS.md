# Veyra — Current Status

- **Last updated:** 2026-12-26
- **Phase:** Phase 1 in progress — **M0 COMPLETE** (2026-12-24; external CI closure 2026-12-25); **owner decisions recorded 2026-12-25: D-15 approved, D-22 approved, D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed)**; **Wave 1A in progress:** M1 core/protocol/selection interfaces complete, **M1-04/M1-05 provisional storage baseline COMPLETE (WP-R2)** with schema v1 **provisional/unfrozen** and plaintext at rest (D-07 conditionally approved but not closed; no encryption implementation), **M1-06 complete with conditions (2026-12-25)** — OS secure-storage adapters, explicit D-15 wrapped fallback, fail-closed selection, capability reporting and tests implemented; Windows file fallback ACL hardening, macOS extended ACL checks and native Windows/macOS keychain evidence remain conditions; **M2-01 complete (WP-R1)**, M2 partial; **S-1/S-3 spike reports complete; S-2/WP-R3B investigation COMPLETE (2026-12-26) — CONDITIONAL GO** (isolated 55/55 harness tests + 38/38 independent Python reference checks; host-first confirmation retained/offline-enumeration hypothesis retracted; **ADR-0010 remains Proposed; D-06 and D-21 remain OPEN**; conditions include spake2 RUSTSEC-2026-0620/provider/schema/contract/native evidence — no pairing implementation). Wave 1B/M3, gated milestones M4–M7 and Phase 1 completion not authorized.
- **CI remediation:** GitHub Actions run #2 (`51824249881`, head `d3385aa`) failed four Rust 1.100.1 Clippy quality jobs; remediation commit `4c5bd3d` was pushed by the owner and remote CI was verified successful (owner-confirmed; see [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md)). The M1-06 commit is not yet pushed; remote CI for M1-06 is pending. WP-R3B documentation/fixture commit is local and not pushed; remote CI pending.
- **Related:** [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [reviews/PHASE_0_FINALIZATION_REPORT.md](../reviews/PHASE_0_FINALIZATION_REPORT.md), [reviews/PHASE_1_M0_COMPLETION_REPORT.md](../reviews/PHASE_1_M0_COMPLETION_REPORT.md), [reviews/PHASE_1_M0_CLOSURE_UPDATE.md](../reviews/PHASE_1_M0_CLOSURE_UPDATE.md), [reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](../reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md), [reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](../reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md), [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](../reviews/PHASE_1_WP_R2_STORAGE_REPORT.md), [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md), [reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md](../reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md), [reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](../reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md), [reviews/fixtures/WP_R3B_S2_TEST_RESULTS.json](../reviews/fixtures/WP_R3B_S2_TEST_RESULTS.json), [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md), [reviews/SECURITY_OWNER_DECISION_BRIEF.md](../reviews/SECURITY_OWNER_DECISION_BRIEF.md), [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md), [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md)

## 1. What exists today

| Area | State | Evidence |
|---|---|---|
| Phase 0 foundation | Complete / finalized 2026-12-24 | Requirements, research, architecture, governance, 20 ADR files (14 accepted, 6 proposed), owner approvals D-01/D-02/D-03/D-23 |
| Cargo workspace | **Created (M0)** — 10 library crates + 2 skeleton binaries | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` (1.95.0), `deny.toml`, `clippy.toml`; ADR-0001 layout |
| Application logic | **Wave 1A implemented subset** | `veyra-core`: domain IDs/identity/installation/profile/conversation/memory/permission/capability/selection types, ports, `VeyraError`, `ExportBundle`, deterministic fakes; `veyra-protocol`: v1 DTOs/events/SSE/errors/pairing shapes; `veyra-platform`: paths/OS info/secure random/capability reporting/logging plus `OsKeychainSecretStore` (Windows Credential Manager, macOS Keychain, Linux Secret Service), explicit `FileFallbackSecretStore` (D-15; Linux/macOS; Windows fail-closed condition), fail-closed selection and tests; `veyra-inference`: `RuntimeManager`, contract suite, testing-only mock; `veyra-storage`: provisional unfrozen SQLite schema v1/migrations/repositories/export/passphrase archive (plaintext at rest). Engine, hardware, models, host, client, CLI and UI remain skeletons |
| Architecture guard tests | Implemented (M0-04) | `crates/veyra-core/tests/architecture.rs` — engine→core only, client excludes host/storage/inference, models excludes hardware/inference, core no Veyra/heavy deps, no cycles, conditional `veyra-ffi` boundary, exact ADR-0001 member set, synthetic violation tests |
| CI / supply chain | **Run #1 passed (M0); run #2 Clippy failures remediated; remote CI verified successful (owner-confirmed); M1-06 commit pending push** | `.github/workflows/ci.yml` (quality matrix, cargo-deny, dependency review, optional SQLCipher), `.github/workflows/release.yml` (CycloneDX SBOM), `.github/dependabot.yml`; actions pinned by full SHA; checkouts `persist-credentials: false`. Run #1 (`51626324679`) on `8ffe06c` succeeded (attempt 4; six executed jobs). Run #2 (`51824249881`) on `d3385aa` concluded `failure`: four Rust 1.100.1 quality jobs failed on Clippy. Remediation commit `4c5bd3d` was pushed by the owner; remote CI was verified successful (owner-confirmed); see [CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md). M1-06 local verification passes on Rust 1.100.1 and 1.95.0; its commit is not yet pushed and remote CI for M1-06 is not yet verified |
| Licensing and notices | **M0 baseline + 2026-12-25 governance/M1-06 update** | `LICENSE` (Apache-2.0), `NOTICE`, `THIRD_PARTY_NOTICES.md`, verbatim `licenses/` texts including M1-06 keyring-rs/rustix notices with SHA-256 provenance, Cargo SPDX metadata (`Apache-2.0`), `deny.toml` allowlist + narrowly scoped `sqlcipher-src =421.0.0` exception (`blessing`/`WTFPL` only); M1-06 adds 71 locked packages, all allowlist-compatible, no new deny exception; local `cargo deny check` passed; SQLCipher not yet activated; see [SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md) and [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md) |
| M0 completion report | Complete (2026-12-24; CI closure 2026-12-25) | `docs/reviews/PHASE_1_M0_COMPLETION_REPORT.md` — verdict **M0 COMPLETE**; `docs/reviews/PHASE_1_M0_CLOSURE_UPDATE.md` records verified remote CI results |
| Product/architecture/research docs | Complete (Phase 0 baseline; M0/Wave 1A updates applied) | PROJECT_BRIEF, PRODUCT_REQUIREMENTS, PRODUCT_SCOPE, NON_GOALS, ROADMAP, ARCHITECTURE, SYSTEM_COMPONENTS, RUST_WORKSPACE_DESIGN, INTERFACE_CONTRACTS, DATA_FLOW, STORAGE_DESIGN, research docs, THREAT_MODEL, RISK_REGISTER, ASSUMPTIONS, OPEN_DECISIONS, THIRD_PARTY_NOTICES |
| Wave 1A reports | Complete | [reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](../reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md); [reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](../reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md) (**WP-R1 COMPLETE**); [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](../reviews/PHASE_1_WP_R2_STORAGE_REPORT.md) (**WP-R2 COMPLETE** — M1-04/M1-05 complete; M1 not complete); [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md) (**M1-06 COMPLETE WITH CONDITIONS** — OS keyring/fallback implementation, tests, dependency/licensing records; Windows ACL/macOS ACL/native evidence/M6-02 UX conditions); [reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md](../reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md) + [reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](../reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md) (**S-2/WP-R3B COMPLETE WITH CONDITIONS — CONDITIONAL GO**; 55/55 harness + 38/38 independent reference; fixture JSON; adversarial A1/A2/A3 reviews; no production code; conditions listed); [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md) (**remote CI verified successful, owner-confirmed**); [reviews/SECURITY_OWNER_DECISION_BRIEF.md](../reviews/SECURITY_OWNER_DECISION_BRIEF.md); [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md) (**owner decisions recorded 2026-12-25**) |
| Wave 1A / M1 / M2 implementation | **Partial — Wave 1A in progress** | M1-01/02/03/07/08 implemented; **M1-04/M1-05 complete (WP-R2)** — schema v1 provisional/unfrozen, plaintext at rest, no `StorageCipher`/SQLCipher; **M1-06 complete with conditions (2026-12-25)** — Windows Credential Manager/macOS Keychain/Linux Secret Service adapters, explicit wrapped fallback (Linux/macOS; Windows file fallback fail-closed pending ACL hardening), fail-closed selection, capability reporting and tests; macOS extended ACL check/native Windows/macOS keychain evidence remain conditions; M2-01 complete (WP-R1), **M2 not complete**; S-1/S-3 complete, **S-2/WP-R3B complete (CONDITIONAL GO, 2026-12-26; D-06/D-21 open; ADR-0010 Proposed; isolated harness/Python reference evidence; PAKE advisory/provider/schema/contract/native conditions; pairing NOT implemented)**. No hardware probes, model-management pipeline, production runtime adapter, engine, host service, pairing, CLI commands or UI yet |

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

- **D-15 — approved; M1-06 storage implementation complete with conditions 2026-12-25:**
  OS secure storage primary (Windows Credential Manager local persistence, macOS login
  Keychain, Linux Secret Service with UTF-8 hex encoding); fallback = explicit
  `VYRSMET1`/`VYRKEY01` Argon2id + XChaCha20-Poly1305 wrapped files in an owner-only
  directory outside the database (Linux/macOS); pairing secrets remain memory-only;
  production storage fails closed with no approved key source; no plaintext/development
  unencrypted mode exists. Conditions: Windows file fallback disabled/fail-closed pending
  ACL/reparse-point hardening; macOS extended ACL checks and native Windows/macOS keychain
  evidence remain; M6-02 owns unlock/strength UX. See
  [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md).
- **D-22 — approved:** no central escrow or undocumented recovery backdoors; host key
  mismatch fails closed; explicit local-admin reset creates a new key, HostId and SPKI;
  previously paired devices are revoked and must re-pair; optional user-controlled encrypted
  identity backup is a future capability; keep database encryption keys, host identity keys,
  device identity keys and backup encryption keys separate; distinguish data restoration from
  host identity restoration. M1-06 supplies the secret-storage foundation (distinct keys/store
  ID/AAD binding; secret-store directory outside exports/backups); reset/re-repair/recovery
  implementation remains pending (M6/M7).
- **D-07 — conditionally approved (NOT closed):** Option A SQLCipher Community Edition via
  `rusqlite` `bundled-sqlcipher`; XChaCha20-Poly1305 for future retained audio/attachments;
  existing `VYRARCH1` archive separate. Mandatory licensing/notice/`cargo-deny`/pin,
  key-check/hardening and Windows/macOS/M7 conditions remain; the D-15/D-22 decision
  prerequisite is satisfied 2026-12-25 and M1-06 D-15 secret-storage implementation is
  complete with conditions (D-22 remains M6/M7); ADR-0011 remains Proposed; schema v1
  remains unfrozen; no encryption implementation exists; SQLCipher is inactive.

**Open/conditional decisions and gates still shaping Phase 1:**

| ID | Decision | Owner | Needed by |
|---|---|---|---|
| D-04 | Runtime binary distribution | Owner + architect | M4 packaging / Phase 2 |
| D-05 | Accept ADR-0009 after spike S-1 | Owner | Before M4 |
| D-06 | Finalize transport/pairing crypto — **WP-R3B COMPLETE investigation/CONDITIONAL GO; D-06 OPEN; ADR-0010 Proposed; PAKE advisory/provider/schema/contract/native conditions** | Architect | Before M6 pairing |
| D-07 | Encryption at rest — **conditionally approved Option A direction; NOT closed; mandatory conditions outstanding; ADR-0011 Proposed** | Owner + architect | **Before M1-04 schema v1 freeze** / M7 |
| D-09 | Memory scope per phase | Owner | Before M5-07 |
| D-18 | Estimator provisional constants | Architect + owner | Before M3-08 (Wave 1B) / Phase 2 |
| D-21 | Local-admin authentication mechanism — **OPEN; WP-R3B findings (host pinning before token, UDS/named-pipe squatting/ACL, reset bootstrap/lifecycle) recorded; loopback alone rejected** | Architect + owner | Before M6-02 / M6-04 |
| D-08, D-10, D-12, D-13, D-14, D-16, D-17, D-19, D-20, D-24 | Phase 2/3/future gates | Owner + architect | Their respective phases (see OPEN_DECISIONS.md) |

D-15 and D-22 were approved on 2026-12-25 and are implementation gates, not open decisions;
M1-06 D-15 storage implementation is complete with conditions; D-15 M6-02 UX/conditions,
D-22 reset/recovery and M6/M7 evidence remain required. Full list:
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
| Remote CI | **Verified successful (owner-confirmed)** after owner pushed remediation commit `4c5bd3d`; the historical failed run `51824249881` is superseded. M1-06 commit is separate and not yet pushed; M1-06 remote CI remains unverified |

### Phase 1 M1-06 Platform Secret Storage (2026-12-25)

Environment: Linux x86_64 (Ubuntu 26.04.1), Rust 1.95.0 (MSRV) and Rust 1.100.1 (stable,
`20ddd0171`), cargo-deny 0.22.2, GNOME Keyring/Secret Service reachable via session D-Bus
(`/run/user/1000/bus`). Cross-target compile-only checks used installed
`x86_64-pc-windows-msvc` and `aarch64-apple-darwin` std targets. See
[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md).

| Check | Result |
|---|---|
| Implementation | `OsKeychainSecretStore` (Windows Credential Manager `persistence=local` + `/` delimiter, macOS login Keychain, Linux Secret Service UTF-8 `veyra-hex-v1:` encoding; `keyring-core` + native store crates behind default-on `keychain` feature); explicit `FileFallbackSecretStore` (`VYRSMET1` metadata wrapping random store ID/master key with Argon2id 64 MiB/t3/p1/v0x13 + `VYRKEY01` per-key XChaCha20-Poly1305 envelope with random DEK/nonces and domain/store/key/header AAD; SHA-256-hashed filenames; owner-only `0700`/`0600`; rustix dirfd `openat`/`O_NOFOLLOW`/`O_NONBLOCK`; no-clobber `linkat` metadata; atomic `renameat`; symlink/FIFO/directory/huge-file rejection); `SecretPassphrase` opaque/redacted/zeroized; `select_platform_secret_store` fail-closed selection; capability projection (`detect`/`detect_with_secret_capability`/`detect_for_secret_store`); `Paths::secret_fallback_dir` under state outside SQLite data |
| Dependencies / licensing | Added `keyring-core 1.0.0`, `windows-native-keyring-store 1.1.0`, `apple-native-keyring-store 1.0.2`, `zbus-secret-service-keyring-store 1.0.1`, `rustix 1.1.7`; 71 locked packages total; all license expressions allowlist-compatible; verbatim licenses under `licenses/{keyring-core,windows-native-keyring-store,apple-native-keyring-store,zbus-secret-service-keyring-store,rustix}/` indexed with SHA-256 in `licenses/README.md` and `THIRD_PARTY_NOTICES.md`; `NOTICE` updated; no new `deny.toml` exception; SQLCipher inactive |
| `cargo fmt --all -- --check` | Passed on Rust 1.95.0 and 1.100.1 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed (0 warnings) on Rust 1.95.0 and 1.100.1; also passed for `-p veyra-platform --no-default-features` and cross target `x86_64-pc-windows-msvc`; macOS target `cargo check` passed |
| `cargo test --workspace --locked` | Passed on Rust 1.95.0 and 1.100.1 — **222 passed, 0 failed, 1 ignored** (ignored = explicit real-OS keychain test; workspace no-default also 222 passed/1 ignored because `veyra-hostd` enables platform default feature) |
| `cargo test --workspace --locked --no-default-features` | Passed on Rust 1.95.0 and 1.100.1 — 222 passed, 0 failed, 1 ignored; **platform-only** `cargo test -p veyra-platform --no-default-features` passed 59 tests with 0 ignored (OS store feature disabled, fallback/fail-closed tests active) |
| Platform test suite | Default: 48 lib + 6 `platform_foundation` + 5 `secret_store` = 59 passed, 1 ignored (real keychain); fallback tests cover roundtrip/reopen/replace/delete/missing, wrong passphrase, metadata/key tamper (all header/salt/nonce/tag fields), invalid KDF/version/profile, key swap, cross-store transplant, corrupt-file non-overwrite, permissions, symlinks, FIFO, directory-as-key, oversized files, no plaintext canaries, no temp leftovers, no-clobber publish, redaction; keyring mock/error-injection and error-mapping canary tests; resolver/headless fail-closed and fallback tests |
| Real Linux Secret Service test | **Passed** (explicit ignored test; unique test service, cleanup): capability probe reported `OsKeychain`/`Supported`, set/get/replace/delete round-trip against GNOME Keyring through session D-Bus (`veyra-hex-v1:` UTF-8 path); no Windows/macOS native runtime evidence in this environment |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | Passed on Rust 1.95.0 and 1.100.1 |
| `cargo deny check` | Passed — `advisories ok, bans ok, licenses ok, sources ok` (only expected duplicate `windows-sys` version warning) |
| Independent reviews | Pre-implementation A1 architecture review (`architect` child `bg-20-18468772`) returned no blockers and actionable H/M guidance; first A2 `security-reviewer` attempt (`bg-21-7721f504`) returned no findings and was not counted; inline pre-implementation `security-reviewer` review found a Blocker (store-level wrapped key/metadata, wrong-passphrase write/delete) and H/M findings — all addressed in design. Post-implementation repo-access code review (`bg-23-f0c8e5d2`, read-only, 30 turns/109 tool uses) returned CHANGES REQUESTED with one Blocker (Windows mock modifier test), High (notices), and Medium/Low findings; post-implementation security review (`bg-24-d420a5f2`, read-only, 29 turns/78 tool uses) returned CONDITIONAL PASS with no Blocker/High and Medium/Low conditions. **Remediation applied:** Windows mock test bypass flag; probe read-check with no env precheck; Linux KDE UTF-8 encoding; FIFO `O_NONBLOCK` + tests; no-clobber `linkat` publish + test; metadata symlink/tag/offset tests; fallback capability projection helper; dependency/notice updates; passphrase/master-key/DEK/plaintext zeroization fixes; real-keychain test no longer vacuously passes; docs updated. Remaining reviewer conditions are recorded below and in the report |
| Scope / gates preserved | No SQLCipher activation/feature, no `StorageCipher`, no schema change, no `veyra-storage` change, `deny.toml` unchanged (exact `sqlcipher-src@421.0.0` exception intact), ADR-0011 remains Proposed, schema v1 unfrozen, D-07 conditionally approved/not closed, D-22 reset/recovery remains M6/M7, pairing secrets memory-only, no development plaintext mode |
| M1-06 conditions | Windows/non-Linux-macOS file fallback fail-closed pending owner-only ACL/reparse-point hardening; macOS extended ACL verification; native Windows/macOS keychain and fallback evidence; M6-02 passphrase/unlock UX/strength; M1 remains incomplete until schema freeze/D-07 and these conditions; M1-06 commit not pushed and remote CI for M1-06 not yet verified |
| Remote CI | **Not verified for M1-06** — local commit prepared only; owner handles pushes. Prior Clippy remediation remote CI success is owner-confirmed |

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
2. **Wave 1A is in progress; WP-R1/WP-R2 complete; M1-06 complete with conditions
   (2026-12-25); S-2/WP-R3B investigation complete (2026-12-26) with CONDITIONAL GO;
   owner decisions recorded 2026-12-25 (D-15/D-22 approved; D-07 conditionally approved,
   NOT closed).** **M1 and M2 are not complete:** M1 remains blocked on D-07/schema-freeze
   and M1-06 conditions; M2 still has gated M4 adapters; D-06/D-21 remain open; ADR-0010
   Proposed. The `veyra-storage` schema v1 is **provisional/unfrozen** and the live database
   is **plaintext at rest** — no real user data may be stored until D-07 mandatory conditions
   are closed and ADR-0011 is accepted; no `StorageCipher` implementation or SQLCipher
   dependency/feature exists.
3. **M1-06 follow-up conditions/verification:** owner must push the M1-06 commit and remote
   CI must verify the new keyring dependency graph and all quality jobs (owner handles all
   pushes); close Windows owner-only ACL/reparse-point hardening before enabling Windows file
   fallback (currently fail-closed); macOS extended ACL checks; native Windows 11/macOS 14+
   keychain/fallback evidence (M7-06); M6-02 passphrase-strength/unlock UX; resolve the
   schema-visible `host_identity.key_storage` label/key-metadata question before schema v1
   freeze. **S-2/WP-R3B is now complete (CONDITIONAL GO)** — next owner actions: review the
   report/conditions, decide D-06/D-21, resolve the `spake2` RUSTSEC-2026-0620 advisory and
   TLS provider/build validation, reconcile memory-only pairing schema and contract/DTO
   additions, and close WP-R3B conditions before M6 is authorized. Do not start Wave 1B/M4–M7.
   Before any SQLCipher/M7-01 activation, complete D-07 condition 7 (key-check/hardening
   design), activate/pin the dependency, run `cargo-deny` (WP-R3A local 0.22.2 check passed;
   remote CI verification required), verify the resolved lockfile/default-feature graph do
   not include `sqlcipher-src 422.0.0`, and complete Windows/macOS builds plus M7-06 native
   evidence.
4. Remaining gates: D-07 conditionally approved but NOT closed — mandatory conditions +
   ADR-0011 acceptance before M1-04 schema v1 freeze / real user data / M7; D-05 before M4;
   **S-2/WP-R3B evidence complete with CONDITIONAL GO (2026-12-26), D-06 + D-21 still OPEN
   and ADR-0010 Proposed before M6**; D-15/D-22 approved 2026-12-25 — M1-06 storage
   implementation complete with conditions, D-15 M6-02 UX/conditions and D-22 M6/M7 remain;
   D-18 provisional constants before M3-08 (Wave 1B); D-09 before M5-07.
5. Wave 1B (M3) begins only after M2 and M1 schema freeze (D-07 conditions closed/ADR-0011
   accepted); M4 after S-1/D-05; M6 after S-2/D-06/D-21 and WP-R3B conditions; M7 after
   D-07 conditions + security review; Phase 1 completion requires all gates, real Windows
   11/macOS 14+ Apple Silicon evidence and exit criteria.
6. Phase 2 remains gated on Phase 1 exit criteria, D-08/D-10/D-12 and decisions D-16…D-20/D-24.
