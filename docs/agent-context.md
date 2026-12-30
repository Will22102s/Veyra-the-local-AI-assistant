# Agent Context — Veyra

> Persistent brief for AI agents working in this repository. Loaded via `opencode.json`.
> Keep this file current at the end of every phase and after major decisions.
> Instructions are model-independent; do not assume a particular coding model.

## 0. Resume snapshot (2026-12-30)

- **Phase 1 Wave 1A in progress — M0 COMPLETE (2026-12-24; external CI closure
  2026-12-25); WP-R1 (P1-M2-01) COMPLETE (2026-12-25); WP-R2 (P1-M1-04/P1-M1-05 storage
  baseline + docs reconciliation) COMPLETE (2026-12-25); M1-06 complete with conditions
  (2026-12-25); WP-R3A cargo-deny verification complete; WP-R3B S-2 pairing/TLS/local-admin
  investigation COMPLETE (2026-12-26) — CONDITIONAL GO; WP-R3C cryptographic remediation
  research COMPLETE (2026-12-27) — NO-GO for M6/production pairing on current evidence,
  CONDITIONAL GO only for RFC 9382 P-256 research direction; WP-R4 independent M1/M2
  integration review COMPLETE (2026-12-27) — M1 PARTIAL/NOT COMPLETE, M2 PARTIAL/NOT
  COMPLETE, M1/M2 integration PASS WITH CONDITIONS for implemented foundations, Wave 1A NOT
  READY for exit, no new authorization; WP-R5 governance/status reconciliation COMPLETE
  (2026-12-27, docs-only sync); WP-R6 M1-07 acceptance closure and D-06-independent contract
  hardening COMPLETE (2026-12-27) — selection/estimate/model-card golden fixtures/tests,
  `ModelCardData` tests, voice-profile/installation-state storage tests with the M5-09
  boundary, `ModelRepoInfo`/`RepositoryInfo` Phase 1 subset clarification, and stale
  source-comment corrections; no decision/schema/pairing/milestone changes; WP-R6A zbus
  security advisory remediation COMPLETE (2026-12-28) — `zbus-secret-service-keyring-store
  2.0.0` / `secret-service 6.0.0` / `zbus 6.9.0`; RUSTSEC-2026-0724 removed; `cargo deny`
  passes; real Linux Secret Service round-trip passes; no decision/schema/milestone
  changes; WP-R7 M2 contract-suite and integration hardening COMPLETE (2026-12-28) —
  22-case contract suite (descriptor/R3 assembly/R5 all-target+stream-error exact
  code+retryable mapping/buffered cancellation/cooperative event cap), default-on
  testing-only `mock` feature with mock-free `--no-default-features` verification, core
  `ScriptedInferenceRuntime` behind `test-util` with engine-only-core test proof,
  `veyra-host` storage→inference and platform→protocol integration tests/helper, and a
  documentation-only CI no-default proposal (no workflow edit); no real adapter/M3–M7/
  schema/SQLCipher/ADR/owner-decision changes; WP-R8 M1-06 platform secret-storage closure
  COMPLETE WITH CONDITIONS (2026-12-28) — macOS extended-ACL verification
  (`acl_get_fd_np`, fail-closed) and Windows feature-gated owner-only protected-DACL/
  reparse/path/safe-file hardening (`windows-file-fallback`, default fail-closed); Linux
  dual-toolchain/real Secret Service and cross-target compile/clippy verification;
  post-implementation A2 security and A3 code reviews closed 2026-12-29 (A2 PASS WITH
  REQUIRED FIXES; A3 PASS WITH FIXES, 4 Low findings fixed); native Windows 11/macOS 14+
  runtime evidence remains an open M1-06/M7 condition and Windows fallback remains disabled
  by default pending it; no decision/schema/M3–M7 changes.** **WP-R9A (2026-12-30) security assessment program planning COMPLETE (documentation-only)** — [SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md) and [WP-R9A report](reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md) added (Layers A/B/C, environment/authorization rules, vulnerability management, HexStrike MCP read-only public-source candidate evaluation only, Phase 1–11 matrix, Phase 1 M6 incremental/M7 comprehensive placement, proposed release gates awaiting owner approval); **no formal security assessment performed**, HexStrike is an unapproved candidate only (not installed/configured/integrated/launched/executed), and no decision/ADR/authorization/Free-Pro/scope change; WP-R8/M1/M2/CI/native-evidence state unchanged.** Owner decisions recorded 2026-12-25: D-15 approved, D-22
  approved (implementation pending M6/M7), D-07 conditionally approved (Option A SQLCipher
  direction; NOT closed; ADR-0011 remains Proposed; schema v1 unfrozen). D-06/D-21 remain
  OPEN; ADR-0009/0010/0011 remain Proposed; D-05 open. **M1 and M2 are NOT complete**; no
  production llama.cpp/OpenAI adapter, production pairing/TLS/auth code, `StorageCipher`/
  database encryption, engine, host service, CLI commands or UI exist.
