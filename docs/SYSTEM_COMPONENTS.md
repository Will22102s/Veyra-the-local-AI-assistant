# Veyra — System Components

- **Status:** Phase 0 baseline (2026-12-24); Wave 1A ownership/dependency reconciliation 2026-12-25; WP-R3C/WP-R4/WP-R5 reconciliation 2026-12-27 (M1/M2 PARTIAL/NOT COMPLETE; Wave 1A NOT READY for exit; gates unchanged)
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [DATA_FLOW.md](DATA_FLOW.md)

This document catalogs every component, its responsibility, its boundary, and whether it is
a crate, module or separate process. "Phase" is the first phase where the component is
implemented.

## 1. Component inventory

| Component | Kind | Phase | Responsibility |
|---|---|---|---|
| `veyra-core` | library crate | 1 | Domain entities, canonical IDs, ports, error taxonomy, capability types. No I/O. |
| `veyra-protocol` | library crate | 1 | Versioned wire DTOs, event envelopes, error codes, capability negotiation. |
| `veyra-engine` | library crate | 1 | Turn pipeline: context assembly, model invocation, tool loop, permission requests, streaming events, cancellation. |
| `veyra-inference` | library crate | 1 | M2-01 implemented: internal `RuntimeBackend`, pass-through `RuntimeManager` implementing `InferenceRuntime`, testing-only mock + shared contract suite. Target (M4, gated): managed llama.cpp adapter, OpenAI-compatible HTTP adapter, full runtime manager/queue/memory/restart. |
| `veyra-hardware` | library crate | 1 | Cross-platform hardware probes, backend usability checks, hardware profile, memory/disk budgets (no fit estimator; `ResourceEstimator` in `veyra-models` owns estimates). |
| `veyra-models` | library crate | 1–2 | Logically separate model-intelligence components: discovery (`ModelSource`), metadata normalization, **resource estimation**, **recommendation**, **selection/onboarding**, **downloading**, **verification**, **model management** (identity/installation/display name/profile bindings), benchmark harness/calibration. See MODEL_SELECTION_AND_ONBOARDING §11. |
| `veyra-storage` | library crate | 1 | SQLite system of record, migrations, repositories, export/delete, passphrase-encrypted archive baseline (provisional unfrozen schema; no at-rest encryption yet — D-07). |
| `veyra-platform` | library crate | 1 | M1-06 implemented: paths, `PlatformOsInfo`, secure random, capability reporting, logging init, OS secure-storage adapters and D-15 wrapped fallback. Planned later: single-instance guard, power/network hints, notifications, autostart, shortcuts (desktop); mobile native boundary per D-24. |
| `veyra-host` | library crate | 1 | Host composition root: API server, pairing, authn/authz, sessions, device registry, mDNS advertisement, turn orchestration glue. |
| `veyra-client` | library crate | 1 | Client SDK: discovery, pairing, secure transport, SSE stream handling, reconnect/resume, local cache, typed API. |
| `apps/veyra-hostd` | binary crate | 1 | Host process entry point: config, logging, wiring, signal handling, shutdown. |
| `apps/veyra-cli` | binary crate (`veyra`) | 1 | Operator and client CLI: host admin, pair, chat, models, devices, hardware, export/delete. |
| `apps/veyra-desktop` | Tauri v2 app | 2 | Desktop GUI shell; UI, model manager, hardware dashboard, permission prompts. |
| `apps/veyra-mobile` | native shells + UniFFI | 3 | Android (Kotlin) and iOS (Swift) client shells and platform integrations; native `PlatformServices`/discovery boundary per D-24. |
| `crates/veyra-ffi` | library crate (UniFFI) | 3 | Mobile bindings; depends only on `veyra-client` + protocol/core DTOs (never host/storage/inference); async/SSE callbacks + error mapping. |
| `llama-server` | child process (external binary) | 1 | Local inference over loopback HTTP. Supervised by `veyra-hostd`; not built by Veyra. |
| Quick Invoke module(s) | platform modules/apps | 4 | Shortcuts, assistant role, App Intents, Quick Panel, optional wake word. |
| Companions module | optional client module | 5 | Characters, animation states, productivity actions via existing tools. |

