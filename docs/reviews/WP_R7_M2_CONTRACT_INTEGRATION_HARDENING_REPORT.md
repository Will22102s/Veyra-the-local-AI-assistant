# Veyra — WP-R7 M2 Contract-Suite and Integration Hardening Report

- **Status:** **COMPLETE** — M2 contract-suite, feature-policy, engine-test-fake and integration hardening delivered; **M2 remains PARTIAL / NOT COMPLETE** and no later milestone is authorized.
- **Date:** 2026-12-28
- **Work package:** WP-R7 — M2 Contract-Suite and Integration Hardening
- **Reviewed repository state:** branch `main`, HEAD `41f201de944aa1694f533b198fc36477c0c12c71` (`docs: reconcile Veyra Phase 1 governance and status`), equal to `origin/main`
- **Scope:** Inference contract-suite hardening, `mock` feature policy, core-level engine-test fake, storage→inference integration coverage, platform→protocol capability reconciliation, `--no-default-features` assessment and CI proposal only. **No** real llama.cpp/OpenAI adapter, **no** M3–M7 implementation, **no** schema/migration/SQLCipher/schema-freeze change, **no** ADR or owner-decision change, and **no** CI workflow edit.
- **Related:** [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [RUST_WORKSPACE_DESIGN.md](../RUST_WORKSPACE_DESIGN.md), [WP_R4_M1_M2_INTEGRATION_REVIEW.md](WP_R4_M1_M2_INTEGRATION_REVIEW.md), [PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](PHASE_1_WP_R1_M2_RECOVERY_REPORT.md), [WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md](WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md)

> **Purpose:** close the WP-R4/WP-R1 M2 contract-suite and integration-test conditions without adding a production adapter or weakening any governance/security boundary. All WP-R7 changes are unstaged/uncommitted.

---

## 1. Executive verdict

**WP-R7 is COMPLETE.** The targeted WP-R4 gaps (I-08, I-09, G-11, G-12, G-13, G-14, G-19, G-20) and WP-R1 findings (F2, F4, F6, F7, F8) are addressed within M2 hardening scope:

| Area | Verdict | Evidence |
|---|---|---|
| Contract-suite hardening | **PASS** | 22-case suite: descriptor check, R1/R6 scripted replay, R3 tool-call assembly (index/id/name/arguments/`FinishReason::ToolCalls`), R4 missing usage, R2 pre-cancelled + buffered-event cancellation, R5 all seven operations + generic stream `Error` with exact `code()` + `retryable()` equality, cooperative event cap; negative faulty-adapter tests prove detectors fail |
| `MockBackend` feature policy | **PASS with documented residual** | `veyra-inference` declares default-on testing-only `mock` feature; mock-dependent tests are `#![cfg(feature = "mock")]`; `cargo test -p veyra-inference --no-default-features --locked` runs only 3 mock-independent metadata tests; no-default docs build passes. Default-on risk for future production composition is documented (see §6/§15) |
| Core engine-test fake | **PASS** | `ScriptedInferenceRuntime` in `veyra-core::testing` behind non-default `test-util`; 4 core unit tests + 2 `veyra-engine` port tests; engine remains dependent only on `veyra-core` (architecture guard passes) |
| Storage→inference integration | **PASS** | `crates/veyra-host/tests/storage_inference.rs`: persisted `SqliteStorage` installation → `RuntimeManager` → testing-only `MockBackend` lifecycle/generate/unload |
| Platform→protocol reconciliation | **PASS** | `veyra_host::platform_capabilities_dto` typed helper (no JSON round-trip) + 3 host integration tests reconciling 9 ordered platform capabilities with protocol DTO and sparse 2-capability fixture |
| `--no-default-features` / CI | **PASS (assessment + proposal only)** | Workspace no-default verified 252 passed/1 ignored with documented feature unification (`keychain`, `mock`, `test-util`); platform-only 59 passed; inference-only 3 passed + no-default Clippy/doc pass; `.github/workflows/ci.yml` **not modified**; CI steps proposed in `RUST_WORKSPACE_DESIGN.md` §12 |
| Dual-toolchain verification | **PASS** | Rust 1.95.0 pinned and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`): fmt/clippy/tests/docs pass — **252 passed, 0 failed, 1 ignored** default and no-default; `cargo deny check` passes; `git diff --check` exit 0 |
| Independent reviews | **PASS with minor/residual notes** | 3 read-only reviewers (`security-reviewer`, `test-engineer`, `code-reviewer`) completed; actionable findings fixed; default-on `mock` residual accepted and documented |
| Decision states | **PRESERVED** | D-05 OPEN; D-06 OPEN; D-07 conditionally approved NOT closed; D-15 approved with M1-06 conditions; D-21 OPEN; D-22 approved/implementation pending; ADR-0009/0010/0011 Proposed; schema v1 unfrozen; M2 exit wording remains proposed; M1/M2 NOT COMPLETE; no later authorization |

**M2 is not promoted to complete.** WP-R7 strengthens M2 contract/integration evidence only; owner confirmation of the proposed M2 exit wording and all gated spike/decision conditions remain outstanding. No owner decision is required by WP-R7 itself.

---

## 2. Exact repository HEAD and baseline working-tree state

Verified at start and final:

| Item | Value |
|---|---|
| Branch | `main` |
| HEAD | `41f201de944aa1694f533b198fc36477c0c12c71` — `docs: reconcile Veyra Phase 1 governance and status` |
| Tracking | `main...origin/main` (equal; HEAD == `origin/main`) |
| Pre-existing owner-local modifications (preserved untouched) | `.obsidian/app.json`, `.obsidian/appearance.json`, `.obsidian/core-plugins.json` |
| Pre-existing untracked owner files (preserved) | `.commandcode/settings.json`, `.commandcode/taste/taste.md`, `docs/reviews/GIT_COMMIT_PUSH_REPORT.md` |
| Ignored local/generated content | `.opencode/` (including per-task checkpoint), `graphify-out/`, `target/` |
| `.DataByte AI/` | **Absent** from the working tree; not created or modified |
| Staged changes at start/final | **None** |
| WP-R7 report at start | Absent; created by WP-R7 |
| Remote CI | HEAD `41f201de` equals `origin/main`; remote CI run `52205441715` succeeded on `41f201de` (session baseline). WP-R7 working-tree changes are unstaged/uncommitted and have no remote CI evidence |
| Scope discipline | No staging/commit/push/amend/reset/clean/stash; no workflow edit; no destructive Git; no owner artifact overwritten |

---

## 3. WP-R7 scope and constraints

Authorized scope executed:

1. Harden the `veyra-inference` adapter contract suite and `MockBackend` error hooks.
2. Settle the `MockBackend` `mock` feature policy and verify a mock-free build.
3. Implement a richer core-level engine-test fake without violating `veyra-engine` → `veyra-core` only.
4. Add persisted storage → inference integration coverage and platform → protocol capability typed reconciliation.
5. Assess workspace `--no-default-features` behavior and propose CI changes without editing workflows.
6. Update authoritative contract/workspace/status/vault docs and produce this report.

Explicitly **not** done: no real llama.cpp/OpenAI adapter, no `RuntimeManager` queue/memory reservation/restart/health implementation (M4-04), no M3–M7 work, no schema/migration/`0001_initial.sql` change, no SQLCipher activation or schema freeze, no pairing/TLS/auth code, no ADR/owner-decision change, no zbus/keyring downgrade or advisory suppression, no CI workflow edit, no commit/push.

---

## 4. Gap-to-change traceability

| Source gap | Change delivered |
|---|---|
| WP-R4 G-11 / I-08; WP-R1 F2/F4/F6/F7/F8 | Expanded `contract_suite.rs` to 22 cases; descriptor check; R3 assembly validation; R5 all targets + stream `Error`; exact-vs-category rule documented and enforced; buffered-event cancellation rule documented/enforced; cooperative event cap (`with_max_stream_events`, default 1024); negative detector tests; `mock` feature; mock-free docs build |
| WP-R4 G-12 / I-08 | `veyra_core::testing::ScriptedInferenceRuntime` behind non-default `test-util`; engine crate test proof (`crates/veyra-engine/tests/scripted_runtime.rs`); architecture guard still passes with engine→core-only dev-dependency |
| WP-R4 G-13 / I-09 | `crates/veyra-host/tests/storage_inference.rs`; `veyra_host::platform_capabilities_dto` + `crates/veyra-host/tests/platform_protocol_capabilities.rs` |
| WP-R4 G-14 | Assessed workspace feature unification (`keychain`, `mock`, `test-util`), added platform-only and inference-only no-default verification, proposed CI steps in `RUST_WORKSPACE_DESIGN.md` §12; no workflow edit |
| WP-R4 G-19 / I-09 | Typed platform→protocol conversion helper and serialization-equality/order tests; no duplicate wire types introduced |
| WP-R4 G-20 / docs | Synced `INTERFACE_CONTRACTS.md`, `RUST_WORKSPACE_DESIGN.md`, `CURRENT_STATUS.md`, `agent-context.md`, `AGENTS.md`, `Home.md`, `PHASE_1_BACKLOG.md`, `PHASE_0_READINESS.md`; refreshed Graphify |

---

## 5. Contract-suite hardening

`crates/veyra-inference/src/contract_suite.rs` now records **22 cases** (`ContractCase::ALL`):

- `Setup`, `Descriptor` (non-empty id/name/version; exact match when `expected_descriptor` set)
- `R1TextWithUsage`, `R1Reasoning`, `R1ToolCallValid`, `R1NoUsage`
- `R2PreCancelled`, `R2MidStreamCancellation`
- `R3MalformedToolCall`
- `R4MissingUsage`
- `R5ProbeError`, `R5GenerateError`, `R5CapabilitiesError`, `R5LoadError`, `R5UnloadError`, `R5CountTokensError`, `R5EmbedError`, `R5StreamError`
- `R6TextReplay`, `R6ReasoningReplay`, `R6ToolCallReplay`
- `Unload`

Key semantics:

- **R3 tool-call validation:** valid tool-call stream must finish with `FinishReason::ToolCalls`; `ToolCallDelta` fragments must arrive before the matching `ToolCallCompleted`, supply non-empty stable id/name at least once per index, concatenate to the completed JSON arguments, and every completed index must have delta fragments; duplicate completed indexes, orphan deltas/completed indexes and id/name changes are rejected. Malformed `ToolCallCompleted` JSON must normalize to a terminal `VeyraError::Protocol` error and must not emit `ToolCallCompleted`.
- **R5 exact mapping:** every injected error operation and generic stream `Error` must produce a stable snake_case `code()` exactly equal to the expected error's `code()` and the same `retryable()`. Same-category errors with different codes fail (clarified in `INTERFACE_CONTRACTS.md` §3 and `ContractHooks` docs).
- **R2 cancellation:** pre-cancelled token yields only `Finished(Cancelled)`; after mid-stream `cancel`, buffered events are discarded and the next yielded event must be `Finished(Cancelled)`, followed by end-of-stream with no leftovers. Documented in `INTERFACE_CONTRACTS.md` §3.
- **Cooperative event cap:** `ContractFixture::with_max_stream_events` (default 1024) bounds yielded events per stream; this is explicitly **not** a wall-clock deadline. Library code adds no runtime/timer; a permanently `Poll::Pending` stream still relies on the caller's harness timeout (documented residual, matching WP-R1 F6 decision).
- **Scenario script:** `ContractScenario::StreamError` added (partial text delta then mapped `Error` terminal); `stream_error_expected()` exported; `check_stream_error_case` also verifies the scripted prefix before the terminal.
- **Negative detector tests:** `crates/veyra-inference/tests/contract_suite.rs` uses faulty adapters to prove failures for descriptor mismatch/empty id/name/version, tool-call finish reason/id/name/arguments/missing delta id+name, exact error mismatch (generate and probe), stream-error mismatch, buffered event after cancel, trailing events after terminal, setup-failure recording/cleanup, and cooperative cap exhaustion.
- **Mock-independent metadata:** `crates/veyra-inference/tests/suite_metadata.rs` (3 tests) verifies stable 22-case names/catalog, canonical scenario single-terminal invariants, and fixture defaults; runs in `--no-default-features`.

Test counts (`veyra-inference`, default features): `contract_suite` 11, `mock_backend` 8, `runtime_manager` 7, `suite_metadata` 3 = **29 tests** (baseline 19; +10).

---

## 6. `MockBackend` feature policy and error hooks

- `crates/veyra-inference/Cargo.toml` declares `[features] default = ["mock"]; mock = []`; `mock` is documented as testing-only and never a production runtime.
- `src/lib.rs` gates `pub mod mock` and mock re-exports behind `#[cfg(feature = "mock")]`; crate docs use plain `MockBackend` text so `RUSTDOCFLAGS="-D warnings" cargo doc -p veyra-inference --no-default-features --no-deps --locked` passes.
- `crates/veyra-inference/tests/{contract_suite,mock_backend,runtime_manager}.rs` are `#![cfg(feature = "mock")]`; `suite_metadata.rs` is mock-independent. `cargo test -p veyra-inference --no-default-features --locked` passes with **3 passed, 0 failed, 0 ignored** (lib/other targets 0 tests).
- `MockBackend` implements `ContractHooks` error injection for all seven `ContractErrorTarget` variants via an `injected_errors` map; `reset_errors` clears only injected errors without clobbering configured capabilities, scripts, token-count/embed results or health. A direct table-driven test covers inject → exact error → reset → normal operation for all seven targets, plus target isolation and state preservation.
- `crates/veyra-host/Cargo.toml` requests `veyra-inference = { workspace = true, features = ["mock"] }` only as a **dev-dependency** for integration tests.

**Accepted residual (code-reviewer Medium):** `mock` is default-on, so the "never production" boundary is convention/documentation-only; no current production crate/binary depends on `veyra-inference` (only host dev-dependency), so there is no present production impact. `RUST_WORKSPACE_DESIGN.md` §5 and `lib.rs` docs now state that future production dependencies on `veyra-inference` must use `default-features = false` (or the workspace should make `mock` non-default) before M4/M6 composition. This residual is recorded for the M4/M6 review gate.

---

## 7. Core `ScriptedInferenceRuntime` and engine test boundary

- Added `ScriptedInferenceRuntime` in `crates/veyra-core/src/testing.rs` behind the existing `#[cfg(any(test, feature = "test-util"))]` module gate (non-default `test-util`).
- Supports queued scripted event sequences (single-terminal validation), configurable probe/capabilities/load/unload/generate/count_tokens/embed results and errors, deterministic unique `mh_<uuidv7>` handles, loaded-handle validation, request/call inspection, pre-cancelled streams (not consuming a script), mid-stream cancellation discarding buffered events and malformed tool JSON normalization to `VeyraError::Protocol("malformed tool arguments")`.
- Core unit tests cover queued scripts/state tracking, cancellation/error scripts/generate-error counter, script validation/malformed JSON, configured count_tokens/embed results and unloaded-handle rejection (4 new tests; core unit 55 → **59**).
- `crates/veyra-engine/Cargo.toml` adds only test dev-dependencies (`veyra-core` with `test-util`, `futures`, `tokio-util`); **no** `veyra-inference` edge. `crates/veyra-engine/tests/scripted_runtime.rs` (2 tests) consumes the fake through `Arc<dyn InferenceRuntime>` for a tool-call stream and cancellation/mapped-error scenarios. Architecture guard tests (14) still pass, including engine→core-only.

---

## 8. Storage→inference integration test

`crates/veyra-host/tests/storage_inference.rs` (1 test) exercises:

1. `SqliteStorage::open_in_memory` with deterministic `FakeClock`/`FakeIdGenerator` (provisional plaintext test store; no real user data).
2. `ModelRegistry::register` with `VerifiedRegistration` (fixture identity/installation/license/verified artifact) then `get_installation` returns the persisted installation.
3. `RuntimeManager::new(MockBackend)` exposed as `Arc<dyn InferenceRuntime>`: descriptor/probe/capabilities, `ensure_loaded(&persisted)`, scripted `generate` event collection, captured request, call/queue counters, `unload`, unloaded-handle `ModelNotFound`, and storage re-read unchanged.

`crates/veyra-host/Cargo.toml` adds minimal production deps (`veyra-platform`, `veyra-protocol`) for the typed helper and test dev-deps (`veyra-core` test-util, `veyra-inference` mock, `veyra-storage`, `futures`, `serde_json`, `tokio`, `tokio-util`); host does **not** depend on `veyra-client` and architecture guard passes. Root `Cargo.toml` adds workspace path entries for `veyra-protocol`, `veyra-inference`, `veyra-storage`; `Cargo.lock` changes only workspace-member dependency entries (no external package/version change).

---

## 9. Platform→protocol capability reconciliation

- `crates/veyra-host/src/lib.rs` adds `pub fn platform_capabilities_dto(&PlatformCapabilities) -> PlatformCapabilitiesDto`, mapping explicitly through shared core `PlatformCapability`/`PlatformCapabilityStatus` (no serde round-trip), preserving report order.
- `crates/veyra-host/tests/platform_protocol_capabilities.rs` (3 tests):
  - 9-capability platform report converts typed, preserves canonical order and per-item capability/status/`status_of`, serializes identically to `PlatformCapabilities`, and DTO round-trips.
  - `FileFallback` and `None` secret-storage capability statuses/reasons survive conversion and serialization equality.
  - Sparse 2-capability protocol fixture (`platform_capabilities.json`) remains a valid DTO without fabrication; converted platform report has 9 serialized capabilities with `secure_storage` matching platform status.
- Host remains a skeleton for M6 behavior; this helper is the only production host code added by WP-R7.

---

## 10. `--no-default-features` assessment and CI proposal

Observed behavior (verified via `cargo tree -p veyra-host -e features --no-default-features --locked` and test runs):

- `cargo test --workspace --locked --no-default-features` runs **252 passed / 1 ignored** because feature unification enables `veyra-platform/keychain` via `veyra-host`/`veyra-hostd` default dependencies, `veyra-inference/mock` via `veyra-host` dev-dependency, and `veyra-core/test-util` via engine/host test dev-dependencies. It is a workspace compatibility check, **not** proof that these features are disabled.
- Package-scoped checks prove the feature-off paths: `cargo test -p veyra-platform --no-default-features --locked` (**59 passed, 0 ignored**) and `cargo test -p veyra-inference --no-default-features --locked` (**3 passed, 0 ignored**), plus inference-only no-default Clippy and `cargo doc` with `-D warnings`.

**CI proposal only (documentation in `RUST_WORKSPACE_DESIGN.md` §12; `.github/workflows/ci.yml` unmodified):** add future CI steps/jobs for
`cargo test -p veyra-platform --no-default-features --locked`,
`cargo test -p veyra-inference --no-default-features --locked`,
`cargo clippy -p veyra-inference --no-default-features --all-targets --locked -- -D warnings`, and
`RUSTDOCFLAGS="-D warnings" cargo doc -p veyra-inference --no-default-features --no-deps --locked`.
Optional SQLCipher job remains a placeholder until D-07 conditions are closed and ADR-0011 accepted; real Linux Secret Service evidence remains opt-in/recorded; release SBOM verification remains a release-pipeline follow-up.

---

## 11. Documentation and governance updates

Updated in the same change set:

- `docs/INTERFACE_CONTRACTS.md` §3/§3.1/§8: 22-case suite, R3 ordering/id/name/arguments rules, exact-vs-category R5 mapping (`code()` + `retryable()`), buffered-event cancellation rule, cooperative event cap/no wall-clock deadline, `mock` feature policy, `ScriptedInferenceRuntime`, host integration coverage, contract-test obligation note (real adapters gated; M2 not complete).
- `docs/RUST_WORKSPACE_DESIGN.md` §2/§5/§11/§12: feature table/status (`mock` default-on testing-only; `test-util`), no-default feature-unification caveat, testing layout, CI proposal (no workflow edit), future production `default-features = false` note.
- `docs/status/CURRENT_STATUS.md`: WP-R7 phase/CI state, what-exists rows, WP-R7 verification subsection, counts and next steps.
- `docs/agent-context.md`, `AGENTS.md`, `docs/Home.md`: WP-R7 resume/status/report links and corrected inference/host/engine descriptions.
- `docs/PHASE_1_BACKLOG.md`: M2 status/P1-M2-01 row (WP-R7 hardened conditions; M2 still NOT complete; exit wording remains proposed for owner confirmation).
- `docs/PHASE_0_READINESS.md`: M2 milestone row and implementation snapshot include WP-R7; no authorization changed.
- Graphify refreshed locally: `graphify update .` exit 0, **3801 nodes / 9062 edges / 232 communities** in gitignored `graphify-out/` (AST-only; one warning that `tree_sitter_sql` is not installed, unchanged from tooling limitation).

---

## 12. Independent review findings

Three independent read-only reviewers were launched after implementation (no file edits by reviewers):

| Assignment | Agent | Session ID | Verdict / summary |
|---|---|---|---|
| R1 | `security-reviewer` | `ses_d442e295dffe5MzgasWW4HcBCm` | **PASS** — no confirmed security vulnerabilities. Scope boundaries respected: no production pairing/TLS/auth, no schema/SQLCipher/zbus change, feature gating real, host edges allowed/no client dep, error redaction unchanged, docs honest. Low/Informational notes: default-on `mock` future risk; workspace no-default unification documented; status doc sync requested (completed); working-tree hygiene. |
| R2 | `test-engineer` | `ses_d442e295affehlM7xvuf0eOFNF` | **PASS WITH MINOR GAPS** — focused tests pass; negative detectors narrower than documented rule surface; `MockBackend` all-target reset only indirect; sparse-fixture assertion weak; stale docs noted. Actioned: added R3 missing-delta id/name negative, probe exact-mapping negative, stream-error prefix check, descriptor empty name/version negatives, all-seven-target reset test, stronger platform order/serialization assertions, exact engine event assertion, core fake configuration/unloaded tests, stale docs synced. |
| R3 | `code-reviewer` | `ses_d442e295effetP5DPUoCUqcFKw` | **Findings present (1 Medium, 4 Low), no Critical/High** — (M) default-on `mock` boundary convention-only → accepted residual documented with future `default-features = false` requirement (no current production dep); (L1) no-default docs broken intra-doc link → fixed and verified; (L2) R3 validator missing delta id/name/order enforcement → enforced + negative test + docs updated; (L3) reset coverage not all targets → table-driven all-7 test added; (L4) missing report link/summary inaccuracies → report created, R6 wording corrected, `test-util` feature-unification caveat added. |

No reviewer findings remain blocking. The accepted Medium residual (default-on `mock` feature) is explicitly recorded in §6/§15 for M4/M6 review.

---

## 13. Dual-toolchain verification results

Environment: Linux x86_64 (Ubuntu 26.04.1 local), cargo-deny 0.22.2 (`~/.cargo/bin`). Commands run from repository root with `PATH="$HOME/.cargo/bin:$PATH"`.

### 13.1 Rust 1.95.0 (pinned MSRV)

`rustc 1.95.0 (59807616e 2026-04-14)`, `cargo 1.95.0 (f2d3ce0bd 2026-03-21)`, `clippy 0.1.95`, `rustfmt 1.9.0-stable`, `cargo-deny 0.22.2`.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 (0 warnings) |
| `cargo test --workspace --locked` | exit 0 — **252 passed, 0 failed, 1 ignored** |
| `cargo test --workspace --locked --no-default-features` | exit 0 — **252 passed, 0 failed, 1 ignored** (feature unification caveat §10) |
| `cargo test -p veyra-platform --no-default-features --locked` | exit 0 — **59 passed, 0 failed, 0 ignored** (47 + 7 + 5 across targets) |
| `cargo test -p veyra-inference --no-default-features --locked` | exit 0 — **3 passed, 0 failed, 0 ignored** (`suite_metadata`) |
| `cargo clippy -p veyra-inference --no-default-features --all-targets --locked -- -D warnings` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p veyra-inference --no-default-features --no-deps --locked` | exit 0 |
| `cargo deny check` | exit 0 — `advisories ok, bans ok, licenses ok, sources ok` (warnings: unmatched `sqlcipher-src@421.0.0` exception, five unmatched license allowances, duplicate `windows-link`/`windows-sys`; zbus only `6.9.0`, `zbus@5.19.0` absent) |
| `git diff --check` | exit 0 |

### 13.2 Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`)

`rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `clippy 0.1.100`, `rustfmt 1.11.0-stable`.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 (0 warnings) |
| `cargo test --workspace --locked` | exit 0 — **252 passed, 0 failed, 1 ignored** |
| `cargo test --workspace --locked --no-default-features` | exit 0 — **252 passed, 0 failed, 1 ignored** |
| `cargo test -p veyra-platform --no-default-features --locked` | exit 0 — **59 passed, 0 failed, 0 ignored** |
| `cargo test -p veyra-inference --no-default-features --locked` | exit 0 — **3 passed, 0 failed, 0 ignored** |
| `cargo clippy -p veyra-inference --no-default-features --all-targets --locked -- -D warnings` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p veyra-inference --no-default-features --no-deps --locked` | exit 0 |
| `cargo deny check` | exit 0 — `advisories ok, bans ok, licenses ok, sources ok` (same non-fatal warnings) |
| `git diff --check` | exit 0 |

Focused breakdown: `veyra-core` 59 unit + 14 architecture; `veyra-engine` 2; `veyra-host` 3 platform/protocol + 1 storage/inference = 4; `veyra-inference` 11 contract_suite + 8 mock_backend + 7 runtime_manager + 3 suite_metadata = 29. Baseline was 232 passed/1 ignored; WP-R7 adds 20 tests (core +4, inference +10, engine +2, host +4) and removes none.