- **Implemented foundations (WP-R4/WP-R5/WP-R6 verified):** Cargo workspace (10 crates + 2
  binaries, architecture guard tests); `veyra-core` domain/ports/selection/fakes plus
  `ModelCardData`/repository-subset tests; `veyra-protocol`
  v1 DTO/events/SSE/errors/pairing shapes (pairing shape-only; WP-R3C confirmed strict
  validation/additive-field/secret-hygiene gaps) plus selection/estimate/model-card golden
  fixtures/tests (WP-R6); `veyra-platform` paths/OS info/secure
  random/capability reporting plus OS secure-storage adapters and explicit D-15 wrapped
  fallback (Linux adapter `zbus-secret-service-keyring-store 2.0.0` / `secret-service 6.0.0`
  / `zbus 6.9.0` after WP-R6A; WP-R8 added macOS extended-ACL verification and Windows
  feature-gated owner-only DACL/reparse/path/safe-file hardening; Windows file fallback
  remains disabled/fail-closed by default pending native Windows 11 runtime verification;
  native Windows/macOS keychain/fallback runtime evidence remains an open condition;
  M6-02 unlock UX pending); `veyra-storage` provisional, unfrozen, **plaintext-at-rest** SQLite schema v1
  (migrations/checksums, repositories, `ExportBundle`, passphrase-encrypted backup/export
  archive, delete cascades; **schema v1 conflicts with D-15 memory-only pairing
  (`pairing_session.secret_hash`/`short_code_hash`), D-22 (`put_host_identity` upsert), and
  has device/session/audit/origin gaps; future additive migration `0002` is design-only and
  blocked**); `veyra-inference` internal `RuntimeBackend`, pass-through `RuntimeManager`
  implementing `InferenceRuntime`, testing-only `MockBackend` behind the default-on
  `mock` feature and 22-case contract suite passing on mock (29 inference tests;
  mock-free build via `-p veyra-inference --no-default-features`); `veyra-core::testing`
  `ScriptedInferenceRuntime` behind `test-util` for core-only engine tests (engine has 2
  WP-R7 port tests; no `veyra-inference` edge); `veyra-host` has the typed
  `platform_capabilities_dto` helper and WP-R7 integration tests only (3 platform/protocol
  + 1 storage/inference), not M6 host behavior. Engine, hardware, models, client, CLI and
  UI remain skeletons; no production execution path.
- **WP-R3C/WP-R4 key findings:** WP-R3C rejects `spake2 0.4.0`, `spake2 0.5.0-pre.0`,
  `spake2-conflux 0.6.0`, `cpace 0.1.0` and `opaque-ke 5.0.0-pre.0` for the SPAKE2 pairing
  path; `pakery-spake2 0.6.2` P-256 is an unaudited conditional research candidate only
  (4/4 RFC 9382 P-256 Appendix B vectors, 9/9 harness checks; needs Veyra wrapper +
  independent audit or explicit owner risk acceptance + exact pins/notices/CI); no production
  PAKE or TLS provider (`aws-lc-rs`/CMake/PQ unvalidated) is approved; pairing DTO/schema/
  local-admin gaps remain. WP-R4 recorded M1-07 PARTIAL; **WP-R6 closed the M1-07
  contract/storage evidence gaps (selection/estimate/model-card golden fixtures/tests,
  `ModelCardData` tests, missing/corrupt voice-profile/installation-state storage tests with
  the M5-09 runtime boundary)**, M1/M2 integration gaps (no storage→inference integration test,
  duplicate platform/protocol capability shapes, M2 engine-test fake access limitation,
  contract-suite coverage limits, selection storage state-machine guards absent), and
  documentation drift now reconciled by WP-R5.