## 2. `veyra-core` — domain and ports

**Owns:** typed identifiers (`HostId`, `DeviceId`, `ConversationId`, `TurnId`, `MessageId`,
`ModelIdentityId`, `ConfirmationId`, etc.; UUIDv7 where generated, content hash for model
identity), `ModelIdentity`, `Installation`, `AssistantProfile`, `Conversation`, `Turn`,
`Message`, `ToolCall`, `PermissionGrant`, `HardwareProfile`/`OsInfo`/`CpuInfo`/`GpuInfo`
(types shared with hardware), `PlatformCapability`/`PlatformCapabilityStatus`, `TaskProfile`,
`InferenceRequest`, `InferenceEvent`, `VeyraError`, `PlatformError`, `WireError`,
`SecretStore`/`SecretKey`/`SecretBytes`/`SecretStoreCapability`, model-selection types
(`CandidateRef`, `TargetDeviceRef`, `InstallPlan`, `ResourceEstimate`, `SelectionSession`,
etc.), and all port traits. `ExportBundle` (M1-05, `veyra-core::export`, implemented in
WP-R2) is a core type so `veyra-storage` can produce exports without depending on
`veyra-protocol`.

**Does not own:** persistence, HTTP, file formats, runtime-specific options, protocol DTOs.

**Boundary rules:** no `tokio` runtime creation, no network, no filesystem, no OS APIs.
Direct dependencies are limited to lightweight domain crates (`serde`, `serde_json`, `uuid`
parse-only, `thiserror`, `async-trait`, `futures-core`, `tokio-util` cancellation token,
`sha2`, `hex`, `unicode-segmentation`, `time`). `tokio-util` transitively carries Tokio
`sync` for `CancellationToken` but core never constructs a runtime; `tokio`, `rusqlite`,
`axum`, `hyper`, `reqwest`, `wgpu`, `sysinfo` are forbidden direct dependencies (including
dev-dependencies) and enforced by the architecture guard tests.

**Why a crate:** every other crate depends on it; keeping it dependency-light keeps the
domain stable and testable.

## 3. `veyra-protocol` — wire contract

**Owns:** `/v1` DTOs, `EventEnvelope`, `ServerEvent`, `ClientCommand`, `ApiError`,
`ProtocolVersion`, capability negotiation payloads, pairing message types, SSE event
formatting/parsing.

**Boundary rules:** DTOs are separate structs from domain entities where defined (explicit
conversion); some event payloads embed core value types directly (e.g. `PermissionRequest`,
`WireError`), which WP-R4 notes as a contract-detail nuance. Backward-compatible additive
changes only within v1; unknown fields ignored; breaking changes require `/v2`. Pairing DTOs
are shape-only with WP-R3C-confirmed strict-validation/additive-field/secret-hygiene gaps;
`/v1/auth/*` DTOs do not exist. No host or client logic.

**Why a crate:** both host and clients must compile against exactly the same contract, and
contract tests can validate golden JSON fixtures without pulling in either side.

## 4. `veyra-engine` — assistant orchestration

**Responsibilities:**

- Accept a `TurnRequest` (conversation, user message, profile, optional model override,
  options) and run the turn lifecycle.
- Assemble context: assistant profile instructions, selected memory (Phase 2), conversation
  history within token budget, tool schemas for permitted tools.
- Call `InferenceRuntime::generate` and translate runtime events into `TurnEvent`s.
- Run the tool loop: detect tool calls, validate against registry schema, request
  authorization through `PermissionGate`, execute via `ToolExecutor`, append tool results,
  continue generation; bounded iterations and token/time budgets.