---

## 14. `cargo deny check`, dependency/feature graph, and zbus integrity

- `cargo deny check` (0.22.2) passes `advisories`, `bans`, `licenses`, `sources` on both toolchains; non-fatal warnings unchanged: inactive `sqlcipher-src@421.0.0` exception, five unmatched license allowances (`BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `ISC`, `Zlib`), duplicate `windows-link`/`windows-sys` (no `syn` duplicate).
- zbus graph unchanged from WP-R6A: `cargo tree -i zbus --locked` shows `zbus v6.9.0` via `secret-service 6.0.0` / `zbus-secret-service-keyring-store 2.0.0` / `keyring-core 1.0.0`; `cargo tree -i zbus@5.19.0 --locked` finds no package; `RUSTSEC-2026-0724` remains removed with no exception/suppression.
- `Cargo.lock` diff adds only workspace-member dependency entries for `veyra-engine` and `veyra-host` (no external package additions/removals/version changes; 158 packages unchanged).
- Architecture guard tests pass with new edges: `veyra-engine` → only `veyra-core` (dev), `veyra-host` production deps only `veyra-platform`/`veyra-protocol` and dev deps within allowed set, no `veyra-client`; no cycle; `veyra-core` remains dependency-light.
- No `.github/workflows/ci.yml` change (`git diff --stat -- .github` empty); SQLCipher inactive; no schema/migration change (`crates/veyra-storage` untouched).

---

## 15. Decision-state verification, limitations, and no later authorization

**Decision/governance states verified unchanged:**

- D-05 OPEN; ADR-0009 Proposed; M4 adapters not implemented.
- D-06 OPEN; ADR-0010 Proposed; WP-R3C NO-GO for M6/production pairing on current evidence; no approved PAKE/TLS provider; no pairing implementation.
- D-07 conditionally approved Option A direction, **NOT closed**; ADR-0011 Proposed; schema v1 unfrozen; provisional plaintext-at-rest storage baseline; no `StorageCipher`/SQLCipher; no real user data.
- D-15 approved with M1-06 conditions (Windows file fallback ACL hardening, macOS extended ACL check, native Windows/macOS keychain evidence, M6-02 unlock UX outstanding).
- D-21 OPEN; D-22 approved policy, implementation pending M6/M7.
- D-09 before M5-07; D-18 before M3-08; Phase 2 decisions unchanged.
- M1 and M2 remain **PARTIAL / NOT COMPLETE**; M2 exit wording remains proposed for owner confirmation; Wave 1B/M3 and gated M4–M7 remain gated; Phase 1 completion not authorized. No new authorization created by WP-R7.

**Limitations / residual risks:**

1. **No production adapter exists.** The contract suite runs only against testing-only `MockBackend` and test-local faulty wrappers; real llama.cpp/OpenAI adapters remain gated (S-1/D-05) and are not verified by this package.
2. **Default-on `mock` residual.** `veyra-inference` default features include `mock`; the testing-only boundary is enforced by convention/docs and absence of production dependencies today. Future M4/M6 composition must use `default-features = false` or make `mock` non-default; this is documented and recorded from code review.
3. **No wall-clock stream deadline.** The suite enforces an optional cooperative event cap only; a permanently pending stream still depends on the caller's test harness timeout. Adding a timer would require a runtime/time dependency not justified in M2 library code.
4. **Workspace `--no-default-features` unification.** Workspace-wide no-default still enables `keychain`, `mock` and `test-util` through composition/dev-dependencies; only package-scoped platform-only/inference-only commands prove those feature-off paths. CI proposal not yet implemented (no workflow edit authorized in WP-R7).
5. **Linux-only evidence.** No native Windows/macOS runtime evidence; `windows-2025`/`macos-15` CI distinctions remain; no remote CI for the unstaged WP-R7 working tree.
6. **Graphify warning.** `graphify update .` succeeded but warns `tree_sitter_sql` is not installed so the `.sql` schema contributed no graph symbols; graph output is gitignored/regenerable.
7. **Integration coverage scope.** Storage→inference test covers the successful persisted-installation lifecycle; it does not cover storage error paths, cancellation through `RuntimeManager`, or real download/verification pipelines (M3/M5). Platform→protocol tests cover conversion/serialization reconciliation, not M6 host `/v1/info` composition.

**No later milestone or Phase 1 completion is authorized.**

---

## 16. Final unstaged Git status

All WP-R7 changes remain **unstaged/uncommitted**; `git diff --cached --stat` is empty; no commit/push/amend/reset/clean/stash was performed. Pre-existing owner-local `.obsidian/*.json` modifications, `.commandcode/`, and `docs/reviews/GIT_COMMIT_PUSH_REPORT.md` were preserved; `.DataByte AI/` is absent.

### 16.1 WP-R7 files changed

Modified:
- `Cargo.toml`, `Cargo.lock`
- `crates/veyra-core/src/testing.rs`
- `crates/veyra-engine/Cargo.toml`
- `crates/veyra-host/Cargo.toml`, `crates/veyra-host/src/lib.rs`
- `crates/veyra-inference/Cargo.toml`, `crates/veyra-inference/src/{contract_suite,lib,mock}.rs`
- `crates/veyra-inference/tests/{contract_suite,mock_backend,runtime_manager}.rs`
- `docs/INTERFACE_CONTRACTS.md`, `docs/RUST_WORKSPACE_DESIGN.md`
- `docs/status/CURRENT_STATUS.md`, `docs/agent-context.md`, `AGENTS.md`, `docs/Home.md`
- `docs/PHASE_1_BACKLOG.md`, `docs/PHASE_0_READINESS.md`

Created (untracked):
- `crates/veyra-engine/tests/scripted_runtime.rs`
- `crates/veyra-host/tests/platform_protocol_capabilities.rs`
- `crates/veyra-host/tests/storage_inference.rs`
- `crates/veyra-inference/tests/suite_metadata.rs`
- `docs/reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md` (this report)

Ignored local checkpoint:
- `.opencode/agent-state/active-task-wp-r7.md`

### 16.2 Preserved pre-existing owner work

- Modified `.obsidian/app.json`, `.obsidian/appearance.json`, `.obsidian/core-plugins.json`
- Untracked `.commandcode/settings.json`, `.commandcode/taste/taste.md`, `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`
- Ignored `.opencode/`, `graphify-out/`, `target/`

### 16.3 Final `git status --porcelain=v1 -uall` snapshot

```text
 M .obsidian/app.json
 M .obsidian/appearance.json
 M .obsidian/core-plugins.json
 M AGENTS.md
 M Cargo.lock
 M Cargo.toml
 M crates/veyra-core/src/testing.rs
 M crates/veyra-engine/Cargo.toml
 M crates/veyra-host/Cargo.toml
 M crates/veyra-host/src/lib.rs
 M crates/veyra-inference/Cargo.toml
 M crates/veyra-inference/src/contract_suite.rs
 M crates/veyra-inference/src/lib.rs
 M crates/veyra-inference/src/mock.rs
 M crates/veyra-inference/tests/contract_suite.rs
 M crates/veyra-inference/tests/mock_backend.rs
 M crates/veyra-inference/tests/runtime_manager.rs
 M docs/Home.md
 M docs/INTERFACE_CONTRACTS.md
 M docs/PHASE_0_READINESS.md
 M docs/PHASE_1_BACKLOG.md
 M docs/RUST_WORKSPACE_DESIGN.md
 M docs/agent-context.md
 M docs/status/CURRENT_STATUS.md
?? .commandcode/settings.json
?? .commandcode/taste/taste.md
?? crates/veyra-engine/tests/scripted_runtime.rs
?? crates/veyra-host/tests/platform_protocol_capabilities.rs
?? crates/veyra-host/tests/storage_inference.rs
?? crates/veyra-inference/tests/suite_metadata.rs
?? docs/reviews/GIT_COMMIT_PUSH_REPORT.md
?? docs/reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT.md
```
