# Veyra — Storage and Memory Design

- **Status:** Phase 0 baseline; SQLite core **Accepted** (ADR-0006); encryption mechanism **ADR-0011 remains Proposed — owner conditionally approved Option A (SQLCipher) direction for D-07 on 2026-12-25, NOT closed (mandatory conditions outstanding)**; D-15 and D-22 **approved 2026-12-25** — **M1-06 D-15 secret-storage implementation complete with conditions 2026-12-25** (D-22 reset/recovery and M6-02/M6/M7 remain pending); S-3 findings appended 2026-12-25; **M1-04/M1-05 provisional baseline implemented (WP-R2, 2026-12-25)** — plaintext at rest, no `StorageCipher` implementation, schema v1 remains **provisional/unfrozen**
- **Date:** 2026-12-25 (owner decision record; WP-R2 storage baseline update; baseline 2026-12-24)
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [DATA_FLOW.md](DATA_FLOW.md), [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md), [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md), [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)

## 1. Storage decision summary

| Concern | Decision | Status |
|---|---|---|
| System of record | Embedded **SQLite** via `rusqlite` (bundled SQLite) on the host | Accepted (ADR-0006) |
| Concurrency | WAL mode, foreign keys on, busy timeout, one writer connection/task, pooled readers | Accepted |
| Schema evolution | Forward-only, versioned, transactional migrations with tests from every prior schema | Accepted |
| Model files | Content-addressed files in the host model store, not in SQLite; DB stores identity + metadata | Accepted |
| Secrets / keys | OS secure storage via `veyra-platform`; never in SQLite | Accepted |
| Encryption at rest | **D-07 conditionally approved (owner, 2026-12-25): Option A SQLCipher direction; NOT closed — key-check/hardening design, actual activation/lockfile pin, cargo-deny verification, Windows/macOS builds and M7-06 native evidence outstanding; see §7** | Conditional approval (ADR-0011 remains Proposed, D-07 not closed) |
| Backups | Online backup / `VACUUM INTO` + validated restore; passphrase-encrypted backup/export archive baseline in Phase 1 (M1-05, WP-R2, isolated from D-07); scheduled rotation/validated restore in Phase 2 | Accepted approach |
| Export | Open JSON/JSONL + Markdown derived from the same model | Accepted |
| Deletion | Explicit cascades + documented limits of secure erase | Accepted |
| Memory | Separate user-visible long-term memory items with provenance; off/explicit-save default | Accepted approach; retrieval details Phase 2 |

Why SQLite: single-user host, embedded, ACID, mature, cross-platform, excellent tooling,
FTS5 for keyword search, backup API, no separate server. It fits the local-first requirement
and avoids adding a service dependency.

## 2. Data model principles

1. **Model identity is immutable.** `model_identity` rows are insert-only; a changed hash,
   revision or artifact creates a new row.
2. **Installations carry user-facing names.** `installation.display_name` is editable and
   never participates in uniqueness, lookup or identity.
3. **Assistant profiles are independent.** A profile references an installation for default
   routing; deleting/renaming an installation does not rewrite the profile's instructions.
4. **Conversations are host-authored.** Clients never write message rows directly; they
   submit turns and commands. `seq` is assigned by the host transaction.
5. **Secrets are not data.** Private keys, tokens, pairing secrets and data keys never enter
   SQLite (except non-secret metadata such as key fingerprint).
6. **Deletion is explicit.** Cascades are defined; derived data (memory) is handled by an
   explicit option, not silently kept or silently deleted.
7. **All timestamps UTC** stored as RFC 3339 text or integer milliseconds (choose one in
   Phase 1; integer milliseconds recommended for sorting, rendered as RFC 3339 on the wire).

## 3. Schema (logical, v1 — provisional/unfrozen)

**Status: provisional and unfrozen.** M1-04 (WP-R2, 2026-12-25) implements this logical
model as a provisional, unfrozen SQLite baseline. The database is **plaintext at rest**: no
at-rest encryption, no SQLCipher dependency/feature and no `StorageCipher` implementation
exist yet (the boundary is planned/pending D-07 / M7-01). Schema v1 must not be frozen (and
no real user data may be stored) until S-3 and D-07 are resolved; D-07 remains
**conditionally approved, not closed** (2026-12-25) because mandatory conditions are
outstanding, so the freeze restriction is preserved and column names, constraints and
indexes may still change before the freeze. Additive implementation details in
`veyra-storage` do not override the gate.

Notation: PK primary key, FK foreign key, UNI unique, IDX indexed.

### 3.1 Models

**`model_identity`** (insert-only)

| Column | Type | Notes |
|---|---|---|
| `id` | TEXT PK | `mid_<sha256>` |
| `source` | TEXT | `huggingface`, `local_file` |
| `repo_id` | TEXT NULL | e.g. `Qwen/Qwen3-8B-GGUF` |
| `revision` | TEXT NULL | 40-char commit SHA |
| `artifact_path` | TEXT | primary weights path within repo or original filename |
| `artifact_sha256` | TEXT | 64 hex (primary artifact) |
| `artifact_size_bytes` | INTEGER | primary artifact size |
| `artifact_manifest_json` | TEXT | canonical list of all artifacts (primary, split shards, tokenizer/config, projector) with path/size/sha256/hash_source |
| `artifact_manifest_sha256` | TEXT | SHA-256 of canonical manifest (included in identity tuple) |
| `hash_source` | TEXT | `publisher_lfs` or `locally_computed` (provenance, not in tuple) |
| `format` | TEXT | `gguf`, `safetensors`, `onnx` (ONNX only when runtime adapter supports it) |
| `role` | TEXT | `llm`, `stt`, `tts`, `embedding`, `vision_projector` |
| `architecture` | TEXT NULL | e.g. `qwen3` |
| `quantization` | TEXT NULL | e.g. `Q4_K_M` |
| `parameter_count` | INTEGER NULL | |
| `context_length` | INTEGER NULL | |
| `license_id` | TEXT NULL | SPDX-ish or `other`/`unknown` |
| `license_name` | TEXT NULL | |
| `license_url` | TEXT NULL | |
| `license_gated` | TEXT | `not_gated`, `auto`, `manual` |
| `metadata_json` | TEXT | bounded normalized metadata (no chat template body) |
| `created_at` | INTEGER | |