- **Verification at current working tree (Linux only; WP-R8, 2026-12-29):** Rust 1.95.0 and
  Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`) fmt/clippy/tests/docs pass — **256 passed, 0
  failed, 1 ignored** default and `--no-default-features` (feature unification caveat:
  workspace no-default still enables `keychain`/`mock`/`test-util` via composition/dev-deps); platform-only
  `-p veyra-platform --no-default-features` **63 passed, 0 failed, 0 ignored**; platform default
  **64 passed, 1 ignored**; inference-only
  `-p veyra-inference --no-default-features` **3 passed, 0 failed, 0 ignored**; `git diff
  --check` exit 0. `cargo deny check` (0.22.2)
  **passes** (`advisories ok, bans ok, licenses ok, sources ok`) after WP-R6A upgraded
  `zbus-secret-service-keyring-store` to 2.0.0 (`secret-service 6.0.0`, `zbus 6.9.0`,
  `keyring-core 1.0.0`); `zbus 5.19.0` and RUSTSEC-2026-0724 are removed. Non-fatal deny
  warnings remain: unmatched `sqlcipher-src@421.0.0` exception, five unmatched license
  allowances (`BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `ISC`, `Zlib`), duplicate
  `windows-link`/`windows-sys` (prior `syn` duplicate removed). Real Linux Secret Service
  test was executed explicitly on the new stack and passed (1 passed; GNOME Keyring via
  session D-Bus); no native Windows/macOS runtime evidence; cross-target `cargo clippy`/check
  passed for Windows default, Windows `--features windows-file-fallback` and macOS
  (compile-only). The named `1.100.1` toolchain lacks local clippy/rustfmt; `stable` resolves
  to rustc 1.100.1 with clippy 0.1.100/rustfmt 1.11.0-stable. WP-R4 baseline at the prior HEAD
  was 222 passed/1 ignored.
- **CI state:** GitHub Actions run #1 (`51626324679`, `8ffe06c`) succeeded; run #2
  (`51824249881`, `d3385aa`) failed four Rust 1.100.1 Clippy jobs; remediation `4c5bd3d` was
  pushed and remote CI run #3 (`51891443224`) succeeded on `4c5bd3d` (six executed jobs
  succeeded; Optional SQLCipher and Dependency review skipped by design). HEAD `219e414`
  equals `origin/main`; remote CI run `52205441715` succeeded on `41f201de` (earlier
  baseline). **No remote CI evidence for `219e414` or WP-R8 uncommitted changes is recorded
  here**; WP-R7/WP-R8 did not edit `.github/workflows/ci.yml`; WP-R7 proposes platform-only
  and inference-only `--no-default-features` CI steps and WP-R8 proposes a Windows feature
  compile/test step in `RUST_WORKSPACE_DESIGN.md` §12. `windows-2025` is a Windows Server 2025 proxy,
  not Windows 11 verification; `macos-15` CI is not M7 native evidence. See
  [reviews/CI_CLIPPY_REMEDIATION.md](reviews/CI_CLIPPY_REMEDIATION.md),
  [reviews/WP_R3A_CARGO_DENY_VERIFICATION.md](reviews/WP_R3A_CARGO_DENY_VERIFICATION.md),
  [reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md),
  [reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md),
  [reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md),
  [reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md](reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md),
  [reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md),
  [reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md](reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md)
  and [reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md).
- **Phase 0 finalized; owner approvals recorded 2026-12-24:** D-01 Apache-2.0 core license
  (ADR-0013); D-02 platform priorities — Windows 11 x64, Linux x64 Ubuntu 24.04
  primary/22.04 where practical, macOS 14+ Apple Silicon primary/Intel best-effort; future
  clients Android then iOS/iPadOS (ADR-0014); D-03 Phase 1 scope with conditions (ADR-0019);
  D-23 execution waves 1A/1B (ADR-0019). See
  [reviews/PHASE_0_FINALIZATION_REPORT.md](reviews/PHASE_0_FINALIZATION_REPORT.md).
