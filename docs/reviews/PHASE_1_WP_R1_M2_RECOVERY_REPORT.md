# Veyra — Phase 1 WP-R1 Report: M2-01 Inference Infrastructure Recovery

- **Status:** **WP-R1 COMPLETE** (2026-12-25) — P1-M2-01 implementation completed, reviewed and verified; **M2 milestone is NOT complete** (see §10)
- **Date:** 2026-12-25
- **Work package:** WP-R1 — finish the interrupted P1-M2-01 implementation (continuation of Wave 1A recovery)
- **Base commit:** `30bcd2d9ae8c9a144788189afbf61b17ec4893ca` (`docs(m0): record external CI closure and mark M0 complete`)
- **Preceding preservation commit:** `c1ebbbf` (`chore(wave1a): preserve interrupted M1 foundation, protocol, platform and spike reports`) — contains the pre-existing uncommitted Wave 1A work recovered in the prior recovery session
- **Related:** [PHASE_1_WAVE_1A_RECOVERY_REPORT.md](PHASE_1_WAVE_1A_RECOVERY_REPORT.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) (M2), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md) §3–§4, [ADR-0002](../adr/ADR-0002-runtime-agnostic-inference-port.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [agent-context.md](../agent-context.md)

> Scope discipline: WP-R1 changed only `crates/veyra-inference/` (the recovered M2-01 crate),
> the M2 backlog/agent-context status and this report. No M1 storage work, no schema freeze,
> no M4 adapters, no pairing implementation, no open-decision changes and no GUI/future
> features were started. No user-facing contract, ADR or decision was altered.

---

## 1. Summary

The interrupted OpenCode session (A7, `ses_d54dacadeffe9KJO5rS0PlPA1C`) had written the
`veyra-inference` implementation files but stopped after `cargo clippy` reported 7 errors,
before formatting, tests, or any M2 report. WP-R1:

1. formatted the crate (11 `rustfmt` diffs resolved);
2. resolved all 7 clippy errors through refactoring with **no lint suppressions**;
3. added 19 inference tests covering the shared contract suite on `MockBackend`, engine-facing
   `RuntimeManager` delegation through `Arc<dyn InferenceRuntime>`, and testing-only mock
   integrity;
4. made the testing-only status of `MockBackend` explicit in docs and tests;
5. commissioned an independent read-only code review (Command Code agent
   `bg-1-245e98e5`), reconciled its findings (no blockers), and fixed the actionable Low
   findings;
6. ran the full workspace verification matrix (all green) and synchronized backlog,
   agent-context and Graphify.

---

## 2. Existing implementation examined (before WP-R1)

| File | State found | Notes |
|---|---|---|
| `crates/veyra-inference/Cargo.toml` | Modified (untracked baseline) | Depends on `veyra-core`, `async-trait`, `futures-core`, `serde_json`, `tokio-util`; `tokio` dev-dependency only |
| `src/lib.rs` | Modified | Exports `RuntimeBackend`, `RuntimeManager`, `MockBackend` set and contract-suite types |
| `src/backend.rs` (110 lines) | Present | Internal `RuntimeBackend` adapter trait (descriptor/probe/capabilities/load/unload/generate + default `count_tokens`/`embed`) |
| `src/manager.rs` (100 lines) | Present | Minimal pass-through `RuntimeManager` implementing `veyra_core::ports::InferenceRuntime`; queue/memory reservation/lazy restart explicitly deferred to M4-04 |
| `src/mock.rs` (615 lines) | Present | Deterministic `MockBackend`, `MockScript`, `validate_script`, deterministic handles, scripted stream with cancellation/malformed-tool-JSON handling; implemented `ContractHooks` |
| `src/contract_suite.rs` (1027 lines) | Present | Reusable adapter contract suite for rules R1–R6: `ContractScenario`, `ContractFixture`, `ContractHooks`, `ContractCase` (14 cases), `run_contract_suite` |
| `tests/` | **Absent** | Zero inference tests; contract suite never executed |

Pre-WP-R1 gate state (recovery session, 2026-12-25):
`cargo fmt --all -- --check` failed with 11 diffs in `src/{contract_suite,mock}.rs`;
`cargo clippy --workspace --all-targets --locked -- -D warnings` failed with 7 errors in
`veyra-inference`; workspace tests were 116 passed with 0 inference tests.

---

## 3. Formatting fixes

- Ran `cargo fmt -p veyra-inference`; all 11 `rustfmt` diffs in
  `crates/veyra-inference/src/contract_suite.rs` and `src/mock.rs` are resolved, plus the new
  `tests/` files are formatted.
- Verified: `cargo fmt --all -- --check` → exit 0.

## 4. Clippy fixes (7 errors, no suppressions)

No `#[allow]` attribute or lint-level change was added anywhere in the crate.

| Clippy error | Location (pre-fix) | Fix |
|---|---|---|
| `too_many_lines` (106/100) | `contract_suite.rs:78` `scenario_script` | Split the match arms into six private per-scenario helpers (`text_with_usage_script`, `reasoning_script`, `tool_call_valid_script`, `no_usage_script`, `mid_stream_cancellation_script`, `malformed_tool_call_script`); the public function dispatches by scenario. Event sequences are unchanged (now pinned by a test, §5). |
| `too_many_lines` (111/100) | `contract_suite.rs:546` `run_contract_suite` | Extracted `record_setup_failure` (Setup failure + "not run: setup failed" for the remaining cases) and `record_scripted_cases` (four scripted runs + seven recorded cases). All 14 cases are still recorded once; execution/recording order is preserved. |
| `collapsible_if` ×3 | `contract_suite.rs` `setup` (`expected_health`, `expected_capabilities`, `expected_handle`) | Collapsed nested `if`/`if let` into let-chains (`if let Some(expected) = ... && ...`). Semantics identical. |
| `collapsible_if` ×1 | `mock.rs:601` `MockInferenceStream::poll_next` | Collapsed the malformed-tool-call check into a let-chain. Semantics identical. |
| `redundant_guards` ×1 | `contract_suite.rs:819` `check_malformed_tool_call` | Replaced `Some(InferenceEvent::Error { error }) if matches!(error, VeyraError::Protocol(_))` with the pattern `Some(InferenceEvent::Error { error: VeyraError::Protocol(_) })`; error-detail arms preserved. |

Verified: `cargo clippy --workspace --all-targets --locked -- -D warnings` → exit 0.

## 5. Contract tests added (`crates/veyra-inference/tests/contract_suite.rs`, 6 tests)

`run_contract_suite` is now actually executed against `MockBackend` through `ContractHooks`:

| Test | What it verifies |
|---|---|
| `contract_suite_passes_on_mock_backend` | Runs all 14 `ContractCase` checks (Setup, R1 text/reasoning/tool-call/no-usage, R2 pre-cancelled + mid-stream cancellation, R3 malformed tool call, R4 missing usage, R5 probe/generate errors, R6 exact replay, Unload); asserts every case is present and passed, `all_passed()` true, no failed cases |
| `contract_suite_accepts_expected_setup_values` | `expected_health`, `expected_capabilities` and deterministic `expected_handle` are accepted by setup |
| `contract_suite_reports_setup_failure_when_capabilities_are_missing` | Setup failure is recorded and every remaining case (incl. `Unload`) is recorded as `not run: setup failed: …` |
| `contract_suite_unloads_model_when_expected_handle_mismatches` | Post-load setup validation failure unloads the model (review F1 fix; `MockBackend::loaded_handles()` empty) |
| `canonical_scenario_scripts_match_documented_sequences` | Pins exact event sequences for all six `ContractScenario` values and `validate_script` acceptance (review F3 fix; guards the clippy refactor) |
| `contract_suite_detects_events_after_terminal` | Runs the suite against a test-local faulty adapter (`TrailingEventBackend`) that emits an event after the terminal; asserts Setup passes while `R1TextWithUsage` fails with "events followed the terminal" and `R6TextReplay` fails (review F2 fix; proves the suite's detectors fire) |

## 6. RuntimeManager verification (`tests/runtime_manager.rs`, 7 tests) and mock tests (`tests/mock_backend.rs`, 6 tests)

All manager tests call the manager through `Arc<dyn InferenceRuntime>` (the engine-facing
port) to verify delegation:

| Test | What it verifies |
|---|---|
| `manager_delegates_descriptor_probe_and_capabilities` | Descriptor equals `mock_descriptor()` with `RuntimeKind::Mock`; probe and per-model capabilities delegate; unknown model identity → `ModelNotFound` (`model_not_found`) |
| `manager_delegates_load_unload_and_wraps_single_backend` | `ensure_loaded` returns a handle bound to installation/model; `unload` delegates; second unload and generate on unloaded handle → `ModelNotFound`; `backend()` points to the single configured backend |
| `manager_delegates_generate_stream_and_request` | Scripted `TextDelta`/`Usage`/`Finished` events stream in order; request captured by backend; call count and script consumption correct |
| `manager_delegates_cancellation_and_preserves_script` | Pre-cancelled token yields only `Finished(Cancelled)` and does not consume the script; mid-stream cancel yields a cancellation terminal, then `None` |
| `manager_propagates_backend_errors_and_reports_missing_scripts` | Probe/generate/load errors propagate with stable categories (`RuntimeUnavailable` retryable, `Timeout`, `ResourceExhausted`); generate with no queued script → `Internal` |
| `manager_surfaces_protocol_error_for_malformed_tool_arguments` | Malformed `ToolCallCompleted` JSON becomes a terminal `Protocol` error and never surfaces as a valid completion |
| `manager_delegates_count_tokens_and_embed` | Default `count_tokens` → `Ok(None)`; configured `Some(42)`; default `embed` → `Unsupported`; configured response returned |

Mock tests (`tests/mock_backend.rs`): testing-only descriptor (`id: "mock"`, `kind: Mock`),
no fabricated capabilities (unconfigured/unknown model → `ModelNotFound`), honest
`count_tokens`/`embed` defaults, script validation (empty / no terminal / duplicate terminal /
events after terminal rejected; enqueue failure leaves queue empty), deterministic unique
handles bound to the installation, `MockLoadBehavior::{Deterministic, Fixed, Fail, Sequence}`
behavior, script consumption, pre-cancel non-consumption, configured generate errors, and
unknown-handle rejection.

### Scope notes (not invented)

- **Backend registration/selection:** M2-01 `RuntimeManager` wraps exactly one configured
  `RuntimeBackend` (constructed via `RuntimeManager::new`; exposed by `backend()`). Multi-
  backend registration/selection is explicitly deferred to M4-04 and was not implemented or
  claimed.
- **Model/runtime compatibility checks:** M2-01 exposes per-model capability discovery
  (`capabilities(&ModelIdentity)`) and the runtime descriptor (`RuntimeKind::Mock` here).
  There is no compatibility-policy API in M2-01 (M3-07/M4); none was invented. Unknown-model
  capability lookup deterministically returns `ModelNotFound`.

## 7. Mock backend integrity (testing-only)

- Module docs and `MockBackend` docs now state explicitly that it is testing-only, performs
  no I/O, loads no model and performs no real inference, reports `RuntimeKind::Mock`, never
  fabricates capabilities (only `set_capabilities`-configured models are known), defaults
  `count_tokens` to `Ok(None)` and `embed` to `Unsupported`, and must not be used as a
  production runtime.
- `MockBackend::new` docs clarify that the injectable descriptor must use `RuntimeKind::Mock`
  (`mock_descriptor()`/`Default` do); feature-gating the mock behind a future `mock` feature
  remains deferred to the target M4 feature layout (`RUST_WORKSPACE_DESIGN.md`).
- Tests assert descriptor kind `Mock`, honest defaults and no fabricated capabilities (§6).

---

## 8. Subagent review

- **Assignment B1 — independent code review (read-only).** Invoked with the Command Code
  `agent` tool, requested `subagent_type: "code-reviewer"`, background run returned confirmed
  agent ID **`bg-1-245e98e5`**; `agent_output` reported `status: completed` and the report was
  received and reconciled. Transparency note: the returned report header printed `agent:
  general` even though `code-reviewer` was requested; the review scope was read-only code
  review and no files were changed by the reviewer.
- **Scope:** all of `crates/veyra-inference/` (manifest, `src/*.rs`, `tests/*.rs`) and the
  dependency/port boundary with `veyra-core`; context from `PHASE_1_BACKLOG.md` P1-M2-01,
  `INTERFACE_CONTRACTS.md` §3/§4, ADR-0001/ADR-0002, `RUST_WORKSPACE_DESIGN.md` and the Wave
  1A recovery report.
- **Verdict:** **no blocking findings**; P1-M2-01 acceptance criteria judged met in source
  review (contract suite passes on mock; engine can test without a real backend). Reviewer
  did not run cargo commands (source review); the primary agent ran and recorded the gates
  in §9.
- **Findings and disposition (all Low/Nit):**

| ID | Severity | Finding | Disposition |
|---|---|---|---|
| F1 | Low | Contract suite could leave a model loaded when post-load setup validation failed | **Fixed** — `fail_after_load` calls `unload` on handle-binding/expected-handle failure and reports cleanup failure; test added |
| F2 | Low | No negative/self-tests proving contract-suite failure detectors fire | **Partially fixed** — trailing-event faulty adapter test added; other detector branches remain an improvement opportunity |
| F3 | Low | Canonical scenario scripts not pinned; R6 replay is self-referential | **Fixed** — canonical scenario sequence test added |
| F4 | Low | Suite coverage limits (R3 tool-call checks partial; R5 only probe/generate; no exact replay for some scenarios; descriptor unchecked) | **Deferred** — documented limitation for M4 real-adapter hardening |
| F5 | Low | `ContractCase::ALL` doc said "in report order" but execution order differs | **Fixed** — doc corrected; use `ContractReport::case` for lookup |
| F6 | Low | No wall-clock deadline around stream polling | **Documented** — suite docs note callers must supply the harness timeout; no runtime added to library code |
| F7 | Nit | Testing-only invariant is by convention (`MockBackend::new` accepts any descriptor); no `mock` feature | **Documented** `new` contract; feature layout deferred to M4 per workspace design |
| F8 | Low (hypothesis) | Mid-stream cancellation check requires the next event to be the cancellation terminal | **Recorded as open interpretation question** for M4/contracts; no contract change made in WP-R1 |
| F9 | Nit | `RuntimeManager::backend()` public surface used only by tests | **No change** — retained for composition-root access |

---

## 9. Exact verification results (WP-R1, executed 2026-12-25)

Environment: Linux x86_64 (Ubuntu 26.04.1), active pinned toolchain `rustc 1.95.0` /
`cargo 1.95.0`; stable 1.100.1 installed but not re-run in this package.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **Exit 0** — clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **Exit 0** — no warnings/errors |
| `cargo test --workspace --locked` | **Exit 0** — **135 passed, 0 failed**: core 51 unit + 14 architecture guards; platform 25 unit + 5 integration; protocol 14 unit + 7 golden; inference 6 `contract_suite` + 6 `mock_backend` + 7 `runtime_manager` (inference lib unit 0) |
| `cargo test --workspace --locked --no-default-features` | **Exit 0** — **135 passed, 0 failed** |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **Exit 0** — clean |
| Architecture guard tests | Included in `cargo test --workspace` — 14/14 pass (`crates/veyra-core/tests/architecture.rs`) |
| `cargo deny check` | **Not run** — `cargo-deny` is not installed in this environment (`error: no such command: deny`); reported rather than silently skipped |

---

## 10. Remaining limitations and remaining M2 work

**WP-R1 (P1-M2-01) is complete. The M2 milestone is NOT complete and is not marked complete.**

Remaining M2-scope items:

- **P1-S1 (llama.cpp sidecar):** spike report complete (conditional GO on Linux x64);
  ADR-0009 remains Proposed and D-05/D-04 remain open (owner decisions); the Rust adapter
  contract-suite run, reasoning live test and Windows/macOS execution are follow-up evidence
  for M4/M7, not WP-R1.
- **P1-S2 (pairing/TLS):** research findings complete; no compiled prototype, no executed
  test vectors, no go/no-go. ADR-0010 remains Proposed; D-06/D-21/D-22 remain open.
- **P1-S3 (encryption at rest):** spike report complete (conditional recommendation);
  ADR-0011 remains Proposed and D-07/D-15/D-22 remain open; schema v1 is not frozen.
- **M2 completion report:** not written; this WP-R1 report is the P1-M2-01 state record. M2
  completion awaits the spike decisions/follow-ups above.
- **M4 (separate milestone, gated):** M4-02 `llamacpp` adapter, M4-03 `openai_compat`
  adapter, M4-04 runtime-manager queue/memory reservation/lazy restart, M4-05 production
  normalization/token counting. Not implemented and not authorized (S-1 + D-05 gate).
- **Contract-suite hardening deferred (review F2/F4/F6/F8):** negative tests for remaining
  detector branches, fuller R3/R5/R6/descriptor coverage, optional deadline hook, and the
  mid-stream cancellation interpretation question for real streaming adapters.
- **Mock feature gating:** `MockBackend` is compiled unconditionally; the target `mock`
  feature flag from `RUST_WORKSPACE_DESIGN.md` is deferred to M4.
- **`cargo deny check`:** unavailable locally; must be run where cargo-deny is installed.
- **Windows/macOS native evidence:** remains M7.
- **Known documentation drift outside WP-R1:** `ARCHITECTURE.md`, `SYSTEM_COMPONENTS.md`,
  `STORAGE_DESIGN.md`, `RUST_WORKSPACE_DESIGN.md` still claim M1-04/M1-05 storage
  implementation that does not exist, and M1/M2 completion reports referenced from the spike
  reports are missing. Recorded in the Wave 1A recovery report; to be corrected in WP-R2.

---

## 11. Git status

- Branch `main`; local only (no push; GitHub credentials unavailable).
- Base commit `30bcd2d9ae8c9a144788189afbf61b17ec4893ca` (M0 closure docs; ahead of
  `origin/main`).
- `c1ebbbf` — `chore(wave1a): preserve interrupted M1 foundation, protocol, platform and spike
  reports`: the pre-existing uncommitted Wave 1A work (root manifests/lockfile, `veyra-core`,
  `veyra-protocol`, `veyra-platform`, modified docs, three spike reports and the Wave 1A
  recovery report) preserved in its own commit so the WP-R1 commit can remain scoped and the
  final HEAD remains buildable. It is a recovery checkpoint, not a milestone completion
  claim; known doc drift is recorded in the recovery report.
- WP-R1 commit (the commit containing this report) — `crates/veyra-inference/` (Cargo.toml,
  `src/` including the clippy/doc fixes, `tests/`), this report, `docs/PHASE_1_BACKLOG.md`,
  `docs/agent-context.md` and the WP-R1 link in `docs/Home.md`. Nothing from M1, storage,
  spike research, adapters, pairing or future features is included.
- `.commandcode/` (Command Code local state) remains untracked and intentionally uncommitted.
- After the WP-R1 commit the working tree is clean except `.commandcode/`; HEAD compiles and
  passes all 135 tests (`cargo test --workspace --locked`).

---

## 12. Recommended next work package

**WP-R2 (not started; requires a separate authorized prompt): complete the interrupted
M1-04/M1-05 provisional `veyra-storage` baseline and reconcile canonical docs.**

- **Scope:** `veyra-storage` SQLite open/pragmas, provisional **unfrozen** schema per
  `STORAGE_DESIGN.md` §3 behind an isolated `StorageCipher` boundary (no SQLCipher
  linkage/dependency before D-07), migration harness, repository contracts; `ExportBundle` in
  `veyra-core`; export + passphrase-encrypted backup archive (isolated from D-07 DB
  encryption) + delete cascades; contract/migration/round-trip/delete/backup tests. Fold in
  the documentation-drift corrections (M1-04/M1-05 claims, missing M1/M2 reports,
  `CURRENT_STATUS`, `Home`, `AGENTS.md`, `agent-context`, Graphify/Obsidian sync).
- **Dependencies/gates:** S-3 evidence exists; **schema must remain unfrozen until D-07 is
  decided**; no SQLCipher feature/dependency before D-07; D-15/D-22 untouched; do not start
  M4/M6/M7 or Wave 1B.
- **Complexity:** Medium–Large (one crate + core export types; the interrupted A6 session's
  design reasoning is recoverable read-only from the OpenCode store if useful, but no files
  landed).

### Final verdict

**WP-R1 COMPLETE** — P1-M2-01 meets its acceptance criteria ("contract suite passes on mock;
engine can test without any real backend"); all required verification gates were executed and
passed (fmt, workspace clippy, 135 tests on default and `--no-default-features`, rustdoc);
independent review found no blockers; remaining M2 work is the spike follow-ups/decisions
above and M4 adapters. WP-R2 was not started.