UNI (`source`, `repo_id`, `revision`, `artifact_path`, `artifact_sha256`,
`artifact_manifest_sha256`, `format`, `role`, `architecture`). Dedup also relies on the
`mid_` PK; SQLite UNIQUE treats NULLs as distinct, so local-file rows (NULL repo/revision)
are deduplicated by `id`.

**`installation`**

| Column | Type | Notes |
|---|---|---|
| `id` | TEXT PK | `inst_<uuidv7>` |
| `identity_id` | TEXT FK → `model_identity.id` | |
| `role` | TEXT | denormalized from identity for queries (`llm`, `stt`, `tts`, `embedding`, `vision_projector`) |
| `display_name` | TEXT | user-editable; not unique |
| `enabled` | INTEGER | 0/1 |
| `default_for_json` | TEXT | JSON array of task profiles |
| `local_rel_path` | TEXT | relative to model store root (never an arbitrary absolute path) |
| `verification_state` | TEXT | `verified`, `missing`, `corrupt` |
| `verified_sha256` | TEXT NULL | lowercase hex artifact hash for `verified` rows (WP-R2 additive column; required by INTERFACE_CONTRACTS §2.2) |
| `verified_at` | INTEGER NULL | |
| `installed_at` | INTEGER | |
| `updated_at` | INTEGER | |

IDX (`identity_id`), IDX (`display_name`) for display only.

**`benchmark_result`** (Phase 2): `id`, `installation_id`, `hardware_profile_id`,
`suite_version`, `runtime_name`, `runtime_version`, `runtime_build`, `model_identity_id`,
`quantization`, `context_tokens`, `metrics_json`, `started_at`, `completed_at`, `status`.

**`hardware_profile_cache`**: `id` (`ProfileSnapshotId`), `target_device_id` (HostId or
DeviceId), `profile_version`, `profile_json`, `captured_at`, `fingerprint`. Device rows may
reference a device's hardware snapshot for future device-specific recommendations.

**`device_hardware_profile`** (future distributed): `device_id`, `hardware_profile_id`,
`captured_at`, `source`. Phase 1–2 stores the host snapshot only; **not in provisional
schema v1** — add by migration when device hardware snapshots are required.

**`idempotency_key`**: `device_id`, `endpoint`, `key`, `request_hash`, `response_json`,
`turn_id`, `created_at`, `expires_at`; PK (`device_id`, `endpoint`, `key`). Scoped to device
+ endpoint; conflicting payload with same key → 409; TTL (e.g. 24 h) and cleanup job.
Survives restarts.

**`metadata_cache`** (Phase 1/2): `source`, `repo_id`, `revision`, `metadata_json`,
`fetched_at`, `expires_at`; PK (`source`, `repo_id`, `revision`). TTL + revision invalidation;
reduces HF N+1/rate-limit pressure.

### 3.2 Conversations and turns

**`conversation`**

| Column | Type | Notes |
|---|---|---|
| `id` | TEXT PK | UUIDv7 |
| `title` | TEXT NULL | |
| `profile_id` | TEXT NULL FK → `assistant_profile.id` | |
| `last_seq` | INTEGER | monotonic message/turn sequence |
| `created_at` | INTEGER | |
| `updated_at` | INTEGER | |
| `deleted_at` | INTEGER NULL | soft delete only if retention requires; hard delete default |

**`turn`**

| Column | Type | Notes |
|---|---|---|
| `id` | TEXT PK | UUIDv7 |
| `conversation_id` | TEXT FK → `conversation.id` ON DELETE CASCADE | |
| `seq` | INTEGER | unique per conversation |
| `installation_id` | TEXT NULL FK → `installation.id` ON DELETE SET NULL | nullable; snapshot columns preserve history if installation removed |
| `model_identity_id` | TEXT | snapshot for history even if installation removed |
| `profile_id` | TEXT NULL | snapshot |
| `input_modality` | TEXT | `text` or `voice` (voice transcript is text; marker only) |
| `status` | TEXT | `queued`, `running`, `completed`, `cancelled`, `failed`, `interrupted` |
| `finish_reason` | TEXT NULL | |
| `error_code` | TEXT NULL | |
| `error_message` | TEXT NULL | redacted |
| `error_retryable` | INTEGER NULL | `WireError.retryable` (0/1; WP-R2 additive column) |
| `error_details_json` | TEXT NULL | identifier-only `WireError.details` JSON (WP-R2 additive column) |
| `prompt_tokens` | INTEGER NULL | |
| `completion_tokens` | INTEGER NULL | |
| `total_tokens` | INTEGER NULL | WP-R2 additive column for `Usage.total_tokens` |
| `created_at`, `started_at`, `completed_at` | INTEGER | |

UNI (`conversation_id`, `seq`), IDX (`status`).

**WP-R3C fact (G-8):** schema v1 `turn` has no `origin_device_id` column (while
`PermissionRequest` carries origin-device binding); durable origin-device binding for turns
requires a future migration or a documented in-memory limitation. Separate authz gap; no
schema change in WP-R3B/WP-R3C.

