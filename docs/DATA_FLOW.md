# Veyra — Data Flow

- **Status:** Phase 0 baseline (2026-12-24)
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md), [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md), [THREAT_MODEL.md](THREAT_MODEL.md)

This document traces the important flows end to end. It describes intended Phase 1–2
behavior; nothing here is implemented yet.

## 1. Host startup and shutdown

```mermaid
sequenceDiagram
    participant Bin as veyra-hostd
    participant Plat as veyra-platform
    participant Store as veyra-storage
    participant HW as veyra-hardware
    participant RT as RuntimeManager
    participant Models as veyra-models
    participant API as Host API / mDNS

    Bin->>Plat: resolve paths, load config, open SecretStore
    Bin->>Store: open SQLite, run pending migrations
    Bin->>Plat: load or create host identity key (Ed25519)
    Bin->>HW: probe hardware profile (cached or refresh)
    Bin->>RT: initialize configured runtime adapters, health probe
    Bin->>Models: reconcile installations vs model store (verify presence)
    Bin->>API: bind 127.0.0.1 (or LAN if explicitly enabled), start TLS + routes
    Bin->>API: advertise _veyra._tcp.local if LAN enabled
    Note over Bin,API: Ready; no model loaded until a turn needs one
```

Shutdown: stop accepting requests → cancel live turns (mark `interrupted` after restart if
not completed) → unload models and terminate child `llama-server` (graceful, then kill after
timeout) → stop mDNS → checkpoint WAL and close SQLite.

## 2. Model discovery, import and installation

### 2.1 Local import (Phase 1)

```mermaid
sequenceDiagram
    participant User as User / CLI
    participant Host as Host API
    participant Models as veyra-models
    participant Store as veyra-storage
    participant HW as veyra-hardware

    User->>Host: POST /v1/models/import { path or file }
    Host->>Models: validate format allowlist (GGUF first), size, path containment
    Models->>Models: compute SHA-256, parse bounded GGUF metadata
    Models->>HW: check runtime/arch compatibility + memory fit estimate
    Models->>Store: upsert model_identity (immutable) + installation (display_name)
    Host-->>User: 201 installation + identity + compatibility + warnings
```

Rules:

- The user-provided display name is stored on the installation only.
- If the same identity is already installed, a new installation may reference it; the
  artifact file is not duplicated.
- Rejections are explicit: unsupported format, hash mismatch, unreadable metadata,
  incompatible architecture, insufficient disk/memory (warning, not always fatal).

### 2.2 Hugging Face discovery and verified download (Phase 1 metadata, Phase 2 download)

```mermaid
sequenceDiagram
    participant User as Client
    participant Host as Host API
    participant Models as veyra-models
    participant HF as Hugging Face Hub
    participant Store as veyra-storage

    User->>Host: GET /v1/models/discover?query=...
    Host->>Models: search(query)
    Models->>HF: GET /api/models?search=... (no token unless user configured)
    HF-->>Models: repo summaries
    Models->>HF: GET /api/models/{repo} + tree/{revision}?recursive=true
    HF-->>Models: cardData, license, gated, artifacts, sha256 (LFS oid), GGUF metadata
    Models->>Store: cache normalized metadata with revision + fetched_at
    Models->>Models: filter by format/runtime/hardware; build candidate set
    Host-->>User: candidates with license, size, compatibility, warnings

    User->>Host: POST /v1/models/install { repo_id, revision_sha, artifact_path, display_name, accept_license }
    Host->>Models: resolve + verify (pinned revision, size limit, hash)
    Models->>HF: GET /resolve/{revision}/{artifact_path} (stream)
    Models->>Models: write temp file, hash while streaming, verify sha256
    Models->>Store: register identity + installation
    Host-->>User: installed model with display name
```

Security rules for this flow: pinned revision only; hash verified before registration; gated
models require a stored Hugging Face token sent only to `huggingface.co`; license shown and
explicitly accepted for gated or non-permissive models; no pickle weights; model card content
is untrusted and rendered safely.

## 3. Conversation turn with tool call and permission

