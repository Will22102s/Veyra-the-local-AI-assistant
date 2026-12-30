# Veyra — Current Status

- **Last updated:** 2026-12-30 (WP-R8E documentation-only reconciliation: WP-R8B/WP-R8C/WP-R8D work, PR #1 merge `26503a8`, and post-merge CI run #12 `52723911801` recorded; M1-06 conditions and authorization gates unchanged)
- **Phase:** Phase 1 in progress — **M0 COMPLETE** (2026-12-24; external CI closure 2026-12-25); **owner decisions recorded 2026-12-25: D-15 approved, D-22 approved, D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed)**; **Wave 1A in progress:** M1 core/protocol/selection interfaces implemented (**M1-07 contract/storage acceptance evidence closed by WP-R6 2026-12-27**: selection/estimate/model-card golden fixtures/tests, dedicated `ModelCardData` tests and voice-profile storage tests; WP-R4 had recorded M1-07 PARTIAL; runtime voice-blocked-only behavior remains M5-09), **M1-04/M1-05 provisional storage baseline COMPLETE (WP-R2)** with schema v1 **provisional/unfrozen** and plaintext at rest (D-07 conditionally approved but not closed; no encryption implementation; schema conflicts with D-15 memory-only pairing and D-22 host-identity upsert remain), **M1-06 complete with conditions (2026-12-25; WP-R8 hardening 2026-12-28; WP-R8D ACL correction + native macOS 15 CI 2026-12-30)** — OS secure-storage adapters, explicit D-15 wrapped fallback, fail-closed selection, capability reporting and tests implemented; WP-R8 implemented macOS extended-ACL verification and Windows feature-gated owner-only DACL/reparse/path/safe-file hardening (`windows-file-fallback`, default fail-closed); WP-R8B replaced `zbus 6.9.0` with `6.10.0` (`RUSTSEC-2026-0740` removed; `cargo deny` passes); WP-R8C diagnosed macOS root ACL open `EACCES` behavior; WP-R8D maps `Errno::ACCESS` to invalid permissions and is merged as `26503a8`; native macOS 15 CI verifies `macos_extended_acl_is_rejected_on_root_and_key_files` in post-merge run #12 `52723911801`; **macOS Keychain real integration remains ignored/unverified, native Windows 11 Credential Manager/fallback runtime evidence remains outstanding, Windows file fallback remains disabled by default, and M6-02 UX remains outstanding**; **M2-01 complete (WP-R1)**, M2 partial; **S-1/S-3 spike reports complete; S-2/WP-R3B investigation COMPLETE (2026-12-26) — CONDITIONAL GO** (isolated 55/55 harness tests + 38/38 independent Python reference checks; host-first confirmation retained/offline-enumeration hypothesis retracted); **WP-R3C cryptographic remediation research COMPLETE (2026-12-27) — NO-GO for M6/production pairing on current evidence; CONDITIONAL GO only for RFC 9382 P-256 research direction** (legacy PAKE candidates rejected; `pakery-spake2 0.6.2` P-256 unaudited candidate only; no approved PAKE/TLS provider; DTO/schema/local-admin gaps remain; **ADR-0010 remains Proposed; D-06 and D-21 remain OPEN**); **WP-R4 independent M1/M2 integration review COMPLETE (2026-12-27) — M1 PARTIAL/NOT COMPLETE; M2 PARTIAL/NOT COMPLETE; M1/M2 integration PASS WITH CONDITIONS for implemented foundations; Wave 1A NOT READY for exit; no new authorization**; **WP-R5 governance/status reconciliation COMPLETE (2026-12-27, docs-only sync)**; **WP-R6 M1-07 acceptance closure and D-06-independent contract hardening COMPLETE (2026-12-27)** — selection/estimate/model-card golden fixtures/tests, `ModelCardData` tests, voice-profile/installation-state storage tests, `ModelRepoInfo`/`RepositoryInfo` Phase 1 subset clarification and stale source-comment corrections; no decision/schema/pairing/milestone changes; **WP-R6A zbus security advisory remediation COMPLETE (2026-12-28)** — `zbus-secret-service-keyring-store 2.0.0` / `secret-service 6.0.0` / `zbus 6.9.0` (zbus version later superseded by WP-R8B); `RUSTSEC-2026-0724` removed from all active paths; `cargo deny check` passes without exception/suppression; Linux Secret Service real round-trip passes on the new stack; no decision/schema/milestone changes; **WP-R7 M2 contract-suite and integration hardening COMPLETE (2026-12-28)** — 22-case inference contract suite (descriptor, R3 tool-call assembly, R5 all-target/stream-error exact code+retryable mapping, buffered-event cancellation rule, cooperative event cap), `veyra-inference` default-on testing-only `mock` feature with mock-free `--no-default-features` verification, core `ScriptedInferenceRuntime` behind `test-util` with engine-only-core test proof, `veyra-host` storage→inference integration test and typed platform→protocol capability reconciliation, and a documentation-only CI no-default proposal (no workflow edit); no real adapter/M3–M7/schema/SQLCipher/ADR/owner-decision changes; **WP-R8 M1-06 platform secret-storage closure COMPLETE WITH CONDITIONS (2026-12-28)** — macOS extended-ACL verification (`acl_get_fd_np`, fail-closed) and Windows feature-gated owner-only protected-DACL/reparse/path/safe-file hardening (`windows-file-fallback`, default fail-closed); Linux dual-toolchain/real Secret Service and cross-target compile/clippy verification; post-implementation A2 security and A3 code reviews closed 2026-12-29 (A2 PASS WITH REQUIRED FIXES; A3 PASS WITH FIXES, 4 Low findings fixed); native Windows 11/macOS 14+ runtime evidence remained outstanding at WP-R8 (later WP-R8D/native macOS 15 CI verified the ACL rejection test; macOS Keychain real integration and native Windows 11 runtime remain unverified), Windows file fallback remains disabled by default pending native verification, and M6-02 UX remains; no decision/schema/M3–M7 changes; **WP-R8B dependency advisory remediation COMPLETE (2026-12-30)** — `Cargo.lock` only: `zbus 6.10.0` / `zbus_macros 6.10.0` / `zbus_utils 6.2.1`, with `zruntime 0.3.1` and `zocket 0.3.0` added while compatible versions remain; `RUSTSEC-2026-0740` removed from the active graph; `cargo deny check` passes; Linux dual-toolchain validation and real Secret Service round-trip pass; **WP-R8C native macOS ACL diagnostic investigation COMPLETE (2026-12-30)** — test-only diagnostic branch `diagnostic/macos-root-directory-acl` (`c5afc80`, not merged) confirmed the root-directory ACL is attached/readable via `acl_get_file()` but `open` fails `EACCES` before a descriptor exists and the key-file ACL path works; **WP-R8D macOS ACL error-classification fix COMPLETE AND NATIVE MACOS 15 CI VERIFIED (2026-12-30)** — implementation commit `a3cea3a` merged by PR #1 as `26503a8`; `open_existing_root()` maps `Errno::ACCESS` to `PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON)`; branch CI run #10 `52695300023` and post-merge CI run #12 `52723911801` succeeded; native macOS 15 test passes (`6 passed; 0 failed; 1 ignored`; ignored test is the real Keychain round-trip); **WP-R8E documentation-only reconciliation COMPLETE (2026-12-30)**; **M1 and M2 remain NOT complete** (D-07/schema freeze, schema conflicts/reconciliation, M1-06 conditions, M2 gates). Wave 1B/M3, gated milestones M4–M7 and Phase 1 completion not authorized.
- **Security assessment program (WP-R9A, 2026-12-30, documentation-only):** planning artifact [SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) and [reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](../reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md) added; **no formal security assessment has been performed**; HexStrike MCP is an unapproved candidate only (read-only public-source desk review; **not installed, configured, integrated, launched, or executed**); proposed release gates await owner approval; decision states, WP-R8/M1-06 conditions, M1/M2 incomplete status, CI/native-evidence state, and authorization boundaries were unchanged by WP-R9A. WP-R8B/C/D/E evidence recorded later (2026-12-30) does not alter the program's planning-only scope.
- **CI state:** GitHub Actions run #1 (`51626324679`, `8ffe06c`) succeeded; run #2 (`51824249881`, `d3385aa`) failed four Rust 1.100.1 Clippy jobs; remediation commit `4c5bd3d` fixed Clippy and remote CI **run #3 (`51891443224`) succeeded on `4c5bd3d`** (six executed jobs succeeded; Optional SQLCipher and Dependency review skipped by design). Earlier baseline run `52205441715` succeeded on `41f201de`. **Current baseline:** `main`/`origin/main` = merge commit `26503a893b5c065f82b831ff2c425f0dd8949221` (PR #1 integrating WP-R8D). WP-R8D branch CI **run #10 (`52695300023`) succeeded on `a3cea3a`** (all required jobs passed: Ubuntu 24.04 Rust 1.95.0, Ubuntu 24.04 Rust 1.100.1, Ubuntu 22.04, Windows Server 2025, macOS 15, cargo-deny). Post-merge **CI run #12 (`52723911801`) succeeded on `26503a8`**; all required executed jobs passed, and native macOS 15 CI reports `macos_extended_acl_is_rejected_on_root_and_key_files ... ok` with platform results `6 passed; 0 failed; 1 ignored`. The ignored test is `os_keychain_real_integration_round_trip`, which requires an unlocked OS keychain, so macOS Keychain integration is **not yet verified**. Dependency review and optional SQLCipher were **skipped by design in post-merge run #12** and are not claimed as passed. `windows-2025` is a Windows Server 2025 proxy, not Windows 11 verification; the macOS 15 ACL test result does not complete every macOS 14+ runtime requirement and is not M7 native evidence. Windows file fallback remains disabled by default; native Windows 11 runtime evidence and M6-02 unlock/passphrase UX remain outstanding. WP-R7/WP-R8/WP-R8B/WP-R8C/WP-R8D/WP-R8E did not modify `.github/workflows/ci.yml`; WP-R7 proposes platform-only/inference-only no-default steps and WP-R8 proposes a Windows feature compile/test step in `docs/RUST_WORKSPACE_DESIGN.md` §12. See [reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md), [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md), [reviews/WP_R3A_CARGO_DENY_VERIFICATION.md](../reviews/WP_R3A_CARGO_DENY_VERIFICATION.md), [reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](../reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md), [reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](../reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md), [reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md) and [reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md](../reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md).
- **Related:** [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md), [reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](../reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md), [reviews/PHASE_0_FINALIZATION_REPORT.md](../reviews/PHASE_0_FINALIZATION_REPORT.md), [reviews/PHASE_1_M0_COMPLETION_REPORT.md](../reviews/PHASE_1_M0_COMPLETION_REPORT.md), [reviews/PHASE_1_M0_CLOSURE_UPDATE.md](../reviews/PHASE_1_M0_CLOSURE_UPDATE.md), [reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](../reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md), [reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](../reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md), [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](../reviews/PHASE_1_WP_R2_STORAGE_REPORT.md), [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md), [reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md](../reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md), [reviews/WP_R3A_CARGO_DENY_VERIFICATION.md](../reviews/WP_R3A_CARGO_DENY_VERIFICATION.md), [reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](../reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md), [reviews/fixtures/WP_R3B_S2_TEST_RESULTS.json](../reviews/fixtures/WP_R3B_S2_TEST_RESULTS.json), [reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](../reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md), [reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](../reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md), [reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md), [reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md](../reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md), [reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](../reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md), [reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md](../reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md), [reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](../reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md), [reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md), [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md), [reviews/SECURITY_OWNER_DECISION_BRIEF.md](../reviews/SECURITY_OWNER_DECISION_BRIEF.md), [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md), [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md)