**`message`**

| Column | Type | Notes |
|---|---|---|
| `id` | TEXT PK | UUIDv7 |
| `conversation_id` | TEXT FK → `conversation.id` ON DELETE CASCADE | |
| `turn_id` | TEXT FK → `turn.id` ON DELETE CASCADE | |
| `seq` | INTEGER | unique per conversation |
| `role` | TEXT | `user`, `assistant`, `tool`, `system` |
| `content_json` | TEXT | array of content parts (v1: text only; attachments deferred to a future migration) |
| `reasoning_text` | TEXT NULL | separate from final content |
| `tool_call_id` | TEXT NULL | |
| `tool_name` | TEXT NULL | |
| `created_at` | INTEGER | |

UNI (`conversation_id`, `seq`), IDX (`turn_id`). A snapshot of tool arguments/results is
stored in the message/audit entry as needed; sensitive payloads follow D-07 encryption.

**Attachments (deferred, not schema v1):** image/audio attachments and an `attachment` table
are reserved for a future migration once a requirement, upload endpoint, allowlist and
encryption story exist. v1 carries text only.

**Retained audio (Phase 2/3, only if `retain_audio=true`):** opt-in raw audio files are
encrypted at rest under D-07 (file-level AEAD or encrypted store), excluded from logs,
diagnostics and default exports, deleted by TTL and on memory/conversation deletion, and
covered by S-3 scope. No audio is stored by default.

### 3.3 Profiles, memory, tools

**`assistant_profile`**: `id`, `name`, `kind` (`general`, `coding`, `custom`),
`system_instructions`, `bindings_json` (LLM/embedding installation IDs),
`voice_input_json` (`enabled`, `stt_installation_id`, `language`, `retain_audio`),
`voice_output_json` (`enabled`, `tts_installation_id`, `voice_id`, `speed`),
`tool_policy_json`, `memory_enabled`, `created_at`, `updated_at`.

Voice input and voice output are independent; both default disabled. Profile bindings
reference `installation.id`; removing/corrupting a bound installation leaves the profile in
a visible blocking state (no silent model substitution).

**`memory_item`** (provisional table included in schema v1 for `MemoryStore`/export baseline; product memory behavior remains gated by D-09 / M5-07)

| Column | Type | Notes |
|---|---|---|
| `id` | TEXT PK | UUIDv7 |
| `scope` | TEXT | `global` or `profile:<id>` |
| `kind` | TEXT | `fact`, `preference`, `summary` |
| `content` | TEXT | user-visible |
| `source_conversation_id` | TEXT NULL | provenance |
| `source_turn_id` | TEXT NULL | provenance |
| `confidence` | REAL NULL | derived items only |
| `sensitivity` | TEXT | `normal`, `sensitive` |
| `created_at`, `updated_at` | INTEGER | |
| `last_accessed_at` | INTEGER NULL | |

**`memory_embedding`** (Phase 2): `memory_item_id` FK, `model_identity_id`, `dimensions`,
`vector` BLOB (float32), `created_at`. Embedding model identity recorded so vectors are
never compared across incompatible models.

**`permission_grant`**: `id`, `device_id`, `tool`, `action`, `scope_json`, `risk`,
`granted_at`, `expires_at`, `revoked_at`, `granted_by_device_id`.

**`tool_audit_log`** (append-only; write/update/delete blocked by SQLite triggers or
restricted connection role): `id`, `conversation_id`, `turn_id`, `device_id`, `tool`,
`action`, `scope_json`, `decision` (`allow_once`, `allow_scope`, `deny`), `outcome`
(`success`, `error`, `denied`), `summary` (redacted, bounded), `created_at`. IDX
(`conversation_id`, `created_at`).

### 3.4 Devices, pairing, sessions

**`host_identity`** (singleton row): `host_id`, `public_key`, `key_fingerprint`,
`created_at`, `key_storage` (`os_keychain`, `file_fallback`). Private key is not stored here.
**WP-R3B (2026-12-26, D-22):** startup must derive public key/`HostId`/SPKI from the stored
private key and compare against this row; missing key with an existing row, or any
public-key/HostId/fingerprint mismatch (including rollback), **fails closed** with no silent
keygen and no `put_host_identity` upsert overwrite. Key present without a row may rebuild
metadata (no devices exist → re-pair). Explicit local-admin reset creates a new key/HostId/SPKI
and revokes all devices/sessions/grants/challenges/windows; cert repair regenerates the same
key's certificate (stable SPKI). No central escrow/backdoor; optional encrypted identity
backup future; data/host/device/backup keys remain separate.

**`device`**: `id` (`dev_...`), `name`, `public_key`, `scopes_json`, `created_at`,
`last_seen_at`, `revoked_at`, `paired_by` (`local_admin`). **WP-R3B proposed policy (owner
confirmation pending):** re-pair requires a fresh device key; a key matching any existing
active or revoked device record is rejected, and old grants/sessions stay revoked. Device
revocation marks revoked, invalidates sessions/challenges, revokes grants and closes live
SSE.