```mermaid
sequenceDiagram
    participant Client
    participant Host as Host API
    participant Engine as veyra-engine
    participant Store as ConversationStore
    participant Gate as PermissionGate
    participant Tool as ToolExecutor
    participant RT as InferenceRuntime

    Client->>Host: POST /v1/conversations/{id}/turns
    Host->>Store: load conversation + profile + recent messages
    Host->>Engine: run_turn(TurnRequest)
    Engine->>Store: create turn (Running) + user message (seq n)
    Engine->>RT: generate(InferenceRequest with history + tool schemas)
    RT-->>Engine: TextDelta / ReasoningDelta stream
    Engine-->>Host: TurnEvent stream
    Host-->>Client: SSE text_delta / reasoning_delta
    RT-->>Engine: ToolCallCompleted {name, arguments_json}
    Engine->>Engine: validate JSON against tool schema + policy
    Engine->>Gate: authorize(PermissionRequest)
    Gate-->>Host: PermissionRequested event
    Host-->>Client: SSE permission_requested
    Client->>Host: POST /v1/turns/{id}/permission {allow_once}
    Host->>Gate: resolve decision
    Gate-->>Engine: AllowOnce
    Engine->>Tool: execute(validated args, ToolContext)
    Tool-->>Engine: ToolOutput (bounded, redacted for logs)
    Engine->>Store: persist tool message + audit entry
    Engine->>RT: generate(history + tool result)
    RT-->>Engine: more TextDelta ... Usage ... Finished
    Engine->>Store: persist assistant message + turn Completed
    Engine-->>Host: TurnCompleted
    Host-->>Client: SSE turn_completed; close stream
```

Failure paths:

- **Permission denied:** engine appends a tool error result ("permission denied by user")
  and lets the model produce a final answer; denial is audited.
- **Runtime crash:** turn marked `Failed` with `runtime_unavailable`; partial text preserved;
  runtime manager restarts the sidecar lazily on the next turn.
- **Client disconnect:** the host keeps running the turn (bounded by timeouts) and persists
  events; the client can resume the SSE stream by `Last-Event-ID`.
- **Cancel:** client POSTs cancel; cancellation token aborts generation/tool; turn marked
  `Cancelled`; partial output kept and labelled.
- **Host crash/restart:** on startup, turns in `Running`/`Queued` become `Interrupted`;
  persisted partial messages remain; client sees `turn_state`.

## 4. Context assembly (engine)

Order of prompt construction for a turn:

1. Assistant profile `system_instructions` (trusted, user-authored).
2. Selected long-term memory items (Phase 2), wrapped with provenance and marked as
   untrusted recall, never as instructions.
3. Conversation history from the most recent messages that fit the token budget (reserve
   space for output and tools).
4. Tool schemas for tools the profile allows and the runtime/model supports.
5. Current user message and any attachments (bounded; images only if model capability says so).

Context trimming: keep the system/profile block, drop oldest history first, preserve the
latest user message and active tool results; record a `context_trimmed` notice in the turn
metadata (not in model output). Token counts use the runtime's tokenizer when exposed,
otherwise a conservative estimator clearly labelled as estimate.

## 5. Pairing and device authorization

```mermaid
sequenceDiagram
    participant Admin as Host owner (local CLI/GUI)
    participant Host as Host API
    participant Client as Client app
    participant Store as veyra-storage

    Admin->>Host: POST /v1/pairing/start (local admin)
    Host->>Store: create pairing_session (id, secret hash, expires, single-use)
    Host-->>Admin: QR payload + short code (displayed locally)
    Client->>Client: scan QR (or enter host address + short code)
    Client->>Host: TLS connect; verify SPKI fingerprint from QR/pinned record
    Client->>Host: POST /v1/pairing/claim (pairing_id, secret proof or SPAKE2 msg, device pubkey)
    Host->>Store: verify session, expiry, attempt count
    Host-->>Client: SPAKE2 response + host identity pubkey + host proof
    Client->>Host: POST /v1/pairing/confirm (client proof, requested device name)
    Host->>Store: create device (pubkey, name, default scopes) + issue credential
    Host-->>Client: device_id + credential; pairing session consumed
    Client->>Client: store device private key in OS secure storage
```