- **Owner decisions recorded 2026-12-25 (governance/compliance only; no implementation):**
  **D-15 approved** — OS secure storage primary (Windows appropriate native secure storage,
  macOS Keychain, Linux Secret Service); fallback = versioned Argon2id +
  XChaCha20-Poly1305 passphrase-wrapped key in owner-only file outside DB; pairing secrets
  memory-only; production storage fails closed with no approved key source; plaintext is not
  an ordinary production fallback; no development-only unencrypted mode is implemented.
  **M1-06 storage implementation complete with conditions 2026-12-25; WP-R8 hardening
  2026-12-28** (macOS extended-ACL verification and Windows feature-gated owner-only
  DACL/reparse/path/safe-file hardening implemented; Windows fallback remains fail-closed
  by default pending native Windows 11 runtime verification; native Windows/macOS
  keychain/fallback runtime evidence remains; M6-02 owns unlock UX/passphrase strength).
  **D-22 approved** — no central escrow/undocumented
  backdoor; host key mismatch fails closed; explicit local-admin reset creates new key,
  HostId and SPKI; previously paired devices revoked and must re-pair; optional
  user-controlled encrypted identity backup future; keep database encryption, host identity,
  device identity and backup keys separate; distinguish data restoration from host identity
  restoration. **D-07 conditionally approved (NOT closed; ADR-0011 remains Proposed)** —
  Option A SQLCipher Community Edition via `rusqlite` `bundled-sqlcipher`; XChaCha20-Poly1305
  for future retained audio/attachments; existing `VYRARCH1` archive separate. Mandatory
  conditions: verify exact SQLCipher/`sqlcipher-src` licensing; inventory bundled components
  and licenses; include required copyright notices/complete license text/conditions/
  disclaimers; record additional dependency notices; narrowly scoped `cargo-deny` policy;
  pin selected dependency version; complete key-check and cryptographic hardening design;
  resolve D-15/D-22 before real user data; preserve Windows/macOS build verification and
  M7 native evidence. **Verification 2026-12-25:** intended chain `rusqlite 0.44.0` →
  `libsqlite3-sys 0.41.0` → `sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`
  (pinned `=421.0.0`; SQLCipher 4.21.0, SQLite 3.54.1, LibTomCrypt 1.18.2); license
  expression `MIT AND BSD-3-Clause AND blessing AND WTFPL`; verbatim notices/texts in
  [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) and `licenses/`; narrow `deny.toml`
  exception for `sqlcipher-src =421.0.0` only. **Outstanding:** key-check/hardening design,
  actual activation/lockfile pin, remote CI verification (WP-R3A local `cargo-deny` 0.22.2
  passed), Windows/macOS builds and M7-06 native evidence. Do not silently switch to Option B.
  See [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md).
- **Authorization now:** M1 core, M2 runtime abstraction + spikes S-1/S-2/S-3 remain
  authorized according to their existing dependencies; WP-R1 completed P1-M2-01 and WP-R2
  completed P1-M1-04/P1-M1-05 (provisional baseline); **M1-06 secret-storage implementation
  complete with conditions 2026-12-25**; **WP-R4 (2026-12-27) records M1 PARTIAL/NOT COMPLETE
  and M2 PARTIAL/NOT COMPLETE** — M1 remains blocked on D-07/schema freeze, schema v1
  conflicts/reconciliation and M1-06 conditions (WP-R6 closed the M1-07 contract/storage
  acceptance evidence gaps; runtime voice-blocked-only behavior remains M5-09); M2 remains
  blocked on S-1/D-05, S-2/D-06/D-21/WP-R3C conditions and S-3/D-07/ADR-0011. **Wave 1B (M3) is NOT YET
  authorized** — starts after M2 and M1 schema freeze (S-3 complete; D-07 conditions closed
  and ADR-0011 accepted), with D-18 provisional constants before M3-08. **Milestones M4–M7
  remain gated** by their listed spikes/decisions (S-1 + D-05 before M4; **S-2/WP-R3B
  evidence complete with CONDITIONAL GO (2026-12-26) and WP-R3C research complete with
  NO-GO for M6/production (2026-12-27); D-06 + D-21 still OPEN and ADR-0010 Proposed before
  M6**, plus WP-R3C conditions; M1-06 native-evidence conditions and D-22 implementation at M6/M7; D-09
  before M5-07). **Phase 1 completion is NOT YET authorized.** See [PHASE_0_READINESS.md](PHASE_0_READINESS.md) §5
  and [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md) for gates.