**`pairing_session`** (provisional schema v1 — **deprecated by WP-R3B/WP-R3C; conflicts with
the D-15 memory-only requirement**): existing columns `id`, `secret_hash NOT NULL`,
`short_code_hash NULL`, `state`, `attempts`, `created_at`, `expires_at`, `consumed_at`.
**Target invariant (WP-R3C reconciliation; no schema change yet):** all pairing window
secret/code/SPAKE2 state, proofs, confirmation MACs and pending-claim snapshots are **host
process memory only** and must never be written to SQLite, read as authority or included in
backups; a 6-digit code verifier would be an offline 10^6 oracle, especially while the
database is plaintext at rest (D-07 not closed). Only the resulting `device` row and
`device_paired` audit event are durable. **Never populate or read `pairing_session` as
authority**; legacy rows are ignored and must be purged (future migration or startup
`DELETE FROM pairing_session`; the existing expiry-only purge helper is insufficient for
unexpired legacy rows). A future pre-freeze memory-only reconciliation migration `0002`
(blocked behind D-07 closure/ADR-0011 acceptance/owner authorization; `0001_initial.sql` is
checksum-enforced and must never be edited) should drop `pairing_session` or reduce it to
non-secret metadata only and update coupled tests/fixtures. Schema v1 remains unfrozen.

**`session`** (optional persisted metadata; tokens may be stateless): existing columns
`id`, `device_id`, `issued_at`, `expires_at`, `revoked_at`, `last_used_at`. **WP-R3B:**
current schema has no token-hash column; if sessions are in-memory, restart invalidates all
sessions and this table is unused; if persisted later (post-D-07/M6 decision), store only
`SHA-256(token)` (never plaintext tokens), preserve restart-invalidation semantics, and update
the schema/contract before use. Pairing/short-code state remains memory-only.

**`device_sync_state`**: `device_id`, `conversation_id`, `last_delivered_seq`,
`updated_at` (for diagnostics; sync itself is client-driven by `after_seq`).

### 3.5 Settings and migrations

**`setting`**: `key` TEXT PK, `value_json`, `updated_at`. Non-secret only; validated keys.

**`schema_migrations`**: `version` PK, `applied_at`, `checksum` (migration file hash).

**`audit_event`** (host-level): `id`, `ts`, `actor` (`local_admin`, device id), `kind`
(`device_paired`, `device_revoked`, `model_installed`, `model_imported`, `model_removed`,
`model_download_started`, `model_download_completed`, `model_download_failed`,
`model_download_cancelled`, `verification_succeeded`, `verification_failed`,
`installation_blocked`, `license_accepted`, `selection_confirmed`, `data_exported`,
`data_deleted`, `settings_changed`), `summary_json`. No message content. **WP-R3B proposes
additive M6 kinds (not yet implemented in `AUDIT_EVENT_KINDS`):** `pairing_started`,
`pairing_failed` (internal reason class only), `pairing_locked`, `device_paired`,
`device_revoked`, `device_scope_changed`, `device_authenticated`, `device_auth_failed`,
`local_admin_auth_failed`, `host_identity_created`, `host_identity_changed`. No secrets,
codes, proofs, signatures or tokens; reason classes are internal and not exposed via API;
audit writes must be bounded/rate-limited and append-only triggers are application-integrity
controls, not tamper-proof logging against a direct DB writer.

### 3.6 Model selection, licensing and downloads (addendum)

**`license_acceptance`**: `id`, `identity_id` FK (inserted in the same transaction as
`model_identity` + `installation` **after verification**), `revision`, `license_id`,
`license_name`, `license_url`, `accepted_at` (confirmation timestamp preserved from
`InstallPlan`), `accepted_by_actor` (`local_admin` or device id), `accepted_via`
(`onboarding`, `manual_search`, `local_import`), `license_text_hash` (optional). Pending
acceptance lives in `selection_session`/`InstallPlan` at confirmation; the FK is satisfied
only when the verified identity exists. Unique per (`identity_id`, `revision`, `license_id`,
`accepted_by_actor`); surfaced in exports.

**`selection_session`**: `id` (`sel_...`), `target_device_kind` (`host`/`device`),
`target_device_id`, `target_hardware_profile_id` (`ProfileSnapshotId`),
`target_hardware_fingerprint`, `profile_id`, `role`, `mode` (`hardware_recommended`,
`manual_search`, `local_import`), `state` (`draft`, `candidates_ready`, `candidate_chosen`,
`preflight_passed`, `confirmed`, `downloading`, `verifying`, `installed`, `cancelled`,
`failed`), `candidates_json` (recommendation snapshot, WP-R2 additive column), `chosen_json` (candidate ref), `estimate_json` (snapshot), `estimate_inputs_json`
(`EstimateInputsSnapshot` for stale checks), `preflight_json`, `install_plan_json`
(persisted at confirmation; mandatory for local import and download), `created_at`,
`updated_at`, `expires_at`. Sessions are resumable across reconnects and purged after expiry
if not installed.

**`download_job`** (Phase 2, schema migration; not schema v1): `id`, `selection_session_id`,
`install_plan_json`, `state` (`queued`, `downloading`, `paused`, `verifying`, `completed`,
`cancelled`, `failed`), `artifacts_json` (path, expected size, expected sha256/hash_source,
bytes done, `.part` path), `bytes_total`, `bytes_done`, `staging_rel_path`, `error_code`,
`attempt_count`, `created_at`, `updated_at`, `completed_at`. Persisted so downloads resume
after host restart; startup reconciles `downloading`/`verifying` jobs; cancelled/failed jobs
cleaned per retention policy. Phase 1 keeps only the `DownloadManager` trait + confirmed
`InstallPlan` invariant with fakes.

**`installation_estimate_snapshot`** (mandatory for every confirmed `InstallPlan` /
installation): `id`, `installation_id` (or `selection_session_id` before registration),
`estimator_version`, `policy_version`, `estimate_json`, `estimate_inputs_json`,
`assumptions_json`, `created_at` — records what the user was shown at confirmation time for
auditability, stale checks and support.