## 1. What exists today

| Area | State | Evidence |
|---|---|---|
| Phase 0 foundation | Complete / finalized 2026-12-24 | Requirements, research, architecture, governance, 20 ADR files (14 accepted, 6 proposed), owner approvals D-01/D-02/D-03/D-23 |
| Cargo workspace | **Created (M0)** — 10 library crates + 2 skeleton binaries | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` (1.95.0), `deny.toml`, `clippy.toml`; ADR-0001 layout |
| Application logic | **Wave 1A implemented subset** | `veyra-core`: domain IDs/identity/installation/profile/conversation/memory/permission/capability/selection types, ports, `VeyraError`, `ExportBundle`, deterministic fakes; `veyra-protocol`: v1 DTOs/events/SSE/errors/pairing shapes; `veyra-platform`: paths/OS info/secure random/capability reporting/logging plus `OsKeychainSecretStore` (Windows Credential Manager, macOS Keychain, Linux Secret Service), explicit `FileFallbackSecretStore` (D-15; Linux/macOS; Windows fail-closed condition), fail-closed selection and tests; `veyra-inference`: `RuntimeManager`, 22-case contract suite (WP-R7), testing-only mock behind default-on `mock` feature; `veyra-core::testing`: `ScriptedInferenceRuntime` behind `test-util` (WP-R7); `veyra-host`: typed platform→protocol capability helper plus WP-R7 integration tests only (host behavior still skeleton); `veyra-storage`: provisional unfrozen SQLite schema v1/migrations/repositories/export/passphrase archive (plaintext at rest). Engine, hardware, models, client, CLI and UI remain skeletons (engine has WP-R7 port tests only) |
| Architecture guard tests | Implemented (M0-04) | `crates/veyra-core/tests/architecture.rs` — engine→core only, client excludes host/storage/inference, models excludes hardware/inference, core no Veyra/heavy deps, no cycles, conditional `veyra-ffi` boundary, exact ADR-0001 member set, synthetic violation tests |
| CI / supply chain | **Run #1 passed (M0); run #2 Clippy failures remediated; run #3 passed on `4c5bd3d`; current `main`/`origin/main` = `26503a8` (PR #1) with post-merge CI run #12 `52723911801` succeeded; WP-R8D branch CI run #10 `52695300023` succeeded; WP-R6A/WP-R8B advisories resolved; native macOS 15 ACL test verified** | `.github/workflows/ci.yml` (quality matrix, cargo-deny, dependency review, optional SQLCipher placeholder), `.github/workflows/release.yml` (CycloneDX SBOM), `.github/dependabot.yml`; actions pinned by full SHA; checkouts `persist-credentials: false`; default matrix never uses `--all-features`. Run #1 (`51626324679`) on `8ffe06c` succeeded (attempt 4; six executed jobs). Run #2 (`51824249881`) on `d3385aa` failed four Rust 1.100.1 quality jobs on Clippy; remediation `4c5bd3d` fixed Clippy and run #3 (`51891443224`) succeeded (six executed jobs succeeded; Optional SQLCipher and Dependency review skipped by design; API-verified). Historical baseline run `52205441715` succeeded on `41f201de`. **Current baseline (2026-12-30):** `main`/`origin/main` = merge commit `26503a893b5c065f82b831ff2c425f0dd8949221` (PR #1 integrating WP-R8D). Branch CI run #10 (`52695300023`, `workflow_dispatch` on `fix/macos-root-acl-error-classification`, commit `a3cea3a`) succeeded: six required jobs + Optional SQLCipher manual job passed; Dependency review skipped. Post-merge CI run #12 (`52723911801`, push to `main`, commit `26503a8`) succeeded: six required jobs passed; Dependency review and Optional SQLCipher skipped by design; macOS 15 platform results `6 passed; 0 failed; 1 ignored` with `macos_extended_acl_is_rejected_on_root_and_key_files ... ok` (ignored = `os_keychain_real_integration_round_trip`). `windows-2025` is a Windows Server 2025 proxy, not Windows 11 verification; macOS 15 CI is not fully M7 native evidence and does not verify macOS Keychain integration. WP-R3A local `cargo-deny` 0.22.2 passed with exact `sqlcipher-src@421.0.0` exception; WP-R4 recorded non-fatal warnings (unmatched SQLCipher exception, five unmatched license allowances, duplicate crates `syn`/`windows-link`/`windows-sys`). **WP-R6A (2026-12-28):** upgraded `zbus-secret-service-keyring-store` to `2.0.0`/`secret-service 6.0.0`/`zbus 6.9.0` (historical; zbus version superseded by WP-R8B); `cargo deny check` passes (`advisories ok, bans ok, licenses ok, sources ok`; warnings: inactive SQLCipher exception, five unmatched allowances, duplicate `windows-link`/`windows-sys`; `syn` duplicate removed). **WP-R8B (2026-12-30):** `Cargo.lock` only — `zbus 6.10.0`, `zbus_macros 6.10.0`, `zbus_utils 6.2.1`; `RUSTSEC-2026-0740` removed from the active graph; `cargo deny check` passes (warnings include inactive SQLCipher exception, five unmatched allowances, duplicate `windows-link`/`windows-sys`/`zocket`/`zruntime`). See [CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md), [WP_R3A_CARGO_DENY_VERIFICATION.md](../reviews/WP_R3A_CARGO_DENY_VERIFICATION.md), [WP_R4_M1_M2_INTEGRATION_REVIEW.md](../reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md), [WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](../reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md) and [WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md) |
| Licensing and notices | **M0 baseline + 2026-12-25 governance/M1-06 update + WP-R3A verification + WP-R6A adapter upgrade + WP-R8 Windows notices + WP-R8B lockfile remediation** | `LICENSE` (Apache-2.0), `NOTICE`, `THIRD_PARTY_NOTICES.md`, verbatim `licenses/` texts including M1-06/WP-R6A keyring-rs/rustix notices and WP-R8 `windows-sys` notices with SHA-256 provenance, Cargo SPDX metadata (`Apache-2.0`), `deny.toml` allowlist + narrowly scoped `sqlcipher-src@421.0.0` exception (`blessing`/`WTFPL` only); M1-06 added 71 locked packages, all allowlist-compatible, no new deny exception; WP-R3A verified exact exception and rejection of 421.0.1/422.0.0/unrelated licenses in isolated fixtures; **WP-R6A upgraded `zbus-secret-service-keyring-store` to 2.0.0 (`secret-service 6.0.0`, `zbus 6.9.0` historical; WP-R8B now `zbus 6.10.0`), license texts byte-identical, no new deny exception**; **WP-R8 added verbatim `licenses/windows-sys/` texts/notices and `windows-sys = "=0.61.2"`; WP-R8B added `zocket 0.3.0`/`zruntime 0.3.1` while compatible older versions remain, current lockfile 160 packages, all allowlist-compatible, no new deny exception**; SQLCipher inactive; see [SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md), [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md), [WP_R3A_CARGO_DENY_VERIFICATION.md](../reviews/WP_R3A_CARGO_DENY_VERIFICATION.md), [WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](../reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md) and [WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md) |
| M0 completion report | Complete (2026-12-24; CI closure 2026-12-25) | `docs/reviews/PHASE_1_M0_COMPLETION_REPORT.md` — verdict **M0 COMPLETE**; `docs/reviews/PHASE_1_M0_CLOSURE_UPDATE.md` records verified remote CI results |
| Product/architecture/research docs | Complete (Phase 0 baseline; M0/Wave 1A updates applied) | PROJECT_BRIEF, PRODUCT_REQUIREMENTS, PRODUCT_SCOPE, NON_GOALS, ROADMAP, ARCHITECTURE, SYSTEM_COMPONENTS, RUST_WORKSPACE_DESIGN, INTERFACE_CONTRACTS, DATA_FLOW, STORAGE_DESIGN, research docs, THREAT_MODEL, RISK_REGISTER, ASSUMPTIONS, OPEN_DECISIONS, THIRD_PARTY_NOTICES |
| Security assessment program (WP-R9A, planning artifact only) | **Documentation-only planning complete — no formal security assessment performed** | [SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) + [reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md](../reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md): assessment layers A/B/C, environment/authorization rules, vulnerability management, Phase 1–11 assessment matrix, Phase 1 M6 incremental/M7 comprehensive placement, proposed release gates awaiting owner approval; HexStrike MCP is an unevaluated candidate only (read-only public-source desk review; not installed/configured/integrated/launched/executed; not approved; program works without it); no assessment/tool-validation evidence and no decision/ADR/authorization/Free-Pro change |
| Wave 1A reports | Complete (with recorded conditions/verdicts) | [reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](../reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md); [reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](../reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md) (**WP-R1 COMPLETE**); [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](../reviews/PHASE_1_WP_R2_STORAGE_REPORT.md) (**WP-R2 COMPLETE** — M1-04/M1-05 provisional baseline; M1 not complete); [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md) (**M1-06 COMPLETE WITH CONDITIONS**); [reviews/WP_R3A_CARGO_DENY_VERIFICATION.md](../reviews/WP_R3A_CARGO_DENY_VERIFICATION.md) (**VERIFIED WITH CONDITIONS** — local 0.22.2); [reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md](../reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md) + [reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](../reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md) (**S-2/WP-R3B COMPLETE WITH CONDITIONS — CONDITIONAL GO**); [reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](../reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md) (**WP-R3C research COMPLETE — NO-GO for M6/production; CONDITIONAL GO RFC 9382 P-256 research only**); [reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](../reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md) (**WP-R4 review COMPLETE — M1/M2 PARTIAL; Wave 1A NOT READY for exit**); [reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md) (**WP-R5 docs reconciliation COMPLETE**); [reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md](../reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md) (**WP-R6 M1-07 contract/storage acceptance closure COMPLETE**; M1/M2 still NOT complete); [reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](../reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md) (**WP-R6A zbus advisory remediation COMPLETE**); [reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md](../reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md) (**WP-R7 M2 contract-suite/integration hardening COMPLETE**; M2 still NOT complete); [reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](../reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md) (**WP-R8 M1-06 platform secret-storage closure COMPLETE WITH CONDITIONS**; subsequent WP-R8B/C/D/E evidence in [WP_R8E report](../reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md): **WP-R8B COMPLETE** — `zbus 6.10.0` replaces `6.9.0`, `RUSTSEC-2026-0740` removed; **WP-R8C COMPLETE** — test-only macOS ACL diagnostic branch `diagnostic/macos-root-directory-acl` (`c5afc80`, unmerged); **WP-R8D COMPLETE AND NATIVE MACOS 15 CI VERIFIED** — commit `a3cea3a` merged as `26503a8`; **WP-R8E documentation-only reconciliation COMPLETE**; native macOS 15 ACL test verified, native macOS Keychain integration and native Windows 11 runtime not yet verified; M1 still NOT complete); [reviews/CI_CLIPPY_REMEDIATION.md](../reviews/CI_CLIPPY_REMEDIATION.md); [reviews/SECURITY_OWNER_DECISION_BRIEF.md](../reviews/SECURITY_OWNER_DECISION_BRIEF.md); [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md) (**owner decisions recorded 2026-12-25**) |
| Wave 1A / M1 / M2 implementation | **Partial — M1 and M2 NOT complete (WP-R4; M1-07 evidence closed by WP-R6)** | M1-01/02/03/07/08 implemented (**M1-07 contract/storage acceptance evidence closed by WP-R6 2026-12-27**: selection/estimate/model-card golden fixtures/tests, `ModelCardData` tests, voice-profile/installation-state storage tests; runtime voice-blocked-only behavior remains M5-09; M1 still NOT complete due to D-07/schema freeze, schema conflicts/reconciliation and M1-06 conditions); **M1-04/M1-05 complete (WP-R2)** — schema v1 provisional/unfrozen, plaintext at rest, no `StorageCipher`/SQLCipher; schema conflicts with D-15 memory-only pairing (`pairing_session.secret_hash`/`short_code_hash`) and D-22 (`put_host_identity` upsert), device/session/audit/origin gaps; **M1-06 complete with conditions (2026-12-25; WP-R8 hardening 2026-12-28; WP-R8B/C/D follow-up 2026-12-30)** — OS keyring/fallback implementation, tests, dependencies/notices; WP-R8 implemented macOS extended-ACL check and Windows feature-gated ACL/DACL/reparse/path/safe-file hardening; WP-R8B upgraded `zbus` to `6.10.0`; WP-R8C diagnosed macOS root ACL `EACCES`; WP-R8D maps `Errno::ACCESS` to invalid permissions and is merged as `26503a8`; native macOS 15 CI verifies `macos_extended_acl_is_rejected_on_root_and_key_files`; macOS Keychain real integration remains ignored/unverified, native Windows 11 runtime evidence remains outstanding, Windows fallback remains disabled by default, and M6-02 UX remains outstanding; **M2-01 complete (WP-R1)**; **WP-R7 M2 contract-suite/integration hardening complete 2026-12-28** (22-case suite, `mock` feature policy, core `ScriptedInferenceRuntime`, storage→inference and platform→protocol integration tests, CI proposal only; no real adapter); **M2 still not complete** (gates/conditions unchanged); S-1 conditional GO Linux x64 (D-05 open/ADR-0009 Proposed); S-2/WP-R3B CONDITIONAL GO + WP-R3C **NO-GO for M6/production** (D-06/D-21 open; ADR-0010 Proposed; no approved PAKE/TLS provider; DTO/schema/local-admin gaps; pairing NOT implemented); S-3 conditional recommendation (D-07 not closed; ADR-0011 Proposed). No hardware probes, model-management pipeline, production runtime adapter, engine, host service, pairing, CLI commands or UI yet |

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
  unencrypted mode exists. WP-R8 (2026-12-28) implemented macOS extended-ACL verification and
  Windows feature-gated owner-only protected-DACL/reparse/path/safe-file hardening
  (`windows-file-fallback`); WP-R8B (2026-12-30) updated `zbus` to `6.10.0`; WP-R8C diagnosed
  macOS root ACL `EACCES`; WP-R8D (`a3cea3a`, merged as `26503a8`) classifies ACL-denied root
  access as invalid, and native macOS 15 CI verifies
  `macos_extended_acl_is_rejected_on_root_and_key_files`. Windows file fallback remains
  disabled/fail-closed by default; native macOS Keychain integration and native Windows 11
  runtime evidence remain unverified/outstanding; M6-02 unlock/strength UX remains
  outstanding. See
  [PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](../reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md),
  [WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](../reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md)
  and [WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md).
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
| D-06 | Finalize transport/pairing crypto — **WP-R3B COMPLETE investigation/CONDITIONAL GO; WP-R3C research COMPLETE — NO-GO for M6/production; CONDITIONAL GO RFC 9382 P-256 research only; D-06 OPEN; ADR-0010 Proposed; no approved PAKE/TLS provider; PAKE/provider/schema/contract/secret-hygiene/local-admin/native conditions** | Architect | Before M6 pairing |
| D-07 | Encryption at rest — **conditionally approved Option A direction; NOT closed; mandatory conditions outstanding; ADR-0011 Proposed** | Owner + architect | **Before M1-04 schema v1 freeze** / M7 |
| D-09 | Memory scope per phase | Owner | Before M5-07 |
| D-18 | Estimator provisional constants | Architect + owner | Before M3-08 (Wave 1B) / Phase 2 |
| D-21 | Local-admin authentication mechanism — **OPEN; WP-R3B/WP-R3C findings (host pinning before token, UDS/named-pipe squatting/ACL, reset bootstrap/lifecycle) recorded; loopback alone rejected** | Architect + owner | Before M6-02 / M6-04 |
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
| Remote CI | **Verified successful on `4c5bd3d`** — GitHub Actions run #3 (`51891443224`) concluded `success` (six executed jobs; Optional SQLCipher and Dependency review skipped by design; read-only API verified 2026-12-27). The historical failed run `51824249881` is superseded. Commits `40fb029` (M1-06), `3e51dbb` (WP-R3B) and `616c961` (WP-R3C) were local/unpushed (ahead 3) at this historical snapshot; current CI evidence is recorded in the follow-up subsection above |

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
| `cargo deny check` | Passed — `advisories ok, bans ok, licenses ok, sources ok`; non-fatal warnings: unmatched `sqlcipher-src@421.0.0` exception, five unmatched license allowances (`BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `ISC`, `Zlib`), three duplicate crates (`syn`, `windows-link`, `windows-sys`). (Earlier wording “only expected duplicate `windows-sys` version warning” was incomplete; corrected by WP-R4/WP-R5.) |
| Independent reviews | Pre-implementation A1 architecture review (`architect` child `bg-20-18468772`) returned no blockers and actionable H/M guidance; first A2 `security-reviewer` attempt (`bg-21-7721f504`) returned no findings and was not counted; inline pre-implementation `security-reviewer` review found a Blocker (store-level wrapped key/metadata, wrong-passphrase write/delete) and H/M findings — all addressed in design. Post-implementation repo-access code review (`bg-23-f0c8e5d2`, read-only, 30 turns/109 tool uses) returned CHANGES REQUESTED with one Blocker (Windows mock modifier test), High (notices), and Medium/Low findings; post-implementation security review (`bg-24-d420a5f2`, read-only, 29 turns/78 tool uses) returned CONDITIONAL PASS with no Blocker/High and Medium/Low conditions. **Remediation applied:** Windows mock test bypass flag; probe read-check with no env precheck; Linux KDE UTF-8 encoding; FIFO `O_NONBLOCK` + tests; no-clobber `linkat` publish + test; metadata symlink/tag/offset tests; fallback capability projection helper; dependency/notice updates; passphrase/master-key/DEK/plaintext zeroization fixes; real-keychain test no longer vacuously passes; docs updated. Remaining reviewer conditions are recorded below and in the report |
| Scope / gates preserved | No SQLCipher activation/feature, no `StorageCipher`, no schema change, no `veyra-storage` change, `deny.toml` unchanged (exact `sqlcipher-src@421.0.0` exception intact), ADR-0011 remains Proposed, schema v1 unfrozen, D-07 conditionally approved/not closed, D-22 reset/recovery remains M6/M7, pairing secrets memory-only, no development plaintext mode |
| M1-06 conditions | Historical 2026-12-25 snapshot: Windows/non-Linux-macOS file fallback fail-closed pending owner-only ACL/reparse-point hardening; macOS extended ACL verification; native Windows/macOS keychain and fallback evidence; M6-02 passphrase/unlock UX/strength; M1-06 commit (`40fb029`) was local/unpushed then. **WP-R8 (2026-12-28) implemented the Windows feature-gated ACL/DACL/reparse hardening and macOS extended-ACL check; subsequent WP-R8D/native macOS 15 CI verified the ACL rejection test; native macOS Keychain integration and native Windows 11 runtime evidence remain unverified/outstanding, Windows file fallback remains disabled by default, and M6-02 UX remains outstanding; M1 remains incomplete until schema freeze/D-07 and these conditions** |
| Remote CI | **Historical snapshot (2026-12-25): not verified for then-current HEAD** — run #3 succeeded on `4c5bd3d`; `40fb029`/`3e51dbb`/`616c961` were ahead 3 and unpushed then; current CI evidence is recorded in the follow-up subsection above and the CI state bullet |