- **Remaining gates:** **D-07 conditionally approved 2026-12-25 but NOT closed — mandatory
  conditions (exact licensing/notice/deny verification, activation/lockfile pin, key-check/
  hardening design, Windows/macOS builds/M7-06 native evidence) and ADR-0011 acceptance
  remain before M1-04 schema v1 freeze, real user data and M7; schema v1 NOT frozen**;
  D-15 approved and D-22 approved 2026-12-25; M1-06 D-15 storage implementation complete
  with conditions (WP-R8 implemented macOS extended-ACL check and Windows feature-gated
  ACL-hardened fallback; native Windows/macOS runtime evidence and M6-02 unlock UX
  outstanding); D-22 implementation remains M6/M7;
  S-1 + D-05 before M4 (+ D-04 packaging); **S-2/WP-R3B complete CONDITIONAL GO (2026-12-26)
  and WP-R3C research complete NO-GO for M6/production (2026-12-27), D-06 + D-21 still OPEN;
  WP-R3C conditions (no approved PAKE/TLS provider; `pakery-spake2 0.6.2` P-256 unaudited
  candidate only; audit/risk acceptance, aws-lc-rs provider validation, memory-only pairing
  schema reconciliation/migration `0002`, pairing DTO/secret-hygiene/additive-field gaps,
  local-admin host pinning/reset bootstrap, client one-shot/no-retry, native evidence)
  before M6**; D-09 before M5-07; D-18 before M3-08. Phase 2 decisions D-08, D-10,
  D-12, D-16…D-20, D-24 remain open. See
  [OPEN_DECISIONS.md](OPEN_DECISIONS.md) (D-01…D-24). P1-DEC-04 resolved in M0 (edition
  2024, MSRV 1.95, toolchain 1.95.0, stable 1.100.1 CI).
- **Addendum + closure review + owner approvals complete (2026-12-24):** [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md)
  specifies General/Coding Assistant profiles, independent optional voice input (STT) and
  voice output (TTS) as separate components, hardware-based and manual HF selection modes,
  model-card contract, resource estimation with ranges/confidence, installation/verification
  workflow, separated model-intelligence responsibilities and target-device scoping.
  Accepted ADRs: 0001–0008, 0005 Amendment 1, 0013 (Apache-2.0), 0014 (platforms), 0015,
  0018, 0019 (Phase 1 scope/waves); remaining Proposed: 0009–0012, 0016, 0017.
- **Spikes required before dependent milestones:** S-1 llama.cpp sidecar (before M4), S-2
  pairing/TLS crypto + local-admin auth prototype (before M6), S-3 SQLCipher vs AEAD
  (**before M1-04 schema v1 freeze** / M7 / real user data). S-1 and S-3 spike reports are
  complete (2026-12-25; ADR-0009/0011 remain Proposed — D-05 open; D-07 conditionally
  approved Option A direction but NOT closed; mandatory conditions outstanding); **S-2/WP-R3B
  investigation complete (2026-12-26) — CONDITIONAL GO** (55/55 isolated harness + 38/38
  independent Python reference; conditions listed; D-06/D-21 OPEN; ADR-0010 Proposed; D-22
  approved 2026-12-25, implementation pending); **WP-R3C research complete (2026-12-27) —
  NO-GO for M6/production pairing on current evidence, CONDITIONAL GO only for RFC 9382
  P-256 research direction** ([WP_R3C report](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md);
  legacy PAKE candidates rejected; `pakery-spake2 0.6.2` P-256 unaudited candidate only;
  no approved PAKE/TLS provider; no production code/deps/schema changes).
