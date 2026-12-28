# Veyra — Data Flow

- **Status:** Phase 0 baseline (2026-12-24); Wave 1A implementation notes and WP-R3B/WP-R3C updates reconciled 2026-12-27 by WP-R5
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md), [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md), [THREAT_MODEL.md](THREAT_MODEL.md), [reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md), [reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md)

This document traces intended end-to-end flows for Phases 1–2. Most host/engine/adapter
flows are design targets and are **not implemented** (M4–M7 and Wave 1B/M3 are gated); the
implemented Wave 1A foundations are noted where relevant (M1-04/M1-05 storage/export/backup,
M1-06 secret storage, D-22 startup matrix notes, memory-only pairing notes). M1 and M2 are
PARTIAL/NOT COMPLETE per WP-R4; no host composition root, engine, real inference backend,
production pairing or complete runtime exists.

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
    Bin->>Plat: load or create host identity key (Ed25519); derive public key/HostId/SPKI
    Bin->>Store: load host_identity; compare derived identity; fail closed on missing key with row or mismatch/rollback (no upsert overwrite)
    Bin->>HW: probe hardware profile (cached or refresh)
    Bin->>RT: initialize configured runtime adapters, health probe
    Bin->>Models: reconcile installations vs model store (verify presence)
    Bin->>API: bind 127.0.0.1 (or LAN if explicitly enabled), start TLS + routes
    Bin->>API: advertise _veyra._tcp.local if LAN enabled
    Note over Bin,API: Ready; no model loaded until a turn needs one
```

**Host identity startup matrix (D-22; WP-R3B/WP-R3C; target for M6, not implemented):** key
+ `host_identity` row consistent → ready; public-key/`HostId`/SPKI/fingerprint mismatch
(including rollback) → fail closed; missing key with existing row → fail closed; key present
without row → rebuild non-secret metadata (no devices exist → re-pair); no key and no row →
first-run generation; certificate repair regenerates from the same key (stable SPKI). There
is no silent keygen-on-mismatch and no `put_host_identity` upsert overwrite. **Implementation
note (WP-R4 I-02):** current `veyra-storage::put_host_identity` is an UPSERT and must not be
used for startup until replaced/guarded with create-only/fail-closed semantics; no startup
wiring exists yet (M6).

Shutdown: stop accepting requests → cancel live turns (mark `interrupted` after restart if
not completed) → unload models and terminate child `llama-server` (graceful, then kill after
timeout) → stop mDNS → checkpoint WAL and close SQLite.

## 2. Model discovery, import and installation

The canonical pipeline for every install (local import, recommended candidate, or manual
Hugging Face selection) is:

`choose candidate → recompute estimate → InstallPreflight → show confirmation (license,
sizes, RAM/VRAM, fit, warnings) → confirm only if preflight ok and not stale → persist
confirmed InstallPlan → download/import → VerificationService → register ModelIdentity +
Installation + finalized license_acceptance in one transaction`.

There is no direct "install" endpoint and no registration before verification. Discovery
returns metadata only and never ranks; filtering/scoring happens in the estimator and
recommender.

### 2.1 Local import (Phase 1)

```mermaid
sequenceDiagram
    participant User as Local admin / CLI (or remote upload)
    participant Host as Host API
    participant Sel as SelectionService
    participant Est as ResourceEstimator
    participant Store as veyra-storage
    participant Ver as VerificationService
    participant Reg as ModelRegistry

    User->>Host: POST /v1/models/import { path or upload ref }
    Note over Host: local path allowed only for local admin or configured import dir; remote clients upload to staging only
    Host->>Sel: create selection session (mode=local_import, role, profile)
    Host->>Sel: inspect bounded metadata, compute estimate, run InstallPreflight
    Sel-->>User: model card + estimates + preflight (license, size, fit, warnings)
    User->>Host: POST /v1/selection/sessions/{id}/confirm { display_name, license_acceptance? }
    Host->>Store: persist confirmed InstallPlan + estimate snapshot + pending license
    Host->>Ver: verify staged artifact (format allowlist, size, SHA-256, bounded metadata)
    alt verification succeeds
        Ver-->>Host: VerifiedArtifact { sha256, hash_source }
        Host->>Reg: register ModelIdentity + Installation + license_acceptance (one transaction)
        Reg-->>User: installed model (identity + display name + compatibility)
    else verification fails
        Ver-->>Host: typed error (integrity_mismatch / unsupported_format / metadata_invalid)
        Host-->>User: failure; nothing registered
    end
