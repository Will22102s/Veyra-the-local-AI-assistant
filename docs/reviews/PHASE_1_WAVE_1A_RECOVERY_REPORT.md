# Veyra — Phase 1 Wave 1A Recovery Report

- **Status:** Recovery complete — existing state reconstructed and documented; no previous work was restarted, overwritten, reverted or committed
- **Date:** 2026-12-25
- **Scope:** Recovery of the interrupted Phase 1 Wave 1A session (M1 core, M2 runtime abstraction, spikes S-1/S-2/S-3) after transfer from OpenCode to Command Code
- **Base commit:** `30bcd2d9ae8c9a144788189afbf61b17ec4893ca` (`docs(m0): record external CI closure and mark M0 complete`)
- **Related:** [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [S-1_LLAMACPP_SIDECAR_SPIKE.md](S-1_LLAMACPP_SIDECAR_SPIKE.md), [S-2_DEVICE_PAIRING_TLS_SPIKE.md](S-2_DEVICE_PAIRING_TLS_SPIKE.md), [S-3_ENCRYPTION_SPIKE.md](S-3_ENCRYPTION_SPIKE.md), [CURRENT_STATUS.md](../status/CURRENT_STATUS.md), [PHASE_1_M0_COMPLETION_REPORT.md](PHASE_1_M0_COMPLETION_REPORT.md)

> This report is a state reconstruction only. It records what exists in the repository as
> of the recovery session, what was interrupted, and what remains. No open decision
> (D-04, D-05, D-06, D-07, D-15, D-21, D-22) was accepted or changed; ADR-0009, ADR-0010 and
> ADR-0011 remain Proposed; schema v1 remains unfrozen.

---

## A. Session interruption

The previous Phase 1 Wave 1A work was conducted in an OpenCode session and transferred to
this Command Code session because the previous agent stopped after reaching the provider's
API usage limit.

Recovered evidence (from the gitignored checkpoint `.opencode/agent-state/active-task-wave1a.md`,
last updated 2026-12-25 10:08:50 +07, and read-only inspection of the OpenCode session
store `~/.local/share/opencode/opencode.db`, tables `session_v2`/`session_message`/`session_part`):

- **Previous parent session:** `ses_d57989420ffdZEUfmvdOwmUBJG` ("Veyra Phase 0 architecture
  blueprint", agent `build`). Its Wave 1A checkpoint is `active-task-wave1a.md`
  (`IN_PROGRESS`).
- **A7 (M2-01 inference) child session:** `ses_d54dacadeffe9KJO5rS0PlPA1C` ("M2-01 inference
  runtime abstraction", agent `general`) — last activity 2026-12-25 10:15:14; ended with
  `provider.free-limit` (HTTP 429, "Free usage limit reached").
- **A6 (M1-04/M1-05 storage) child session:** `ses_d54dacae0ffe0NMJw6CdvF4NSh` ("M1-04/M1-05
  storage implementation", agent `general`) — last activity 2026-12-25 10:18:04; ended with
  the same `provider.free-limit` (HTTP 429) error.
- A6 made **142 tool calls, all `shell`/`read` — zero `write`/`edit` calls**; its storage
  implementation never reached the repository. A7 made 11 `write` and 7 `edit` calls; its
  files landed, but it was interrupted immediately after `cargo clippy` reported 7 errors,
  before writing tests.
- The child sessions and their histories exist in the OpenCode database (read-only
  accessible via Python `sqlite3`), but they **cannot be resumed** from this environment:
  Command Code's `agent` tool has no OpenCode session-ID continuation. No previous child
  session was resumed, and no new subagent was launched in this recovery session.
- This recovery session is not a new project kickoff; all existing uncommitted work and
  untracked files were preserved untouched.

---

## B. Git state

| Item | Value |
|---|---|
| Branch | `main` (only local branch; `origin/HEAD` → `origin/main`) |
| HEAD | `30bcd2d9ae8c9a144788189afbf61b17ec4893ca` — `docs(m0): record external CI closure and mark M0 complete` |
| Remote tracking | `origin/main` at `8ffe06c`; local `main` is **ahead by 1 commit** (the M0 closure docs commit `30bcd2d` is not pushed; previous sessions had no GitHub credentials) |
| Commits (recent) | `30bcd2d` docs(m0) closure; `8ffe06c` chore(m0) workspace and quality gates; `705db08` docs: finalize Phase 0 and record owner approvals; `408ed9b` docs: Phase 0 owner decision brief; `97c5152` docs: Phase 0 closure review; `bddd061` initial commit |
| Staged changes | none (`git diff --cached` empty) |
| Unstaged tracked modifications | **18 files** (+3087 / −129 lines total): `Cargo.toml`, `Cargo.lock`, 4 crate manifests, 4 crate `lib.rs` files, `veyra-core/src/error.rs`, `veyra-core/src/testing.rs`, 6 canonical docs |
| Untracked files | **45 entries**: 43 project files (13 core src, 4 inference src, 5 platform src + 1 platform test, 6 protocol src + 1 golden test + 10 fixtures, 3 spike reports) + 2 Command Code environment files (`.commandcode/settings.json`, `.commandcode/taste/taste.md`, created 19:30 — not previous-session project work) |
| Stashes / other branches | none |
| Gitignored local state | `.opencode/agent-state/{active-task.md, active-task-m0.md, active-task-wave1a.md}` (OpenCode checkpoints, not in git status) |

The working tree is dirty with the interrupted Wave 1A work. Nothing was reset, cleaned or
reverted.

---

## C. Work inventory

| Workstream | Status | Evidence | Remaining work |
|---|---|---|---|
| M1 | **Partial** | **M1-01/02/07/08** implemented in `veyra-core`: 13 new modules (`capabilities`, `conversation`, `ids`, `inference`, `installation`, `memory`, `model`, `permissions`, `ports`, `profile`, `selection`, `time`, `contract_tests`) + extended `error.rs`/`testing.rs`; 51 unit tests pass (incl. 10 port/selection contract tests in `contract_tests.rs`) and 14 architecture guard tests pass. **M1-03** implemented in `veyra-protocol`: 6 modules (`dto`, `error`, `events`, `pairing`, `sse`, `version`) + 10 golden fixtures + `tests/golden.rs`; 14 unit + 7 golden tests pass. **M1-06** non-gated parts implemented in `veyra-platform`: `paths`, `os_info`, `secure_random`, `capabilities`, `secret_store` (`UnavailableSecretStore` + in-memory fake only); 25 unit + 5 integration tests pass. **M1-04/M1-05 not started**: `crates/veyra-storage` is still the M0 skeleton (`src/lib.rs` 6 lines, empty `[dependencies]`, no untracked/modified files, no `rusqlite` in `Cargo.lock`). | P1-M1-04 (SQLite open/pragmas, provisional unfrozen schema, migration harness, repositories) and P1-M1-05 (`ExportBundle`, encrypted backup/export baseline, delete cascades) — A6 produced zero files and must be redone; P1-M1-06 OS `SecretStore` implementation and D-15 fallback (**blocked on D-15**); M1 completion report; canonical doc corrections (see §G) |
| M2 | **Partial** | P1-M2-01 code exists in `veyra-inference`: `backend.rs` (110 lines), `manager.rs` (100), `mock.rs` (615), `contract_suite.rs` (1027), updated `lib.rs`/`Cargo.toml`; `cargo check --workspace --all-targets --locked` passes. **Not complete:** `veyra-inference` has **0 tests** (contract suite never executed on `MockBackend`), `cargo fmt --check` fails on `contract_suite.rs`/`mock.rs`, and `cargo clippy -- -D warnings` fails with 7 errors. No M2 completion report. | Finish P1-M2-01: fix formatting + 7 clippy errors, add tests running `run_contract_suite` against `MockBackend` and `RuntimeManager` delegation, verify all quality gates, write M2 completion report; P1-M4-* adapters remain gated on S-1 + D-05 and are not authorized |
| S-1 | **Complete** (spike investigation; conditional GO on Linux x64) | `docs/reviews/S-1_LLAMACPP_SIDECAR_SPIKE.md` — live Linux CPU/CUDA sidecar tests on b13693 with Qwen2.5 0.5B/1.5B GGUF, measurements, flag/security analysis, negative-test matrix, conditional GO for ADR-0009 on Linux x64; ADR-0009 remains Proposed, D-05/D-04 open | Owner decision D-05/D-04; Rust adapter contract suite, reasoning live test, repeated benchmarks, Windows/macOS execution remain outstanding before M4 production integration (M4/M7 work, not authorized yet) |
| S-2 | **Partial** (research/design findings complete; no executed test vectors or go/no-go) | `docs/reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md` — recommended crates/versions verified via crates.io/docs.rs/GitHub, TLS/SPKI pinning design, Ed25519 identities, QR + SPAKE2 transcript specification, session/scope model, D-21/D-22 analysis, negative test matrix; contract gaps (`POST /v1/auth/challenge`, `POST /v1/auth/token`, `pairing_failed`/`pairing_unavailable`) recorded in `docs/INTERFACE_CONTRACTS.md` as pending D-06; ADR-0010 remains Proposed, D-06/D-21/D-22 open | No code was compiled or executed; test vectors not generated, no go/no-go; D-06/D-21/D-22 remain owner/architect decisions; S-2 follow-up work (if requested) is bounded to generating/validating test vectors or a scratch prototype |
| S-3 | **Complete** (spike investigation; conditional recommendation) | `docs/reviews/S-3_ENCRYPTION_SPIKE.md` — Linux x64 experiments for SQLCipher (`rusqlite 0.44.0` `bundled-sqlcipher`), XChaCha20-Poly1305 AEAD, `age`, Argon2id costs, backup/rekey/tamper results, license allowlist failure (`sqlcipher-src` `blessing`/`WTFPL`); conditional recommendation Option A (SQLCipher) + file-level AEAD + passphrase-encrypted archives; D-07 remains Open, ADR-0011 proposed, D-15/D-22 open; schema v1 **not frozen** | Owner decision D-07 (ADR-0011 acceptance), D-15, D-22; Windows/macOS/mobile build verification; `deny.toml` exception/attribution if Option A is chosen; backup fresh-host recovery semantics |

### Task-level breakdown (M1/M2)

| Task | Status | Evidence |
|---|---|---|
| P1-M1-01 | Complete | Core domain types in `crates/veyra-core/src/*` (IDs, `ModelIdentity`, `Installation`, profiles, conversations, permissions, capabilities, `VeyraError`); unit tests pass |
| P1-M1-02 | Complete | `crates/veyra-core/src/ports.rs`: 18 port traits (`Clock`, `IdGenerator`, `InferenceRuntime`, `ConversationStore`, `MemoryStore`, `PermissionGate`, `Tool`, `ToolRegistry`, `ToolExecutor`, `HardwareProbe`, `ModelSource`, `SecretStore`, `ResourceEstimator`, `RecommendationEngine`, `SelectionService`, `DownloadManager`, `VerificationService`, `ModelRegistry`) + in-memory fakes in `testing.rs`; contract tests pass |
| P1-M1-03 | Complete | `crates/veyra-protocol`: DTOs, event envelope, SSE parser/formatter, 43-code `ErrorCode`, capability negotiation, pairing shapes, platform capabilities; 14 unit + 7 golden tests pass |
| P1-M1-04 | **Not started** | `crates/veyra-storage` unchanged M0 skeleton; docs incorrectly claim implementation (see §G) |
| P1-M1-05 | **Not started** | `ExportBundle`/`StorageCipher` do not exist in code; docs incorrectly claim implementation (see §G) |
| P1-M1-06 | Partial / blocked on D-15 | Non-gated `veyra-platform` foundations implemented (25 unit + 5 integration tests pass); real OS keychain/Secret Service and fallback intentionally omitted |
| P1-M1-07 | Complete | Core addendum domain: `ModelRole`, `ProfileKind`, `VoiceInputSettings`/`VoiceOutputSettings` (default off), `ModelCardData`, `CandidateRef`, `TargetDeviceRef`, `EstimateInputsSnapshot`, selection/estimate types; protocol golden fixtures |
| P1-M1-08 | Complete | `crates/veyra-core/src/selection.rs` (1460 lines), `ports.rs` selection/download/verification/model-registry ports, `contract_tests.rs` selection contract tests (no download without confirmed plan, stale invalidation, deterministic fake estimator, verification/registration); tests pass |
| P1-M2-01 | Partial | Code present and compiling; 0 tests, fmt/clippy failing; no completion report |

---

## D. Existing changes

All Wave 1A changes are uncommitted in the working tree (HEAD remains `30bcd2d`).

### D1. Tracked files modified (unstaged)

| Area | Files | Change |
|---|---|---|
| Workspace | `Cargo.toml` (+19), `Cargo.lock` (+517) | Workspace path dep `veyra-core`; external deps added (`async-trait`, `futures-core`, `futures`, `getrandom`, `hex`, `serde`, `serde_json`, `sha2`, `time`, `tokio-util`, `unicode-segmentation`, `uuid`, `rusqlite`, `chacha20poly1305`, `argon2`, `zeroize`, `tempfile`, `tokio`); lockfile now 94 packages. **Note:** `rusqlite`, `chacha20poly1305`, `argon2`, `zeroize` are declared but unused by any crate and are **not** in `Cargo.lock` (no storage implementation exists). |
| `veyra-core` | `Cargo.toml` (+16/−2), `src/lib.rs` (+22/−5), `src/error.rs` (+110/−9), `src/testing.rs` (+1942/−5) | M1-01/02/07/08 domain, ports, errors, fakes, contract tests |
| `veyra-protocol` | `Cargo.toml` (+3), `src/lib.rs` (+31/−5) | M1-03 wire contract |
| `veyra-platform` | `Cargo.toml` (+7), `src/lib.rs` (+19/−4) | M1-06 non-gated foundations |
| `veyra-inference` | `Cargo.toml` (+8), `src/lib.rs` (+28/−4) | M2-01 partial (interrupted A7) |
| Canonical docs | `docs/ARCHITECTURE.md` (+19/−6), `docs/INTERFACE_CONTRACTS.md` (+195/−47), `docs/OPEN_DECISIONS.md` (+8/−8), `docs/RUST_WORKSPACE_DESIGN.md` (+37), `docs/STORAGE_DESIGN.md` (+44/−8), `docs/SYSTEM_COMPONENTS.md` (+62/−26) | S-1/S-2/S-3 findings appended; M1/M2 partial implementation notes (some premature — see §G) |

### D2. Untracked project files (43)

- `crates/veyra-core/src/`: `capabilities.rs`, `contract_tests.rs`, `conversation.rs`, `ids.rs`, `inference.rs`, `installation.rs`, `memory.rs`, `model.rs`, `permissions.rs`, `ports.rs`, `profile.rs`, `selection.rs`, `time.rs` (13)
- `crates/veyra-protocol/src/`: `dto.rs`, `error.rs`, `events.rs`, `pairing.rs`, `sse.rs`, `version.rs` (6); `tests/golden.rs` (1); `tests/fixtures/*.json|*.txt` (10)
- `crates/veyra-platform/src/`: `capabilities.rs`, `os_info.rs`, `paths.rs`, `secret_store.rs`, `secure_random.rs` (5); `tests/platform_foundation.rs` (1)
- `crates/veyra-inference/src/`: `backend.rs`, `contract_suite.rs`, `manager.rs`, `mock.rs` (4)
- `docs/reviews/`: `S-1_LLAMACPP_SIDECAR_SPIKE.md`, `S-2_DEVICE_PAIRING_TLS_SPIKE.md`, `S-3_ENCRYPTION_SPIKE.md` (3)

### D3. Explicitly untouched (no previous-session changes)

- `crates/veyra-storage/` (M0 skeleton; A6 wrote nothing)
- `crates/veyra-engine/`, `veyra-hardware/`, `veyra-models/`, `veyra-host/`, `veyra-client/`, `apps/veyra-hostd`, `apps/veyra-cli`
- `.github/` workflows, `deny.toml`, `clippy.toml`, `rust-toolchain.toml`, `LICENSE`, `NOTICE`
- `AGENTS.md`, `docs/status/CURRENT_STATUS.md`, `docs/agent-context.md`, `docs/PHASE_1_BACKLOG.md`, `docs/Home.md`, `docs/adr/*`, `docs/ADR_INDEX.md`, Graphify output (`graphify-out/` last built at 00:10, before Wave 1A)

### D4. Environment-added untracked state (not previous-session work)

- `.commandcode/settings.json`, `.commandcode/taste/taste.md` (Command Code local state, created 2026-12-25 19:30)
- `.opencode/agent-state/` checkpoints (gitignored; see §B)

---

## E. Verification state

### E1. Checks actually executed in this recovery session

Environment: Linux x86_64 (Ubuntu 26.04.1), active pinned toolchain `rustc 1.95.0` /
`cargo 1.95.0` (`rust-toolchain.toml`), stable `1.100.1` installed but not re-run in this
session.

| Command | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` | **Passed** (exit 0) |
| `cargo test --workspace --locked` | **Passed** — 116 tests, 0 failed: core 51 unit + 14 architecture guards; platform 25 unit + 5 integration; protocol 14 unit + 7 golden; inference/storage/engine/hardware/models/host/client 0 tests |
| `cargo test --workspace --locked --no-default-features` | **Passed** — 116 passed, 0 failed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **Passed** (exit 0) |
| `cargo fmt --all -- --check` | **FAILED** — 11 diffs, all in `crates/veyra-inference/src/contract_suite.rs` and `mock.rs` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **FAILED** — 7 errors in `veyra-inference`: 2× `too_many_lines` (`contract_suite.rs:78`, `:546`), 4× `collapsible_if` (`contract_suite.rs:682`, `:691`, `:705`; `mock.rs:601`), 1× `redundant_guards` (`contract_suite.rs:819`) |
| `cargo deny check` | **Not run** — `cargo-deny` is not installed in this environment (`error: no such command: deny`); the previous session's `/tmp/opencode` tooling is gone |
| `RUSTUP_TOOLCHAIN=stable rustc --version` | `rustc 1.100.1` available; stable-toolchain build/tests were **not** re-run in this recovery session |

### E2. Prior-session verification recovered from the checkpoint

The checkpoint recorded: `cargo test -p veyra-core` 51 passed; `veyra-protocol` 14 unit + 7
golden passed; `veyra-platform` 25 unit + 5 integration passed (with and without default
features); architecture guard tests 14 passed; and a warning that lockfile consistency was
"churning while A6/A7 finish". All non-inference results are confirmed by E1. The
prior-session claim of clean fmt/clippy did **not** extend to the inference files written
last by A7.

Spike experiments (S-1/S-3 live probes; S-2 research) are documented in their reports and
were not re-executed in this recovery session.

### E3. Missing verification/artifacts

- No `PHASE_1_M1_COMPLETION_REPORT.md` or `PHASE_1_M2_COMPLETION_REPORT.md` exists (both are
  linked from the S-1/S-2/S-3 reports — broken relative links).
- `cargo deny check` has not been run against the current manifests (new crates are present
  in `Cargo.lock`; `deny.toml` unchanged).
- No Windows/macOS verification (M7 requirement; unavailable locally).

---

## F. Subagent state

OpenCode delegated work ledger recovered from `.opencode/agent-state/active-task-wave1a.md`
and reconciled against the workspace and the OpenCode session store:

| Assignment | Agent | Status | Task/session ID | Outcome |
|---|---|---|---|---|
| A1 — S-3 encryption spike | general | **Completed** | `ses_d56f252c2ffeFGLf68t6v1NXR9` | `docs/reviews/S-3_ENCRYPTION_SPIKE.md` present; conditional recommendation; ADR-0011/D-07 open |
| A2 — S-1 llama.cpp sidecar | general | **Completed** | `ses_d56f252c1ffecq7k1AP8JXjTwG` | `docs/reviews/S-1_LLAMACPP_SIDECAR_SPIKE.md` present; conditional GO Linux x64; ADR-0009/D-05 open |
| A3 — S-2 pairing/TLS/local-admin | security-reviewer | **Completed** | `ses_d56f252bdffePzpsKM32Shumn4` | `docs/reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md` present; research findings; D-06/D-21/D-22 open |
| A4 — M1/M2 boundary and plan review | architect | **Completed** | `ses_d56f252bbffelP451h1tJ6p3dj` | Ownership/dependency/test corrections applied in core/protocol docs and code |
| A5 — M1-06 non-gated platform | general | **Completed** | `ses_d54dacadeffd2V6kyTNwsUPtpr` | Platform modules + tests present and passing; D-15 parts intentionally omitted |
| A6 — M1-04/M1-05 `veyra-storage` | general | **Interrupted** (failed `provider.free-limit`, HTTP 429 at 10:18:04) | `ses_d54dacae0ffe0NMJw6CdvF4NSh` | **Zero files written** (142 tool calls: 114 shell, 28 read); no storage implementation landed; planning only existed in child-session reasoning; session history readable in `opencode.db` but not resumable from Command Code |
| A7 — M2-01 `veyra-inference` | general | **Interrupted** (failed `provider.free-limit`, HTTP 429 at 10:15:14) | `ses_d54dacadeffe9KJO5rS0PlPA1C` | Partial: `backend.rs`, `manager.rs`, `mock.rs`, `contract_suite.rs`, `lib.rs`, `Cargo.toml` written and compiling; cut off right after clippy reported 7 errors, before tests/fmt; session not resumable from Command Code |
| (recovery session) | — | — | — | No subagents launched |

Inaccessible/unresumable: all OpenCode child sessions are inaccessible as live sessions
from Command Code (only read-only database inspection was possible). No completed assignment
was re-delegated; A6 and A7 are the interrupted assignments requiring fresh, bounded
assignments in a future session.

---

## G. Architectural consistency

### G1. Consistent with accepted ADRs and milestone boundaries

- **ADR-0001 (modular monolith workspace):** 12 member set unchanged; architecture guard
  tests (`crates/veyra-core/tests/architecture.rs`) pass all 14 tests.
- **ADR-0002 / engine port boundary:** `veyra-inference` depends only on `veyra-core` (+
  `async-trait`, `futures-core`, `serde_json`, `tokio-util`); `RuntimeManager` implements
  `veyra_core::ports::InferenceRuntime`; no engine code exists yet; no runtime creation in
  core (documented transitive `tokio` via `tokio-util`, recorded in
  `docs/RUST_WORKSPACE_DESIGN.md`).
- **ADR-0005 + Amendment 1 (model identity):** `ModelIdentity` carries role, artifact
  manifest, `hash_source`; canonical identity hashing tested.
- **ADR-0006 (SQLite system of record):** no contradicting storage choice; only non-SQLCipher
  `rusqlite` (`bundled`) declared (unused); no SQLCipher feature.
- **ADR-0007 / ADR-0018 / ADR-0019 gates:** no llama.cpp adapter, no TLS/pairing
  implementation, no SQLCipher, no M3+/Wave 1B work, no schema freeze, no GUI/downloader/
  voice pipeline. `INTERFACE_CONTRACTS.md` adds `/v1/auth/challenge`, `/v1/auth/token` and
  `pairing_failed`/`pairing_unavailable` explicitly marked "S-2 gap, pending D-06" — additive
  and not a decision.
- **ADR-0009 / ADR-0010 / ADR-0011 remain Proposed;** D-05/D-06/D-07/D-15/D-21/D-22 remain
  Open; S-1/S-2/S-3 reports state they do not accept them.

### G2. Documentation drift / defects to reconcile (not yet corrected)

The interrupted session updated canonical docs ahead of A6's storage work, which never
landed. These statements currently describe unimplemented behavior as implemented and must
be corrected or made true by the next package:

- `docs/ARCHITECTURE.md:259` — claims M1 provides "provisional storage schema/repositories/
  export/encrypted-backup baseline" (no storage code exists).
- `docs/SYSTEM_COMPONENTS.md:43`, `:187-194` — claims `ExportBundle` (M1-05) is a core type
  and "M1-05 implements the provisional repository, export and passphrase-encrypted backup
  archive baseline" (neither `ExportBundle` nor `StorageCipher` exists in code).
- `docs/STORAGE_DESIGN.md:45-46`, `:367-369`, `:454` — claims M1-04 implements an unfrozen
  SQLite baseline behind `StorageCipher` and `ExportBundle` is defined in `veyra-core`.
- `docs/RUST_WORKSPACE_DESIGN.md:307` — "Wave 1A dependency additions (implemented with
  M1/M2...)" lists `rusqlite`, `chacha20poly1305`, `argon2`, `zeroize` as used by
  `veyra-storage`; they are declared in root `Cargo.toml` but unused and absent from
  `Cargo.lock`.
- S-1/S-2/S-3 reports link to non-existent `PHASE_1_M1_COMPLETION_REPORT.md` and
  `PHASE_1_M2_COMPLETION_REPORT.md`.
- Stale status/knowledge files still describe M0 as the latest state ("M1 core/M2 and spikes
  authorized to begin (not started)"): `docs/status/CURRENT_STATUS.md`, `docs/agent-context.md`,
  `docs/PHASE_1_BACKLOG.md`, `docs/Home.md`, `AGENTS.md`.
- Graphify (`graphify-out/`) was last built at 00:10 (M0; 966 nodes / 1391 edges) and has
  not been refreshed for the Wave 1A code; Obsidian/Home notes were not updated for Wave 1A
  (only the spike reports were added).

No documentation change in the working tree contradicts an accepted ADR; the defects are
accuracy/staleness issues, not architectural conflicts.

---

## H. Recommended continuation

Priority order for the next sessions: S-3 gate evidence is delivered (D-07 owner decision
still pending), M1 core work remains, M2-01 is partially landed, and S-2 follow-up is
optional pending decisions.

### Recommended next single work package — WP-R1: Complete M2-01 (finish interrupted A7 work)

- **Why first:** smallest safe package; restores the repository's own quality gates (fmt and
  clippy currently fail on the only partially-landed implementation), closes the acceptance
  criterion "contract suite passes on mock", and requires no open decision or new
  dependency. It directly clears the interrupted A7 work before starting anything new.
- **Scope:**
  1. Fix formatting in `crates/veyra-inference/src/{contract_suite,mock}.rs`.
  2. Resolve the 7 clippy pedantic errors without weakening rules (collapse `if`s, express
     the redundant guard pattern, split the two >100-line functions).
  3. Add tests (unit and/or `tests/`) that run `run_contract_suite` against `MockBackend`
     via `ContractHooks` and assert all 14 cases pass; add a `RuntimeManager` delegation test
     through `Arc<dyn InferenceRuntime>`; verify cancellation, malformed tool JSON, missing
     usage, error mapping.
  4. Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D
     warnings`, `cargo test --workspace --locked`, `--no-default-features`, rustdoc; fix any
     regressions; write `docs/reviews/PHASE_1_M2_COMPLETION_REPORT.md` (or note remaining
     M2 items) and update status docs as part of a consolidated documentation pass.
- **Dependencies:** none (M1 core types and ports are present and tested); no gated
  decisions; `tokio` dev-dependency already declared.
- **Complexity:** **Small** — one crate, 2 source files + tests, no new dependencies, no
  public API change expected.

### Following package — WP-R2: M1-04/M1-05 provisional storage baseline (redo interrupted A6)

- **Scope:** `veyra-storage` SQLite open/pragmas, provisional **unfrozen** schema per
  `STORAGE_DESIGN.md` §3 behind an isolated `StorageCipher` boundary (no SQLCipher linkage),
  migration harness, repository contracts, `ExportBundle` in `veyra-core`, export + passphrase
  encrypted backup archive (isolated from D-07 DB encryption) + delete cascades, with
  contract/migration/round-trip/delete/backup tests.
- **Dependencies/gates:** S-3 evidence exists; **schema must remain unfrozen until D-07 is
  decided**; no SQLCipher feature/dependency before D-07; D-15/D-22 untouched.
- **Complexity:** **Medium–Large** (one crate + core export types; the interrupted A6
  session's design notes are recoverable read-only from the OpenCode DB if useful).
- **Also fold in:** the documentation-drift corrections in §G2, the missing M1/M2 completion
  reports, `CURRENT_STATUS`/`agent-context`/`PHASE_1_BACKLOG`/`Home`/`AGENTS.md` status
  reconciliation, Graphify refresh + `remember`, and Obsidian link sync.

### Remaining decisions / blockers

- **Owner/architect:** D-04, D-05 (ADR-0009), D-06 (ADR-0010), D-07 (ADR-0011 — blocks
  schema v1 freeze), D-15 (blocks full M1-06), D-21/D-22 (M6/M7), D-09 (M5-07), D-18 (M3-08).
- **Environment:** `cargo-deny` must be installed/made available again for the full
  quality-gate matrix; Windows/macOS native evidence remains M7.
- **S-2:** if continued before M6, the bounded follow-up is generated/validated test vectors
  and crate build checks in scratch (no production pairing code; D-06 open).
- **Git:** Wave 1A changes are uncommitted; commit only after the quality gates pass and
  docs are reconciled (and only when the owner requests a commit).

### Suggested next execution prompt (WP-R1)

> Resume Phase 1 Wave 1A in Veyra from `docs/reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md`.
> Preserve all existing uncommitted work. Complete interrupted M2-01 (`veyra-inference`):
> fix `cargo fmt` and the 7 clippy errors, add tests that run `run_contract_suite` against
> `MockBackend` and verify `RuntimeManager` delegation through `InferenceRuntime`, run the
> full verification matrix (fmt, clippy, test, `--no-default-features`, rustdoc), and write
> the M2 completion/state notes without starting M4 adapters or touching open decisions.
> Do not freeze schema v1 or implement gated features.