- **Phase 1 task list:** [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md) (M0–M7).
- **Environment observed at WP-R4/WP-R5/WP-R6/WP-R6A (2026-12-27/28):** Linux x86_64 (Ubuntu 26.04.1 local;
  CI baseline Ubuntu 24.04), 8 logical CPUs, 18 GiB RAM, NVIDIA GeForce MX250 (2 GiB VRAM);
  Rust 1.95.0 pinned + `RUSTUP_TOOLCHAIN=stable` resolving to rustc 1.100.1 with clippy
  0.1.100 and rustfmt 1.11.0-stable (named `1.100.1` toolchain lacks local clippy/rustfmt);
  cargo-deny 0.22.2 at `~/.cargo/bin`; `graphify` 0.9.115; Obsidian vault config present.
  Historical M0 environment: cargo-deny 0.22.3, cargo-cyclonedx 0.5.10, graphify 0.9.115.
  Global OpenCode config and the Python Desktop Release Auditor project were not modified.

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

- **Workspace:** modular monolith in one Cargo workspace (M0 skeleton created). Crates:
  `veyra-core`, `veyra-protocol`, `veyra-engine`, `veyra-inference`, `veyra-hardware`,
  `veyra-models`, `veyra-storage`, `veyra-platform`, `veyra-host`, `veyra-client`; binaries
  `apps/veyra-hostd`, `apps/veyra-cli`; Phase 2 `apps/veyra-desktop` (Tauri v2 proposed).
  M0 scaffolding: `VeyraError` skeleton + `FakeClock`/`FakeIdGenerator` in `veyra-core`;
  `logging::init_logging` in `veyra-platform`. **Wave 1A update (2026-12-25):** `veyra-core`
  now holds the M1 domain types, ports and in-memory fakes; `veyra-protocol` holds the v1
  DTO/event/SSE/error/pairing contracts; `veyra-platform` holds path/OS-info/secure-random/
  capability reporting plus OS secure-storage secret storage and explicit D-15 wrapped
  fallback (M1-06 complete with conditions); `veyra-inference` holds the internal
  `RuntimeBackend`, pass-through `RuntimeManager`, testing-only `MockBackend` behind the
  default-on `mock` feature and 22-case shared contract suite; `veyra-core::testing` adds
  `ScriptedInferenceRuntime` behind `test-util` (WP-R7); `veyra-host` adds only the typed
  platform→protocol capability helper and WP-R7 integration tests; `veyra-storage` holds the
  provisional unfrozen SQLite schema v1, migrations, repositories, export/passphrase archive
  baseline (plaintext at rest; no `StorageCipher`). `veyra-engine`, `veyra-hardware`,
  `veyra-models`, `veyra-client` and both binaries remain M0 skeletons (engine has WP-R7
  port tests only). Architecture guard tests live in `crates/veyra-core/tests/architecture.rs`.
- **Engine depends only on `veyra-core` ports.** Runtime adapters live in `veyra-inference`.
- **Initial inference (proposed, ADR-0009):** managed `llama-server` (llama.cpp) sidecar over
  loopback HTTP with per-launch token and built-in tools/UI/MCP disabled; generic
  OpenAI-compatible adapter for external local servers (Ollama/LM Studio/mistral.rs/vLLM);
  mock runtime for tests. No FFI linkage to llama.cpp.
- **Host–client (proposed, ADR-0010):** TLS 1.3 (rustls) + pinned host cert, Ed25519 device
  keys, QR high-entropy secret or SPAKE2 short code, per-device scopes, SSE streaming with
  `Last-Event-ID` resume, mDNS discovery + manual fallback, loopback default / LAN opt-in,
  no remote exposure by default. WP-R3C (2026-12-27): NO-GO for M6/production pairing on
  current evidence; D-06/D-21 OPEN; no approved PAKE/TLS provider; no production code.