```

Rules:

- The user-provided display name is stored on the installation only; identity is immutable.
- If the same identity is already installed, a new installation may reference it; the
  artifact file is not duplicated.
- Rejections are explicit: unsupported format, hash mismatch, unreadable metadata,
  incompatible architecture, insufficient disk/memory (warning, not always fatal).
- Local-path import is restricted to local admin or a configured import directory;
  canonicalize and contain paths (no symlink escape).

### 2.2 Hugging Face discovery, selection and verified download (Phase 1 metadata; Phase 2 download)

```mermaid
sequenceDiagram
    participant User as Client
    participant Host as Host API
    participant Disc as ModelSource (HF)
    participant Est as ResourceEstimator
    participant Rec as RecommendationEngine
    participant Sel as SelectionService
    participant HF as Hugging Face Hub
    participant DL as DownloadManager
    participant Ver as VerificationService
    participant Reg as ModelRegistry

    User->>Host: GET /v1/models/discover or /v1/selection/search (filters)
    Host->>Disc: search/inspect (pinned revision, tree, README, config/GGUF metadata)
    Disc->>HF: GET /api/models, tree/{revision}, raw/config.json, GGUF header Range (bounded)
    HF-->>Disc: metadata, sizes, LFS OIDs, license, gated state
    Disc->>Host: cache normalized metadata (TTL/revision) — discovery only, no ranking
    Host->>Est: estimate candidates for target hardware
    Host->>Rec: rank by profile/role with hard filters and license policy
    Rec-->>User: model cards (rating, reasons, confidence, warnings; Unrated for discovery-only)
    User->>Host: POST /v1/selection/sessions/{id}/choose { candidate }
    Host->>Est: recompute estimate + preflight
    Host-->>User: confirmation view (license, download/installed/staging sizes, RAM/VRAM, fit, warnings)
    User->>Host: POST /v1/selection/sessions/{id}/confirm { display_name, license_acceptance? }
    Host->>Sel: persist confirmed InstallPlan (fails if preflight blocked or estimate stale)
    User->>Host: POST /v1/downloads { confirmation_id } (Phase 2)
    Host->>DL: start(confirmation_id) — server loads persisted plan; rejects unconfirmed/stale
    DL->>HF: GET /resolve/{revision}/{artifact} (stream; no auth on cross-origin redirects)
    DL-->>User: download_progress / download_state on GET /v1/events
    DL->>Ver: staged artifacts + expected manifest (size, sha256/hash_source)
    Ver->>Ver: format allowlist, bounded metadata, SHA-256/size check
    alt verification succeeds
        Ver-->>Host: VerifiedArtifact
        Host->>Reg: register ModelIdentity + Installation + license_acceptance (one transaction)
        Host-->>User: install_state installed
    else verification fails
        Ver-->>Host: typed error; no registration
        Host-->>User: install_state failed
    end
