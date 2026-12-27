# Veyra — Phase 1 Implementation Backlog

- **Status:** **M0 COMPLETE** (2026-12-24; external CI closure 2026-12-25); owner-approved scope and waves 2026-12-24 (D-03 with conditions, D-23; ADR-0019). **Owner decisions recorded 2026-12-25:** D-15 approved, D-22 approved, **D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; schema v1 freeze still blocked)** — see [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md). **Phase 1 Wave 1A in progress (2026-12-25):** M1-01/02/03/07/08 implemented; **M1-06 complete with conditions (2026-12-25)** — OS `SecretStore` adapters (Windows Credential Manager, macOS Keychain, Linux Secret Service), capability reporting, explicit Argon2id + XChaCha20-Poly1305 wrapped fallback and fail-closed selection implemented; **Windows file fallback disabled/fail-closed pending owner-only ACL hardening; macOS extended ACL check and native Windows/macOS keychain runtime evidence remain conditions**; **M1-04/M1-05 complete (WP-R2) as a provisional, unfrozen, plaintext-at-rest baseline** (schema v1 NOT frozen; no `StorageCipher`/SQLCipher; no real user data until D-07 mandatory conditions are closed); **P1-M2-01 complete (WP-R1)**; S-1/S-3 spike reports complete (ADR-0009 proposed/D-05 open; ADR-0011 proposed/D-07 conditionally approved but not closed); **S-2/WP-R3B investigation complete 2026-12-26 — CONDITIONAL GO** (55/55 isolated harness + 38/38 independent Python reference; host-first confirmation retained; ADR-0010 remains Proposed; D-06/D-21 OPEN; conditions: spake2 RUSTSEC-2026-0620/PAKE audit, aws-lc-rs/provider validation, memory-only pairing schema, contract/DTO alignment, secret DTO/zeroization, local-admin host pinning/reset bootstrap, client one-shot/no-retry, native evidence; no production pairing code). **M1 and M2 are NOT complete.** Wave 1B/M3 and gated milestones M4–M7 require their listed gates. See [reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md), [reviews/PHASE_1_M0_CLOSURE_UPDATE.md](reviews/PHASE_1_M0_CLOSURE_UPDATE.md), [reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md), [reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md), [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](reviews/PHASE_1_WP_R2_STORAGE_REPORT.md), [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md) and [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md).
- **Related:** [PHASE_0_READINESS.md](PHASE_0_READINESS.md), [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [ARCHITECTURE.md](ARCHITECTURE.md), [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md), [ADR-0018](adr/ADR-0018-phase1-model-selection-contract-subset.md), [ADR-0019](adr/ADR-0019-phase1-scope-and-execution-waves.md), [PHASE_0_FINALIZATION_REPORT.md](reviews/PHASE_0_FINALIZATION_REPORT.md)

Tasks are ordered by dependency and priority. `P0` = blocks the phase; `P1` = required for
Phase 1 exit; `P2` = nice-to-have inside Phase 1 if time permits. Every milestone ends with
tests, documentation sync and status update. Nothing from Phase 2+ (GUI, downloader,
recommendation engine v1, model-card UI, voice pipeline, embeddings, Quick Invoke,
Companions, distributed inference) is in scope.

**Execution waves (D-23 — APPROVED 2026-12-24):** Phase 1 is split into **Wave 1A — Core
Host and CLI Foundation** (M0, M1 core, M2, M4, M5 core, M6, M7 core host/CLI) and **Wave 1B
— Model Intelligence and Selection Foundations** (M3 hardware/model import/estimator/
selection/profile plus addendum CLI surfaces). **Both waves are required for Phase 1
completion.** M0 before dependent implementation; **S-3 before M1-04 schema freeze**; **S-1
before M4**; **S-2 before M6**; S-1 and S-2 investigations may run alongside suitable M1/M2
work; all milestone dependencies and security gates are preserved and spikes must not be
bypassed. See ADR-0019 and `PHASE_0_READINESS.md` §5 for the authorization matrix.

## 0. Decisions and prerequisites (before dependent milestones)

| ID | Item | Owner | Blocks | Priority |
|---|---|---|---|---|
| P1-DEC-01 | Approve license (D-01 / ADR-0013) so Cargo metadata and `cargo deny` allowlist are final | Owner | M0 dependency checks | **APPROVED 2026-12-24 — Apache-2.0** |
| P1-DEC-02 | Approve platform priority and minimum targets (D-02 / ADR-0014) | Owner | M0 CI matrix | **APPROVED 2026-12-24** |
| P1-DEC-03 | Approve Phase 1 scope (D-03, including ADR-0018 subset; exclusions and gates per ADR-0019) | Owner | Phase 1 start | **APPROVED WITH CONDITIONS 2026-12-24** |
| P1-DEC-04 | Confirm Phase 1 toolchain/MSRV (≥1.95) and PATH handling (`~/.cargo/bin`) | Architect | M0 | P0 |
| P1-DEC-05 | Run spikes S-1/S-2/S-3 and approve D-05/D-06/D-07 (ADR-0009/0010/0011); S-3 before M1-04 schema v1 freeze. **2026-12-25: S-3 complete; D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; mandatory conditions outstanding); D-05/D-06 remain open** | Architect + owner | M4 (runtime), M6 (pairing), M1-04 freeze/M7 (encryption) | P0 |
| P1-DEC-06 | Decide runtime binary distribution (D-04) | Owner + architect | M4 packaging, Phase 2 | P1 |
| P1-DEC-07 | Decide headless secure-storage fallback UX (D-15). **APPROVED 2026-12-25 (owner): OS secure storage primary; versioned Argon2id + XChaCha20-Poly1305 passphrase-wrapped fallback in owner-only file outside DB; production fails closed; plaintext not an ordinary production fallback; dev-only unencrypted mode explicit and separated; pairing secrets memory-only — M1-06 storage implementation complete with conditions 2026-12-25; M6-02 unlock/passphrase UX and platform conditions remain** | Architect + owner | M1-06 / M6-02 key storage | P0 |
| P1-DEC-08 | Decide memory scope for Phase 1 (D-09) | Owner | M5 minimal memory | P1 |
| P1-DEC-09 | Decide local-admin authentication mechanism (D-21) | Architect + owner | M6-02/M6-04 | P0 |
| P1-DEC-10 | Decide Phase 1 execution split/waves (D-23) | Owner | Phase 1 start | **APPROVED 2026-12-24 — split 1A + 1B** |
| P1-DEC-11 | Record D-18 provisional estimator constants (headroom, fit thresholds, unified working-set cap) | Architect + owner | M3-08 (Wave 1B) | P1 |