- Persist messages/turn state via `ConversationStore`; emit usage and completion events.
- Handle cancellation, timeouts, runtime failures and partial output.

**Does not:** know about HTTP, SSE, SQLite, llama.cpp, Hugging Face, OS paths or Tauri.

**Why a crate:** it is the product's core logic and must be testable against in-memory fakes
with zero infrastructure.

## 5. `veyra-inference` — runtime adapters and management

**Implemented in M2-01 (Wave 1A):** internal `RuntimeBackend` adapter trait; minimal
`RuntimeManager` implementing `InferenceRuntime` as a pass-through over one configured
backend; deterministic `MockBackend` with scripted event sequences; reusable adapter
contract suite for rules 1–6 (`veyra-inference`, mock tests). No production HTTP/process
adapter exists yet.

**Target responsibilities after their gates:**

- Define adapter implementations of `InferenceRuntime`:
  - `mock` — deterministic scripted runtime for tests (implemented M2-01).
  - `llamacpp` — supervises a `llama-server` child process (spawn, health check, per-launch
    token, loopback binding, log capture, shutdown) and speaks its OpenAI-compatible API
    (gated on S-1 + D-05; M4).
  - `openai_compat` — connects to an externally managed local server (Ollama, LM Studio,
    mistral.rs serve, vLLM, llama-server) configured by URL + optional token; loopback
    hosts only by default (M4).
- Normalize requests/events: text deltas, reasoning deltas, tool-call deltas/arguments,
  usage, finish reason, errors.
- Capability probing per adapter and per model: streaming, tool calling, JSON schema,
  vision/audio (future), embeddings, context window, quantization formats, backends.
- Full runtime manager: memory reservation, single-worker queue, lazy restart with backoff
  (M4-04; explicitly not implemented in M2-01).
- **Speech components (proposed, D-16):** separate optional STT/TTS runtime adapters
  (`SpeechRuntime` port or role-aware adapter capabilities) for whisper.cpp, sherpa-onnx,
  Candle Whisper, Kokoro/ONNX etc.; the engine receives text from STT and emits text to TTS
  and never depends on a specific speech engine. Not implemented in Phase 1.

**Boundary rules:** no runtime-specific types cross the port. llama.cpp-specific flags and
parsing stay in this crate. Adding a heavy in-process runtime (e.g. Candle) later may justify
a separate crate to isolate build dependencies.

**Why a crate:** isolates external process/protocol complexity and lets the engine compile
without any adapter.

## 6. `veyra-hardware` — hardware profiling

**Responsibilities:**

- Collect `HardwareProfile`: OS, CPU (arch, features, cores), RAM (total/available), swap,
  disks and free space, GPU adapters (name, vendor, discrete/integrated, dedicated VRAM or
  unified memory, driver), NPU presence, available acceleration backends and confidence/source.
- Probe backend usability by asking runtime adapters (e.g. does the configured llama-server
  build list CUDA/Metal/Vulkan devices?) and optionally running a tiny smoke test.
- Provide **budgets** only: dedicated VRAM, unified/shared memory budget (including Metal
  `recommended_max_working_set_bytes` when available), system RAM, free disk, OS reserve.
- Cache profiles with fingerprint/snapshot id and invalidation; expose refresh.

**Boundary rules:** detection ≠ performance; hardware profiling never decides models or
produces fit classes. `ResourceEstimator` (in `veyra-models`, pure/versioned) owns memory-fit
estimation and profile resource plans using hardware budgets + model metadata + runtime
capabilities + calibration. No benchmark scores are fabricated here; performance numbers
come only from the benchmark harness (Phase 2).

**Why a crate:** platform-specific probing is substantial and independently testable with
recorded fixtures per OS.

## 7. `veyra-models` — model intelligence and lifecycle

`veyra-models` hosts **logically separate responsibilities** (modules/ports within one
crate; see [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md) §11).
They must not call each other's internals and are independently testable:

| Responsibility | Module / port | Owns | Never does |
|---|---|---|---|
| **Model discovery** | `ModelSource` (Hugging Face, local file) | Search/filter, repo inspection, pinned revision, tree/artifact metadata, provenance | Ranking, downloading |
| **Resource estimation** | `ResourceEstimator` (pure, versioned) | Download/installed disk/RAM/VRAM/performance ranges, fit class, confidence, profile resource plan | Reading live host state implicitly, loading models |
| **Recommendation** | `RecommendationEngine` (pure policy) | Hard filters, per-profile/role scoring, relative rating, reasons/warnings/confidence | Downloading, bypassing filters |
| **Selection / onboarding** | `SelectionService` state machine | Selection session, mode (hardware-recommended vs manual search), user choice, explicit confirmation → `InstallPlan` | Starting downloads without confirmation |
| **Downloading** | `DownloadManager` | Confirmed-plan downloads, progress events, pause/cancel/resume, staging | Choosing models, registering installations |
| **Verification** | `VerificationService` | Format allowlist, SHA-256/size check, bounded metadata parse, license/provenance checks | Registering unverified artifacts |
| **Model management** | `ModelManager` + registry | Immutable identities, installations, display names, profile bindings, license acceptance records, storage accounting, removal | Runtime execution |
| **Benchmarking / calibration** (Phase 2) | `BenchmarkService` + `CalibrationStore` | Fixed benchmark suite, hardware fingerprint, measured metrics feeding estimator/recommender | Fabricating estimates or ranking by popularity |

**Boundary rules:** does not execute models; delegates to `InferenceRuntime`. Does not own
model store paths (uses `veyra-platform` paths + `veyra-storage` records). Discovery never
ranks; hardware profiling never decides models; estimation and recommendation are pure and
deterministic given versioned inputs + a `TargetDeviceRef`; selection owns user intent;
verification is mandatory before registration.

**Why a crate:** model metadata, selection, recommendation and benchmarking form a large,
evolving domain independent of the assistant loop. One crate keeps cohesion; the logical
separation is enforced by module boundaries, port traits and tests rather than extra crates.

## 8. `veyra-storage` — persistence

**Implemented (M1-04/M1-05, WP-R2 2026-12-25 — provisional, unfrozen, plaintext at rest):**

- `SqliteStorage` opens a bundled `SQLite` database (WAL, foreign keys, busy timeout,
  `synchronous=NORMAL`), validates/applies embedded forward-only migrations with SHA-256
  checksums in `schema_migrations` (refuses newer databases, checksum mismatches and
  unrecognized non-empty databases), and uses one `std::sync::Mutex`-guarded connection with
  synchronous helpers (lock never held across `.await`).
- Provisional schema v1 tables: `model_identity`, `installation`, `hardware_profile_cache`,
  `host_identity`, `device`, `pairing_session`, `session`, `device_sync_state`,
  `assistant_profile`, `conversation`, `turn`, `message`, `memory_item`, `permission_grant`,
  `tool_audit_log` (append-only triggers), `setting`, `audit_event` (append-only triggers),
  `license_acceptance`, `selection_session`, `installation_estimate_snapshot`,
  `idempotency_key`, `metadata_cache`, `schema_migrations`.
- Repositories: `ConversationStore`, `MemoryStore` (keyword baseline; no FTS5), `ModelRegistry`
  (identity + installation + finalized license acceptance in one transaction), plus inherent
  methods for installation rename/remove/list, profiles, license acceptances, selection
  session/install plan/estimate snapshot persistence, hardware-profile and metadata caches,
  settings (validated non-secret keys), audit events, idempotency records, host identity
  metadata, device insert/revoke (session/grant revocation in one transaction) and
  pairing-session purge.
- `ExportBundle` (`veyra-core::export`): conversations with turns/messages, non-sensitive
  memory by default, profiles, installations without `local_path`, non-secret settings,
  license acceptances and reserved empty `benchmark_results`; `export_bundle_json`.