### WP-R3A cargo-deny verification (2026-12-25)

Environment: Linux x86_64; cargo-deny 0.22.2 (CI-aligned) at `~/.cargo/bin`; `deny.toml` corrected to `crate = "sqlcipher-src@421.0.0"` package-spec syntax. See [reviews/WP_R3A_CARGO_DENY_VERIFICATION.md](../reviews/WP_R3A_CARGO_DENY_VERIFICATION.md).

| Check | Result |
|---|---|
| `cargo deny check` | Passed — `advisories ok, bans ok, licenses ok, sources ok`; non-fatal warnings: unmatched `sqlcipher-src@421.0.0` exception and unmatched global license allowances |
| Isolated exception fixtures | `sqlcipher-src 421.0.0+...` allowed via exact exception; `421.0.1`, `422.0.0`, `GPL-3.0-only`, and unrelated crate with `blessing`/`WTFPL` rejected; no global `blessing`/`WTFPL` allowlist; no exception rejected |
| Scope | `deny.toml`/report/AGENTS guidance only; no SQLCipher activation, schema freeze, or Cargo manifest/lock change; D-07 remains conditionally approved/not closed; ADR-0011 Proposed |

### WP-R3C cryptographic remediation research (2026-12-27)

Research/evidence only; no production pairing/TLS/auth code, no production crypto dependency, no schema/migration/SQLCipher change. See [reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](../reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md).