After pairing: client requests session token by proving possession of the device private key
(signature over host challenge + transcript); host issues a short-lived bearer token bound
to device ID and allowed scopes. Every request checks token validity, device revocation and
scope.

## 6. Reconnect, resume and synchronization

```mermaid
sequenceDiagram
    participant Client
    participant Host
    participant Store

    Note over Client: SSE connection drops mid-turn
    Client->>Host: GET /v1/turns/{turn_id}/events (Last-Event-ID: 42)
    alt Turn still live
        Host-->>Client: replay events seq > 42, then continue live stream
    else Turn finished/cancelled/failed
        Host-->>Client: turn_state from storage + persisted messages
    end

    Note over Client: Host was offline/restarted
    Client->>Host: GET /v1/conversations/{id}/messages?after_seq=120
    Host->>Store: fetch messages after seq
    Host-->>Client: messages + last_seq; any Running turns now Interrupted
```

- Per-conversation `seq` is monotonic and assigned by the host inside the write transaction.
- Client cache stores messages keyed by `(conversation_id, seq)`; it never invents seqs.
- Pending client outbox (explicit offline send) is Phase 2; it retries with the same
  `Idempotency-Key` so a retried POST cannot create two turns.
- Host unreachable: client shows "Host offline" with cached read-only conversations; no cloud
  fallback.

## 7. Memory (Phase 2)

```mermaid
sequenceDiagram
    participant Engine
    participant Mem as MemoryStore
    participant Embed as Embedding model (InferenceRuntime)
    participant RT as Chat model

    Note over Engine: User explicitly saves a fact (or confirms a proposed memory)
    Engine->>Mem: remember(item, provenance)
    Mem->>Embed: embed(text) (if available; else keyword-only)
    Mem-->>Engine: stored item

    Note over Engine: New turn arrives
    Engine->>Mem: retrieve(query, limit, scope)
    Mem-->>Engine: items with provenance + similarity/keyword score
    Engine->>RT: generate(context includes memory marked as untrusted recall)
```

Rules: memory is off/explicit-save by default; every item is user-visible and deletable;
derived summaries record their source turns; deleting a conversation offers removal of
derived memory; retrieved memory is never treated as instructions.

## 7.1 Model selection, estimation, download and installation (addendum)

```mermaid
sequenceDiagram
    participant User as User (CLI / desktop / mobile)
    participant Host as Host API
    participant HW as HardwareProfiler
    participant Disc as ModelDiscovery (HF / local)
    participant Est as ResourceEstimator
    participant Rec as RecommendationEngine
    participant Sel as SelectionService
    participant DL as DownloadManager
    participant Ver as VerificationService
    participant MM as ModelManager
    participant RT as RuntimeManager

    User->>Host: start onboarding / choose profile + role (+ voice toggles)
    Host->>HW: hardware profile (cached or refresh)
    Host->>Disc: candidates for role (recommended pool or manual search)
    Disc-->>Host: normalized metadata + pinned revision + artifact sizes/hashes
    Host->>Est: estimate(candidate, target=host, runtime caps, calibration)
    Est-->>Host: ResourceEstimate (ranges, fit, confidence, assumptions)
    Host->>Rec: recommend(profile/role, candidates, estimates, license policy)
    Rec-->>Host: ranked RecommendationSet (rating, reasons, warnings)
    Host-->>User: model cards / list (auto-selected candidate or manual pick)
    User->>Host: choose candidate (manual mode applies same validation)
    Host->>Sel: choose + compute preflight
    Sel-->>User: selected model + license + estimates + preflight (explicit confirm)
    User->>Host: confirm download
    Host->>Sel: confirm → InstallPlan (requires models.manage)
    Host->>DL: start(InstallPlan)
    DL-->>User: download_progress events (bytes, %, speed)
    User->>Host: pause / cancel / resume (optional)
    DL->>Ver: staged artifacts + expected sha256/size
    Ver->>Ver: format allowlist, bounded metadata parse, SHA-256/size check
    Ver-->>Host: VerifiedArtifact (or typed error; no registration on failure)
    Host->>MM: register ModelIdentity + Installation (display name, license acceptance)
    Host->>RT: optional capability probe / smoke test / benchmark
    Host-->>User: installed + profile bound (or clear failure state)
```