**`calibration_record`** (Phase 2, extends `benchmark_result`): keyed by
(`hardware_fingerprint`, `runtime_name`, `runtime_version`, `runtime_build`,
`model_identity_id`, `quantization`, `context_tokens`, `suite_version`), with metrics JSON,
source (`local_benchmark`), timestamps. Used only by the estimator/recommender with
provenance; never fabricated.

**Storage locations:** model artifacts live in the content-addressed model store
(`models/sha256/<prefix>/<sha256>`), staging files in `models/.staging/` on the same
filesystem, and metadata in SQLite. Display names never affect paths. Staging files expire
after a configurable TTL and are cleaned on startup.

## 4. Indexes and query patterns

- Conversation list: `conversation(updated_at DESC)` excluding deleted.
- Message pagination: `message(conversation_id, seq)` UNI covers `after_seq` queries.
- Turn recovery: `turn(status)` for `queued`/`running` at startup.
- Memory retrieval: the provisional Phase 1 baseline filters scope rows in Rust and uses
  case-insensitive substring keyword matching (no FTS5 virtual table). FTS5 `memory_fts(content)`
  triggers are deferred until D-07 is resolved (Option B would break FTS5 on encrypted content).
  Embeddings (Phase 2) are scanned by cosine similarity for small sets; `sqlite-vec` or
  brute-force in Rust if needed (no extra extension dependency in Phase 1).
- Model install lookup: `installation(identity_id)`, `installation(default_for_json)` is not
  indexed (small table; filter in Rust).

## 5. Transactions and concurrency

- One writer task owns a `rusqlite::Connection`; commands arrive over a bounded channel and
  return results via oneshot. Read pool uses `r2d2_sqlite`/`deadpool-sqlite` or a small
  dedicated read connection pool (decide in Phase 1). **Wave 1A baseline (WP-R2):**
  `veyra-storage` currently uses a single `std::sync::Mutex`-guarded `Connection` with
  synchronous SQL helpers (the guard is never held across `.await`); the host (M6) owns the
  blocking worker / `spawn_blocking` wrapper and any read pool.
- Assigning `seq` and inserting message/turn happen in one `BEGIN IMMEDIATE` transaction.
- Turn state transitions are guarded (`WHERE status IN (...)`), so duplicate completion
  cannot overwrite a cancelled turn.
- WAL checkpoint on shutdown and periodically; `PRAGMA synchronous = NORMAL` with WAL is the
  default; `FULL` optional for maximum durability.
- No long-running transactions across network or model calls.

## 6. Migrations

- Migration files are numbered SQL (or Rust) applied in order inside a transaction; each
  records a checksum in `schema_migrations`.
- Forward-only. No destructive change without an explicit backup step and a documented
  compatibility note.
- Startup refuses to open a database newer than the binary (`schema version too new`) and
  refuses to run if a migration checksum mismatches.
- Tests: for every released schema version, a fixture database migrates to latest and passes
  repository contract tests. Phase 1 starts at schema v1 and establishes the harness.
- Destructive operations (dropping columns/tables) follow expand–migrate–contract across
  releases.

## 7. Encryption at rest (D-07 conditionally approved direction; ADR-0011 remains Proposed)