- Passphrase-encrypted backup/export archive baseline (custom v1 `VYRARCH1`,
  XChaCha20-Poly1305 + Argon2id 64 MiB/t3/p1, `VACUUM INTO` snapshot in a private temp dir,
  header as AAD, manifest with payload SHA-256/size, 256 MiB single-shot cap, generic decrypt
  error). Isolated from database at-rest encryption and from D-07/D-15/D-22.

**Not implemented / planned:** database at-rest encryption (`StorageCipher`, SQLCipher
feature) — pending D-07/M7-01; restore, scheduled rotation and key recovery (D-22); host
blocking worker/read pool (M6); CLI/admin backup/export commands and Markdown/JSONL/import
(Phase 2+); permission-gate policy, selection state machine, download manager and pairing
logic (M5/M6/Wave 1B). No production data is stored; audit triggers are application-integrity
controls, not tamper-proof logging. **WP-R3C/WP-R4 notes:** `pairing_session.secret_hash`/
`short_code_hash` conflict with D-15 memory-only pairing (must never be populated; future
additive migration `0002` is design-only/blocked); `put_host_identity` is an UPSERT
contradicting D-22 fail-closed/no-overwrite; `session` lacks `token_hash`; `turn` lacks
`origin_device_id`; device lookup/uniqueness and nine proposed M6 audit kinds are missing;
storage selection persistence does not enforce the selection state machine (WP-R4 I-11).

**Boundary rules:** SQL and migrations stay here; no HTTP or engine logic. Returns domain
types, not rows. `veyra-storage` depends only on `veyra-core`; `ExportBundle` and export
records are core types, and the host/CLI assembles protocol output later. The schema is
**provisional and unfrozen** until S-3 + D-07; no production data is stored yet. Full
schema in [STORAGE_DESIGN.md](STORAGE_DESIGN.md).

**Why a crate:** persistence is shared by host and tools (CLI admin/export) and needs its
own migration test matrix.

## 9. `veyra-platform` — OS services

**Implemented in M1-06 (complete with conditions, 2026-12-25; WP-R8 platform hardening 2026-12-28):** path resolution (including
`Paths::secret_fallback_dir` under the user state directory, outside the SQLite data
directory), basic OS info, secure random wrapper over `getrandom`, platform-capability
reporting, logging initialization, and the approved D-15 secret-storage stack:

- `OsKeychainSecretStore`: Windows Credential Manager via `windows-native-keyring-store`
  (`persistence = "local"`, `/` delimiter), macOS login Keychain via
  `apple-native-keyring-store` (`keychain`), Linux Secret Service via
  `zbus-secret-service-keyring-store` (UTF-8 `veyra-hex-v1:` encoding for arbitrary binary
  secrets/KDE Wallet compatibility), composed through `keyring-core` behind the default-on
  `keychain` feature. Missing entries are `Ok(None)`/idempotent delete; locked/denied native
  failures map to `PlatformError::Unavailable`; raw backend details never leak.
- `FileFallbackSecretStore`: explicit `create`/`open` passphrase-protected store using
  `VYRSMET1` authenticated metadata (Argon2id 64 MiB/t3/p1/v0x13 wrapping a random master
  key; random store ID) and `VYRKEY01` per-key XChaCha20-Poly1305 envelope files (random DEK
  and nonces, AAD binding domain/store ID/key/header, SHA-256-hashed filenames), with
  bounded sizes/parameters, generic authentication errors, zeroization/redaction, owner-only
  `0700`/`0600` checks, rustix dirfd `openat`/`O_NOFOLLOW`/`O_NONBLOCK`, no-clobber `linkat`
  metadata publication, atomic `renameat` updates, and symlink/FIFO/directory rejection.
  On macOS an audited `acl_get_fd_np` check rejects extended ACLs on the root and every
  opened/created file (fail-closed). On Windows the implementation is compiled only behind
  the non-default `windows-file-fallback` feature: local fixed NTFS volume required, strict
  path/ADS/reserved-name validation, reparse checks, protected owner-only DACL via SDDL/
  `SECURITY_ATTRIBUTES`, owner/DACL/ACE bounds verification on every handle, handle-based
  rename/delete; the default Windows build remains fail-closed `Unsupported`.