```

Security rules for this flow: pinned revision only; publisher LFS SHA-256 verified when
available, otherwise locally computed hash recorded with `hash_source=locally_computed` and
explicit user acknowledgment of the provenance limitation; gated models require a stored
Hugging Face token sent only to `huggingface.co` with `Authorization` stripped on
cross-origin redirects; license shown and explicitly accepted for gated or non-permissive
models; no pickle weights; repository scripts are never downloaded/executed; model card
content is untrusted and rendered safely. No automatic selection ever starts a download.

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

    Client->>Host: POST /v1/conversations/{id}/turns (Idempotency-Key)
    Host->>Store: load conversation + profile + recent messages
    Host->>Engine: run_turn(TurnRequest with origin_device_id)
    Engine->>Store: create turn (Queued → Running) + user message (seq n)
    Engine->>RT: ensure_loaded(installation) [RuntimeManager implements InferenceRuntime]
    Engine->>RT: generate(handle, InferenceRequest with history + tool schemas)
    RT-->>Engine: TextDelta / ReasoningDelta stream
    Engine-->>Host: TurnEvent stream (event_seq per turn)
    Host-->>Client: SSE text_delta / reasoning_delta
    RT-->>Engine: ToolCallCompleted {name, arguments_json}
    Engine->>Engine: validate JSON against tool schema + policy
    Engine->>Gate: authorize(PermissionRequest {request_id, origin_device_id})
    Gate-->>Host: PermissionRequested event
    Host-->>Client: SSE permission_requested (origin device only)
    Client->>Host: POST /v1/turns/{id}/permission {request_id, allow_once} [origin device/local admin]
    Host->>Gate: resolve decision
    Gate-->>Engine: AllowOnce
    Engine->>Tool: execute(validated args, ToolContext)
    Tool-->>Engine: ToolOutput (bounded, redacted for logs)
    Engine->>Store: persist tool message + audit entry
    Engine->>RT: generate(handle, history + tool result)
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
  messages/turn state; events are not persisted. The client resumes by `Last-Event-ID` from
  the bounded per-turn replay buffer if still live, or receives `turn_state` + persisted
  messages via `after_seq`.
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
5. Current user message (v1: text only; attachments are deferred to a future migration).

Context trimming: keep the system/profile block, drop oldest history first, preserve the
latest user message and active tool results; record a `context_trimmed` notice in the turn
metadata (not in model output). Token counts use `InferenceRuntime::count_tokens` when the
runtime exposes it, otherwise a conservative estimator clearly labelled as estimate.

## 5. Pairing and device authorization

```mermaid
sequenceDiagram
    participant Admin as Host owner (local CLI/GUI)
    participant Host as Host API
    participant Client as Client app
    participant Store as veyra-storage

    Admin->>Host: POST /v1/pairing/start (LocalAdmin auth, not loopback alone)
    Host->>Host: generate memory-only window (pairing_id, 256-bit secret, 6-digit code, fresh nonce(s)); TTL clamp 60–600s
    Host-->>Admin: QR payload + short code (displayed locally; memory-only, single-use, never logged/persisted)
    Client->>Client: scan QR (or enter host address + short code; code one-shot, no auto-retry)
    Client->>Host: TLS 1.3 connect; QR path verifies pinned SPKI/host_id before sending proof
    Note over Client,Host: code path: provisional cert acceptance strictly checks Ed25519 SPKI/CertificateVerify; SPKI/observed values bound into SPAKE2 shared_ctx (pairing_id excluded; T binds it)
    Client->>Host: POST /v1/pairing/claim (pairing_id for QR / optional code, nonce, device pubkey, name, requested scopes, QR proof or SPAKE2 A msg)
    Host->>Host: verify active window/expiry/attempt; evaluate one attempt (QR proof or SPAKE2 B); compute fresh host_nonce, granted scopes, T, host_signature, host_confirm
    Host-->>Client: host identity (id/name/pub/SPKI), host_nonce, protocol_version, granted scopes, host_signature, host_confirm, SPAKE2 B (code)
    Client->>Client: verify echoed fields, QR equality, host_id/SPKI relation, granted⊆requested, host_signature and host_confirm BEFORE sending confirm
    Client->>Host: POST /v1/pairing/confirm (pairing_id, host_nonce, client_confirm, device_signature)
    Host->>Host: reject stale host_nonce without aborting current claim; verify client_confirm + device_signature; reject duplicate/revoked device key (fresh key required)
    Host->>Host: verify pending claim in memory; consume/zeroize window state (memory-only)
    Host->>Store: one DB transaction: register device (device_id derived from pubkey, name, granted scopes, fresh paired_at) + audit device_paired
    Host-->>Client: device_id/name/scopes/paired_at/protocol_version + signed credential (no bearer token)
    Client->>Client: verify credential signature/fields/derived device_id; store device private key in OS secure storage; QR response-loss recovery requires verified host pin (code-mode response loss requires fresh window)