| Check | Result |
|---|---|
| Verdict | **NO-GO for M6/production pairing on current evidence; CONDITIONAL GO only for RFC 9382 P-256 research direction** |
| Advisory/candidates | `RUSTSEC-2026-0620` verified (`spake2 0.4.0`/`spake2-conflux 0.6.0` fail cargo-deny); `spake2 0.4.0`, `0.5.0-pre.0`, `spake2-conflux 0.6.0`, `cpace 0.1.0`, `opaque-ke 5.0.0-pre.0` rejected for SPAKE2 path; `pakery-spake2 0.6.2` P-256 unaudited candidate only (4/4 RFC 9382 P-256 Appendix B vectors, 9/9 harness checks; needs wrapper + audit/risk acceptance + exact pins/notices/CI); no approved PAKE or TLS provider (`aws-lc-rs`/CMake/PQ unvalidated) |
| Contract/schema findings | Pairing DTO strict-canonical-validation/additive-field/secret-hygiene/`/v1/auth/*` gaps confirmed; `pairing_session.secret_hash`/`short_code_hash` conflicts D-15 memory-only; `put_host_identity` upsert conflicts D-22; future additive migration `0002` design-only/blocked; no schema/code change |
| Decision state | D-06/D-21 OPEN; D-22 approved policy/implementation pending; D-15 approved with M1-06 conditions; D-07 conditionally approved/not closed; ADR-0010/0011 Proposed; schema v1 unfrozen; no production code/deps/schema changes |
| Verification note | WP-R3C §15.4 originally recorded 156 workspace tests; WP-R4 fresh runs on current HEAD recorded **222 passed, 0 failed, 1 ignored** on Rust 1.95.0 and Rust 1.100.1; WP-R5 corrected the WP-R3C record and added deny/toolchain detail (§15.4/§15.5) |