- `select_platform_secret_store` / `select_secret_store_with_probe`: OS store if the
  read-only probe succeeds, otherwise an explicit caller-supplied fallback, otherwise
  fail-closed `UnavailableSecretStore`; no automatic plaintext fallback and no development
  unencrypted mode. `SecretPassphrase` is opaque, redacted, non-cloneable and zeroized.
- Capability reporting: `PlatformCapabilities::detect()` reports OS-store probe status;
  `detect_with_secret_capability`/`detect_for_secret_store` project `OsKeychain`/active
  `FileFallback`/`None` honestly (fallback-active is `Unsupported` for the OS-keychain
  capability with an explicit fallback-active reason).

**Conditions:** WP-R8 (2026-12-28) implemented the Windows owner-only ACL/DACL/reparse/path/
safe-file hardening behind the non-default `windows-file-fallback` feature and the macOS
extended-ACL check; Windows file fallback remains disabled/fail-closed by default pending
native Windows 11 runtime verification, and native Windows/macOS keychain/fallback runtime
evidence remains M7/CI work (local Linux real Secret Service round-trip passed). M6-02 owns
passphrase-strength/unlock UX and D-22 reset/recovery remains M6/M7. Pairing secrets remain
memory-only. See
[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md)
and [reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md).

**Remaining responsibilities:** single-instance guard, power/network change hints, and
other OS integrations remain later work. Existing logging initialization from M0 is
preserved.

**Later:** autostart, tray/menu-bar, notifications, global shortcuts, local-network
permission prompts, app lifecycle hooks — each behind capability traits with per-OS modules.

**Boundary rules:** narrow traits; callers must handle `Unsupported`. The `SecretStore`
trait, `SecretKey`, `SecretBytes`, `SecretStoreCapability` and `PlatformError` are defined
in `veyra-core`; `veyra-platform` provides implementations and concrete OS services:
`Paths`, `PlatformOsInfo`/`detect_os_info` (concrete type, not an `OsInfo` trait; distinct
from the core `OsInfo` data struct), `SecureRandom`/`secure_random`, capability reporting
and logging init. `SingleInstance`, `PowerHints`, `LocalNetworkInfo` and other OS services
are planned/not implemented (M6+). No UI toolkit or Tauri dependency. `veyra-platform`
services are canonical for OS behavior; the Tauri desktop shell either delegates to them or
documents exactly which WebView-facing features use Tauri plugins (one capability detector;
ADR-0012 Phase 2 spike). Mobile Keychain/Keystore, NSD/Bonjour and permission prompts use
native Swift/Kotlin `PlatformServices` passed across UniFFI (or `cfg(target_os)` modules)
per D-24; mobile discovery uses native NSD/Bonjour adapters behind a `Discovery` port, not
desktop `mdns-sd`.

**Why a crate:** host, CLI and desktop/mobile shells need the same OS abstractions, and
platform code is where conditional compilation concentrates.

## 10. `veyra-host` — host composition and API

**Responsibilities:**

- Compose concrete storage, platform, inference, hardware, models and engine.
- HTTP/TLS server: routing, request validation, authn/authz middleware, rate limiting,
  body limits, SSE streaming, error mapping. **WP-R3B (2026-12-26, proposal only; no
  production code):** TLS 1.3-only strict SPKI-pinned listener, `/v1/auth/challenge` and
  `/v1/auth/token` contract shapes in INTERFACE_CONTRACTS §5.5.2, local-admin separate
  OS-local channel (D-21 open; host pinning before token), monotonic TTLs/SSE revalidation.
