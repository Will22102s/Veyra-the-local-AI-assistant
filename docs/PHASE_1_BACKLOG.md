# Veyra — Phase 1 Implementation Backlog

- **Status:** Proposed (2026-12-24); Phase 1 has not started
- **Related:** [PHASE_0_READINESS.md](PHASE_0_READINESS.md), [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [ARCHITECTURE.md](ARCHITECTURE.md), [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md)

Tasks are ordered by dependency and priority. `P0` = blocks the phase; `P1` = required for
Phase 1 exit; `P2` = nice-to-have inside Phase 1 if time permits. Every milestone ends with
tests, documentation sync and status update. Nothing from Phase 2+ (GUI, downloader UX,
recommendation engine, embeddings, Quick Invoke, Companions, distributed inference) is in
scope.

## 0. Decisions and prerequisites (before dependent milestones)

| ID | Item | Owner | Blocks | Priority |
|---|---|---|---|---|
| P1-DEC-01 | Approve license (D-01 / ADR-0013) so Cargo metadata and `cargo deny` allowlist are final | Owner | M0 dependency checks | P0 |
| P1-DEC-02 | Approve platform priority and minimum targets (D-02 / ADR-0014) | Owner | M0 CI matrix | P0 |
| P1-DEC-03 | Approve Phase 1 scope (D-03) | Owner | Phase 1 start | P0 |
| P1-DEC-04 | Confirm Phase 1 toolchain/MSRV and PATH handling (`~/.cargo/bin`) | Architect | M0 | P0 |
| P1-DEC-05 | Run spikes S-1/S-2/S-3 and approve D-05/D-06/D-07 (ADR-0009/0010/0011) | Architect + owner | M4 (runtime), M6 (pairing), M7 (encryption) | P0 |
| P1-DEC-06 | Decide runtime binary distribution (D-04) | Owner + architect | M4 packaging, Phase 2 | P1 |
| P1-DEC-07 | Decide headless secure-storage fallback UX (D-15) | Architect + owner | M7 / secret store | P1 |
| P1-DEC-08 | Decide memory scope for Phase 1 (D-09) | Owner | M5 minimal memory | P1 |

## 1. Milestones

```
M0 Workspace/CI ─┬─► M1 Domain/Protocol/Storage ─┬─► M3 Hardware + Model import ─► M4 Inference adapters ─► M5 Engine/Permissions/Tools ─► M6 Host/Pairing/CLI ─► M7 Hardening/Review
                 │                               │
                 └─► Spikes S-1/S-2/S-3 ─────────┴─► (unblock M4/M6/M7 decisions)
```

### M0 — Workspace, toolchain and quality gates

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M0-01 | Create Cargo workspace (`Cargo.toml`, `rust-toolchain.toml`, `deny.toml`) with crates and binaries per ADR-0001 | Workspace builds on Linux/Windows/macOS | P0 |
| P1-M0-02 | Shared lints (`unsafe_code = forbid`, clippy warn/deny, `unwrap_used` warn), profiles, `Cargo.lock` committed | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean | P0 |
| P1-M0-03 | CI workflow: matrix (Ubuntu, Windows, macOS), fmt, clippy, test, doc, `cargo deny check`, `--no-default-features` core build | Green CI on all three OSes | P0 |
| P1-M0-04 | Architecture guard tests (engine depends only on core; client not on host/storage/inference; no cycles) | Tests fail on dependency violations | P0 |
| P1-M0-05 | Common crate scaffolding: error types, tracing setup, test utilities (clock/ID fakes), license/NOTICE files | Skeleton crates with docs | P1 |
| P1-M0-06 | Decide and document MSRV/edition and dependency shortlist versions; initial `cargo deny` license allowlist | `docs/RUST_WORKSPACE_DESIGN.md` updated | P1 |

**Exit:** CI green on all three desktop OSes; empty/skeleton crates; `cargo deny` passes;
dependency rules enforced.

### Spikes (parallel with M1; time-boxed)

| ID | Spike | Method | Exit evidence |
|---|---|---|---|
| P1-S1 | llama.cpp sidecar feasibility (ADR-0009) | Small Rust harness spawns `llama-server` on loopback with per-launch token and `--no-ui`; stream a small GGUF; test tool call JSON, cancellation, shutdown; measure TTFT/decode/RSS/VRAM on Linux CPU and MX250 | Spike report with commands, versions, model hash, measurements; go/no-go for ADR-0009 |
| P1-S2 | Pairing/transport cryptography (ADR-0010) | Prototype TLS 1.3 with pinned self-signed cert, Ed25519 device keys, QR-secret proof and SPAKE2 code flow, session token; negative tests (wrong code, replay, expiry, revocation) | Test vectors, transcript spec, chosen crates/versions, go/no-go for ADR-0010 |
| P1-S3 | Encryption at rest (ADR-0011) | Compare SQLCipher (`bundled-sqlcipher`) vs app-level XChaCha20-Poly1305 (with/without FTS) on Windows/Linux/macOS: build, bundle, performance, backup/restore, key fallback | Spike report with recommendation; ADR-0011 accepted |

### M1 — Domain, protocol and storage skeleton

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M1-01 | `veyra-core`: IDs (UUIDv7), `ModelIdentity`, `Installation`, `AssistantProfile`, `Conversation`, `Turn`, `Message`, permissions, capabilities, `VeyraError` taxonomy | Unit tests for canonical identity hash, serialization, error codes | P0 |
| P1-M1-02 | `veyra-core::ports`: `InferenceRuntime`, `ConversationStore`, `MemoryStore`, `PermissionGate`, `Tool`, `HardwareProbe`, `ModelSource`, `SecretStore`, `Clock`, `IdGenerator` + in-memory fakes | Engine can be written against fakes | P0 |
| P1-M1-03 | `veyra-protocol`: v1 DTOs, event envelope, SSE formatting/parsing, error mapping, capability negotiation, pairing message shapes | Golden JSON fixtures + compatibility tests (unknown fields ignored) | P0 |
| P1-M1-04 | `veyra-storage`: SQLite open/pragmas, schema v1 (models, conversations, turns, messages, profiles, devices, pairing, grants, audit, settings, migrations), migration harness | Repository contract tests, migration tests from v0, sequence transaction test | P0 |
| P1-M1-05 | `veyra-storage`: export model (`ExportBundle`) and delete cascades | Round-trip/delete tests | P1 |
| P1-M1-06 | `veyra-platform`: paths, OS info, secure random, `SecretStore` trait + OS implementations + capability reporting | Tests with fake keychain; Linux headless capability path | P1 |
| P1-M1-07 | Addendum domain: `ModelRole` (`llm`, `stt`, `tts`, `embedding`), General/Coding `AssistantProfile` kinds, role bindings, independent voice input/output settings (default off), `ModelCardData` DTO, selection/estimate/download DTOs | Protocol golden fixtures + storage/profile tests; voice default off; missing voice model blocks only voice | P0 |
| P1-M1-08 | Addendum ports: `ModelDiscovery`, `ResourceEstimator`, `RecommendationEngine`, `SelectionService` state machine, `InstallPlan`/`InstallPreflight`, `DownloadManager`/`VerificationService` traits with fakes; `TargetDeviceRef` threaded through requests | Contract tests: no download without confirmed plan; target device passed explicitly; estimator deterministic per version | P0 |

**Exit:** protocol/storage contract tests pass without network or runtime; schema v1
established; export/delete behavior tested; model roles/profile/voice schema and selection
interfaces established.

### M3 — Hardware profiler and model import

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M3-01 | `veyra-hardware`: profile v1 (OS, CPU, RAM, disks, adapters) using `sysinfo` + platform probes; provenance/confidence | Recorded fixture tests per OS class; missing values stay `None` | P0 |
| P1-M3-02 | GPU probes: DXGI/NVML/wgpu (Windows), sysfs/NVML/ROCm/wgpu (Linux), Metal/wgpu (macOS) | Fixture tests; no fabricated VRAM on unified memory | P0 |
| P1-M3-03 | Backend usability probe via runtime adapter descriptor/health; `BackendStatus` reasons | Probe tests with mock runtime; honest "unavailable" reasons | P0 |
| P1-M3-04 | Memory-fit estimator (weights + KV + overhead heuristics; fit classes; headroom) | Property/unit tests; clearly labelled estimates | P1 |
| P1-M3-05 | `veyra-models`: GGUF format allowlist, bounded metadata parser, SHA-256 verification, canonical `ModelIdentityId`, installation/display-name logic, import from local path | Import/reject tests (pickle rejected, hash mismatch rejected, rename preserves identity, shared artifact preserved) | P0 |
| P1-M3-06 | Hugging Face metadata client (search/inspect/tree/README) with fixtures and no download; token only to `huggingface.co` | Wiremock/recorded fixture tests; no default network in tests | P1 |
| P1-M3-07 | Compatibility check (format/arch/runtime support) and warnings | Unit tests with fixture metadata | P1 |
| P1-M3-08 | **ResourceEstimator v0** (pure, versioned): download bytes, installed disk range (staging + reserve), RAM range (weights + KV + overhead + OS reserve), VRAM/shared-memory range, fit class, performance estimate with `EstimateSource`/confidence, assumptions, warnings; profile resource plan including optional STT/TTS | Unit/property tests for GGUF LLM metadata fixtures; unified memory handling; no fabricated values; estimator version recorded | P0 |
| P1-M3-09 | **Selection/install pipeline for local import:** selection session state machine, `InstallPlan`, `InstallPreflight`, explicit confirmation record, verification (allowlist, bounded metadata, SHA-256/size), license acceptance recording, atomic registration; discovery/estimation/recommendation/selection/download/verification/management interfaces kept separate | Tests: preflight blockers (disk/format/license), no registration before verification, stale estimate invalidates choice, pickle rejected, license recorded | P0 |
| P1-M3-10 | `ModelCardData` assembly (data only; no UI) from candidate + estimate + compatibility + license + provenance | Contract tests against fixture candidates; ranges/confidence/labels present | P1 |
| P1-M3-11 | Basic recommendation v0 (optional in Phase 1): deterministic candidate ranking from fixture candidates + estimates for General/Coding profiles; no downloader | Fixture tests; never ranks by downloads/likes/params; hard filters applied | P2 |

**Exit:** hardware profile and model import work on Linux (verified) and are fixture-tested
for Windows/macOS; model identity/display name semantics proven; resource estimator v0 and
local-import selection/preflight/verification/license flow tested; interfaces separated.

### M4 — Inference adapters and runtime manager

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M4-01 | `veyra-inference`: normalized request/events, capability descriptor, mock runtime + shared adapter contract suite | Contract suite passes on mock | P0 |
| P1-M4-02 | `llamacpp` adapter: sidecar spawn/supervise, loopback bind, random port, per-launch token, disable UI/tools/MCP/CORS, health/readiness, log capture, graceful shutdown/kill, orphan cleanup | Contract suite passes (env-gated); test asserts loopback-only listener and no orphan | P0 |
| P1-M4-03 | `openai_compat` adapter: configurable local base URL + optional token; loopback-only by default; capability detection | Contract suite passes against a stub server | P1 |
| P1-M4-04 | Runtime manager: single-worker queue per model, memory reservation, cancellation, health, lazy restart with backoff | Concurrency/cancellation tests; queue fairness | P0 |
| P1-M4-05 | Tool-call normalization (JSON validation, malformed arguments → error), reasoning/usage/finish mapping | Contract tests with fixture streams | P0 |
| P1-M4-06 | Record S-1 measurements in a spike report; accept/adjust ADR-0009 | Decision recorded | P0 |

**Exit:** contract suite passes on mock, stub and llama.cpp (gated); loopback/security tests
pass; ADR-0009 accepted or fallback chosen.

### M5 — Engine, permissions, safe tools and minimal memory

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M5-01 | Turn pipeline: create turn/user message, context assembly (profile + history within budget), stream events, persist assistant message, usage/finish/error/cancel handling | Engine tests with fakes for text, reasoning, cancellation, runtime failure, context trim | P0 |
| P1-M5-02 | Assistant profiles: CRUD, default model routing by installation ID, graceful degradation if missing | Storage/engine tests | P0 |
| P1-M5-03 | Tool loop: registry, schema validation, bounded iterations, tool errors, audit entries | Tests for loop bound, invalid args, denied tool | P0 |
| P1-M5-04 | Permission gate: allow-once, allow-for-scope, deny, timeout→deny, revoke, expiry; host-mediated prompt plumbing | Permission tests; no prompt spoofing | P0 |
| P1-M5-05 | Safe tools: `time.now`, `calculator` (no side effects) registered explicitly | Unit tests; audit entries | P1 |
| P1-M5-06 | Optional read-only file tool with scoped path grant + containment tests — only if security tests exist | Path traversal/symlink tests; explicit permission | P2 |
| P1-M5-07 | Minimal explicit memory (if D-09 says yes): save/list/delete facts with provenance, keyword retrieval, off by default | Storage/engine tests; delete cascade | P1 |
| P1-M5-08 | Cancellation and timeouts end-to-end (engine → runtime → sidecar) | Integration test with mock + llama.cpp | P0 |
| P1-M5-09 | General Assistant and Coding Assistant profile behavior: role bindings (LLM), independent voice settings default off, blocked-voice state when STT/TTS installation missing/corrupt, text chat unaffected; one LLM can serve both profiles | Profile/engine tests; no cloud fallback; no silent model substitution | P0 |

**Exit:** streaming cancellable turns with profiles and permission-gated tool loop work
against the mock runtime and a real llama.cpp model; no risky tools shipped; General/Coding
profile behavior and voice-disabled/blocked states tested.

### M6 — Host service, pairing/authz, streaming, sync and CLI

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M6-01 | `veyra-host`: Axum router, error mapping, body limits, timeouts, rate limits, request IDs, tracing spans | Route/contract tests; error format tests | P0 |
| P1-M6-02 | Host identity + TLS listener (rustls), pinned cert, loopback default, explicit LAN enable, listener address reporting | TLS/pinning tests; assert loopback by default | P0 |
| P1-M6-03 | Pairing subsystem per S-2 (QR secret + SPAKE2 code, window expiry, single-use, attempt limit, device credential issue) | Negative tests: wrong code/secret, replay, expiry, lockout; audit events | P0 |
| P1-M6-04 | Device registry, session tokens/challenge-response, scopes middleware, revocation, local-admin-only endpoints | Scope/revocation tests; default scopes exclude admin | P0 |
| P1-M6-05 | Turn orchestration + SSE stream + `Last-Event-ID` resume + cancel + permission decision endpoints | Resume/reconnect/cancel tests; duplicate POST idempotency | P0 |
| P1-M6-06 | Conversation sync API (list/create/get/patch/delete, messages after_seq) and interrupted-turn recovery on startup | Restart/recovery tests | P0 |
| P1-M6-07 | mDNS advertisement/browse + manual address fallback (`mdns-sd`); minimal TXT records | Advertise/browse tests where possible; no trust from discovery | P1 |
| P1-M6-08 | `veyra-client`: discovery, pairing, TLS pinning, session, typed API, SSE resume, reconnect/backoff, error mapping, local read cache (if time) | Client integration tests against ephemeral host | P0 |
| P1-M6-09 | `apps/veyra-hostd`: config loading/validation, tracing, startup sequence, signal handling, graceful shutdown | Startup/shutdown tests; config precedence tests | P0 |
| P1-M6-10 | `apps/veyra-cli`: `host run/status`, `hardware`, `models list/inspect/import/rename/remove`, `devices list/revoke`, `pair`, `chat`, `export`, `delete`, `doctor` | CLI E2E tests (pair + chat + rename + revoke) | P0 |
| P1-M6-11 | Device management UI/API: rename, change scopes, revoke; audit view | Tests | P1 |
| P1-M6-12 | CLI addendum surfaces: `profiles list/create/bind/voice-on/voice-off`, `models estimate`, `models card` (data output), `models import --preflight`, selection session commands for local import; no downloader commands | CLI E2E tests: estimate output includes ranges/confidence/source; voice toggles independent/default off; license acceptance recorded | P1 |

**Exit:** two processes on one machine (host + CLI) pair over loopback/LAN, chat with a real
model, resume after disconnect, revoke a device, manage General/Coding profiles and voice
toggles, estimate/import models with preflight/verification, and pass security tests.

### M7 — Hardening, data lifecycle, review and Phase 1 close

| ID | Task | Deliverable / exit | Priority |
|---|---|---|---|
| P1-M7-01 | Encryption at rest per D-07/S-3 (`StorageCipher`, key management, fallback UX) | Encryption/wrong-key/rotation tests; docs updated | P0 |
| P1-M7-02 | Backup/restore, export archive, delete-all flow with confirmation and honest limits | Tests; docs updated | P1 |
| P1-M7-03 | Log redaction layer + canary tests; diagnostics bundle command (no content/keys) | Redaction tests; diagnostics inspection | P0 |
| P1-M7-04 | Security test suite completion (pairing, authz, permissions, path containment, sidecar, model ingestion) | Security tests green; threat model updated | P0 |
| P1-M7-05 | Independent security review of Phase 1 trust boundaries | Recorded review with findings resolved or tracked | P0 |
| P1-M7-06 | Cross-platform verification: build/run host+CLI on Windows/Linux/macOS; record evidence | CI green + manual smoke notes | P0 |
| P1-M7-07 | Performance sanity: streaming overhead, memory, startup time; record baseline | Numbers recorded (no invented targets) | P1 |
| P1-M7-08 | Documentation sync, Obsidian, Graphify refresh, CURRENT_STATUS, Phase 1 completion record | Checklist complete | P0 |

**Exit:** all Phase 1 exit criteria in ROADMAP §Phase 1 met with recorded evidence; Phase 2
entry conditions assessed.

## 2. Phase 1 exit checklist (summary)

- [ ] ADR-0009/0010/0011 accepted (or fallbacks recorded); D-01/D-02/D-03 approved.
- [ ] Workspace and CI green on Windows/Linux/macOS; `cargo deny` passes.
- [ ] Hardware profile + backend probing fixture-tested and verified on Linux.
- [ ] Model import with hash verification; identity/display name separation proven.
- [ ] Mock + llama.cpp adapters pass the shared contract suite; loopback/token/no-orphan tests pass.
- [ ] Engine turns stream, cancel and persist; profiles work; tool loop bounded.
- [ ] Permission gate allow/deny/timeout/revoke tested; only safe tools shipped.
- [ ] Pairing, TLS pinning, device scopes, revocation, SSE resume and restart recovery tested.
- [ ] CLI performs the end-to-end flow; hostd runs with safe defaults (loopback, no telemetry).
- [ ] Encryption at rest implemented per approved ADR; export/delete/backup tested.
- [ ] Security review recorded; threat model, docs, status and graph updated.
- [ ] Addendum: General/Coding profiles, independent voice settings (default off), estimator
      v0 with ranges/confidence, separated selection interfaces, local-import preflight/
      verification/license recording, and `ModelCardData` contract tested.

## 3. Explicitly deferred to Phase 2+

Desktop GUI, model downloader and resumable download UX, recommendation engine v1, model-card
UI (cards/detail/compare/accessible list), Hugging Face manual search UI, benchmark
harness/calibration, voice STT/TTS adapters and capture/playback pipeline (D-16), embeddings/
memory retrieval, Quick Invoke, wake word, Quick Panel, Companions, mobile apps,
distributed/hybrid inference, Pro/payments.

## 4. Phase 2 addendum preview (not Phase 1)

- Recommendation engine v1 (hardware-based automatic + manual recommended candidates) with
  relative rating tiers, reasons/confidence/warnings; D-17/D-18/D-20 resolved.
- Manual Hugging Face search/filter UI with mandatory validation parity; unsupported-model
  reasons.
- Desktop onboarding/selection UI: model cards, detail, comparison, arrow/keyboard
  navigation, first-class accessible list view; explicit confirmation with estimates/license.
- Verified resumable `DownloadManager` (progress/pause/cancel/resume), preflight, integrity
  verification, storage management/removal.
- Local benchmark harness and calibration store feeding estimator confidence/source labels.
- Optional STT/TTS model selection, independent voice input/output settings, and voice
  pipeline/adapters if D-16 approves (otherwise Phase 3).