### WP-R4 independent M1/M2 integration review (2026-12-27)

Read-only review; no implementation or decision changes; report not staged/committed by WP-R4. See [reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](../reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md).

| Check | Result |
|---|---|
| Verdict | **M1 PARTIAL — NOT COMPLETE; M2 PARTIAL — NOT COMPLETE; M1/M2 integration PASS WITH CONDITIONS for implemented foundations; Wave 1A NOT READY for exit; no new authorization** |
| M1 findings | M1-01/02/03/04/05/06/08 PASS or PASS WITH CONDITIONS; **M1-07 PARTIAL** (no selection/estimate/model-card protocol golden fixtures, `ModelCardData` untested, voice-only blocking not evidenced end-to-end); M1 exit blocked by D-07/schema freeze, schema v1 conflicts/reconciliation, M1-06 conditions, M1-07 gap |
| M2 findings | P1-M2-01 PASS WITH CONDITIONS (mock/contract suite; engine test fake access/contract-suite hardening follow-up); S-1 PASS WITH CONDITIONS (Linux x64 conditional GO; D-05/ADR-0009 open); S-2 PARTIAL (WP-R3C NO-GO production); S-3 PARTIAL (ADR-0011 not accepted); M2 exit criterion was missing (WP-R5 adds proposed wording) |
| Integration findings | Dependency direction clean; no host composition/engine/real backend; missing storage→inference/platform→protocol integration tests; duplicate platform/protocol capability shapes; storage selection state-machine guards absent; pairing DTO/schema/host-identity/device/session/audit/origin gaps |
| Verification (Linux, HEAD at WP-R4) | Rust 1.95.0 pinned and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`, rustc 1.100.1, clippy 0.1.100, rustfmt 1.11.0-stable): fmt/clippy/tests/docs pass — **222 passed, 0 failed, 1 ignored** default and no-default; platform-only `-p veyra-platform --no-default-features` **59 passed, 0 failed, 0 ignored**; `cargo deny check` (0.22.2) passes with unmatched `sqlcipher-src@421.0.0` exception, five unmatched license allowances, three duplicate crates (`syn`, `windows-link`, `windows-sys`). Real Linux Secret Service test is `#[ignore]`d and was not rerun; no native Windows/macOS runtime; cross-target artifacts compile-only |
| CI/evidence scope | Historical at WP-R4: remote run #3 succeeded on `4c5bd3d`; then-current HEAD (`616c961`, ahead 3) had no remote CI evidence; `windows-2025` is Windows Server 2025 proxy, not Windows 11; `macos-15` CI not M7 native evidence; WP-R3B/R3C harnesses not rerun; Graphify/Obsidian MCP not refreshed by WP-R4. Current CI evidence is recorded in the 2026-12-30 follow-up subsection above |

### WP-R5 governance/status reconciliation (2026-12-27)

Documentation-only reconciliation of WP-R3C/WP-R4 findings into canonical governance/status/roadmap/backlog/architecture docs. See [reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md).

| Check | Result |
|---|---|
| Scope | Documentation only; no production code/tests/fixtures/manifests/lockfile/schema/migrations/CI/toolchain/ADR/decision-status changes; no source-code comment edits (deferred to WP-R6) |
| Decision states | D-06 OPEN; D-21 OPEN; D-07 conditionally approved NOT closed; D-22 policy approved/implementation pending; D-15 approved with conditions; ADR-0010/0011 Proposed; schema v1 unfrozen — verified unchanged |
| Verification | Relative-link check, `git diff --check`, stale-claim searches, complete diff review; no Cargo builds/tests run for docs-only package; Graphify/Obsidian MCP not refreshed (not claimed) |

### WP-R6 M1-07 acceptance closure and D-06-independent contract hardening (2026-12-27)

Code/tests/fixtures plus docs/comment cleanup; D-06-independent only; no decision/schema/pairing/milestone changes. See [reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md](../reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md).