**S-3 spike evidence (2026-12-25; evidence base for the owner's conditional direction):** see
[reviews/S-3_ENCRYPTION_SPIKE.md](reviews/S-3_ENCRYPTION_SPIKE.md). On Linux x64:

- Option A SQLCipher via `rusqlite 0.44.0` `bundled-sqlcipher` (SQLCipher 4.21.0 / SQLite
  3.54.1) builds on Rust 1.95.0 and stable with system OpenSSL 3.5.5; WAL/FTS5 work,
  plaintext canaries are absent, wrong/missing key and tampering fail closed, keyed
  `VACUUM INTO`/backup work, `PRAGMA rekey` works, DB size grows ~6.4% and performance was
  within noise at the tested scale. **`cargo-deny check licenses` fails** the current
  allowlist because `sqlcipher-src` declares `MIT AND BSD-3-Clause AND blessing AND WTFPL`;
  adopting it requires a reviewed license exception and SQLCipher/LibTomCrypt/SQLite
  attribution. Windows/macOS/mobile builds were not verified.
- Option B pure-Rust XChaCha20-Poly1305 field/row AEAD (28 packages) passes the current
  license allowlist and measured ~1.1 GiB/s with Argon2id derivation costs measured at
  33.4 ms (19 MiB/t2/p1), 166.4 ms (64 MiB/t3/p1) and 690.6 ms (256 MiB/t3/p1), but breaks
  FTS5/indexed search and requires envelope columns plus accepting metadata leakage.
- Option C dual-database is impractical because `libsqlite3-sys` allows one SQLite linkage
  per binary. `age 0.13.0` (147 packages) took ~1.23 s for a 5 MiB file; a custom
  XChaCha20-Poly1305 + Argon2id archive uses 28 packages.
- S-3's conditional recommendation is Option A (SQLCipher) + file-level XChaCha20-Poly1305
  for future retained audio/attachments + passphrase-encrypted backup archives.

**Owner decisions recorded 2026-12-25 (governance only; no encryption implementation is
authorized by this record; see [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)):**

- **D-07 — conditionally approved (NOT closed; ADR-0011 remains Proposed):** Option A
  SQLCipher Community Edition via `rusqlite` `bundled-sqlcipher`; XChaCha20-Poly1305 for
  future retained audio/attachments; existing `VYRARCH1` archive remains separate. Mandatory
  conditions: verify exact SQLCipher/`sqlcipher-src` licensing; inventory bundled components
  and individual licenses; include required copyright notices/complete license text/
  conditions/disclaimers; record additional dependency notices; establish narrowly scoped
  `cargo-deny` licensing policy; pin selected dependency version; complete key-check and
  cryptographic hardening design; resolve D-15 and D-22 before real user data; preserve
  Windows/macOS build verification and M7 native evidence requirements. **Licensing
  verification (2026-12-25):** intended chain `rusqlite 0.44.0` → `libsqlite3-sys 0.41.0` →
  `sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2` (pinned
  `=421.0.0`; SQLCipher 4.21.0, SQLite 3.54.1, LibTomCrypt 1.18.2); license expression `MIT
  AND BSD-3-Clause AND blessing AND WTFPL`; notices and verbatim texts prepared in
  [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) and `licenses/`; narrow exception in
  `deny.toml` for `sqlcipher-src =421.0.0` only (`blessing`, `WTFPL`). **Still open:**
  key-check/hardening design, actual feature activation/lockfile pin, local `cargo-deny`
  verification (tool unavailable locally), Windows/macOS builds and M7-06 native evidence.
  Do not silently switch to Option B; any unresolved licensing conflict is reported for
  owner review.
- **D-15 — approved; M1-06 storage implementation complete with conditions (2026-12-25):**
  OS secure storage primary — Windows Credential Manager (explicit local/non-roaming
  persistence), macOS Keychain, Linux Secret Service via keyring-rs components behind the
  default-on `keychain` feature; fallback when unavailable = versioned `VYRSMET1` metadata
  wrapping a random store master key with Argon2id (64 MiB/t3/p1, v0x13) and per-key
  `VYRKEY01` XChaCha20-Poly1305 envelope-encrypted files under an owner-only directory
  outside the database; explicit `create`/`open` lifecycle and fail-closed selection.
  Pairing secrets remain memory-only; production fails closed when no approved key source is
  available; no plaintext/development unencrypted mode exists. WP-R8 (2026-12-28)
  implemented macOS extended-ACL verification and Windows feature-gated owner-only
  DACL/reparse/path/safe-file hardening (`windows-file-fallback`); Windows file fallback
  remains fail-closed by default pending native Windows 11 runtime verification; native
  Windows/macOS runtime evidence remains open; M6-02 owns passphrase/unlock UX and strength
  guidance.
- **D-22 — approved (implementation pending M6/M7):** no central escrow; no undocumented
  recovery backdoors; host key mismatch fails closed; explicit local-admin reset creates a
  new key, HostId and SPKI; previously paired devices are revoked and must re-pair; optional
  user-controlled encrypted identity backup is a future capability; keep database encryption
  keys, host identity keys, device identity keys and backup encryption keys separate;
  distinguish data restoration from host identity restoration.
- **Schema v1 is not frozen.** M1-04 (WP-R2) implements a provisional, unfrozen SQLite
  baseline with **plaintext data at rest**; no `StorageCipher` implementation exists and no
  SQLCipher dependency or `sqlcipher` feature is added to the workspace. The `StorageCipher`
  boundary remains planned/pending D-07/M7-01; mandatory D-07 conditions remain outstanding,
  so the schema freeze restriction is preserved.

Requirement: sensitive user data at rest should be encrypted; keys must not live in the same
database; the design must work on Windows, Linux, macOS and later mobile; headless Linux
may lack a Secret Service.

### Option A — SQLCipher (full-database encryption)

- `rusqlite` supports `bundled-sqlcipher` (SQLCipher Community Edition, BSD-style license
  requiring attribution in an accessible location; builds against OpenSSL).
- Encrypts all pages, including FTS index and WAL; queries unchanged.
- Costs: native OpenSSL/SQLCipher build on all targets (including mobile cross-compilation),
  key management still required, license notice obligation, performance overhead.

### Option B — Application-level AEAD for sensitive fields

- XChaCha20-Poly1305 (RustCrypto `chacha20poly1305`) per field/row with a per-install data
  key; nonces random/derived; key in OS secure storage or wrapped by a passphrase (Argon2id).
- No extra native dependency; works on all targets.
- Costs: encrypted columns cannot be indexed/searched (FTS on memory content breaks);
  embeddings/vectors and metadata may leak information; more application code to get right.

### Option C — Hybrid

- SQLCipher for the whole DB when available; fallback to app-level AEAD for the most
  sensitive blobs (message content, memory content, tool payloads) when SQLCipher build is
  not available; OS full-disk encryption is recommended but never assumed.

**Decision direction (conditional):** Spike S-3 is complete; the owner conditionally
approved Option A direction on 2026-12-25 subject to the mandatory conditions recorded
above and in the [approval record](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md). ADR-0011
remains **Proposed** and D-07 is **not closed**. Schema v1 must not be frozen before S-3
and D-07 are resolved (owner-approved D-03 condition); the schema v1 freeze restriction is
therefore preserved and Phase 1 development uses non-sensitive test data only. **No
`StorageCipher` implementation exists in WP-R2** (the boundary is planned/pending D-07 /
M7-01; Option A is connection-level encryption, not a field-level encrypt/decrypt trait).
The sketch below is illustrative only — `StorageError`/`DataKey` are not defined and this is
not implemented:

```rust
// Illustrative only; not implemented (Option A does not map to field encrypt/decrypt).
pub trait StorageCipher: Send + Sync {
    fn key_version(&self) -> u32;
}
```

Key management (common to all options):

- A random 256-bit data key per host; stored in OS secure storage (`SecretStore`). Keep
  database encryption keys, host identity keys, device identity keys and backup encryption
  keys separate (D-22 approved 2026-12-25); distinguish data restoration from host identity
  restoration.
- If secure storage is unavailable (D-15 approved 2026-12-25; M1-06 implementation complete
  with conditions): use the versioned `VYRSMET1` metadata + per-key `VYRKEY01` envelope
  format (Argon2id 64 MiB/t3/p1 + XChaCha20-Poly1305, random store ID/master key/DEK/nonces,
  AAD binding domain/store ID/key name/header) in an owner-only directory outside the
  database (`Paths::secret_fallback_dir`, under state, excluded from exports/backups).
  Production storage fails closed when no approved key source is available; plaintext is not
  an ordinary production fallback and no development unencrypted mode exists. Pairing
  secrets remain memory-only. Never silently store the key next to the database; the
  `VYRARCH1` backup archive format remains independent from this secret-store format.
- Key-check metadata and cryptographic hardening (D-07 mandatory condition 7) are **not yet
  designed/finalized**; S-3 identified wrong-key/corrupt-file ambiguity (`file is not a
  database` for both) requiring key-check metadata, plus evaluation of
  `cipher_memory_security`, extension-loading disablement, and SQLCipher stderr logging.
  Complete this design before encryption activation/M7-01.
- Key rotation: re-encrypt via backup/restore path or SQLCipher `PRAGMA rekey` (Option A);
  rotation triggers documented in S-3.
- **File encryption scope:** retained voice audio and future attachment files are outside
  SQLCipher/DB-field encryption and must be encrypted at the file level (AEAD) under the
  same data-key policy when implemented; S-3 includes this scope. Attachments are deferred
  from schema v1; retained audio is opt-in and Phase 2/3.
- **Backups/exports** are encrypted with a user-supplied passphrase (age/XChaCha20-Poly1305)
  from Phase 1 onward when they contain sensitive data (or require restrictive file
  permissions + explicit warning + non-default opt-in until passphrase encryption ships).
  A plaintext database copy must never bypass at-rest encryption. The M1-05 backup archive
  encryption is deliberately isolated from database at-rest encryption: it protects the
  exported archive with a user-supplied passphrase and does not decide D-07. **Implemented
  baseline (WP-R2):** custom versioned archive v1 (`VYRARCH1`, XChaCha20-Poly1305 + Argon2id
  64 MiB/t3/p1, 256 MiB single-shot payload cap) containing an authenticated manifest and a
  `VACUUM INTO` snapshot; restore, scheduled rotation and data-key recovery remain M7-02
  implementation work (D-22 policy approved 2026-12-25; implementation pending).

## 8. Backup, export, import and deletion

### Backup

- Online backup via SQLite backup API or `VACUUM INTO` while the host runs (writer paused
  briefly or backup from a read snapshot).
- Phase 1 (M1-05 baseline implemented in WP-R2): storage-layer passphrase-encrypted archive
  (custom v1: XChaCha20-Poly1305 + Argon2id) containing an authenticated manifest (schema
  version, app version, created_at, payload SHA-256/size, model identities) and a consistent
  `VACUUM INTO` snapshot; no public plaintext backup API. The CLI/admin command, explicit
  unencrypted opt-in and Markdown/JSONL export commands remain M6/M7; a backup is a full
  database copy (including sensitive memory and ephemeral tables) inside the ciphertext and
  excludes private keys/data keys.
- Phase 2/M7: scheduled local rotation (opt-in), restore command with validation and
  automatic migration, and fresh-host data-key recovery semantics (D-22 approved
  2026-12-25; implementation remaining in M7-02).
- Model files are **not** included in backups by default (large, re-downloadable or
  re-importable); manifest lists identities so restore can report missing models.
- **Host identity key loss:** deleting host keys (or `delete-all`) or reinstalling the host
  changes `HostId`/SPKI and invalidates every paired device's pinned certificate; devices
  must re-pair. **D-22 approved 2026-12-25:** no central escrow and no undocumented recovery
  backdoors; host key mismatch fails closed; explicit local-admin reset creates a new key,
  HostId and SPKI; previously paired devices are revoked and must re-pair; optional
  user-controlled encrypted identity backup is a future capability; data restoration and
  host identity restoration are distinct. Implementation remains pending (M6/M7). Backups
  exclude private keys unless the user explicitly chooses an encrypted identity backup.

### Export

- Canonical export model (`ExportBundle`) is defined in `veyra-core::export` (WP-R2,
  2026-12-25) so `veyra-storage` depends only on `veyra-core` (the host/CLI maps it to
  protocol/JSON/Markdown later): `export_version` (1), `exported_at`, `host_info`
  (optional; host_id/public key/fingerprint/key_storage — no private key or paths),
  `conversations` (with turns and messages), `memory` (sensitive items excluded by default via
  `ExportOptions { include_sensitive_memory: false }`), `profiles`, `installations`
  (identity + installation id + display name + enabled/defaults + verification; **no
  `local_path`**), `settings` (non-secret), `license_acceptances`, `benchmark_results`
  (reserved placeholder; always empty in schema v1 because `benchmark_result` is Phase 2).
- JSON is implemented via `export_bundle_json` and a passphrase-encrypted export archive via
  `create_encrypted_export`/`decrypt_export_archive`; plaintext JSON file output, JSONL and
  Markdown per conversation remain host/CLI work (callers own opt-in warnings and file
  permissions).
- Excludes: device public/private keys, pairing sessions/sessions, HF tokens, data keys, logs,
  raw retained audio, audit logs, idempotency records, caches and host-local model paths.
- Import (Phase 2+): validate schema, never overwrite existing IDs silently; report conflicts.

### Deletion

| Action | Deletes | Notes |
|---|---|---|
| Delete message/turn | Not exposed in Phase 1; conversation delete only | Simplifies sync semantics |
| Delete conversation | conversation, messages, turns, retained audio/attachments (if not referenced) | Optionally delete derived memory (`delete_derived_memory=true`) |
| Delete memory item | memory row + embedding | |
| Remove installation | installation row | `delete_files=false` default; if true and no other installation references the artifact, delete the file |
| Revoke device | device row marked revoked; sessions invalidated; all device permission grants revoked; live tokens rejected immediately | Audit event kept; pending challenges invalidated; live SSE closed; re-pair requires a fresh device key (WP-R3B proposed policy) |
| Host identity reset | explicit local-admin reset: new host key/HostId/SPKI; revoke all devices/sessions/grants/challenges/pairing windows; local-admin token rotation; audit | D-22 policy; implementation pending M6/M7; fail closed on key/row mismatch/rollback; no escrow/backdoor; optional encrypted identity backup future; data restoration distinct from identity restoration |
| Delete all data | all tables, model files (if chosen), logs, caches, keys | Requires explicit confirmation; states what cannot be guaranteed erased |

**Honest limits:** SQLite/WAL pages, filesystem journaling, SSD wear-levelling, OS backups
and snapshots mean "secure erase" cannot be guaranteed at the application level. Documentation
must say so.

## 9. Memory architecture (conceptual, Phase 2)

- **Two layers:** conversation history (verbatim messages) and long-term memory (explicit
  facts/preferences and user-approved summaries).
- **Default off / explicit save.** Veyra does not silently memorize conversations. A user
  action ("remember this") or an approved proposal creates a memory item.
- **Provenance is mandatory** for derived items (`source_conversation_id`, `source_turn_id`).
- **User control:** list, search, edit, delete per item; delete all memory; memory is
  included in export.
- **Retrieval:** local embedding model via `InferenceRuntime::embed` when available,
  keyword/FTS fallback otherwise. Top-k results with score threshold; injected into context
  with clear untrusted-recall framing (mitigates memory poisoning, OWASP ASI06).
- **Scope:** global and per-profile initially; per-device scope is not needed because the
  host owns memory.
- **Sensitivity:** items marked `sensitive` are excluded from logs, diagnostics and default
  exports unless explicitly included.
- **Embeddings:** stored with the embedding model identity; never compared across models;
  recomputed on model change; vectors are treated as sensitive data under D-07.

## 10. Retention and housekeeping

- No persisted pairing/auth-ephemeral state is authoritative: pairing window secret/code,
  SPAKE2 state/`K`, proofs, pending claims, auth challenges and sessions are host process
  memory only and discarded on restart; legacy `pairing_session` rows are ignored and
  must be purged (future migration or startup cleanup); the existing expiry-only purge
  helper is insufficient for unexpired legacy rows; schema v1 is unfrozen and no schema
  change was made in WP-R3C.
- Log retention (size/age caps) configured; default 7 files × 10 MB (tunable).
- Orphaned temp download files cleaned on startup; model store verified lazily on access.
- No automatic deletion of conversations or memory without explicit user configuration.
- Attachments: bounded total size warning; no silent eviction in the initial product.

## 11. Test obligations

**Implemented baseline (WP-R2, 2026-12-25):** `crates/veyra-storage/tests/` covers migration
harness (fresh/v0/reopen/checksum/newer/unknown/trigger tests), `ConversationStore` contract
(sequence, guarded transitions, cascade, pagination, error/usage round-trip, file persistence),
`MemoryStore` contract/provenance, `ModelRegistry`/installation/profile/license tests,
selection-session/plan/estimate/hardware-cache round-trips, settings/audit/idempotency/caches/
devices, export exclusions/round-trip, delete cascades and encrypted backup/export archive
tests. Database at-rest encryption tests remain gated on D-07 (none exist yet; D-07 is
conditionally approved but not closed; M1-06 D-15 secret-storage tests exist in
`veyra-platform` as of 2026-12-25, including real Linux Secret Service round-trip;
D-22 reset/revocation/re-pair/fresh-host restore tests remain pending M6/M7).

- Repository contract tests against a temporary SQLite file and `:memory:`.
- Migration tests: fresh DB → latest; fixture DB for each prior schema → latest; checksum
  mismatch and newer-schema refusal.
- Sequence tests: concurrent turn creation yields unique monotonic `seq` per conversation.
- Cascade tests: deleting a conversation removes messages/turns/attachments and leaves audit
  events; deleting memory removes embeddings.
- Identity tests: renaming a display name leaves `model_identity` and `ModelIdentityId`
  untouched; removing an installation does not delete a shared artifact.
- Encryption tests (after D-07 conditions are closed and M7-01 implements encryption): DB
  file does not contain plaintext markers for protected fields; wrong key fails cleanly and
  is distinguished from corrupt DB via key-check metadata; key rotation preserves data;
  file-level retention encryption; M1-06 D-15 fail-closed key-source/wrapped-key fallback
  tests are implemented in `veyra-platform`; remaining D-22 tests for reset/revocation/
  re-pair and fresh-host restore remain pending M6/M7.
- Export/import round-trip; deletion leaves no rows in deleted tables.
- Model roles/profiles (addendum): General/Coding profiles store independent voice
  settings defaulting off; binding a `stt`/`tts` installation enforces role match; removing
  a bound installation leaves the profile blocked, not silently rebound.
- Selection/downloads (addendum): license acceptance recorded before installation;
  `InstallPlan` + estimate snapshot persisted at confirmation; download job resumes after
  simulated restart; cancelled job cleanup; duplicate artifact deduplication; removal
  deletes a file only when no other installation references it.