- Pairing subsystem: host-first confirmation with memory-only window/short-code/SPAKE2
  state, fresh per-claim `host_nonce`, `host_nonce` pending-claim binding in confirm,
  strict canonical transcript/client checks, fresh device key re-pair, no bearer token from
  pairing; D-06/D-21 gates and WP-R3B/WP-R3C conditions apply. **WP-R3C research (2026-12-27)
  records NO-GO for M6/production pairing on current evidence; CONDITIONAL GO only for RFC
  9382 P-256 research; no approved PAKE/TLS provider; pairing/auth/TLS are not yet
  implemented.**
- Device registry and session management: scopes, revocation, audit, hash-only session
  tokens, live revocation/challenge invalidation; no schema migration changed in WP-R3B.
- mDNS advertisement and manual address reporting.
- Turn orchestration glue: create turn, spawn engine task, fan out events to SSE
  subscribers, handle permission decisions from clients, cancel.
- Host-level background jobs: hardware refresh, runtime health, storage maintenance,
  optional metadata refresh.

**Boundary rules:** no business logic beyond coordination; engine logic lives in
`veyra-engine`, persistence in `veyra-storage`, runtime details in `veyra-inference`.

**Why a crate (library) + binary (`apps/veyra-hostd`):** the library is integration-testable
with an ephemeral loopback server; the binary is a thin entry point.

## 11. `veyra-client` — client SDK

**Responsibilities:**

- Host discovery (mDNS + manual address), pairing flows, certificate pinning, device key
  proof, session token lifecycle.
- Typed API methods mirroring protocol v1: conversations, turns, streaming (SSE with
  `Last-Event-ID` resume), permissions, models, hardware, devices, memory, settings, export.
- Reconnect with exponential backoff + jitter, heartbeat, resume.
- Local read cache (SQLite or file cache) in Phase 1; pending outbox and explicit offline
  send are Phase 2.
- Invocation intent entry point (text/audio reference) for future Quick Invoke.

**Boundary rules:** no engine, storage-host or inference dependencies. Works over a
pluggable transport for tests (in-memory transport).

**Why a crate:** CLI, desktop, mobile (via UniFFI) and future Quick Invoke all share it.

## 12. Applications

### 12.1 `apps/veyra-hostd`

Loads config, initializes tracing and platform, opens storage/migrates, loads host identity
and keys, starts hardware probe, runtime manager, model manager, API server (loopback or LAN),
mDNS, then waits for shutdown signals. Handles graceful shutdown and restart of children.

### 12.2 `apps/veyra-cli` (`veyra`)

Subcommands (Phase 1): `host run|status`, `hardware`, `models list|inspect|estimate|card|
import|rename|remove`, `profiles list|create|bind|voice-on|voice-off`, `devices list|revoke`,
`pair`, `chat` (interactive streaming, permission prompts), `export`, `delete`, `doctor`
(diagnostics). It is both a host admin tool (local admin via explicit D-21 authentication,
never loopback alone) and a network client.

### 12.3 `apps/veyra-desktop` (Phase 2)

Tauri v2 shell with a Rust backend using `veyra-client` (and optionally embedding the host
for single-device mode). System WebView frontend; capability-scoped IPC; no Node runtime in
production. UI scope: chat, model manager, hardware dashboard, devices/pairing, permissions,
memory, settings/export/delete.

### 12.4 Mobile shells (Phase 3)

- Android: Kotlin app + Rust `veyra-client` via UniFFI; `VoiceInteractionService` integration
  only where the user selects Veyra as assistant and the OS allows it; foreground service
  rules respected; notifications.
- iOS/iPadOS: Swift app + Rust `veyra-client` via UniFFI; App Intents, Shortcuts and Action
  Button entry points where supported; local network permission; no background wake word.