| Check | Result |
|---|---|
| Scope | Added 5 protocol golden fixtures (`candidate_ref`, `target_device_ref`, `estimate_inputs_snapshot`, `resource_estimate`, `model_card_data`) and 4 golden tests; dedicated `ModelCardData`/subset tests in `veyra-core::selection`; missing/corrupt voice-profile/installation-state storage test; `ModelRepoInfo`/`RepositoryInfo` Phase 1 subset clarification; `ErrorCode` HTTP-status docs/test; stale D-15/D-07/pairing/DTO/`set_setting`/`put_host_identity` comment corrections. No pairing DTO/validation change, `/v1/auth/*`, crypto deps, schema/migration/SQLCipher, host-identity behavior, Cargo/deny/CI/toolchain change, or ADR/decision change |
| M1-07 result | **Contract/storage acceptance evidence closed** — golden fixtures/tests verify selection/estimate/model-card wire contracts including `Unrated` and optional/additive fields; `ModelCardData` tests verify construction/round-trip/Unrated/optional/no-fabricated-values/Phase 1 subset; storage test proves missing/corrupt bound STT/TTS rejects only that voice-binding save while text chat/TTS or text-only profile saves remain possible. **Runtime engine voice-blocked-only behavior remains M5-09 (not implemented).** M1 remains **PARTIAL/NOT COMPLETE** due to D-07/schema freeze, schema v1 conflicts/reconciliation and M1-06 conditions |
| Decision states | D-06/D-21 OPEN; D-07 conditionally approved NOT closed; D-22 approved/implementation pending; D-15 approved with conditions; ADR-0010/0011 Proposed; schema v1 unfrozen — unchanged |
| Verification (Linux, both toolchains) | Rust 1.95.0 pinned and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`): fmt/clippy/tests/docs pass — **231 passed, 0 failed, 1 ignored** default and `--no-default-features`; platform-only `-p veyra-platform --no-default-features` **59 passed, 0 failed, 0 ignored**; `git diff --check` exit 0. At WP-R6 time `cargo deny check` failed advisories on pre-existing `zbus 5.19.0` (RUSTSEC-2026-0724); **resolved by WP-R6A on 2026-12-28** (`zbus 6.9.0` via `zbus-secret-service-keyring-store 2.0.0`; deny now passes advisories/bans/licenses/sources) |
| Independent reviews | 4 read-only reviewers completed (`code-reviewer` protocol fixtures, `code-reviewer` core/storage, `architect` contract/comments, `security-reviewer` boundaries); blocking clippy findings (doc-markdown/too-many-lines/expect_used) were fixed without lint suppression; remaining review notes addressed (SecretBytes zeroization wording qualified, docs synced) |

### WP-R6A zbus security advisory remediation and dependency qualification (2026-12-28)

Dependency/security remediation for `RUSTSEC-2026-0724`; no D-15/D-07/D-22/D-06/D-21/ADR/schema decision changed. See [reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](../reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md).

| Check | Result |
|---|---|
| Remediation | Upgraded workspace `zbus-secret-service-keyring-store` `=1.0.1` → `=2.0.0` (published maintained 2026-12-23 release; `keyring-core ^1`, `secret-service ^6`, `zbus ^6`; MSRV 1.89; MIT OR Apache-2.0). `Cargo.lock` now resolves `secret-service 6.0.0` and `zbus 6.9.0` (historical; zbus superseded by WP-R8B `6.10.0`); removed `zbus 5.19.0`, `secret-service 5.2.0` and 37 other old async-io/zbus-5 packages; added 7 packages (158 total at WP-R6A, was 190). No advisory exception, suppression, incompatible patch, or custom adapter |
| Functional evidence | Real Linux Secret Service ignored test executed explicitly on new stack: `os_keychain_real_integration_round_trip` **1 passed, 0 failed** (GNOME Keyring via session D-Bus; creation/retrieval/replacement/key isolation/delete); platform unit/mock/fallback/fail-closed tests pass; Windows/macOS compile checks pass (`x86_64-pc-windows-msvc`, `aarch64-apple-darwin`), zbus absent from those target graphs |
| Verification (Linux, both toolchains) | Rust 1.95.0 pinned and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`): fmt/clippy/tests/docs pass — **232 passed, 0 failed, 1 ignored** default and `--no-default-features`; platform-only `-p veyra-platform --no-default-features` **59 passed, 0 failed, 0 ignored**; `cargo deny check` (0.22.2) passes: `advisories ok, bans ok, licenses ok, sources ok` (warnings: inactive SQLCipher exception, five unmatched allowances, duplicate `windows-link`/`windows-sys`; `syn` duplicate removed) |
| Decision states | D-15 approved with M1-06 conditions; D-07 conditionally approved NOT closed; D-22 approved/implementation pending; D-06/D-21 OPEN; ADR-0011 Proposed; schema v1 unfrozen — unchanged |
| Independent reviews | 3 read-only reviewers completed (`architect` dependency qualification PASS; `code-reviewer` platform integration PASS with limitations; `security-reviewer` PASS with limitations); no blockers; minor notices precision fixed; stale docs/report finalized by main agent |

### WP-R7 M2 contract-suite and integration hardening (2026-12-28)

Environment: Linux x86_64 (Ubuntu 26.04.1), Rust 1.95.0 pinned MSRV and Rust 1.100.1
(`RUSTUP_TOOLCHAIN=stable`, rustc `20ddd0171`, Clippy `0.1.100`, rustfmt `1.11.0-stable`),
cargo-deny 0.22.2. See
[reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md](../reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md).