After pairing: client requests `POST /v1/auth/challenge` (single-use 60s nonce) and signs
`veyra-auth-v1 || host_id || device_id || challenge_id || nonce || protocol_version` with
the device key; `POST /v1/auth/token` verifies and issues a 32-byte opaque bearer token whose
SHA-256 only is stored (30 min absolute/10 min idle, server monotonic clock), bound to
device ID and live scopes. **Status: proposed/pending D-06/D-21; not implemented**; current
schema v1 `session` table has no token-hash column and is not written by production code
(WP-R3C recommends in-memory sessions/restart invalidation or a future persisted token-hash
schema). Every request checks token validity, device revocation and scope; revocation/
changes invalidate immediately and SSE streams are revalidated/closed. Pairing secrets/
short code/K/proofs and pending-claim state are memory-only; confirm verifies the pending
claim and consumes/zeroizes window state in memory while holding the window mutex, then
registers the device and `device_paired` audit in one DB transaction. Schema
`pairing_session.secret_hash`/`short_code_hash` must not be populated and legacy rows are
never read as authority (future additive migration `0002` pending D-07/schema-freeze
authorization). Any local-admin client using an Option A token must pin/verify the host
SPKI/host_id before sending it; D-21 remains OPEN. **WP-R3C (2026-12-27): NO-GO for
M6/production pairing on current evidence; CONDITIONAL GO only for RFC 9382 P-256 research;
no approved PAKE/TLS provider; no production pairing/TLS/auth code exists.**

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
    participant Disc as ModelSource (HF / local)
    participant Est as ResourceEstimator
    participant Rec as RecommendationEngine
    participant Sel as SelectionService
    participant DL as DownloadManager (Phase 2)
    participant Ver as VerificationService
    participant MM as ModelRegistry
    participant RT as RuntimeManager

    User->>Host: start onboarding / choose profile + role (+ voice toggles)
    Host->>HW: hardware profile snapshot (cached or refresh)
    Host->>Disc: candidates for role (recommended pool or manual search)
    Disc-->>Host: normalized metadata + pinned revision + artifact sizes/hashes
    Host->>Est: estimate(candidate, target=host, runtime caps, calibration)
    Est-->>Host: ResourceEstimate (ranges, fit, confidence, assumptions)
    Host->>Rec: recommend(profile/role, candidates, estimates, license policy)
    Rec-->>Host: ranked RecommendationSet (rating, reasons, warnings)
    Host-->>User: model cards / list (auto-selected candidate or manual pick)
    User->>Host: choose candidate (manual mode applies same validation)
    Host->>Est: recompute estimate for chosen candidate
    Host->>Sel: preflight (disk, memory, runtime, license, hash policy)
    Sel-->>User: selected model + license + estimates + preflight (explicit confirm)
    User->>Host: confirm download (requires models.manage; fails if preflight blocked/stale)
    Host->>Sel: confirm → persist InstallPlan + estimate snapshot + pending license
    Host->>DL: start(confirmation_id) — server loads persisted plan
    DL-->>User: download_progress events on GET /v1/events
    User->>Host: pause / cancel / resume (optional)
    DL->>Ver: staged artifacts + expected manifest (size, sha256/hash_source)
    Ver->>Ver: format allowlist, bounded metadata parse, SHA-256/size check
    Ver-->>Host: VerifiedArtifact (or typed error; no registration on failure)
    Host->>MM: register ModelIdentity + Installation + finalized license_acceptance (one transaction)
    Host->>RT: optional capability probe / smoke test / benchmark
    Host-->>User: installed + profile bound (or clear failure state)
```

Rules: auto-selection never starts a download; confirmation is mandatory; stale estimates
(hardware/runtime/revision changed) invalidate the choice and require reconfirmation;
manual mode uses the same validation; nothing registers before verification; the downloader
accepts only a persisted confirmed `InstallPlan` referenced by `ConfirmationId`.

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

- **Export:** host streams a JSON archive of conversations, memory (sensitive items excluded
  by default), profiles, non-secret settings, model installations (identities + display
  names/defaults without host-local paths), license acceptances and reserved benchmark
  results (empty in schema v1); excludes device keys, tokens, pairing material, audit/
  idempotency/cache tables and logs. Storage-layer `ExportBundle`/JSON/encrypted export is
  implemented in WP-R2; JSONL/Markdown rendering and CLI wiring remain M6/Phase 2.
- **Backup:** storage-layer passphrase-encrypted archive baseline (M1-05, WP-R2) wraps a
  consistent `VACUUM INTO` snapshot + authenticated manifest; the archive is a full database
  copy inside ciphertext (includes sensitive memory/ephemeral tables; excludes keys) and is
  isolated from database at-rest encryption (D-07 conditionally approved 2026-12-25 but
  NOT closed; ADR-0011 remains Proposed). CLI/admin command, restore validation/migration
  (M7-02), scheduled rotation and key recovery remain M6/M7 implementation work (D-22 policy
  approved 2026-12-25, implementation pending); no public plaintext backup API exists.
- **Delete conversation:** removes conversation + messages + turns in one transaction;
  derived memory is kept with provenance references cleared (`ON DELETE SET NULL`, WP-R2);
  an explicit derived-memory deletion option is not implemented; audit events survive the
  deletion (audit triggers are application-integrity controls, not tamper-proof logging).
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
| Conversation messages | Yes (currently plaintext at rest; planned encryption once D-07 conditions close / M7-01) | No (redacted) | Yes, to authorized device | Never | Yes |
| Memory items | Yes | No | Yes | Never | Yes |
| Model files | Model store (not DB) | No | Never | Download only | No |
| Model identity / display name | Yes | ID only | Yes | Repo metadata only | Yes |
| Device public keys | Yes | No | Own device only | Never | No (excluded) |
| Device private keys | No (OS secure storage on client) | Never | Never | Never | Never |
| Host private key | No (OS secure storage) | Never | Never | Never | Never |
| HF token | SecretStore | Never | Never | Only to huggingface.co | Never |
| Tool audit entries | Yes | Summary only | Admin view | Never | Optional |
| Logs / diagnostics | Log dir | — | On request (admin) | Never automatically | No |