Rules: auto-selection never starts a download; confirmation is mandatory; stale estimates
(hardware/runtime/revision changed) invalidate the choice and require reconfirmation;
manual mode uses the same validation; nothing registers before verification; the downloader
accepts only a confirmed `InstallPlan`.

## 7.2 Voice input/output (addendum, optional and independent)

```mermaid
sequenceDiagram
    participant Client
    participant Host as Host API
    participant STT as STT component (optional)
    participant Engine as Assistant Engine
    participant LLM as LLM
    participant TTS as TTS component (optional)

    Note over Client: voice_input.enabled == true
    Client->>Host: stream microphone audio (only while recording/active)
    Host->>STT: transcribe(audio, language)
    STT-->>Host: transcript text (+ confidence if available)
    Host->>Engine: run turn with text (input_modality = voice)
    Engine->>LLM: generate
    LLM-->>Engine: text stream
    Note over Client: voice_output.enabled == true
    Engine-->>Host: text deltas / completion
    Host->>TTS: synthesize(text, voice_id)
    TTS-->>Client: stream audio chunks for playback
    Note over Client: raw audio discarded after transcription by default
```

- Voice input and voice output are independent: either path may be disabled without
  affecting the other or text chat.
- Missing/corrupt STT or TTS installation blocks only that voice capability with a clear
  prompt; no cloud fallback.
- Raw microphone audio is discarded after transcription by default (`retain_audio=false`);
  transcripts follow conversation storage rules; TTS audio is not stored by default.
- The LLM does not need audio capability; STT/TTS are separate model roles/installations.

## 8. Export, backup and deletion

- **Export:** host streams a JSON/JSONL archive of conversations, memory, profiles, settings
  (non-secret), model installation metadata (identities + display names) and benchmark
  results; excludes device private keys, tokens and pairing material. Markdown rendering per
  conversation is derived from the same export model.
- **Backup:** online SQLite backup or `VACUUM INTO` to a temporary file, wrapped in an
  encrypted archive (Phase 2, pending D-07), written to a user-selected location; restore
  validates schema version and migrations.
- **Delete conversation:** removes conversation + messages + turns in one transaction;
  optionally removes derived memory; audit log records the deletion event without content.
- **Delete all data:** requires explicit confirmation; deletes database rows, model files
  only if requested, logs, caches and keys; warns that SSD wear-levelling, filesystem
  snapshots, backups and OS copies cannot be guaranteed erased.

## 9. Benchmark flow (Phase 2)

1. User selects an installed model (or accepts a recommendation candidate).
2. Host refuses if the runtime/model is incompatible or memory budget is exceeded.
3. Engine loads the model exclusively (no concurrent turns) for the benchmark run.
4. Harness runs a fixed, versioned suite (chat, tool call, long-context needle, multilingual
   prompt, throughput/TTFT, peak memory) with fixed sampling and warmup.
5. Result records: suite version, model identity, runtime name/version/build flags, hardware
   profile ID, driver/OS, timestamps, per-case metrics, failures.
6. Results persist locally and feed the recommendation engine's measured-performance table
   for that hardware fingerprint. Estimates remain labelled until measured.

## 10. Data classification (what may go where)

| Data | Host DB | Logs | Wire to client | HF / Internet | Export |
|---|---|---|---|---|---|
| Conversation messages | Yes (encrypted per D-07) | No (redacted) | Yes, to authorized device | Never | Yes |
| Memory items | Yes | No | Yes | Never | Yes |
| Model files | Model store (not DB) | No | Never | Download only | No |
| Model identity / display name | Yes | ID only | Yes | Repo metadata only | Yes |
| Device public keys | Yes | No | Own device only | Never | No (excluded) |
| Device private keys | No (OS secure storage on client) | Never | Never | Never | Never |
| Host private key | No (OS secure storage) | Never | Never | Never | Never |
| HF token | SecretStore | Never | Never | Only to huggingface.co | Never |
| Tool audit entries | Yes | Summary only | Admin view | Never | Optional |
| Logs / diagnostics | Log dir | — | On request (admin) | Never automatically | No |