| Check | Result |
|---|---|
| Scope | Hardened `veyra-inference` contract suite to 22 cases (descriptor, R3 tool-call assembly/index/id/name/`FinishReason::ToolCalls`, R5 all seven operations + stream `Error` with exact `code()`+`retryable()`, buffered-event cancellation rule, cooperative event cap, negative faulty-adapter tests); added default-on testing-only `mock` feature (`--no-default-features` mock-free build); added core `ScriptedInferenceRuntime` behind `test-util` and engine-only-core test proof; added `veyra-host` storage→inference integration test and typed platform→protocol capability reconciliation/helper; documented CI no-default proposal only (no `.github/workflows/ci.yml` edit); no real adapter/M3–M7/schema/SQLCipher/ADR/owner-decision change |
| Verification (Linux, both toolchains) | Rust 1.95.0 pinned and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`): fmt/clippy/tests/docs pass — **252 passed, 0 failed, 1 ignored** default and `--no-default-features` (feature unification caveat documented); platform-only `-p veyra-platform --no-default-features` **59 passed, 0 failed, 0 ignored**; inference-only `-p veyra-inference --no-default-features` **3 passed, 0 failed, 0 ignored** (mock-free library/test build); `cargo clippy -p veyra-inference --no-default-features --all-targets --locked -- -D warnings` and `cargo doc -p veyra-inference --no-default-features --no-deps --locked` with `-D warnings` pass; `git diff --check` exit 0; `cargo deny check` passes (`advisories ok, bans ok, licenses ok, sources ok`; same non-fatal warnings) |
| Focused tests | Inference 29 tests (`contract_suite` 11, `mock_backend` 8, `runtime_manager` 7, `suite_metadata` 3); core 59 unit + 14 architecture guard; engine 2 scripted-runtime port tests; host 4 integration tests (3 platform/protocol + 1 storage/inference) |
| Decision states | D-05 OPEN; D-06 OPEN; D-07 conditionally approved NOT closed; D-15 approved with M1-06 conditions; D-21 OPEN; D-22 approved/implementation pending; ADR-0009/0010/0011 Proposed; schema v1 unfrozen; M1/M2 NOT complete; M2 exit wording remains proposed; no later authorization — unchanged |
| Independent reviews | 3 read-only reviewers completed (`code-reviewer`, `security-reviewer`, `test-engineer`); findings and fixes recorded in the WP-R7 report |

### WP-R8 M1-06 platform secret-storage closure (2026-12-28; A2/A3 reviews closed 2026-12-29)

Environment: Linux x86_64 (Ubuntu 26.04.1), Rust 1.95.0 pinned and Rust 1.100.1
(`RUSTUP_TOOLCHAIN=stable`, rustc `20ddd0171`, Clippy `0.1.100`, rustfmt `1.11.0-stable`),
cargo-deny 0.22.2, GNOME Keyring/Secret Service reachable via session D-Bus. Cross-target
compile/clippy used installed `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` std
targets — **compile-only, not native runtime evidence**. See
[reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](../reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md).

| Check | Result |
|---|---|
| Implementation | macOS extended-ACL verification via narrow audited `acl_get_fd_np(fd, ACL_TYPE_EXTENDED)` check (reject any non-NULL ACL, fail closed on lookup errors other than ENOENT); Windows feature-gated `windows-file-fallback` backend: local fixed NTFS volume required, strict raw path/ADS/reserved-name validation, ancestor/root/target reparse checks, protected owner-only DACL via SDDL/SECURITY_ATTRIBUTES, owner/SID/protected-DACL/ACE bounds verification on every handle, handle-based rename/delete, default Windows build remains fail-closed `Unsupported`; no D-15 crypto/format/AAD/zeroization changes; no plaintext fallback |
| Tests | Pure Windows path validation tests (4, including path/component length bounds and longest derived must-fit-within-259-unit assertions) run on Linux; macOS ACL negative test added (not run locally); Windows feature negative/roundtrip tests added (not run locally); existing fallback/tamper/permission/symlink/FIFO/redaction/fail-closed tests pass; real Linux Secret Service round-trip **1 passed** |
| Verification (Linux, both toolchains) | Rust 1.95.0 and 1.100.1: fmt/clippy/tests/docs pass — **256 passed, 0 failed, 1 ignored** default and `--no-default-features`; platform-only `-p veyra-platform --no-default-features` **63 passed, 0 failed, 0 ignored**; platform default **64 passed, 1 ignored**; `cargo deny check` passes (`advisories ok, bans ok, licenses ok, sources ok`; same non-fatal warnings); cross-target `cargo clippy -p veyra-platform --all-targets --locked -- -D warnings` passes for Windows default, Windows `--features windows-file-fallback`, and macOS (pinned toolchain); `git diff --check` exit 0 |
| Native platform evidence | **Unavailable locally at WP-R8**: no native Windows 11 Credential Manager/fallback runtime or macOS 14+ Keychain/ACL runtime evidence; Windows/macOS results were compile/clippy only. Subsequent WP-R8D/native macOS 15 CI verified the ACL rejection test (see follow-up subsection below); macOS Keychain integration remains unverified, native Windows 11 runtime evidence remains outstanding, and Windows file fallback remains disabled by default pending native verification |
| Decision states | D-05 OPEN; D-06 OPEN; D-07 conditionally approved NOT closed; D-15 approved with M1-06 conditions; D-21 OPEN; D-22 approved/implementation pending; ADR-0009/0010/0011 Proposed; schema v1 unfrozen; M1/M2 NOT complete; no later authorization — unchanged |
| Independent reviews | Pre-implementation `security-reviewer` completed with findings F1–F11 (all addressed); post-implementation security review completed **PASS WITH REQUIRED FIXES** (length bounds, ACE SID validation, doc fix applied; residual risks accepted); post-implementation code review completed **PASS WITH FIXES** (4 Low findings fixed: superscript COM/LPT reserved names, 185-unit root bound with derived-path tests, existing-parent docs, redundant post-publication validation removed) — details/limitations in the WP-R8 report; both post-implementation reviews are source-only and not native runtime evidence |

### WP-R8B/WP-R8C/WP-R8D/WP-R8E platform secret-storage follow-up (2026-12-30)

Environment: Linux x86_64 local validation (Rust 1.95.0 pinned and Rust 1.100.1
`RUSTUP_TOOLCHAIN=stable`) plus GitHub Actions macOS 15 and Windows Server 2025 proxy jobs;
WP-R8E was documentation-only. See
[reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md](../reviews/WP_R8E_PLATFORM_SECRET_STORAGE_STATUS_RECONCILIATION_REPORT.md).

| Check | Result |
|---|---|
| WP-R8B dependency advisory remediation | **COMPLETE** (`5135c28639f6c7d47234f7f367ba7c8288575361`, `Cargo.lock` only): `zbus 6.9.0` → `6.10.0`, `zbus_macros 6.10.0`, `zbus_utils 6.2.1`; added `zocket 0.3.0`/`zruntime 0.3.1` while compatible older versions remain; `RUSTSEC-2026-0740` removed from the active graph; `cargo deny check` passes (non-fatal warnings include duplicate `windows-link`/`windows-sys`/`zocket`/`zruntime`); Linux dual-toolchain fmt/clippy/tests/docs and real Linux Secret Service round-trip passed |
| WP-R8C native macOS ACL diagnostic | **COMPLETE (diagnostic only, unmerged)** — branch `diagnostic/macos-root-directory-acl`, commit `c5afc802e1820a9f71439c444ec335998f7e12ee`, test-only changes; `chmod +a`/`ls -lde` confirmed root ACL attachment and `acl_get_file()` retrieval, but protected root `open()` returned `EACCES` before a descriptor existed (old code classified generic I/O), while the protected key-file ACL path worked; branch/commit remain intact and unmerged into `main` |
| WP-R8D macOS ACL error-classification fix | **COMPLETE AND NATIVE MACOS 15 CI VERIFIED** — commit `a3cea3accde27ffc9ab3eeab773feda2f6f2d391` maps `Errno::ACCESS` in `open_existing_root()` to `PlatformError::Invalid(UNSAFE_PERMISSIONS_REASON)` while preserving fail-closed descriptor ACL validation, `O_NOFOLLOW`, owner/mode checks and existing error mappings; merged via PR #1 as `26503a893b5c065f82b831ff2c425f0dd8949221` |
| CI evidence | Branch CI run #10 (`52695300023`, `workflow_dispatch`, branch `fix/macos-root-acl-error-classification`, commit `a3cea3a`) succeeded: six required jobs + Optional SQLCipher manual job passed; Dependency review skipped. Post-merge CI run #12 (`52723911801`, push to `main`, commit `26503a8`) succeeded: six required jobs passed; Dependency review and Optional SQLCipher skipped by design and not claimed as passed |
| Native macOS 15 test evidence and limitations | Post-merge macOS job log confirms `macos_extended_acl_is_rejected_on_root_and_key_files ... ok`; platform test binary reports `6 passed; 0 failed; 1 ignored`. Ignored test is `os_keychain_real_integration_round_trip` (requires unlocked OS keychain), so **native macOS 15 ACL test VERIFIED**, **native macOS Keychain integration NOT YET VERIFIED**. This is not M7 native evidence and does not close the broader macOS 14+ Apple Silicon evidence requirement |
| Remaining M1-06 conditions | Native Windows 11 Credential Manager/fallback runtime evidence remains outstanding (`windows-2025` is a Windows Server 2025 proxy, not Windows 11); **Windows file fallback DISABLED BY DEFAULT**; M6-02 unlock/passphrase UX outstanding; D-22 reset/recovery remains M6/M7; schema reconciliation/`host_identity.key_storage` remain before schema freeze; M1-06 remains COMPLETE WITH CONDITIONS, NOT fully closed; **M1 and M2 remain NOT complete** |
| WP-R8D local Linux validation | `/tmp/opencode/wp_r8d_validation.log` (outside repository): Rust 1.95.0 and 1.100.1 fmt/clippy/workspace tests/docs pass — **256 passed, 0 failed, 1 ignored** default and `--no-default-features`; platform default **64 passed, 1 ignored**, platform no-default **63 passed, 0 ignored**; cross-target clippy pass for Windows default, Windows `--features windows-file-fallback`, and macOS (compile-only); `cargo deny check` passes |
| WP-R8E documentation reconciliation | Documentation-only: updated `docs/status/CURRENT_STATUS.md`, `docs/PHASE_1_BACKLOG.md`, `docs/ROADMAP.md`, `docs/reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md`, `docs/reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md`, `docs/reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md` and added the WP-R8E report; historical findings preserved via dated addenda; no production code/tests/Cargo/lockfile/CI/license/ADR changes; no push |
| Decision states | D-01/D-02/D-03/D-15/D-22 approvals unchanged; D-05/D-06/D-21 OPEN; D-07 conditionally approved NOT closed; ADR-0009/0010/0011 Proposed; schema v1 unfrozen; SQLCipher inactive; no production PAKE/TLS/pairing authorization; WP-R3C NO-GO for M6 production pairing; no Wave 1B/M3 or M4–M7 authorization; Phase 1 completion not authorized; WP-R9A planning-only; HexStrike NOT APPROVED — unchanged |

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
- Rust: 1.95.0 (MSRV, pinned by `rust-toolchain.toml`) and `RUSTUP_TOOLCHAIN=stable`
  resolving to rustc 1.100.1 (with clippy 0.1.100/rustfmt 1.11.0-stable), installed via
  rustup at `~/.cargo/bin` (not on the non-interactive `PATH`). The named `1.100.1`
  toolchain lacks local clippy/rustfmt components; CI installs components explicitly per
  matrix toolchain.
- Tooling used locally: `cargo-deny` 0.22.2 (CI-aligned, `~/.cargo/bin`), `cargo-cyclonedx`
  0.5.10 in `/tmp/opencode` (not project dependencies); `graphify` 0.9.115; git 2.53.0.
- Knowledge tooling: Obsidian vault config under `.obsidian/`; `.graphifyignore` present;
  no global configuration modified. Obsidian MCP was historically unavailable; WP-R4/WP-R5
  did not refresh Graphify/Obsidian MCP and do not claim a refresh.

## 6. Next steps

1. **M0 is complete** — remote CI run #1 passed on all executed jobs; no M0 condition remains.
   Preserve the distinction: `windows-2025` CI is a Windows Server 2025 proxy, not Windows 11
   verification, and `macos-15` CI is not M7 native evidence.
2. **Wave 1A is in progress; WP-R1/WP-R2/M1-06/WP-R3A/WP-R3B/WP-R3C/WP-R4/WP-R5/WP-R6/WP-R6A/WP-R7/WP-R8/WP-R8B/WP-R8C/WP-R8D/WP-R8E recorded;
   M1 and M2 are NOT complete (WP-R4; WP-R7 hardened M2 contract/integration evidence only; WP-R8 hardened M1-06 platform secret-storage implementation; WP-R8B/C/D resolved dependency advisory and macOS ACL error-classification verification, with macOS Keychain/Windows 11/M6-02 conditions remaining).** WP-R3C research (2026-12-27) is **NO-GO for
   M6/production pairing on current evidence; CONDITIONAL GO for RFC 9382 P-256 research
   direction only**; D-06/D-21 remain OPEN; ADR-0010/0011 Proposed; D-07 conditionally
   approved/not closed; schema v1 unfrozen/plaintext at rest; no `StorageCipher`/SQLCipher;
   no real user data. M1 remains blocked on D-07/schema freeze, schema v1 conflicts/
   reconciliation and M1-06 conditions (native macOS Keychain integration unverified; native
   Windows 11 runtime evidence outstanding; Windows file fallback disabled by default; M6-02
   UX outstanding; WP-R6 closed the M1-07 contract/storage acceptance evidence gaps; runtime
   voice-blocked-only behavior remains M5-09); M2 remains blocked on S-1/D-05,
   S-2/D-06/D-21/WP-R3C conditions and S-3/D-07/ADR-0011; M4 adapters remain gated.
3. **CI/evidence follow-up:** `main`/`origin/main` = merge commit `26503a8` (PR #1
   integrating WP-R8D); post-merge CI run #12 (`52723911801`) succeeded on `26503a8`;
   WP-R8D branch CI run #10 (`52695300023`) succeeded on `a3cea3a`; native macOS 15 ACL test
   passed (`6 passed; 0 failed; 1 ignored`; ignored = `os_keychain_real_integration_round_trip`);
   Dependency review and Optional SQLCipher were skipped by design in run #12 and are not
   claimed as passed; `windows-2025` is a Windows Server 2025 proxy, not Windows 11.
   WP-R7/WP-R8/WP-R8B/WP-R8C/WP-R8D/WP-R8E did not edit `.github/workflows/ci.yml`;
   WP-R7/WP-R8 CI proposals remain documentation-only. Local Linux verification on WP-R8D
   passed **256 tests/1 ignored** default and no-default, platform default 64 passed/1
   ignored, platform-only no-default 63 passed; cargo-deny passes with non-fatal warnings
   (inactive SQLCipher exception, five unmatched license allowances, duplicate
   `windows-link`/`windows-sys`/`zocket`/`zruntime`). WP-R8E is documentation-only (no
   Cargo/CI run claimed); the WP-R8E branch commit is local/unpushed and has no remote CI
   evidence yet (owner handles push).
4. **M1-06/M1-07 conditions:** WP-R8 implemented Windows owner-only ACL/reparse-point
   hardening behind the non-default `windows-file-fallback` feature and the macOS extended
   ACL check; WP-R8B replaced `zbus 6.9.0` with `6.10.0` and removed `RUSTSEC-2026-0740`;
   WP-R8C diagnosed macOS root ACL `EACCES`; WP-R8D maps `Errno::ACCESS` to invalid
   permissions and is merged as `26503a8`; **native macOS 15 ACL test VERIFIED** in
   post-merge CI; **native macOS Keychain integration NOT YET VERIFIED** (ignored test
   requires an unlocked OS keychain) and **native Windows 11 Credential Manager/fallback
   runtime NOT YET VERIFIED** (`windows-2025` proxy is not Windows 11); **Windows file
   fallback DISABLED BY DEFAULT**; **M6-02 unlock/passphrase UX OUTSTANDING**;
   `host_identity.key_storage` label must be resolved before schema freeze; macOS 14+ Apple
   Silicon/M7 native evidence remains. **WP-R6 closed the
   M1-07 selection/estimate/model-card fixtures, `ModelCardData` tests and profile/voice
   storage evidence; M5-09 retains end-to-end runtime voice-blocked-only behavior.** Do not
   start Wave 1B/M4–M7 or production pairing code without their gates.
   **Supply-chain follow-up:** WP-R6A (2026-12-28) resolved `RUSTSEC-2026-0724` by upgrading
   `zbus-secret-service-keyring-store` to 2.0.0 (`secret-service 6.0.0` / historical `zbus
   6.9.0`); WP-R8B (2026-12-30) resolved `RUSTSEC-2026-0740` by updating `Cargo.lock` to
   `zbus 6.10.0` (`zbus_macros 6.10.0`, `zbus_utils 6.2.1`; `zocket 0.3.0`/`zruntime 0.3.1`
   added while compatible older versions remain); `cargo deny check` passes without
   exception/suppression, and the real Linux Secret Service round-trip passes. No owner
   decision is needed for WP-R6A/WP-R8B; owner handles pushing the local WP-R8E commit.
5. **WP-R3C/WP-R3B conditions before M6:** decide D-06/D-21; accept/reject `pakery-spake2
   0.6.2` P-256 conditional candidate (independent audit or explicit owner risk acceptance +
   Veyra wrapper + exact pins/notices/CI) or defer; validate TLS provider (`aws-lc-rs` vs
   `ring`); reconcile memory-only pairing schema and contract/DTO/secret-hygiene/local-admin
   gaps; close WP-R3B/WP-R3C conditions. No production PAKE or TLS provider is approved.
6. **Before any SQLCipher/M7-01 activation:** complete D-07 condition 7 (key-check/hardening
   design), activate/pin the dependency, run `cargo-deny` (WP-R3A local 0.22.2 passed; remote
   CI verification required), verify resolved lockfile/default-feature graph do not include
   `sqlcipher-src 422.0.0`, and complete Windows/macOS builds plus M7-06 native evidence.
   Schema v1 must remain unfrozen until D-07 is closed and ADR-0011 accepted.
7. Remaining gates: D-07 conditionally approved but NOT closed — mandatory conditions +
   ADR-0011 acceptance before M1-04 schema v1 freeze / real user data / M7; D-05 before M4;
   **S-2/WP-R3B + WP-R3C evidence with NO-GO for M6/production, D-06 + D-21 OPEN, ADR-0010
   Proposed before M6**; D-15/D-22 approved 2026-12-25 — M1-06 storage implementation
   complete with conditions, D-15 M6-02 UX/conditions and D-22 M6/M7 remain; D-18 provisional
   constants before M3-08 (Wave 1B); D-09 before M5-07. Wave 1B (M3) begins only after M2
   and M1 schema freeze (D-07 conditions closed/ADR-0011 accepted); M4 after S-1/D-05; M6
   after S-2/D-06/D-21 and WP-R3C conditions; M7 after D-07 conditions + security review;
   Phase 1 completion requires all gates, real Windows 11/macOS 14+ Apple Silicon evidence
   and exit criteria. Phase 2 remains gated on Phase 1 exit criteria, D-08/D-10/D-12 and
   decisions D-16…D-20/D-24.
8. **Security assessment program (WP-R9A, 2026-12-30, documentation-only):**
   [SECURITY_ASSESSMENT_PLAN.md](../SECURITY_ASSESSMENT_PLAN.md) and the
   [WP-R9A report](../reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT.md) define the
   tool-independent assessment program, environment/authorization rules, vulnerability
   management, Phase 1–11 matrix, Phase 1 placement (incremental during M6 as eligible
   surfaces appear and gates are satisfied; comprehensive during M7 hardening/Phase 1
   closure) and proposed release gates. **No formal assessment has been performed**;
   HexStrike MCP is an unevaluated candidate only (read-only public-source desk review;
   not installed/configured/integrated/launched/executed); proposed gates await owner
   approval; no decision/ADR/authorization/scope or Free/Pro boundary changed. Subsequent
   WP-R8B/C/D/E verification does not alter WP-R9A's planning-only status or HexStrike's
   unapproved status.