- **Storage (accepted, ADR-0006):** SQLite via `rusqlite`, WAL, forward-only migrations;
  model identity (`mid_<sha256>`, immutable) vs installation/display name vs assistant
  profile; secrets in OS secure storage; encryption at rest — D-07 conditionally approved
  Option A SQLCipher direction 2026-12-25 but NOT closed (ADR-0011 remains Proposed;
  mandatory licensing/hardening/cross-platform conditions outstanding; schema v1 unfrozen;
  provisional baseline plaintext at rest, no `StorageCipher` implementation); D-15/D-22
  approved 2026-12-25; M1-06 D-15 secret-storage implementation complete with conditions,
  D-22 reset/recovery remains M6/M7.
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
  [SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md),
  [ADR_INDEX.md](ADR_INDEX.md) + `adr/`
- Planning/review: [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [PHASE_0_READINESS.md](PHASE_0_READINESS.md),
  [reviews/PHASE_0_CLOSURE_REVIEW.md](reviews/PHASE_0_CLOSURE_REVIEW.md),
  [reviews/PHASE_0_OWNER_DECISION_BRIEF.md](reviews/PHASE_0_OWNER_DECISION_BRIEF.md),
  [reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md),
  [reviews/PHASE_1_M0_CLOSURE_UPDATE.md](reviews/PHASE_1_M0_CLOSURE_UPDATE.md),
  [reviews/SECURITY_OWNER_DECISION_BRIEF.md](reviews/SECURITY_OWNER_DECISION_BRIEF.md),
  [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md),
  [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md),
  [reviews/WP_R3A_CARGO_DENY_VERIFICATION.md](reviews/WP_R3A_CARGO_DENY_VERIFICATION.md),
  [reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md),
  [reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md),
  [reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md),
  [reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md),
  [reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md](reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md),
  [reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md),
  [reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md](reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md),
  [reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md),
  [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md), [licenses/README.md](../licenses/README.md),
  [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md), [phases/PHASE_0_FOUNDATION.md](phases/PHASE_0_FOUNDATION.md)
- Process: [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md), [Home.md](Home.md)

## 4. Non-negotiables for any agent session

1. Do not implement beyond the authorized phase. Phase 1 owner approvals D-01, D-02, D-03,
   D-23 (2026-12-24) and D-15/D-22 (2026-12-25) are recorded; D-07 is conditionally approved
   (2026-12-25) but NOT closed — ADR-0011 remains Proposed, schema v1 remains unfrozen and
   no encryption/real user data is authorized until mandatory conditions are resolved. M0 is
   complete; M1 core/M2/spikes are authorized; Wave 1B/M3 and gated milestones M4–M7 require
   their gates.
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

**WP-R5 (2026-12-27) reconciled governance/status docs with WP-R3C/WP-R4 and WP-R6
(2026-12-27) closed the M1-07 contract/storage acceptance evidence gaps; no decision changed
and no milestone was promoted.** M0 is complete; WP-R1 completed P1-M2-01 and WP-R2
completed P1-M1-04/P1-M1-05 as a provisional, unfrozen, plaintext-at-rest baseline
(2026-12-25); M1-06 D-15 secret-storage implementation is complete with conditions
(2026-12-25); WP-R3A cargo-deny verification is complete; WP-R3B S-2 investigation is
complete with CONDITIONAL GO (2026-12-26); **WP-R3C research is complete (2026-12-27) —
NO-GO for M6/production pairing on current evidence, CONDITIONAL GO for RFC 9382 P-256
research direction only**; **WP-R4 independent integration review is complete (2026-12-27) —
M1 PARTIAL/NOT COMPLETE, M2 PARTIAL/NOT COMPLETE, integration PASS WITH CONDITIONS for
implemented foundations, Wave 1A NOT READY for exit, no new authorization**. See
[reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md),
[reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md) and
[reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md).

**M1 and M2 are NOT complete** (M1 remains blocked on D-07/schema-freeze, schema v1
conflicts/reconciliation and M1-06 conditions — WP-R6 closed the M1-07 contract/storage
acceptance evidence gaps; M2 remains blocked on S-1/D-05, S-2/D-06/D-21/WP-R3C conditions
and S-3/D-07/ADR-0011; no M2 exit criterion was previously explicit — WP-R5 added proposed
wording for owner confirmation in `PHASE_1_BACKLOG.md`). ADR-0009/0010/0011 remain Proposed; D-05/D-06/D-21 remain OPEN;
D-07 conditionally approved but NOT closed; schema v1 unfrozen. Owner decisions recorded
2026-12-25: **D-15 approved, D-22 approved, D-07 conditionally approved** — see
[reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md);
no database encryption/recovery implementation is authorized by that record.

**WP-R8 (2026-12-28) M1-06 platform secret-storage closure COMPLETE WITH CONDITIONS** —
macOS extended-ACL verification and Windows feature-gated owner-only DACL/reparse/path/
safe-file hardening implemented; native Windows 11/macOS 14+ runtime evidence remains open,
Windows fallback remains disabled by default pending it, and M6-02 UX remains. No package is
authorized by WP-R4/WP-R5/WP-R6/WP-R6A/WP-R7/WP-R8. Owner actions still required: commit/push
the uncommitted WP-R8 work and verify remote CI on the resulting HEAD (HEAD `219e414` equals
`origin/main`; remote CI run `52205441715` succeeded on `41f201de`; no remote CI evidence
for `219e414` or WP-R8 changes is recorded here); review/decide D-06/D-21 and WP-R3C
conditions; resolve schema reconciliation/migration `0002` design and
`host_identity.key_storage` label before schema freeze; close M1-06 native Windows/macOS
runtime evidence and M6-02 UX conditions; do not implement production pairing/TLS/auth
code, SQLCipher, schema freeze or real user data before their gates. WP-R6A resolved the
zbus advisory; no owner decision is required for WP-R6A.

**WP-R9A (2026-12-30) documentation-only security assessment program planning COMPLETE** —
[SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md) and the
[WP-R9A report](reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md) define the
tool-independent program (Layers A/B/C), environment/authorization rules, vulnerability
management, HexStrike MCP read-only candidate evaluation (unevaluated candidate; not
installed/configured/integrated/launched/executed), Phase 1–11 matrix, Phase 1 M6 incremental/
M7 comprehensive placement and proposed release gates. **No formal security assessment has
been performed**; proposed gates await owner approval; no decision, ADR, authorization,
Free/Pro boundary, WP-R8/M1/M2/CI/native-evidence state changed. No package is authorized by
WP-R9A.

Gates: D-07 conditionally approved but NOT closed — mandatory conditions + ADR-0011
acceptance before schema v1 freeze / real user data / M7 (current live database is plaintext
at rest and stores no real user data; no `StorageCipher` exists); S-1 + D-05 before M4;
**S-2/WP-R3B complete CONDITIONAL GO (2026-12-26) + WP-R3C NO-GO for M6/production
(2026-12-27); D-06 + D-21 remain OPEN and WP-R3C conditions (no approved PAKE/TLS provider;
`pakery-spake2 0.6.2` P-256 unaudited candidate only; audit/risk acceptance, provider
validation, memory-only schema reconciliation, contract/DTO/secret-hygiene, local-admin
host pinning/reset bootstrap, client one-shot/no-retry, native evidence) must close before
M6**; D-15/D-22 approved 2026-12-25 — M1-06 storage implementation complete with conditions
(WP-R8 platform hardening implemented; native Windows/macOS runtime evidence remains),
D-22 and M6-02/M6/M7 remain; D-09 before M5-07; D-18 before M3-08. Read
[PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md),
[reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md),
[reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](reviews/PHASE_1_WP_R2_STORAGE_REPORT.md),
[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md),
[reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md),
[SECURITY_ASSESSMENT_PLAN.md](SECURITY_ASSESSMENT_PLAN.md),
[reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md),
[reviews/CI_CLIPPY_REMEDIATION.md](reviews/CI_CLIPPY_REMEDIATION.md),
[reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md),
[reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md),
[reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md),
[PHASE_0_READINESS.md](PHASE_0_READINESS.md) §5,
[MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md),
[OPEN_DECISIONS.md](OPEN_DECISIONS.md) and
[ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md) before writing code. Never start
dependent implementation on an unresolved decision or before its spike evidence.
