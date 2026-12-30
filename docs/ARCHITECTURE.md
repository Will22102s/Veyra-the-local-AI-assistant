# Veyra — System Architecture

- **Status:** Phase 0 baseline; architecture decisions recorded in [ADR_INDEX.md](ADR_INDEX.md); Wave 1A partial implementation noted where relevant (M0 complete; M1/M2 PARTIAL/NOT COMPLETE per WP-R4; no gated behavior implemented); WP-R3C research and WP-R5 governance/status reconciliation recorded 2026-12-27
- **Date:** 2026-12-25 (reconciled 2026-12-27)
- **Related:** [SYSTEM_COMPONENTS.md](SYSTEM_COMPONENTS.md), [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [DATA_FLOW.md](DATA_FLOW.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md), [THREAT_MODEL.md](THREAT_MODEL.md)

> **Implementation status note (WP-R4/WP-R5, 2026-12-27):** the target architecture below is
> not fully implemented. Implemented foundations are M0 workspace/CI, M1 core domain/ports/
> protocol/storage baseline/secret storage (with conditions), and M2-01 mock/contract suite.
> The host composition root, engine, real inference backend, production pairing/TLS/auth,
> CLI/UI and complete runtime **do not exist**; M3–M7 and Wave 1B remain gated. See
> [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md) and
> [reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md).

## 1. Architectural summary

Veyra is a **modular monolith** in a single Rust workspace, deployed as a **centralized
host–client system**:

- **Host** (`veyra-hostd`) — one device owns data and inference. It runs an embedded HTTP/TLS
  service, the assistant engine, the storage layer, the model manager, hardware profiler and
  inference runtime supervisor.
- **Clients** — CLI (`veyra`), desktop shell, mobile shells — connect to the host over the
  local network (or loopback). They render conversations, manage models/devices and answer
  permission prompts. They never need a Veyra cloud service.
- **Inference runtimes** — external or managed local inference servers (initially
  `llama-server` from llama.cpp, plus generic OpenAI-compatible HTTP servers) run as
  separate processes behind the `InferenceRuntime` port. The engine never links a runtime.

The design follows **ports and adapters** at the crate level. `veyra-core` defines domain
types and ports; `veyra-engine` orchestrates using only ports; infrastructure crates
implement ports; `veyra-host` composes them; `veyra-client` consumes the wire protocol.

```mermaid
flowchart LR
    subgraph ClientDevices["Client devices"]
        CLI["veyra CLI"]
        Desktop["Desktop app (Tauri, Phase 2)"]
        Mobile["Android / iOS apps (Phase 3)"]
        Quick["Quick Invoke (Phase 4)"]
        Comp["Companions (Phase 5)"]
    end

    subgraph HostDevice["Host device (veyra-hostd)"]
        API["Host API: HTTPS + SSE\npairing · authz · sessions"]
        Engine["Assistant Engine\norchestration · tools · permissions"]
        Storage["Storage\nSQLite + migrations"]
        Models["Model Manager\nidentities · installations · recommendations"]
        HW["Hardware Profiler"]
        RTM["Runtime Manager"]
        LLAMA["llama-server sidecar\n(loopback, per-launch token)"]
        OtherRT["Other local runtimes\n(Ollama / LM Studio / mistral.rs / vLLM)"]
    end

    HF["Hugging Face Hub\n(user-initiated only)"]

    CLI -->|"LAN/loopback TLS + SSE"| API
    Desktop --> API
    Mobile --> API
    Quick -.->|"future: invocation intent"| API
    Comp -.->|"future: read events + actions"| API

    API --> Engine
    API --> Storage
    API --> Models
    API --> HW
    Engine --> Storage
    Engine --> RTM
    Models --> Storage
    Models --> HW
    Models -->|"metadata / download"| HF
    RTM --> LLAMA
    RTM --> OtherRT
    LLAMA --> GGUF["Local model store\n(GGUF files, hash-verified)"]
    OtherRT --> GGUF
```

## 2. Architectural principles in concrete terms

| Principle | Concrete implementation |
|---|---|
| Local-first | Host data and inference live on the host. Only user-initiated model discovery/download contacts Hugging Face. No telemetry by default. |
| Model-runtime independence | `InferenceRuntime` port in `veyra-core`; `veyra-inference` provides the internal `RuntimeBackend`, pass-through `RuntimeManager`, mock and contract suite; `veyra-engine` depends only on `veyra-core` (WP-R4 notes engine-level mock/fake access is a follow-up condition; no real adapter exists). |
| Centralized first, distributed later | One host is authoritative. IDs (UUIDv7), protocol envelopes and the runtime port are chosen so remote/worker runtimes can be added without changing the engine or client contract. |
| Explicit security boundaries | Loopback default; LAN opt-in; per-device keys and scopes; deny-by-default tools; inference sidecar locked to loopback with a per-launch token and built-in tools disabled. |
| No premature microservices | One workspace, one host process (plus inference sidecar and optional separate processes only for isolation). |
| Replaceable components | Runtime adapters, model sources, transports and platform services are ports with one or more implementations. |
| Rust-first, not Rust-only | Native shells for iOS/Android platform APIs and OS integration; Rust core shared via UniFFI where needed. |
| Testability | Deterministic clock/ID ports; contract suites per port; no default test touches network, GPU or a real model. |

## 3. Process and deployment topology

### 3.1 Processes on the host

| Process | Role | Isolation reason |
|---|---|---|
| `veyra-hostd` | Host API, engine, storage, model manager, hardware profiler, runtime supervisor, mDNS advertisement | Main trusted process; owns keys and data |
| `llama-server` (child) | Model inference over loopback HTTP | Native C++ runtime; crash/GPU fault isolation; optional user-supplied binary; keeps `veyra-hostd` free of C++ build coupling |
| External local runtime (optional) | User-managed Ollama/LM Studio/mistral.rs/vLLM endpoint | User choice; not bundled; reached through the OpenAI-compatible adapter |
| Tool sandbox subprocess (future/optional) | Risky tools (shell, file transforms) where OS sandboxing is available | Least privilege for tool execution |

`veyra-hostd` starts and supervises `llama-server` per loaded model: loopback bind, random
port, per-launch bearer token, no web UI, no built-in server tools, no MCP proxy, no CORS,
strict health/readiness checks and graceful shutdown. Details:
[INFERENCE_RUNTIME_RESEARCH.md](INFERENCE_RUNTIME_RESEARCH.md) §6 and
[THREAT_MODEL.md](THREAT_MODEL.md) §4.3.

### 3.2 Client processes

| Client | Process model | Phases |
|---|---|---|
| `veyra` CLI | One process; embeds `veyra-client`; can also run a local host for development | 1 |
| Desktop app | Tauri v2 shell (Rust backend + system WebView) embedding `veyra-client` and host admin views; optional embedded host for single-device users | 2 |
| Mobile apps | Native Swift/Kotlin shell embedding `veyra-client` via UniFFI; platform integrations in native code | 3 |
| Quick Invoke / Companions | Optional modules/shells using the same client API and events | 4–5 |

The host does not require any GUI. On desktop, a single-device user may later run the host
as a tray/menu-bar-managed background process; that packaging decision is open (D-12).

## 4. Internal layering

```mermaid
flowchart TB
    subgraph Apps["Application / composition layer"]
        HOST["veyra-host\n(API, pairing, authz, sessions, sync)"]
        CLIAPP["apps/veyra-cli"]
        HOSTD["apps/veyra-hostd"]
    end

    subgraph Core["Domain and orchestration"]
        ENGINE["veyra-engine\nturn pipeline · tool loop · context"]
        COREP["veyra-core\nentities · IDs · ports · errors"]
        PROTO["veyra-protocol\nwire DTOs · versioning · error codes"]
    end

    subgraph Capabilities["Capability / infrastructure crates"]
        INF["veyra-inference\nruntime port impls · adapters · mock"]
        HW["veyra-hardware\nprobes · profile · backend checks"]
        MODELS["veyra-models\nHF client · normalization · recommend · benchmark"]
        STORE["veyra-storage\nSQLite · migrations · repositories"]
        PLAT["veyra-platform\npaths · keychain · OS services"]
    end

    subgraph ClientSide["Client side"]
        CLIENT["veyra-client\ndiscovery · pairing · transport · cache"]
    end

    HOSTD --> HOST
    CLIAPP --> HOST
    CLIAPP --> CLIENT
    HOST --> ENGINE
    HOST --> INF
    HOST --> HW
    HOST --> MODELS
    HOST --> STORE
    HOST --> PLAT
    HOST --> PROTO
    ENGINE --> COREP
    INF --> COREP
    HW --> COREP
    MODELS --> COREP
    STORE --> COREP
    PROTO --> COREP
    CLIENT --> PROTO
    CLIENT --> PLAT
```

Dependency rules (enforced by review and CI `cargo deny`/`cargo tree` checks):

1. `veyra-core` depends on no other Veyra crate and no I/O-heavy dependency.
2. `veyra-engine` depends only on `veyra-core` (ports) — never on storage, inference,
   hardware, models or host.
3. Capability crates depend on `veyra-core` and implement its ports.
4. `veyra-host` is the only crate that composes concrete implementations for the host.
5. `veyra-protocol` depends on `veyra-core` for shared vocabulary but owns wire DTOs; no
   protocol type leaks into the engine.
6. `veyra-client` depends on `veyra-protocol` and `veyra-platform`; it never depends on host
   or storage crates.
7. No cycles. `cargo deny`/CI check the dependency graph.

## 5. Ports (the stable seams)

Ports live in `veyra-core::ports` (full signatures in [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md)):

| Port | Responsibility | Phase 1 implementations |
|---|---|---|
| `InferenceRuntime` | Engine-facing port: ensure_loaded/unload, capabilities, generate/cancel, count_tokens, optional embeddings | M2-01 implements `RuntimeManager` as a pass-through over one configured `RuntimeBackend` plus testing-only `MockBackend`/contract suite; real `llama.cpp`/OpenAI-compatible adapters are target M4 work (gated on S-1 + D-05; not implemented) |
| `ConversationStore` | Conversations, turns, messages, sequence cursors, guarded turn transitions | SQLite in `veyra-storage` (M1-04) |
| `MemoryStore` | Long-term memory items and scored/scope retrieval | SQLite (keyword; embeddings in Phase 2) |
| `PermissionGate` | Authorize tool/sensitive actions with request id + cancellation; record decisions | Host-mediated prompt (origin device) in M5/M6; grant rows persisted by `veyra-storage` (M1-04) |
| `ToolRegistry` / `ToolExecutor` | Explicit tool catalog and bounded execution | Built-in safe tools implemented in `veyra-host` (OS tools via `veyra-platform`) |
| `HardwareProbe` | Produce `HardwareProfile` facts/budgets + fingerprint/snapshot | OS probes in `veyra-hardware` |
| `ModelSource` | Search/inspect/resolve model artifacts (discovery only) | Hugging Face client / local file source |
| `ResourceEstimator`, `RecommendationEngine`, `SelectionService`, `DownloadManager`, `VerificationService`, `ModelRegistry` | Model selection/install responsibilities (ADR-0015/0018) | `veyra-models` + storage (SQLite registration/installation/profile persistence in `veyra-storage` M1-04); pure estimator/recommender |
| `SecretStore` | Device keys and data keys | Trait/types in `veyra-core::ports`; implementations in `veyra-platform`: `OsKeychainSecretStore` (Windows Credential Manager, macOS Keychain, Linux Secret Service) and explicit `FileFallbackSecretStore` (D-15; M1-06 complete with conditions; WP-R8 platform hardening) |
| `Clock`, `IdGenerator` | Deterministic time and IDs | System (UUIDv7) / fake in tests |

Idempotency records, settings, audit events, metadata/hardware-profile caches, selection
sessions/install plans/estimate snapshots, host identity metadata and devices/grants are
storage methods in `veyra-storage` (not separate canonical ports).

## 6. Asynchronous execution model

- **Runtime:** Tokio multi-threaded runtime inside `veyra-hostd` and the CLI. No global
  runtime in library crates; async functions are runtime-agnostic.
- **Inference concurrency:** one loaded model handle is served by a single inference worker
  with a bounded queue. Multiple models may be loaded if memory allows (Phase 2+); the
  runtime manager tracks memory reservations and refuses loads that would exceed budget.
- **Admission control:** bounded `mpsc` channels and semaphores; per-turn cancellation via
  `tokio_util::sync::CancellationToken`. Dropping a stream cancels generation upstream.
- **Blocking work:** filesystem hashing, parsing large metadata, SQLite calls via dedicated
  blocking worker/connection, and archive operations run on `spawn_blocking` or dedicated
  threads — never on async worker threads.
- **Backpressure:** token streams are coalesced/batched (e.g. 20–50 ms or N tokens) before
  SSE emission so slow clients cannot exhaust memory; per-session outbound buffers are bounded.
- **Shutdown:** cancellation token broadcast; inference child processes receive graceful
  shutdown then kill after timeout; SQLite WAL checkpointed; in-flight turns marked
  `interrupted`.

## 7. Event architecture

Veyra does **not** use a global event bus, actor framework or event sourcing. Events are
explicit, typed streams scoped to a turn or a session.

- **Engine events (`TurnEvent`)** — conceptual event model for `veyra-engine` as it runs a
  turn (M5 not implemented); wire names in `veyra-protocol::ServerEvent` are authoritative:
  `turn_started`, `reasoning_delta`, `text_delta`, `tool_call`, `permission_requested`,
  `permission_decided`, `tool_started`, `tool_finished`, `usage`, `turn_completed`,
  `turn_cancelled`, `turn_failed`, `turn_state`. M5 maps engine events to these wire names;
  no separate `TurnEvent` Rust enum exists yet.
- **Persistence vs streaming:** durable state is written to `conversation`/`message`/`turn`
  tables; events are not persisted. Each turn has a per-turn `event_seq` (independent of the
  per-conversation `seq` used for persisted messages) and a bounded in-memory replay buffer.
  On reconnect with `Last-Event-ID`, the host replays buffered events if the turn is still
  live; otherwise it emits a terminal `turn_state` reconstructed from storage and the client
  fetches missed messages via `after_seq`.
- **Protocol events (`ServerEvent`)** — `veyra-protocol` wraps turn events plus host-level
  events on `GET /v1/events` (device paired/revoked, model installed/removed, hardware
  profile changed, selection/download/verification/install state). Every envelope carries
  `event_id`, `event_seq`, `host_id`, `ts`, `protocol_version`.
- **Host internal events** — runtime manager state changes and model installation changes
  use `tokio::sync::broadcast` with bounded capacity; lagging subscribers resync from
  storage rather than replaying history.

Events are additive within protocol v1. Removing or reinterpreting a field is a breaking
change.

## 8. Error handling model

- **Typed errors in libraries:** `thiserror` enums per crate; `anyhow` only in binary entry
  points for context. No `unwrap`/`expect` on untrusted input or I/O paths.
- **Core error taxonomy (`VeyraError`):** `Validation`, `NotFound`, `Conflict`,
  `PermissionDenied`, `Unauthenticated`, `RuntimeUnavailable`, `ModelIncompatible`,
  `ModelNotFound`, `ResourceExhausted`, `Cancelled`, `Timeout`, `Storage`, `Transport`,
  `Protocol`, `Unsupported`, `Internal`.
- **Stable wire codes:** `veyra_protocol::ErrorCode` is the single source of truth for the 43
  stable `snake_case` wire codes and HTTP status/retryability mapping (base codes plus
  additive model-selection/installation and pairing codes; see
  [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md) §5.4). Core `VeyraError` keeps the
  16-category taxonomy above plus `PlatformError` for OS services; the generic mapping
  covers matching categories, and additive selection/installation codes are constructed
  explicitly at the protocol boundary as `ErrorCode`/`ApiError`. Core `WireError`
  (`{code, message, retryable, details?}`) is the persisted/SSE shape. Messages are redacted
  fixed/default strings or safe context; wire errors never contain secrets, raw paths
  outside the data dir, or model content.
- **Failure isolation:** a runtime crash fails the current turn and marks the runtime
  unhealthy; the host stays up. A tool failure returns a structured tool error to the engine.
  A malformed model artifact is rejected before registration.
- **Retries:** only idempotent operations retry (metadata GET, SSE reconnect, discovery);
  generation is never silently retried after partial output. Idempotency keys protect turn
  creation against duplicate POSTs.
- **Wave 1A implementation note (2026-12-25):** M1 provides the core domain/ports and typed
  errors, protocol DTO/envelope/error/SSE code, a **provisional, unfrozen, plaintext-at-rest**
  SQLite baseline (`veyra-storage`, M1-04/M1-05: migrations, repositories, `ExportBundle` in
  `veyra-core::export`, passphrase-encrypted backup/export archive isolated from database
  at-rest encryption) and platform secret-storage services (M1-06 complete with conditions
  2026-12-25; WP-R8 hardening 2026-12-28: Windows Credential Manager/macOS Keychain/Linux
  Secret Service adapters, explicit D-15 wrapped fallback, fail-closed selection, macOS
  extended-ACL verification and Windows feature-gated owner-only DACL/reparse/path/safe-file
  hardening; default Windows fallback remains fail-closed pending native Windows 11 runtime
  verification and native Windows/macOS runtime evidence remains a condition). The `StorageCipher`
  boundary and database encryption at rest are **not implemented** (planned/pending
  D-07/M7-01; D-07 is conditionally approved for the SQLCipher direction 2026-12-25 but NOT
  closed, and ADR-0011 remains Proposed); schema v1 is not frozen and no real user data may
  be stored yet.
  M2 provides the runtime port adapter contract, minimal pass-through `RuntimeManager` and
  mock backend (WP-R4: M1/M2 PARTIAL/NOT COMPLETE; WP-R6 closed the M1-07 selection/estimate/
  model-card golden-fixture and `ModelCardData`/voice-profile storage evidence gaps, while
  runtime voice-blocked-only behavior remains M5-09; schema v1 conflicts with D-15 memory-only
  pairing and D-22 host-identity upsert; no real inference backend or production execution
  path). Engine, HTTP server, production
  pairing/TLS/auth, real inference adapters and CLI/admin backup/export commands remain
  unimplemented or gated (M3–M7); platform OS secure-storage adapters are implemented in
  M1-06 with conditions (not in the unimplemented list). WP-R3C research (2026-12-27) records
  NO-GO for M6/production pairing on current evidence; D-06/D-21 OPEN; ADR-0010 Proposed;
  no approved PAKE/TLS provider.

## 9. Configuration, paths and secrets

- **Precedence:** CLI flags > environment variables > config file > compiled defaults.
- **Config format:** TOML (`config.toml`) with a `config_version` field, parsed into typed
  structs; unknown keys warn, invalid values fail startup with a clear message.
- **Data directory:** resolved per OS by `veyra-platform::paths::Paths` using environment
  variables directly (not the `directories` crate):
  - Linux: config `$XDG_CONFIG_HOME/veyra` (default `~/.config/veyra`), data
    `$XDG_DATA_HOME/veyra` (default `~/.local/share/veyra`), cache `$XDG_CACHE_HOME/veyra`,
    state `$XDG_STATE_HOME/veyra` (default `~/.local/state/veyra`); logs under state, models
    under data.
  - macOS: config/data/state under `~/Library/Application Support/Veyra`, cache under
    `~/Library/Caches/Veyra`, logs under `~/Library/Logs/Veyra`, models under data.
  - Windows: config `%APPDATA%\Veyra`; data/cache/state/logs under `%LOCALAPPDATA%\Veyra`;
    models under data; `%USERPROFILE%\AppData\Roaming`/`Local` fallbacks when unset.
  - Config, cache, state, logs and models live in separate documented subdirectories;
    `secret_fallback_dir()` is under state (outside the SQLite data directory).
- **Secrets:** never in `config.toml`. Device private keys, data keys and Hugging Face tokens
  live in `SecretStore` (OS secure storage); pairing secrets remain memory-only. **D-15
  approved 2026-12-25; M1-06 implementation complete with conditions:** when OS secure storage
  is unavailable, explicit `create`/`open` fallback uses versioned `VYRSMET1`/`VYRKEY01`
  metadata + envelope files (Argon2id + XChaCha20-Poly1305, owner-only directory outside the
  SQLite database) with fail-closed selection and no plaintext/development unencrypted mode.
  Windows file fallback is compiled only behind the non-default `windows-file-fallback`
  feature and remains fail-closed by default pending native Windows 11 runtime verification;
  macOS extended-ACL verification is implemented and native Windows/macOS runtime evidence
  remains a condition (see [OPEN_DECISIONS.md](OPEN_DECISIONS.md) D-15,
  [SYSTEM_COMPONENTS.md](SYSTEM_COMPONENTS.md) §9,
  [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md)
  and [reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md)).
- **Host network defaults:** `bind = "127.0.0.1"`, `lan_enabled = false`, no UPnP, no remote
  exposure. Enabling LAN requires an explicit setting and displays the listening addresses.

## 10. Logging, diagnostics and observability

- `tracing` spans per request, turn, tool call and model load; structured fields only.
- Log levels: `error`, `warn`, `info`, `debug`, `trace`; default `info`. Per-module filters.
- Sinks: stderr (human or JSON via `--log-format json`) and rotating local log files with
  size/retention limits.
- **Redaction:** message content, prompts, memory text, tool arguments/outputs, tokens and
  keys are never logged at `info` or above. A redaction layer is applied to logs and error
  strings. Full-content debug logging requires an explicit flag and a visible warning.
- **Diagnostics bundle:** user-initiated only; contains config (redacted), versions, hardware
  profile, log tail, schema version, runtime health; excludes conversations, memory, keys and
  file contents. No automatic upload.
- **Metrics:** internal counters (turns, tokens, latency, queue depth, runtime restarts) are
  local only and exposed via an authenticated admin endpoint or status command.

## 11. Security architecture summary

Detailed in [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md) and [THREAT_MODEL.md](THREAT_MODEL.md).
Key boundaries:

1. **Client ↔ Host:** TLS 1.3 with a per-host certificate pinned at pairing; device
   authentication with per-device Ed25519 keys; per-device scoped grants; pairing is
   short-lived and single-use (QR high-entropy secret, or SPAKE2 for typed codes with
   SPKI/cert fingerprint bound into the transcript). Permission decisions and cancellation
   are bound to the originating device. Local-admin endpoints require an explicit OS-user-
   bound local-admin credential (D-21), never loopback alone.
2. **Host ↔ Inference runtime:** loopback-only child process with per-launch token passed
   via environment/stdin/fd (never argv); built-in tools/UI/MCP/CORS disabled; no external
   interface binding.
3. **Model ↔ Engine:** model output, model cards, chat templates and tool arguments are
   untrusted data. Tool calls are schema-validated and authorized before execution; high-risk
   tools always require explicit approval.
4. **Tool ↔ OS:** explicit tools only; deny-by-default permissions; scoped path allowlists;
   argument-array process execution (no shell interpolation); audit log; optional OS sandbox.
5. **Host ↔ Internet:** no outbound traffic except user-initiated model discovery/download
   and explicit integrations. Hugging Face tokens stored via write-only setup in SecretStore,
   sent only to `huggingface.co`, stripped on cross-origin redirects, never in URLs/logs.
6. **Data at rest:** SQLite system of record; **D-07 conditionally approved Option A SQLCipher
   direction 2026-12-25 but NOT closed** (ADR-0011 remains Proposed; schema v1 unfrozen; live
   DB plaintext at rest), with keys outside the database; D-15 approved with M1-06
   secret-storage implementation complete with conditions (OS stores + explicit wrapped file
   fallback; no SQLCipher/D-07 change); backups/exports use the passphrase-encrypted `VYRARCH1`
   archive baseline; retained audio/attachments file-level XChaCha20-Poly1305 when implemented.

## 12. Host–client architecture summary

- **Discovery:** mDNS/DNS-SD service `_veyra._tcp.local` advertising host ID, protocol major
  version, pairing-required flag and capabilities. Manual `host:port` entry is always
  available. TXT records contain no personal data.
- **Pairing (WP-R3B S-2 completion 2026-12-26 — CONDITIONAL GO; WP-R3C research 2026-12-27
  — NO-GO for M6/production on current evidence; pending D-06/D-21 owner decisions):** host
  opens a single-use 60–600 s (default 300 s) window requiring LocalAdmin auth and displays
  QR (addresses, host ID, SPKI fingerprint, 256-bit pairing secret) and a 6-digit code; QR
  client pins host SPKI before proving the secret; code client runs SPAKE2 with SPKI/identity/
  transcript binding and host-first confirmation (`host_confirm` in claim, verified before
  client confirm). A fresh `host_nonce` binds the pending claim/confirm; stale confirms are
  rejected. Both paths exchange long-term device public keys (fresh device key on re-pair),
  grant least-privilege scopes and issue a host-signed non-secret device credential. Pairing
  secrets/short code/K/pending state are memory-only (schema `pairing_session.secret_hash`/
  `short_code_hash` conflict must be reconciled before freeze; future additive migration
  `0002` is design-only/blocked); no bearer token is issued by pairing. WP-R3C rejects legacy
  PAKE candidates and records `pakery-spake2 0.6.2` P-256 as an unaudited candidate only (no
  approved PAKE or TLS provider); pairing DTO/schema/local-admin gaps remain. See
  [WP-R3B report](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md) and
  [WP-R3C report](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md); ADR-0010 remains
  Proposed, D-06/D-21 open, no production pairing/TLS/auth code exists.
- **Sessions (proposed, pending D-06):** after pairing, device proves possession of its key
  over a single-use 60 s challenge including host/device/challenge/nonce/protocol binding;
  short-lived opaque bearer tokens whose SHA-256 only is stored (30 min absolute/10 min idle,
  server monotonic clock; protocol_version-bound); scope changes and revocation take effect
  immediately; revocation invalidates challenges/sessions/grants and closes SSE; capability
  negotiation on connect; explicit disconnect; no tokens in URLs/logs. `/v1/auth/*` shapes
  are proposed in INTERFACE_CONTRACTS §5.5.2 pending D-06; no endpoint implementation exists.
  Current schema v1 `session` table has no token-hash column; WP-R3C recommends in-memory
  sessions (restart invalidation) or a future persisted token-hash schema.
- **Streaming:** `POST /v1/conversations/{id}/turns` returns a `turn_id`; client opens
  `GET /v1/turns/{turn_id}/events` (SSE) with `Last-Event-ID` resume (bounded replay buffer +
  `turn_state` fallback). Host-level events use `GET /v1/events`. Cancellation and permission
  decisions are separate POSTs bound to the originating device. WebSocket is reserved for
  future full-duplex voice (D-19).
- **Sync & offline:** host is source of truth; per-conversation `seq`; clients cache for
  offline reading; reconnect fetches missed messages and resumes live turns; interrupted
  turns are marked explicitly after host restart.
- **Remote exposure:** never enabled by default; no relay/NAT traversal in the initial
  product.

## 13. Future compatibility boundaries

| Future capability | Existing boundary | Not built now |
|---|---|---|
| Distributed / hybrid inference | `InferenceRuntime` port; host/worker IDs in protocol; UUIDv7; capability descriptors; `TargetDeviceRef` on estimation/recommendation/selection | Scheduler, worker registry, placement policy, consensus, device-specific recommendation UX |
| Quick Invoke | `veyra-client` invocation intent (text or audio reference); platform capability model; optional voice input capability | Shortcut/wake-word/assistant-role implementations |
| Companions | Read-only subscription to conversation/turn events; tools via permission model; optional voice output settings | Character engine, animation assets, UI |
| Productivity actions | Tool registry + permission gate | Specific grammar/clipboard/cross-device tools |
| Model marketplace/extensions | `ModelSource` trait; recommendation inputs source-agnostic; role-aware `ModelCardData` | Additional sources, curation, marketplace UX |
| Additional model roles | `ModelRole` enum + capability descriptors + role-specific scoring (e.g. end-to-end speech, reranker) | New roles/adapters |
| Optional Pro | Separate components licensed independently; stable core APIs | Billing, licensing checks, Pro features |

## 14. Deliberately absent from the architecture

- No cloud backend, account system or telemetry pipeline.
- No microservices, message broker or event sourcing.
- No dynamic plugin loading in the core.
- No runtime kernel implementation; no model training.
- No distributed scheduler, multi-host consensus or fleet management.
- No payment/subscription system.

## 15. Model selection, onboarding and voice (Phase 0 addendum)

Full specification: [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md).
Summary of how this fits the architecture:

- **Model roles.** `ModelIdentity` carries a `role` (`llm`, `stt`, `tts`, `embedding`,
  future `vision_projector`). STT, LLM and TTS are separate functional components with
  separate installations and runtime adapters. A text-only LLM suffices for voice input and
  output; the engine sees text and optional speech events, never a specific speech engine.
- **Assistant profiles.** Initial profiles **General Assistant** and **Coding Assistant**
  bind role → installation. Voice input (`stt`) and voice output (`tts`) are independent
  optional settings, default off, and may be enabled separately. One LLM may serve both
  profiles.
- **Two selection modes.** (A) Hardware-based recommendations — automatic selection or
  manual pick from recommended candidates; (B) manual Hugging Face search/filter with the
  same validation. Both require explicit user confirmation before download; auto-selection
  never auto-downloads; manual mode never bypasses compatibility, integrity, license or
  security validation.
- **Separated responsibilities inside `veyra-models`:** discovery (`ModelSource`), resource
  estimation (`ResourceEstimator`, pure/versioned), recommendation (`RecommendationEngine`,
  pure policy), selection (`SelectionService` state machine + `InstallPlan`), downloading
  (`DownloadManager`), verification (`VerificationService`), model management
  (`ModelManager`), benchmarking/calibration (Phase 2). Hardware profiling stays in
  `veyra-hardware`; runtime capability probing/execution stays in `veyra-inference`.
- **Resource estimation** returns ranges + provenance + confidence for download, installed
  disk, RAM, VRAM/shared memory and expected performance, plus a profile resource plan
  (LLM + optional STT/TTS). Estimates are labelled as estimates; only benchmark records are
  labelled measured. No fabricated exact memory requirements or tok/s.
- **Install flow:** preflight → explicit confirmation (`InstallPlan`) → resumable download
  with progress/cancel → integrity verification (pinned revision, size, SHA-256, format
  allowlist, bounded metadata, no repository code execution) → registration (identity,
  installation, display name, license acceptance) → optional load/benchmark.
- **Target-device scoping.** Estimation/recommendation/selection take a `TargetDeviceRef`
  (the host today). Future distributed deployments can request recommendations for another
  registered device's hardware profile without changing the engine or protocol shape.
- **Host-scoped first.** Phase 1–2 recommendations target the centralized host; voice
  engines/phase (D-16), auto-selection policy (D-17), calibration thresholds (D-18), voice
  packaging/audio retention (D-19) and candidate catalog (D-20) remain proposals.