**P1-DEC-04 resolved 2026-12-24 (M0-06):** edition 2024, MSRV 1.95 (`rust-version`),
`rust-toolchain.toml` pinned to 1.95.0, current stable 1.100.1 tested in CI, PATH guidance
(`export PATH="$HOME/.cargo/bin:$PATH"`) in `AGENTS.md` and `RUST_WORKSPACE_DESIGN.md` §4.

## 1. Milestones

```
M0 Workspace/CI ─┬─► M1 Domain/Protocol/Storage ─┬─► M2 Runtime abstraction + spikes ─► M3 Hardware + Model import/selection ─► M4 Inference adapters ─► M5 Engine/Permissions/Tools ─► M6 Host/Pairing/CLI ─► M7 Hardening/Review
                 │                               │
                 └─► Spikes S-1/S-2/S-3 ─────────┴─► (unblock M4/M6/M7 decisions; S-3 before M1-04 freeze)
```

### M0 — Workspace, toolchain and quality gates

**Status: M0 COMPLETE (2026-12-24; external CI closure 2026-12-25).** P1-M0-01..08
implemented (M0-05 scaffolding only; full ports/domain deferred to M1 as planned). Local
Linux verification passed on Rust 1.95.0 and 1.100.1; `cargo deny check` passed; architecture
guard tests enforce the dependency rules. **Remote CI:** GitHub Actions `CI` run #1
(`51626324679`) on commit `8ffe06c` completed `success` (run attempt 4); all six executed
jobs succeeded (Ubuntu 24.04 with Rust 1.100.1 and 1.95.0, Ubuntu 22.04, Windows 2025,
macOS 15, cargo-deny), with dependency-review and manual SQLCipher skipped by design.
**Preserved distinction:** `windows-2025` is a Windows Server 2025 proxy, not Windows 11
verification; `macos-15` CI is not M7 native evidence; real Windows 11/macOS 14+ Apple
Silicon evidence remains required in M7. See
[reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md) and
[reviews/PHASE_1_M0_CLOSURE_UPDATE.md](reviews/PHASE_1_M0_CLOSURE_UPDATE.md).

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M0-01 | Create Cargo workspace (`Cargo.toml`, `rust-toolchain.toml`, `deny.toml`) with crates and binaries per ADR-0001; MSRV ≥ 1.95 provisional | Workspace builds on Linux/Windows/macOS | P0 |
| P1-M0-02 | Shared lints (`unsafe_code = "deny"` with audited module `allow` + safety comments; clippy warn/deny; `unwrap_used` warn), profiles, `Cargo.lock` committed | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` clean | P0 |
| P1-M0-03 | CI workflow: pinned runner images matching baseline (e.g. `ubuntu-22.04`, Windows 11-compatible, `macos-14` arm64), fmt, clippy, test, `cargo test --workspace --no-default-features`, doc, `cargo deny check`; **no `--all-features` in default matrix** | Green CI on all three OSes | P0 |
| P1-M0-04 | Architecture guard tests (engine depends only on core; client not on host/storage/inference; models not on hardware/inference; no cycles; ffi boundary) | Tests fail on dependency violations | P0 |
| P1-M0-05 | Common crate scaffolding: error types, tracing setup, test utilities (clock/ID fakes), license/NOTICE files | Skeleton crates with docs | P1 |
| P1-M0-06 | Decide and document MSRV/edition, per-OS build prerequisites (MSVC/Xcode/CMake/pkg-config/NASM), dependency shortlist versions, `cargo deny` license allowlist (incl. TLS provider) | `docs/RUST_WORKSPACE_DESIGN.md` updated | P1 |
| P1-M0-07 | Supply chain: pin GitHub Actions by full commit SHA, dependency review, SBOM generation at release; add `cargo deny`/license checks; optional SQLCipher job with OpenSSL prerequisites | CI workflow + policy documented | P0 |
| P1-M0-08 | Add Phase 1 Rust verification commands to `AGENTS.md` and run the skeleton checks | AGENTS.md verification section updated | P1 |

**Exit:** CI green on all three desktop OSes with pinned runners (verified by remote CI run
#1: Ubuntu 24.04/22.04, Windows Server 2025 proxy, macOS 15 arm64; native Windows 11/macOS
evidence remains M7); skeleton crates; `cargo deny` passes; dependency rules enforced;
verification commands documented.

### M1 — Domain, protocol and storage skeleton

**Status: PARTIAL (2026-12-25) — M1 is NOT complete.** P1-M1-01/02/03/07/08 implemented;
**P1-M1-04/P1-M1-05 complete in WP-R2** (`veyra-storage` provisional, unfrozen,
plaintext-at-rest SQLite schema v1/migrations/repositories/export/passphrase-encrypted
backup/export archive; **schema v1 NOT frozen** until S-3 + D-07 are resolved — D-07 is
conditionally approved 2026-12-25 but **NOT closed**, so the freeze restriction remains; no
`StorageCipher` implementation or SQLCipher feature; no real user data); **P1-M1-06 complete
with conditions (2026-12-25)** — OS secure-storage adapters, capability reporting, explicit
versioned Argon2id + XChaCha20-Poly1305 passphrase-wrapped fallback and fail-closed selection
implemented; Windows file fallback is disabled/fail-closed pending owner-only ACL hardening;
macOS ACL verification and native Windows/macOS runtime evidence remain conditions. See
[reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](reviews/PHASE_1_WP_R2_STORAGE_REPORT.md),
[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md) and
[reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md).

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M1-01 | `veyra-core`: IDs, `ModelIdentity` (role + artifact manifest + hash_source per ADR-0005 Amendment 1), `Installation`, `AssistantProfile` (General/Coding, role bindings, independent voice settings default off), `Conversation`, `Turn`, `Message`, permissions, capabilities, `VeyraError` taxonomy | Unit tests for canonical identity hash (incl. role/manifest), serialization, error codes | P0 |
| P1-M1-02 | `veyra-core::ports`: canonical list in INTERFACE_CONTRACTS §4 — `InferenceRuntime` (engine-facing port), `ConversationStore` (incl. turn lookup/guarded transitions), `MemoryStore` (scoped/scored retrieval), `PermissionGate` (request id + cancel), `ToolRegistry`/`ToolExecutor`, `HardwareProbe`, `ModelSource` (single discovery port), `SecretStore`, `Clock`, `IdGenerator` + in-memory fakes | Engine can be written against fakes | P0 |
| P1-M1-03 | `veyra-protocol`: v1 DTOs, event envelope (`event_seq`), SSE formatting/parsing, host-level `/v1/events` shapes, error mapping, capability negotiation, pairing message shapes, platform capabilities | Golden JSON fixtures + compatibility tests (unknown fields ignored) | P0 |
| P1-M1-04 | `veyra-storage`: SQLite open/pragmas, schema v1 per STORAGE_DESIGN §3 (models incl. manifest/hash_source, conversations, turns/messages with input_modality, profiles, devices/pairing/grants, audit, settings, migrations, `idempotency_key`, `selection_session`, `license_acceptance`, `installation_estimate_snapshot`, `metadata_cache`, `hardware_profile_cache`); **download_job/attachments are not v1**; migration harness | Repository contract tests, migration tests from v0, sequence/idempotency transaction tests; **schema v1 NOT frozen before S-3 and D-07 are resolved** (owner D-03 condition) | P0 |
| P1-M1-05 | `veyra-storage`: export model (`ExportBundle`), encrypted backup/export baseline, delete cascades | Round-trip/delete/encrypted-backup tests | P1 |
| P1-M1-06 | `veyra-platform`: paths, OS info, secure random, `SecretStore` trait + OS implementations + capability reporting (D-15 fallback; **complete with conditions 2026-12-25** — Windows Credential Manager/macOS Keychain/Linux Secret Service, explicit wrapped fallback, fail-closed selection; Windows fallback ACL hardening + native Windows/macOS evidence conditions) | Tests with fake keychain; Linux headless capability path; fail-closed and wrapped-key fallback tests; real Linux Secret Service round-trip passed 2026-12-25 | P1 |
| P1-M1-07 | Addendum domain: `ModelRole` (`llm`, `stt`, `tts`, `embedding`; `vision_projector` reserved), General/Coding `AssistantProfile` kinds, role bindings, independent voice input/output settings (default off), `ModelCardData` (rating may be `Unrated`), selection/estimate DTOs (`CandidateRef`, `TargetDeviceRef`, `EstimateInputsSnapshot`) | Protocol golden fixtures + storage/profile tests; voice default off; missing voice model blocks only voice | P0 |
| P1-M1-08 | Addendum ports/state: `ModelSource` (single), `ResourceEstimator`, `RecommendationEngine`, `SelectionService` state machine, `InstallPlan`/`InstallPreflight`/`ConfirmationId`, `DownloadManager`/`VerificationService` traits with fakes; `TargetDeviceRef` threaded through requests; no `ModelDiscovery` duplicate | Contract tests: no download without persisted confirmed plan; target device passed explicitly; estimator deterministic per version; stale snapshot invalidates | P0 |

**Exit:** protocol/storage contract tests pass without network or runtime; schema v1
established only after S-3 and D-07 are resolved; export/delete behavior tested; model
roles/profile/voice schema and selection interfaces established.

*(Wave 1A state, 2026-12-25: protocol/storage/export/delete contract tests pass; schema v1 is
a provisional, unfrozen baseline — the "established only after S-3 and D-07" condition is
**not** met (D-07 conditionally approved 2026-12-25 but not closed; mandatory conditions
outstanding); M1 exit is not satisfied until the schema freeze is resolved and M1-06
conditions are closed (M1-06 implementation complete with conditions 2026-12-25).)*

### M2 — Runtime abstraction, contract suite and spikes (parallel with M1/M3)

**Status: PARTIAL (2026-12-26) — M2 is NOT complete.** P1-M2-01 implemented in WP-R1
(`veyra-inference`: internal `RuntimeBackend`, pass-through `RuntimeManager` implementing
`InferenceRuntime`, testing-only `MockBackend`, shared contract suite; contract suite passes
on mock; 19 inference tests; workspace 135 tests pass; fmt/clippy/rustdoc clean). P1-S1 and
P1-S3 spike reports are complete investigations (ADR-0009/0011 remain **Proposed**; D-05
open; **D-07 conditionally approved 2026-12-25 but NOT closed; ADR-0011 remains Proposed**).
**P1-S2 completed investigation in WP-R3B (2026-12-26): verdict CONDITIONAL GO** — isolated
protocol/TLS harness 55/55 tests + independent Python reference 38/38 checks; host-first
confirmation retained (offline-enumeration hypothesis retracted); transcript/auth/negative
matrix and contract proposals recorded; **conditions:** `spake2 0.4.0`/`curve25519-dalek
4.1.3` fails cargo-deny (RUSTSEC-2026-0620) and is unaudited/non-constant-time, TLS provider
`aws-lc-rs` unvalidated (ring Linux evidence only), schema memory-only reconciliation,
contract/DTO alignment, client/host UX/native evidence; **ADR-0010 remains Proposed;
D-06/D-21 remain OPEN**; **D-22 approved 2026-12-25, implementation pending**. M4 adapters,
runtime-manager queue/memory reservation/lazy restart (M4-04) and real-adapter contract runs
remain outstanding and gated. See
[reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md),
[reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md)
and [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md).

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M2-01 | `veyra-inference`: normalized request/events, capability descriptor, mock runtime + shared adapter contract suite; `RuntimeBackend` internal trait and `RuntimeManager` implementing `InferenceRuntime` port | Contract suite passes on mock; engine can test without any real backend — **implemented (WP-R1, 2026-12-25)** | P0 |
| P1-S1 | llama.cpp sidecar feasibility (ADR-0009): spawn `llama-server` on loopback with per-launch token (env/stdin/fd, never argv), `--no-ui`, no tools/MCP/CORS; stream small GGUF; tool JSON, cancellation, shutdown, orphan cleanup; measure TTFT/decode/RSS/VRAM on Linux CPU + MX250 | Spike report with commands/versions/model hash/measurements; go/no-go for ADR-0009 | P0 |
| P1-S2 | Pairing/transport cryptography (ADR-0010): TLS 1.3 pinned cert, Ed25519 keys, QR-secret proof, SPAKE2 code flow with SPKI in transcript, single-use challenge/TTL/clock skew, local-admin auth prototype, cert rotation/repair notes, negative tests | Test vectors, transcript spec, chosen crates/versions, go/no-go for ADR-0010 — **WP-R3B 2026-12-26: COMPLETE investigation — CONDITIONAL GO; 55/55 isolated harness tests + 38/38 independent Python reference checks; transcript spec/negative matrix/contract proposals; ADR-0010 remains Proposed; D-06/D-21 OPEN; PAKE advisory/provider/schema/contract/native conditions** | P0 |
| P1-S3 | Encryption at rest (ADR-0011): SQLCipher vs app-level XChaCha20-Poly1305 vs hybrid on Windows/Linux/macOS (and mobile cross-compile feasibility): build, bundle, performance, backup/restore, key fallback (D-15), file encryption scope; **complete before M1-04 schema v1 freeze** | Spike report with recommendation; ADR-0011 accepted | P0 |

### M3 — Hardware profiler, model import and selection pipeline

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M3-01 | `veyra-hardware`: profile v1 (OS, CPU, RAM, disks, adapters, budgets) using `sysinfo` + platform probes; `fingerprint` + `profile_snapshot_id`; provenance/confidence | Recorded fixture tests per OS class; missing values stay `None` | P0 |
| P1-M3-02 | GPU probes: DXGI/NVML/wgpu (Windows), sysfs/NVML/ROCm/wgpu (Linux), Metal/wgpu + `recommended_max_working_set_bytes` (macOS) | Fixture tests; no fabricated VRAM on unified memory | P0 |
| P1-M3-03 | Backend usability probe: M3 consumes `RuntimeCapabilities` fixtures/mock from M2; real adapter probing verified in M4; `BackendStatus` reasons | Probe tests with mock runtime; honest "unavailable" reasons | P0 |
| P1-M3-05 | `veyra-models`: GGUF format allowlist, bounded metadata parser, SHA-256 verification, artifact manifest (`artifact_manifest_sha256`), `hash_source` provenance, canonical `ModelIdentityId`, installation/display-name logic, local import (local-admin/configured import dir, containment) | Import/reject tests (pickle rejected, hash mismatch rejected, locally-computed hash warning/ack, rename preserves identity, shared artifact preserved) | P0 |
| P1-M3-06 | Hugging Face metadata client (search/inspect/tree/README + bounded config.json/GGUF header Range) with fixtures and no download; explicit metadata sources; server/client filter coverage; gated enum; token only to `huggingface.co`, redirect auth strip; metadata cache + 429/pagination handling | Wiremock/recorded fixture tests; no default network in tests | P1 |
| P1-M3-07 | Compatibility check (format/arch/runtime support, capability evidence tiers) and warnings; tool calling as scoring/warning pre-install + runtime gate | Unit tests with fixture metadata | P1 |
| P1-M3-08 | **ResourceEstimator v0** (pure, versioned, core types only; Wave 1B; requires P1-DEC-11/D-18 provisional constants): download/installed disk/staging_peak/free_space_required, RAM/VRAM ranges with per-field source/confidence, fit class with provisional D-18 constants, performance `Unknown` unless versioned heuristic published, assumptions/warnings, profile resource plan including optional STT/TTS; deterministic (injected clock) | Unit/property tests for GGUF LLM metadata fixtures; unified memory single-headroom; no fabricated values; estimator/policy version recorded | P0 |
| P1-M3-09 | **Selection/install pipeline for local import:** selection session state machine, `InstallPreflight`, explicit confirmation → persisted `InstallPlan` + estimate snapshot + pending license, `VerificationService` (allowlist, bounded metadata, SHA-256/size, manifest), atomic registration of identity + installation + finalized license acceptance; separate discovery/estimation/recommendation/selection/download/verification/management/runtime interfaces | Tests: preflight blockers (disk/format/license/hash policy), no registration before verification, stale estimate invalidates choice, pickle rejected, license recorded in same transaction, local path restricted | P0 |
| P1-M3-10 | `ModelCardData` assembly (data only; no UI) from candidate + estimate + compatibility + license + provenance; rating may be `Unrated` | Contract tests against fixture candidates; ranges/confidence/source labels present | P1 |
| P1-M3-11 | *(removed from Phase 1)* Recommendation engine v1 is Phase 2; no product ranking in Phase 1 | — | — |

**Exit:** hardware profile and model import work on Linux (verified) and are fixture-tested
for Windows/macOS; model identity/display name/manifest semantics proven; estimator v0
(performance may be `Unknown`) and local-import selection/preflight/verification/license
flow tested; interfaces separated.

### M4 — Inference adapters and runtime manager

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M4-02 | `llamacpp` adapter (`RuntimeBackend`): sidecar spawn/supervise, loopback bind, random port, per-launch token via env/stdin/fd (never argv), disable UI/tools/MCP/CORS, health/readiness, log capture, graceful shutdown/kill, orphan cleanup | Contract suite passes (env-gated); test asserts loopback-only listener, no token in argv, no orphan | P0 |
| P1-M4-03 | `openai_compat` adapter: configurable local base URL + optional token; loopback-only by default; capability detection | Contract suite passes against a stub server | P1 |
| P1-M4-04 | Runtime manager: implements `InferenceRuntime` port; single-worker queue per model, memory reservation, cancellation, health, lazy restart with backoff | Concurrency/cancellation tests; queue fairness | P0 |
| P1-M4-05 | Tool-call normalization (JSON validation, malformed arguments → error), reasoning/usage/finish mapping; token counting (`count_tokens`) | Contract tests with fixture streams | P0 |
| P1-M4-06 | Record S-1 measurements in a spike report; accept/adjust ADR-0009 | Decision recorded | P0 |

**Exit:** contract suite passes on mock, stub and llama.cpp (gated); loopback/security tests
pass; ADR-0009 accepted or fallback chosen.

### M5 — Engine, permissions, safe tools and minimal memory

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M5-01 | Turn pipeline: create turn (Queued → Running) + user message, context assembly (profile + history within budget via `count_tokens`), stream events (`event_seq`), persist assistant message, usage/finish/error/cancel handling, idempotency | Engine tests with fakes for text, reasoning, cancellation, runtime failure, context trim | P0 |
| P1-M5-02 | Assistant profiles: CRUD, role bindings by installation ID, graceful degradation/blocking if missing, General/Coding kinds | Storage/engine tests | P0 |
| P1-M5-03 | Tool loop: registry, schema validation, bounded iterations, tool errors, audit entries; built-in safe tools implemented in `veyra-host` | Tests for loop bound, invalid args, denied tool | P0 |
| P1-M5-04 | Permission gate: request_id/origin_device_id, allow-once, allow-for-scope, deny, timeout→deny, revoke, expiry; host-mediated prompt plumbing is implemented with M6 (M5 tests use a fake gate) | Permission tests; no prompt spoofing; high-risk tool_policy refusal | P0 |
| P1-M5-05 | Safe tools: `time.now`, `calculator` (no side effects) registered explicitly | Unit tests; audit entries | P1 |
| P1-M5-06 | Optional read-only file tool with scoped path grant + containment tests — only if security tests exist | Path traversal/symlink tests; explicit permission | P2 |
| P1-M5-07 | Minimal explicit memory (if D-09 says yes): save/list/delete facts with provenance, keyword retrieval, off by default | Storage/engine tests; delete cascade | P1 |
| P1-M5-08 | Cancellation and timeouts end-to-end (engine → runtime port → RuntimeManager → sidecar) | Integration test with mock + llama.cpp | P0 |
| P1-M5-09 | General Assistant and Coding Assistant profile behavior: role bindings (LLM), independent voice settings default off, blocked-voice state when STT/TTS installation missing/corrupt, text chat unaffected; one LLM can serve both profiles | Profile/engine tests; no cloud fallback; no silent model substitution | P0 |

**Exit:** streaming cancellable turns with profiles and permission-gated tool loop work
against the mock runtime (and real llama.cpp once M4/S-1 complete); no risky tools shipped;
General/Coding profile behavior and voice-disabled/blocked states tested.

### M6 — Host service, pairing/authz, streaming, sync and CLI

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M6-01 | `veyra-host`: Axum router, error mapping, body limits, timeouts, rate limits, request IDs, tracing spans; security-sensitive settings classification | Route/contract tests; error format tests | P0 |
| P1-M6-02 | Host identity + TLS listener (rustls), pinned cert, loopback default, explicit LAN enable, listener address reporting; local-admin auth (D-21) | TLS/pinning tests; assert loopback by default; local-admin auth tests | P0 |
| P1-M6-03 | Pairing subsystem per S-2/WP-R3B/WP-R3C (QR secret + RFC 9382 SPAKE2 code with SPKI in transcript, window expiry, single-use, attempt limit, scope selection, device credential issue); **WP-R3C traceability (pending D-06/D-21/D-07, not implemented): memory-only pairing secret/code/SPAKE2 state (no `pairing_session` writes), strict canonical DTO validation/additive fields, schema reconciliation/migration `0002` decision, pairing golden/negative fixtures, secret-DTO redaction/zeroization** | Negative tests: wrong code/secret, replay, expiry, lockout, QR exposure; audit events | P0 |
| P1-M6-04 | Device registry, session tokens/challenge-response (single-use nonce, TTL, clock skew), scopes middleware, revocation (incl. grants), local-admin-only endpoints, security-sensitive settings authz; **WP-R3C traceability (pending D-06/D-21/D-07, not implemented): `/v1/auth/*` DTOs + golden fixtures, memory-only challenge/session state, create-only/fail-closed host identity (`put_host_identity` upsert conflict), device lookup/uniqueness, audit kinds** | Scope/revocation/expiry tests; default scopes exclude admin; non-admin loopback refusal | P0 |
| P1-M6-05 | Turn orchestration + SSE stream (`event_seq` + bounded replay buffer) + `Last-Event-ID` resume + cancel + permission decision endpoints bound to origin device; host-level `/v1/events` stream | Resume/reconnect/cancel/origin-denial tests; duplicate POST idempotency (survives restart) | P0 |
| P1-M6-06 | Conversation sync API (list/create/get/patch/delete, messages after_seq) and interrupted-turn recovery on startup | Restart/recovery tests | P0 |
| P1-M6-07 | mDNS advertisement/browse + manual address fallback (`mdns-sd`); minimal TXT records | Advertise/browse tests where possible; no trust from discovery | P1 |
| P1-M6-08 | `veyra-client`: discovery, pairing, TLS pinning, session, typed API, SSE resume, reconnect/backoff, error mapping, local read cache | Client integration tests against ephemeral host | P0 |
| P1-M6-09 | `apps/veyra-hostd`: config loading/validation, tracing, startup sequence, signal handling, graceful shutdown | Startup/shutdown tests; config precedence tests | P0 |
| P1-M6-10 | `apps/veyra-cli`: `host run/status` (feature `host-admin`), `hardware`, `models list/inspect/estimate/card/import/rename/remove`, `devices list/revoke`, `pair`, `chat`, `export`, `delete`, `doctor` | CLI E2E tests (pair + chat + rename + revoke + import) | P0 |
| P1-M6-11 | Device management API: rename, change scopes, revoke; audit view | Tests | P1 |
| P1-M6-12 | CLI addendum surfaces: `profiles list/create/bind/voice-on/voice-off` (voice returns blocked/`voice_model_missing` without models), `models estimate`, `models card` (data output), `models import --preflight`, local-import selection session commands; no downloader commands; HF token write-only setup (`secrets set-hf-token`) | CLI E2E tests: estimate output includes ranges/confidence/source; voice toggles independent/default off; license acceptance recorded | P1 |

**Exit:** two processes on one machine (host + CLI) pair over loopback/LAN with local-admin
auth, chat with a real model, resume after disconnect, revoke a device, manage General/Coding
profiles and voice toggles, estimate/import models with preflight/verification, and pass
security tests.

### M7 — Hardening, data lifecycle, review and Phase 1 close

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M7-01 | Encryption at rest per D-07/S-3 (`StorageCipher`, key management, fallback UX D-15, file-level encryption scope for retained audio/future attachments). **Gated: D-07 conditionally approved 2026-12-25 — start only after mandatory conditions are resolved (licensing/notices/deny verification, activation/lockfile pin, key-check/hardening design, Windows/macOS builds/M7-06) and ADR-0011 is accepted; M1-06 D-15 secret-storage implementation complete with conditions 2026-12-25; D-22 reset/recovery remains M6/M7** | Encryption/wrong-key/key-check/rotation tests; docs updated; third-party notices included | P0 |
| P1-M7-02 | Backup/restore (passphrase-encrypted archive), export archive, delete-all flow with confirmation and honest limits; host key loss/re-pair documented | Tests: backup contains no plaintext protected fields; restore validates schema; docs updated | P1 |
| P1-M7-03 | Log redaction layer + canary tests; diagnostics bundle command (no content/keys); no automatic upload | Redaction tests; diagnostics inspection | P0 |
| P1-M7-04 | Security test suite completion (pairing, local-admin auth, origin binding, authz, permissions, path/import containment, sidecar token not in argv, model ingestion/redirect strip, backup plaintext, key rotation/repair) | Security tests green; threat model updated | P0 |
| P1-M7-05 | Independent security review of Phase 1 trust boundaries | Recorded review with findings resolved or tracked | P0 |
| P1-M7-06 | Cross-platform verification: recorded real runs on Windows 11 x64 and macOS 14+ Apple Silicon for host, hardware profile, backend probe and llama.cpp sidecar smoke (Linux CI/fixtures are not Windows/macOS evidence); build/run host+CLI on Linux | Evidence recorded; any gap explicitly tracked | P0 |
| P1-M7-07 | Performance sanity: streaming overhead, memory, startup time; record baseline | Numbers recorded (no invented targets) | P1 |
| P1-M7-08 | Documentation sync, Obsidian links, Graphify refresh + `remember` durable notes, CURRENT_STATUS, Phase 1 completion record | Checklist complete | P0 |

**Exit:** all Phase 1 exit criteria in ROADMAP §Phase 1 met with recorded evidence; Phase 2
entry conditions assessed.

## 2. Phase 1 exit checklist (summary)

- [ ] ADR-0009/0010/0011 accepted (or fallbacks recorded); D-01/D-02/D-03/D-23 approved 2026-12-24; D-15/D-22 approved 2026-12-25 — M1-06 secret-storage implementation complete with conditions 2026-12-25 (D-22 and M6-02/M6/M7 implementation/conditions remain); D-07 conditionally approved 2026-12-25 but NOT closed (mandatory conditions outstanding; ADR-0011 remains Proposed); D-21 open.
- [ ] Workspace and CI green on Windows/Linux/macOS with pinned runners; `cargo deny` passes; CI actions pinned; SBOM plan recorded.
- [ ] Hardware profile + backend probing fixture-tested and verified on Linux; Windows/macOS real evidence recorded in M7.
- [ ] Model import with manifest/hash verification and hash-source provenance; identity/display name separation proven.
- [ ] Mock + llama.cpp adapters pass the shared contract suite; loopback/token/no-argv-token/no-orphan tests pass.
- [ ] Engine turns stream, cancel and persist; profiles work; tool loop bounded; idempotency tested.
- [ ] Permission gate allow/deny/timeout/revoke/origin-binding tested; only safe tools shipped.
- [ ] Local-admin auth, pairing, TLS pinning, device scopes, revocation, SSE resume, host events and restart recovery tested.
- [ ] CLI performs the end-to-end flow; hostd runs with safe defaults (loopback, no telemetry).
- [ ] Encryption at rest implemented per approved ADR; encrypted backup/export/delete tested.
- [ ] Security review recorded; threat model, docs, status and graph updated.
- [ ] Addendum: General/Coding profiles, independent voice settings (default off), estimator v0 (performance may be `Unknown`), separated selection interfaces, local-import selection/preflight/verification/license recording, and `ModelCardData` contract tested.

## 3. Explicitly deferred to Phase 2+

Desktop GUI, model downloader and resumable download UX (`download_job` schema migration), recommendation engine v1, model-card UI (cards/detail/compare/accessible list), Hugging Face manual search UI, benchmark harness/calibration, voice STT/TTS adapters and capture/playback pipeline (D-16), attachments, embeddings/memory retrieval, Quick Invoke, wake word, Quick Panel, Companions, mobile apps, distributed/hybrid inference, Pro/payments.

## 4. Phase 2 addendum preview (not Phase 1)

- Recommendation engine v1 (hardware-based automatic + manual recommended candidates) with
  versioned `SelectionPolicy`, relative rating tiers, reasons/confidence/warnings; D-17/D-18/D-20 resolved.
- Manual Hugging Face search/filter UI with mandatory validation parity; unsupported-model reasons.
- Desktop onboarding/selection UI: model cards, detail, comparison, arrow/keyboard navigation, first-class accessible list view; explicit confirmation with estimates/license.
- Verified resumable `DownloadManager` (progress/pause/cancel/resume) + `download_job` migration; storage management/removal.
- Local benchmark harness and calibration store feeding estimator confidence/source labels.
- Optional STT/TTS model selection, independent voice input/output settings, and voice pipeline/adapters if D-16 approves (otherwise Phase 3).