### 12.5 Future modules

- **Quick Invoke:** per-platform invocation providers that call the client API with an
  invocation intent; compact Quick Panel UI; optional local wake-word detector on
  desktop/eligible hosts only (explicit opt-in, visible indicator, no cloud audio) reusing
  the optional voice input capability. Mobile activation is limited to OS assistant/App
  Intents/foreground push-to-talk.
- **Companions:** optional client-side module subscribing to conversation/turn events,
  rendering characters and animations, and invoking existing permissioned tools for text,
  grammar, clipboard and cross-device actions. Client-local actions (clipboard, selected
  text, overlays) require a future client-action capability/permission contract and platform
  limits (iOS no overlays; Android overlay special permission; Wayland compositor-dependent);
  "no engine changes" is not assumed for client-local productivity actions.
- **Voice pipeline (optional, independent):** client-side microphone capture and speaker
  playback + host-side STT/TTS components selected per profile (`ModelRole::Stt` /
  `ModelRole::Tts`); text-only profiles and clients never depend on it. Engines and phase
  are open (D-16).

## 13. External processes and services

| External thing | Relationship | Trust |
|---|---|---|
| `llama-server` binary | Managed child process; loopback HTTP with per-launch token | Trusted binary (bundled or user-supplied), untrusted model inputs |
| User-managed local runtime (Ollama, LM Studio, mistral.rs, vLLM) | Optional configured endpoint | Trusted local service; responses still treated as untrusted model output |
| Hugging Face Hub | User-initiated metadata and downloads only | Untrusted remote data; verify hashes; never send tokens elsewhere |
| OS services (keychain, mDNS, notifications) | Platform abstractions | Trusted OS, capability may be unavailable |
| Model files (GGUF, safetensors) | Data loaded by runtimes | Untrusted data; allowlisted formats; verified hashes |

## 14. Component-to-phase matrix

| Component | P1 | P2 | P3 | P4 | P5 | P6+ |
|---|---|---|---|---|---|---|
| `veyra-core`, `veyra-protocol`, `veyra-engine` | ● | ● | ● | ○ | ○ | ○ |
| `veyra-inference` (mock, llama.cpp, openai_compat) | ● | ● | ● | ● | ● | ○ |
| `veyra-hardware` | ● | ● | ● | ● | ● | ○ |
| `veyra-models` (identity/import/HF metadata/estimator v0/selection interfaces) | ● | ● | ● | ● | ● | ○ |
| `veyra-models` (recommendation, selection UI flow, downloader, benchmark/calibration) | — | ● | ● | ● | ● | ○ |
| Optional voice input/output (STT/TTS adapters, profile settings) | schema only | ◐ (D-16) | ● | ● | ● | ○ |
| `veyra-storage` | ● | ● | ● | ● | ● | ○ |
| `veyra-platform` | ● | ● | ● | ● | ● | ○ |
| `veyra-host` + `veyra-hostd` | ● | ● | ● | ● | ● | ○ |
| `veyra-client` + CLI | ● | ● | ● | ● | ● | ○ |
| Desktop app (Tauri) | — | ● | ● | ● | ● | ○ |
| Mobile shells | — | — | ● | ● | ● | ○ |
| Quick Invoke | — | — | — | ● | ● | ○ |
| Companions | — | — | — | — | ● | ○ |
| Distributed inference / Pro | — | — | — | — | — | ● |

● = in phase scope/active, ◐ = conditional/partial (voice pipeline phase depends on D-16),
○ = maintained or extended only as required, — = absent. **Implementation status is separate
from phase scope:** per WP-R4/WP-R5, only M0/M1 foundations and M2-01 mock/contract suite are
implemented; `veyra-engine`, `veyra-hardware`, `veyra-models`, `veyra-host`, `veyra-client`
and both binaries are M0 skeletons, and M3–M7 remain gated (see `status/CURRENT_STATUS.md`).
