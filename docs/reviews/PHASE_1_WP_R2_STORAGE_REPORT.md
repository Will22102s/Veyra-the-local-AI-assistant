# Veyra — Phase 1 WP-R2 Report: M1-04/M1-05 Storage Foundation & Documentation Reconciliation

- **Status:** **WP-R2 COMPLETE** (2026-12-25) — P1-M1-04/P1-M1-05 provisional, unfrozen, plaintext-at-rest baseline implemented, reviewed and verified; **M1 milestone is NOT complete** (M1-06 partial; D-15 open; schema v1 NOT frozen), **M2 milestone is NOT complete** (unchanged from WP-R1)
- **Date:** 2026-12-25
- **Work package:** WP-R2 — establish the provisional storage foundation and reconcile documentation drift
- **Base commit:** `aa8b489` (`feat(m2): complete M2-01 inference runtime abstraction (WP-R1)`)
- **Branch:** `main` (local; no push)
- **Related:** [PHASE_1_WAVE_1A_RECOVERY_REPORT.md](PHASE_1_WAVE_1A_RECOVERY_REPORT.md), [PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](PHASE_1_WP_R1_M2_RECOVERY_REPORT.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md) (M1), [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md) §2/§4/§8, [ADR-0006](../adr/ADR-0006-sqlite-system-of-record.md), [ADR-0011](../adr/ADR-0011-encryption-at-rest.md), [S-3 spike](S-3_ENCRYPTION_SPIKE.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [agent-context.md](../agent-context.md)

> Scope discipline: WP-R2 changed only `crates/veyra-storage/` (implementation + tests),
> `crates/veyra-core/src/export.rs` + `lib.rs` (`ExportBundle` type), root `Cargo.toml` /
> `Cargo.lock` storage dependency additions, this report, and canonical documentation/status
> reconciliation. No schema freeze, no SQLCipher dependency/feature, no `StorageCipher`
> implementation, no real user data, no M3+/M4/M5/M6/M7 behavior, no pairing/selection/
> permission state machines, no open-decision changes and no GUI/future features were
> started. Existing commits (`8ffe06c`, `30bcd2d`, `c1ebbbf`, `aa8b489`) and all existing
> work were preserved; no reset/clean/history rewrite was performed.

---

## 1. Executive summary

- Implemented the authorized **P1-M1-04** provisional storage baseline in `veyra-storage`:
  bundled-`SQLite` open/pragmas (`foreign_keys=ON`, WAL, `busy_timeout`, `synchronous=NORMAL`),
  embedded forward-only migration v1 with SHA-256 checksums in `schema_migrations`
  (refuses newer databases, checksum mismatches, non-contiguous/unknown versions and
  unrecognized non-empty databases), provisional unfrozen schema v1, `ConversationStore`,
  `MemoryStore` (keyword baseline) and `ModelRegistry` repositories plus management/
  operational repository methods, and 57 storage tests (19 unit + 38 integration).
- Implemented the authorized **P1-M1-05** baseline: `ExportBundle` in `veyra-core::export`,
  JSON export with sensitive-memory default exclusion and host-local path/secret exclusions,
  delete cascades (conversation → turns/messages, memory provenance `SET NULL`, installation
  removal leaves identity/shared records, device revocation cascades sessions/grants),
  and a passphrase-encrypted backup/export archive (custom v1 `VYRARCH1`,
  XChaCha20-Poly1305 + Argon2id 64 MiB/t3/p1, authenticated manifest, `VACUUM INTO`
  snapshot, 256 MiB cap, uniform decrypt error) deliberately isolated from database at-rest
  encryption.
- **The live database remains provisional, unfrozen and plaintext at rest.** D-07/ADR-0011
  stay open; no `StorageCipher` trait/implementation and no SQLCipher dependency/feature
  exist; no real user data may be stored until D-07; schema v1 is not frozen.
- Reconciled the documented storage drift across ARCHITECTURE, SYSTEM_COMPONENTS,
  STORAGE_DESIGN, RUST_WORKSPACE_DESIGN, SECURITY_RESEARCH, DATA_FLOW, CURRENT_STATUS,
  PHASE_1_BACKLOG, AGENTS, agent-context, Home and spike-report links.
- Completed two read-only pre-implementation reviews (architecture + security) and two
  read-only post-implementation reviews (code + security). No blocker was found; all Medium
  findings and actionable Low findings were fixed and covered by tests; residual limitations
  are recorded in §11.
- Verification: `cargo fmt --all -- --check` passed; `cargo clippy --workspace --all-targets
  --locked -- -D warnings` passed; `cargo test --workspace --locked` **193 passed / 0
  failed**; `cargo test --workspace --locked --no-default-features` **193 passed / 0
  failed**; `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` passed.
  `cargo-deny` is unavailable locally (`no such command: deny`) and was not run.
- **M1-04 complete, M1-05 complete, M1-06 partial (D-15), M1 milestone NOT complete.**
  **M2 remains partial** (unchanged). WP-R3 was not started.

---

## 2. M1-04 progress

**P1-M1-04 — COMPLETE** for the authorized provisional baseline:
SQLite open/pragmas, provisional unfrozen schema v1, migration harness, repository contract
tests, migration tests from v0 and sequence/idempotency transaction tests are implemented
and passing. **Schema v1 is NOT frozen** (D-03 condition / S-3 + D-07 unresolved) and the
database is plaintext at rest.

### Delivered

- `crates/veyra-storage/Cargo.toml` — `rusqlite 0.44.0` (`default-features = false`,
  `features = ["bundled"]`; **no `sqlcipher`/`backup` feature**), `serde`, `serde_json`,
  `sha2`, `hex`, `async-trait`, `chacha20poly1305` (`zeroize`), `argon2` (`zeroize`),
  `zeroize`, `getrandom`, `tempfile` (runtime staging dir); dev `tokio`, `veyra-core`
  (`test-util`). `Cargo.lock` regenerated/committed; `veyra-storage` depends only on
  `veyra-core` among Veyra crates.
- `src/storage.rs` — `SqliteStorage::open` / `open_in_memory`, pragmas
  (`busy_timeout=5s`, `foreign_keys=ON`, migrations before `journal_mode=WAL`, then
  `synchronous=NORMAL`), single `std::sync::Mutex<Connection>` baseline (guard never held
  across `.await`; host worker/read pool deferred to M6 and documented).
- `src/migrations.rs` + `src/migrations/0001_initial.sql` — embedded v1 migration, SHA-256
  checksum in `schema_migrations`, per-migration `BEGIN IMMEDIATE` transaction, refusal of
  newer schema / checksum mismatch / non-contiguous / unknown versions / unrecognized
  non-empty databases (tables, views or triggers; including stray empty `schema_migrations`
  plus foreign objects), v0 empty-file and empty-`schema_migrations` migration, reopen
  idempotence.
- Provisional schema v1 tables: `model_identity`, `installation` (including additive
  `verified_sha256`), `hardware_profile_cache`, `host_identity`, `device`, `pairing_session`,
  `session`, `device_sync_state` (FKs to device/conversation, cascade), `assistant_profile`,
  `permission_grant`, `tool_audit_log` + append-only triggers, `conversation`, `turn`
  (additive `error_retryable`, `error_details_json`, `total_tokens`), `message`,
  `memory_item`, `setting`, `audit_event` + append-only triggers, `license_acceptance`
  (unique expression index), `selection_session` (additive `candidates_json`),
  `installation_estimate_snapshot`, `idempotency_key`, `metadata_cache`. Enum-like columns
  carry CHECK constraints; tables explicitly excluded as non-v1: `benchmark_result`,
  `memory_embedding`, `download_job`, attachments, `calibration_record`,
  `device_hardware_profile`. No FTS5/`memory_fts`.
- Repositories:
  - `ConversationStore` (all 11 methods): atomic `BEGIN IMMEDIATE` sequence assignment,
    guarded turn transitions (`can_transition_to`), upsert transition validation, immutable
    turn sequence on update, conversation ownership checks, append-only turn/message
    consistency, cascade delete, error/usage/modality round-trip, deleted filter, bounded
    read limits.
  - `MemoryStore` (5 methods): content/size/finite-confidence validation, scope/kind/
    sensitivity round-trip, keyword retrieval parity with the in-memory fake (case-insensitive
    substring, threshold, limit, provenance `keyword`), update/delete errors; conversation
    delete clears provenance via `ON DELETE SET NULL` and keeps the memory row.
  - `ModelRegistry` (`register`, `get_installation`, `get_profile`) + inherent management:
    identity/installation/verified-artifact validation, relative artifact-path validation,
    identity + installation + finalized license acceptance in one transaction (idempotent
    identical acceptance; rollback on conflict), insert-only `model_identity`, license
    acceptance listing, installation rename/remove/list, profile upsert with binding
    existence/role/verified-state validation and no silent rewrite on installation removal.
  - Operational/selection primitives: selection session upsert/get, write-once
    `save_install_plan`/get, estimate snapshot save/get, hardware-profile cache, metadata
    cache with TTL/purge and size/validation caps, settings (validated non-secret keys,
    secret-marker segment/compound heuristic, 64 KiB cap), host-level audit append/list
    (actor/kind/bounds validation, 0..=1000 rows), typed bounded `tool_audit_log`
    append/list, idempotency record/lookup/cleanup with clock-based expiry and
    conflict/replay semantics, host identity metadata, device insert/get, permission grant
    insert/list, transactional device revoke (cascades session/grant revocation), pairing
    session purge.
- Schema/migration tests: exact provisional table set (no extra/FTS/virtual tables), trigger
  behavior (UPDATE/DELETE/`INSERT OR REPLACE`/`ON CONFLICT DO UPDATE`), pragma/WAL/FK
  behavior, v0 migration, checksum/newer/unknown/foreign-object refusals (bytes unchanged
  for newer schema), failed-migration rollback, non-contiguous/unknown version unit tests.

---

## 3. M1-05 progress

**P1-M1-05 — COMPLETE** for the authorized baseline:

- **`ExportBundle`** in `crates/veyra-core/src/export.rs` (`pub mod export` in
  `veyra-core`): `export_version` (`EXPORT_VERSION = 1`), `exported_at`,
  `host_info` (optional public host id/public key/fingerprint/created_at/key_storage; no
  private key/paths), `conversations` (with turns and messages), `memory` (sensitive items
  excluded by default via `ExportOptions { include_sensitive_memory: false }`), `profiles`,
  `installations` (id + identity_id + display name + enabled + defaults + verification +
  identity; **no `local_path`**), `settings` (non-secret), `license_acceptances`
  (`STORAGE_DESIGN` §3.6), `benchmark_results` reserved placeholder (always empty in schema
  v1 because `benchmark_result` is Phase 2).
- `SqliteStorage::export_bundle` reads from a consistent deferred read transaction;
  `export_bundle_json` produces pretty JSON (caller owns file permissions/opt-in warning);
  `create_encrypted_export` writes a passphrase-encrypted export archive with manifest from
  the same snapshot; `decrypt_export_archive` decrypts, validates payload checksum and
  rejects unsupported `export_version`.
- **Encrypted backup archive**: custom versioned v1 `VYRARCH1` (format version 1, kind
  backup/export, KDF profile id 1 = Argon2id 64 MiB/t3/p1, 16-byte salt, 24-byte nonce,
  plaintext length u64 BE; header validated before KDF; full header + `veyra-archive-v1`
  domain prefix as AAD; XChaCha20-Poly1305 single-shot payload; manifest inside ciphertext
  with schema version, app version, created_at, payload SHA-256/size, model identities;
  256 MiB cap with bounded archive file read; `Zeroizing` passphrase/derived key/plaintext
  buffers; uniform `backup archive failed: invalid passphrase or corrupt archive` error;
  `VACUUM INTO` snapshot in a private `tempfile` staging dir; destination `create_new`
  with owner-only 0600 permissions on Unix; no public plaintext backup API;
  `verify_encrypted_backup`; backup is a full database snapshot inside ciphertext, not an
  encrypted live database).
- **Delete cascades**: conversation deletion removes turns/messages via FK cascade, keeps
  audit and tool-audit rows, and clears memory provenance (`SET NULL`) without silently
  deleting memory; memory deletion; installation removal keeps identity/shared records and
  clears `turn.installation_id` (`SET NULL`) while preserving the model identity snapshot;
  device revocation marks device/sessions/grants revoked in one transaction and keeps rows.
- Tests: export round-trip/exclusions/sensitive-memory opt-in, encrypted export round-trip
  and tamper/wrong-passphrase/version checks, encrypted backup round-trip/manifest/
  wrong-passphrase/tamper/canary-absence/0600 mode/oversized sparse-file rejection/full
  snapshot contents, delete cascades and audit survival.

---

## 4. Implemented storage functionality

| Area | Implemented (provisional, unfrozen, plaintext at rest) |
|---|---|
| Open/pragmas | `SqliteStorage::open` / `open_in_memory`; `foreign_keys=ON`, `busy_timeout=5s`, WAL for file DB (`memory` tolerated for `:memory:`), `synchronous=NORMAL`; migrations validated before persisted WAL change |
| Migrations | Embedded v1 SQL (`include_str!`), SHA-256 checksums in `schema_migrations`, transactional apply, newer/checksum/non-contiguous/unknown/foreign-object refusal, v0 → v1, reopen idempotence |
| Schema | 22 provisional v1 domain tables + `schema_migrations`; additive round-trip columns; CHECK constraints on enum-like columns; explicit FK actions; append-only audit triggers; no virtual/FTS tables; Phase 2/deferred tables excluded |
| Conversations | `ConversationStore` full contract; atomic shared `last_seq` across turns/messages; guarded transitions; immutable turn seq; conversation ownership enforcement; cascade; pagination |
| Memory | `MemoryStore` contract; keyword retrieval baseline; scope/kind/sensitivity; confidence/content validation; provenance kept with `SET NULL` on conversation delete |
| Models/profiles | `ModelRegistry` registration transaction; identity insert-only; license acceptance idempotency; relative artifact-path validation; installation rename/remove/list; profiles with binding role/verified validation; verification states round-trip |
| Selection/estimate | Selection session round-trip (incl. candidates), write-once confirmed install plan, estimate snapshots (session/installation), hardware-profile cache |
| Operations | Settings (validated allowed charset, secret-marker heuristic, 64 KiB), host audit events (kind/actor/size validation, 0..=1000), bounded tool audit entries, idempotency records (replay/conflict/TTL/replace), metadata cache (TTL/purge/validation/size), host identity metadata, devices/grants/revoke cascade, pairing-session purge |
| Export | `ExportBundle` in core; consistent read snapshot; JSON; sensitive-memory default exclusion; no `local_path`/device keys/pairing/idempotency/caches/audit; license acceptances; empty benchmark placeholder; encrypted export archive |
| Backup/archive | `VYRARCH1` v1 passphrase archive; authenticated manifest; `VACUUM INTO` snapshot; bounded reads/payload; uniform errors; 0600 `create_new`; no plaintext backup API; isolated from D-07 |
| Delete | Conversation cascade + memory provenance `SET NULL` + audit survival; memory delete; installation remove (identity/shared records retained; turn installation ref cleared); device revoke cascade |

**Not implemented (out of scope / gated):** database at-rest encryption (`StorageCipher`,
SQLCipher feature — D-07/M7-01); restore/scheduled rotation/key recovery (D-22/M7-02); host
blocking worker/read pool (M6); CLI/admin backup/export commands; JSONL/Markdown export and
import (M6/Phase 2); `PermissionGate` policy loop (M5/M6); `SelectionService` state machine
and `DownloadManager`/verification pipeline (Wave 1B/M3); pairing/TLS/session issuance
(M6); memory embeddings/FTS5/retrieval product behavior (D-09/M5-07); benchmark/calibration
tables (Phase 2); attachments/download_job/device_hardware_profile (deferred).

---

## 5. Encryption and schema boundaries

### Required boundary statements

1. **D-07 / ADR-0011 remains Open/Proposed.** The WP-R2 `SQLite` schema is a **provisional,
   unfrozen, plaintext-at-rest baseline**. It adds no SQLCipher dependency or `sqlcipher`
   feature and makes no claim that the database is encrypted. No `StorageCipher` trait or
   implementation exists (planned/pending D-07/M7-01). Schema v1 is not frozen and **no real
   user data may be stored until D-07 is decided/ADR-0011 accepted**. The M1-05
   passphrase-encrypted backup/export archive protects only archive files with a
   user-supplied passphrase, is deliberately isolated from database at-rest encryption, does
   not decide D-07, and does not encrypt the live database, WAL or transient `VACUUM INTO`
   snapshot.
2. **D-15 remains Open.** No OS-keychain-unavailable fallback is implemented: no
   passphrase-wrapped host/data key, no file fallback and no explicit-unencrypted-mode UX.
   `KeyStorage::FileFallback` is a persisted label only, not an implementation. The backup
   archive passphrase is a per-archive secret, not a D-15 key-storage fallback.
3. **D-22 remains Open.** No host-key backup/escrow/rotation/certificate repair or
   fresh-host restore/recovery is implemented. Backups contain the full database snapshot
   (including sensitive memory and ephemeral tables inside ciphertext) but exclude private
   keys/data keys because those are not stored in `SQLite`; losing host keys or the archive
   passphrase is not recoverable by WP-R2.
4. **D-09 remains Open.** `memory_item` and the keyword `MemoryStore` are provisional
   storage primitives for the schema/export baseline; product memory scope/behavior remains
   gated (memory defaults off; no embeddings/FTS5; no D-09 resolution).
5. **Honest limitations:** no secure-erase guarantee (SQLite/WAL pages, filesystem
   journaling, SSD wear-levelling, OS backups/snapshots; T-48); provisional store does not
   protect against local unprivileged processes/same-user malware (T-40) or stolen disks
   without OS full-disk encryption (T-41); append-only triggers are application-integrity
   controls, not tamper-proof logging against a direct database writer; backup is a full DB
   snapshot inside ciphertext (includes sensitive memory/ephemeral tables; excludes keys);
   restore, rotation, key management and delete-all UI/confirmation remain M7-02 work.

### Sensitive-column inventory (all plaintext in provisional schema v1)

| Table | Plaintext storage |
|---|---|
| `model_identity` | Model metadata, artifact manifest paths/hashes, license metadata; `metadata_json` placeholder `{}` |
| `installation` | Display name, relative local model path, verification state/hash |
| `hardware_profile_cache` | Hardware profile JSON (host hardware facts/fingerprint) |
| `host_identity` | Host public key, key fingerprint, key-storage label (private key never stored) |
| `device` / `session` / `pairing_session` | Device names/public keys/scopes; session ids/metadata; pairing secret/short-code hashes (no cleartext secrets; pairing logic M6) |
| `assistant_profile` | Name, system instructions, role bindings, voice settings, tool policy JSON |
| `conversation` / `turn` / `message` | Title; error message/details and snapshot ids; message content JSON, reasoning text, tool ids/names |
| `memory_item` | Memory content, provenance ids, confidence, sensitivity classification |
| `permission_grant` | Tool/action, scope JSON, risk, timestamps |
| `tool_audit_log` / `audit_event` | Tool/action/scope, decision/outcome, bounded redacted summary; host actor/kind/identifier-only summary (append-only triggers) |
| `setting` | Validated key + JSON value (non-secret caller contract; secret-like key heuristic; 64 KiB cap) |
| `license_acceptance` | License id/name/url/revision, accepted actor/via/timestamp/hash |
| `selection_session` / `installation_estimate_snapshot` | Candidate/recommendation/estimate/preflight/install-plan JSON, hardware fingerprint, planned paths/display names |
| `idempotency_key` | Device/endpoint/key, request hash, bounded `response_json` (may contain user content), turn id |
| `metadata_cache` | Cached repository metadata JSON (public model metadata) |

D-07 must address all sensitive columns above (messages/reasoning, memory, instructions,
settings, audit summaries, idempotency responses, selection/plan snapshots, etc.) before
real user data is stored.

---

## 6. Documentation reconciliation

Corrected inaccurate or stale storage claims while keeping future requirements:

- `docs/ARCHITECTURE.md` — fixed port table rows (ConversationStore no longer claims
  idempotency; PermissionGate/ModelRegistry distinguish M1-04 persistence from M5/M6/Wave 1B
  behavior), added storage-method note, replaced Wave 1A note with accurate provisional
  storage/plaintext/`StorageCipher` status and M1-06 partial/M1 not complete.
- `docs/SYSTEM_COMPONENTS.md` — storage inventory note; `ExportBundle` now `veyra-core::export`
  (WP-R2); §8 rewritten into implemented (schema/repositories/export/archive), not
  implemented/planned (at-rest encryption/StorageCipher, restore/rotation/key recovery, host
  worker, CLI, policy/state machines), and boundary/status statements.
- `docs/STORAGE_DESIGN.md` — status/date; backups table; §3 provisional plaintext status;
  additive `verified_sha256`, turn error/usage columns, `selection_session.candidates_json`,
  `device_hardware_profile` not v1; `memory_item` status; FTS5 deferred pending D-07;
  Mutex concurrency baseline; §7 no `StorageCipher`/illustrative sketch and implemented
  archive baseline; §8 backup/export/delete details (full snapshot semantics, `local_path`
  omitted, license acceptances, sensitive-memory default, empty benchmark placeholder,
  exported exclusions, provenance `SET NULL`); §11 implemented test baseline and D-07-gated
  encryption tests.
- `docs/RUST_WORKSPACE_DESIGN.md` — status/date, tree and implementation note, SQLite
  Mutex baseline, dependency table (async-trait/serde/sha2/hex/getrandom/tempfile runtime/
  tokio tests/zeroize features; actual consumption of rusqlite/chacha20poly1305/argon2/
  zeroize/tempfile/getrandom; lockfile resolved), SQLCipher/StorageCipher absence.
- `docs/SECURITY_RESEARCH.md` — passphrase-encrypted archive Phase 1 baseline vs live DB
  plaintext until D-07.
- `docs/DATA_FLOW.md` — export fields/exclusions/default sensitive-memory behavior,
  backup full-snapshot semantics/limits, delete conversation provenance/audit behavior.
- `docs/status/CURRENT_STATUS.md` — Wave 1A state, reports, open decisions, and a Wave 1A
  verification table with exact WP-R2 commands/results; next steps updated.
- `docs/PHASE_1_BACKLOG.md` — top status and M1 status block (M1-04/M1-05 complete as
  provisional baseline, M1-06 partial, M1 NOT complete, schema unfrozen), M1 exit
  annotation, WP-R2 report link.
- `docs/agent-context.md` — resume snapshot, workspace bullet, authorization text and §5
  next action updated for WP-R2; M1/M2 not complete; schema unfrozen/plaintext; WP-R3
  recommendation.
- `AGENTS.md` — current phase paragraph and Status section updated with Wave 1A/WP-R1/WP-R2
  state, verification summary and gates.
- `docs/Home.md` — WP-R2 report link added.
- `docs/reviews/S-1_LLAMACPP_SIDECAR_SPIKE.md`, `S-2_DEVICE_PAIRING_TLS_SPIKE.md`,
  `S-3_ENCRYPTION_SPIKE.md` — broken links to nonexistent M1/M2 completion reports pointed
  at existing WP-R1/WP-R2 reports; S-3's "isolated `StorageCipher` boundary" claim corrected
  to provisional plaintext baseline with planned boundary.
- `docs/adr/ADR-0011-encryption-at-rest.md` — **not edited** (Proposed ADR; D-07 open). Its
  consequence line saying backups/exports are encrypted "in Phase 2" conflicts with the
  Phase 1 M1-05 baseline; flagged here for the owner/architect to reconcile when accepting
  ADR-0011.
- Historical `docs/reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md` and
  `docs/reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md` were left unchanged as historical
  records.

---

## 7. Subagent execution manifest

All subagents ran read-only; the primary agent owned implementation, fixes, integration,
documentation and verification. Actual execution was verified via the background agent
results (completed status and full reports returned). Requests were role-specific review
prompts executed on distinct Command Code background agents (general runner); none modified
files or launched further subagents.

| ID | Assignment | Requested role/prompt | Agent ID | Status | Outcome |
|---|---|---|---|---|---|
| C1 | Pre-implementation architecture review | architect | `bg-2-94b54c9a` | completed | Approved scope with refinements: no `StorageCipher` code; schema tables + round-trip columns; minimal repositories; no FTS5; single Mutex baseline documented; `ExportBundle` in core; passphrase archive; docs reconciliation list |
| C2 | Pre-implementation security review | security-reviewer | `bg-3-c4625681` | completed | Conditionally acceptable; findings F-01…F-22 covering plaintext/decision boundaries, archive crypto, export exclusions, schema FK/triggers, turn guards, bounds, redaction, migrations, dependencies, honest limits |
| D1 | Post-implementation code review | code-reviewer | `bg-4-6d719fb1` | completed | No blocking issue; Medium F1–F5 and Low F6–F16 reported; all Medium + actionable Low fixed and tested (see §8) |
| D2 | Post-implementation security review | security-reviewer | `bg-5-3b8b9a6f` | completed | Conditional PASS; no High crypto/framing defect; Medium 01–03 and Low 04–12 reported; blockers (bounds, tool-audit API, turn integrity, tests/docs) addressed (see §8) |

---

## 8. Independent security review

### Pre-implementation security review (C2) — key findings adopted

- **F-01/F-02:** Deferred `StorageCipher` entirely (no fake trait/no-op encryption); no
  SQLCipher dependency/feature; crate docs/system docs name the provisional plaintext store
  explicitly and state no real user data until D-07.
- **F-03/F-04/F-05:** Fixed versioned archive header with allowlisted KDF profile id (no
  arbitrary KDF params), header validated before KDF allocation, header+domain AAD, 256 MiB
  plaintext cap and exact total-length check, manifest inside ciphertext with payload
  size/SHA-256 verification, `getrandom` salt/nonce, zeroized passphrase/derived key,
  uniform decrypt error, private `tempfile` staging dir with RAII cleanup, `create_new`
  0600 destination, no plaintext backup public API.
- **F-06/F-07/F-08:** Export avoids `Installation.local_path`, minimizes `host_info`,
  includes `license_acceptances`, excludes sensitive memory by default with explicit
  opt-in, and provides encrypted export path; JSON caller-warning documented.
- **F-10/F-11/F-12:** Explicit FK actions (`ON DELETE CASCADE/SET NULL`), audit tables
  survive conversation delete, append-only triggers block UPDATE/DELETE/`INSERT OR REPLACE`/
  `ON CONFLICT DO UPDATE`, turn/message sequence and ownership guards with transaction
  rollback.
- **F-13–F-17:** Settings validation/caps, parameterized SQL, redacted error mapping,
  migration refusal ordering/checksums, dependency shape/lockfile; cargo-deny unavailability
  reported rather than skipped silently.

### Post-implementation code review (D1) and security review (D2) resolutions

| Finding | Severity | Resolution |
|---|---|---|
| D1 F1 — profile bindings not checked for existence/role/verified state | Medium | `upsert_profile` now validates each binding against installation+identity (`llm`/`embedding`/`stt`/`tts` role match and `verified` state); tests cover wrong role, missing binding, valid STT binding; removal still leaves binding unchanged/blocked |
| D1 F2 / D2 04 — non-finite memory confidence poisons reads | Medium/Low | `remember` rejects non-finite or out-of-`0..=1` confidence with Validation; tests for NaN/Infinity/1.5 |
| D1 F3 / D2 03 — `upsert_turn` seq/conversation integrity | Medium | Existing-update path checks conversation ownership, treats turn seq as immutable (seq 0 keeps stored), new turns require seq 0 or exactly next shared sequence; tests for seq reset, seq change, wrong conversation, skipped/explicit next seq |
| D1 F4 / D2 01 — unbounded archive reads before size cap | Medium | `verify_encrypted_backup` checks metadata length and reads through a bounded `take(MAX+1)` reader; backup creation checks snapshot metadata size before reading; test rejects a sparse 300 MiB file before reading |
| D1 F5 — duplicate license acceptance blocked re-registration | Medium | `register` treats an identical existing finalized acceptance as satisfied (skip insert, no conflict), deduplicating per `(identity_id, revision, license_id, actor)`; test re-registers with same acceptance and rolls back a failed registration's new acceptance |
| D1 F6 — export not in one read transaction; manifest second lock | Low | `export_bundle` and `create_encrypted_export` use one deferred read transaction for bundle + manifest inputs |
| D1 F7 — hidden 1000-row caps | Low | Documented safety caps in code/§11; `list_conversations` keeps `None` unbounded for export while explicit limits are capped 1000 |
| D1 F8 — install plan overwrite | Low | `save_install_plan` is write-once (`WHERE install_plan_json IS NULL`), returning Conflict on a second confirmation; test added |
| D1 F9 — idempotency expiry used entry timestamp | Low | Expiry check uses injected clock now; rejects `expires_at <= created_at`; unit test covers expired replacement and validation |
| D1 F10 / D2 09 — setting markers false positives / audit actor shape | Low | Segment/compound secret-marker matching (allows `model.tokenizer_path`, rejects `token`/`secret`/`password`/`passphrase`/`bearer`/`api_key`/`private_key` etc.); audit actor must be `local_admin` or a `DeviceId`; tests added; settings remain caller-contract non-secret only |
| D1 F11 / D2 — audit list limit 0 | Low | `list_audit_events(0)` returns empty; tool audit list likewise 0..=1000 |
| D1 F12 — schema defense nits | Low | Dropped redundant `idx_turn_conversation`; added CHECKs on enum-like columns; `device_sync_state` FKs cascade; `metadata_json` placeholder documented as limitation |
| D1 F13 / D2 05 — empty `schema_migrations`/view-only/trigger-only foreign DB | Low | Refusal counts tables/views/triggers and rejects stray foreign objects when migrations are empty; tests for view-only and stray foreign DBs |
| D1 F14 / D2 11 — plaintext buffers not zeroized | Low | `Zeroizing` wrapped around archive plaintext, snapshot bytes, decrypted plaintext/payload in verify/export; temporary snapshot removal remains best-effort (no secure erase) |
| D1 F15 — export archive version gate | Low | `decrypt_export_archive` rejects `export_version != EXPORT_VERSION` with `Unsupported`; unit test added |
| D2 02 — no typed bounded `tool_audit_log` API | Medium | Added `ToolAuditEntry`/`ToolAuditRecord`, decision/outcome allowlists, 64 KiB summary cap, `append_tool_audit_entry`/`list_tool_audit_entries`; tests for bounds and survival after conversation deletion |
| D2 06 — redaction not asserted in tests | Low | Tests assert malformed stored JSON error excludes content canary, wrong passphrase errors exclude passphrase canary, tampered archive error equals generic error, missing-path error excludes path canary, archive bytes exclude plaintext/SQLite-header/passphrase canaries |
| D2 08 — crate-level backup/trigger caveats | Low | Backup module docs state full-DB snapshot sensitivity and best-effort temp cleanup; operations docs + SQL comment state triggers are not tamper-proof against direct database writers |
| D2 10 — exported model artifact paths unvalidated | Low | `register` validates primary/artifact-manifest paths as relative without traversal (`validate_relative_path`) before insertion |
| D2 12 / D1 F7/F12 — remaining unbounded fields, placeholder metadata, read caps | Low | Documented as caller/host responsibilities and known limitations (§11); not invented requirements |

Residual recognized limitations (not defects for this baseline) are listed in §11. No High
finding or blocker remained after these fixes.

---

## 9. Unit and integration test results

Environment: Linux x86_64 (Ubuntu 26.04.1), Rust 1.95.0 pinned MSRV (`rust-toolchain.toml`);
`cargo-deny` unavailable locally.

| Command | Actual result |
|---|---|
| `cargo fmt --all -- --check` | Passed (exit 0) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed (exit 0, 0 warnings) |
| `cargo test --workspace --locked` | **Passed — 193 passed, 0 failed** |
| `cargo test --workspace --locked --no-default-features` | **Passed — 193 passed, 0 failed** |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | Passed (exit 0) |
| `cargo deny check` | **Not run — unavailable** (`error: no such command: deny`; no cargo-deny binary in `/tmp/opencode` paths) |
| Architecture guard tests | Included and passing (14 tests in `crates/veyra-core/tests/architecture.rs`) |

Test breakdown (193 total):
- `veyra-core`: 52 unit tests (incl. export bundle round-trip) + 14 architecture guard = 66.
- `veyra-protocol`: 14 unit + 7 golden = 21.
- `veyra-platform`: 25 unit + 5 integration = 30.
- `veyra-inference`: 6 contract_suite + 6 mock_backend + 7 runtime_manager = 19.
- `veyra-storage`: **57** = 19 unit (11→19: migration rollback/clock + non-contiguous/unknown +
  empty-migrations foreign objects; backup roundtrip/tamper/header-KDF/manifest/checksum/
  salt-nonce/size/snapshot + export version; operations revoke/purge/host/idempotency +
  expired replacement) + 38 integration: `conversations.rs` 8 (contract for memory/file,
  persistence, soft-delete filter, turn sequence/conversation integrity, failed-insert
  rollback, concurrent appends, stored-JSON redaction), `export_backup.rs` 6 (export
  contents/exclusions, encrypted export, encrypted backup, delete cascades, oversized sparse
  archive rejection, IO path redaction), `memory_store.rs` 3, `migrations.rs` 12 (schema
  exact table set/no virtual tables, pragmas/FK, v0 variants, reopen, checksum, newer schema,
  unknown DB, triggers, view/stray DB, tool-audit upsert), `models_profiles.rs` 3,
  `operations.rs` 5, `selection_store.rs` 1.

Coverage highlights: repository contracts, sequence monotonicity/rollback/concurrency,
transaction rollback, migration from v0 and all refusal paths, idempotency replay/conflict/
TTL/persistence, export round-trip and exclusions, sensitive-memory opt-in, delete cascades,
encrypted archive round-trip/tamper/wrong-passphrase/passphrase-canary/plaintext-canary/
full-snapshot content/0600 mode/bounded read, profile voice defaults/binding roles/removal
blocked state, verification states, selection/plan/estimate/hardware cache round-trips,
settings/audit/tool-audit/cache bounds, device revoke cascade, pairing purge.

---

## 10. Remaining open decisions

Unchanged (no owner decision was approved or altered by WP-R2):

- **D-07 / ADR-0011 (Proposed):** encryption at rest (SQLCipher vs application-level AEAD).
  **Blocks M1-04 schema v1 freeze, real user data storage, Wave 1B/M3 and M7.** S-3 evidence
  exists with a conditional recommendation; owner decision outstanding. SQLCipher license
  exception and cross-platform evidence also outstanding if Option A is chosen.
- **D-15:** headless secure-storage fallback UX. **Blocks M1-06 completion and M6-02.**
- **D-22:** host key recovery/rotation/cert repair and fresh-host restore semantics. Needed
  at S-2/M6/M7; backup restore/rotation remain unimplemented.
- **D-09:** memory scope per phase. Blocks M5-07/product memory behavior; WP-R2 implemented
  only provisional schema/repository primitives.
- Also open as before: D-04 (runtime packaging), D-05 (ADR-0009 after S-1), D-06 (transport/
  pairing after S-2), D-17/D-18/D-20 (selection/estimation policy), D-21 (local-admin auth),
  D-08/D-10/D-12/D-13/D-14/D-16/D-19/D-24 (Phase 2/3/future gates).

---

## 11. Known limitations

- **Plaintext at rest; schema unfrozen.** No encryption-at-rest, no `StorageCipher`, no
  SQLCipher feature/dependency; no real user data may be stored until D-07; column names,
  constraints/indexes may change before freeze.
- **Backups:** single-shot 256 MiB plaintext cap (no chunked streaming); a full database
  snapshot (includes sensitive memory/ephemeral tables inside ciphertext; excludes keys) is
  briefly written to a private temporary staging dir and removed best-effort (no secure
  erase guarantee); restore, scheduled rotation and key recovery (D-22) are not implemented;
  backup creation reads the whole snapshot into memory (bounded by the 256 MiB cap);
  transient/write-to-disk plaintext snapshot exposure remains a T-40/T-41/T-48 risk until
  D-07 and M7-02.
- **Export:** storage layer returns JSON string/bytes; file output, permissions, warnings,
  JSONL/Markdown derivation, CLI/admin commands and import (Phase 2+) are host/CLI work.
  Soft-deleted conversations are excluded; sensitive memory excluded only from default
  exports (still returned by `MemoryStore::list`/`retrieve`); no derived-memory deletion
  option (conversation delete clears provenance via `SET NULL` and keeps memory);
  `benchmark_results` always empty in schema v1; audit/tool-audit/idempotency/cache rows are
  not exported.
- **Repository boundaries:** selection state-machine transitions/preflight/download/
  verification logic, permission-gate policy, pairing/session issuance and device
  authorization remain M3/M5/M6 work; storage exposes persistence primitives only
  (`selection_session`, write-once `install_plan`, estimate snapshots, tools audit tables,
  devices/grants/sessions tables). `session`/`pairing_session`/`device_sync_state` have no
  dedicated repository API beyond device revoke/pairing purge.
- **Bounds and validation:** explicit list/retrieve limits capped at 1000 rows
  (`list_conversations` with `None` is unbounded for export); message content/title,
  profile instructions, selection/hardware JSON and scope JSON have no storage-level byte
  caps (caller/host request limits remain M6 responsibility); settings keys use a segment/
  compound secret-marker heuristic (not an allowlist) and values are caller-contract
  non-secret; error mapping collapses SQLite constraint violations to `Conflict` after
  repository pre-validation; `model_identity.metadata_json` is a `{}` placeholder; artifact
  paths are validated relative/no-traversal but content normalization is M3 work.
- **Concurrency/performance:** single `std::sync::Mutex<Connection>` baseline with
  synchronous SQLite calls inside async trait methods (guard never held across `.await`);
  host blocking worker/read pool deferred to M6. Debug-build Argon2id tests (64 MiB/t3/p1)
  dominate storage test time (~15–20 s for crypto suites); release performance was measured
  in S-3 (~166 ms KDF).
- **Verification gaps:** cargo-deny not run locally; Windows/macOS execution not performed
  (Linux-only evidence; remains M7); no restore/import tests (not implemented); temporary
  staging-dir cleanup is covered by RAII/code review rather than a concurrency-safe
  filesystem assertion.
- **Documentation:** ADR-0011 (Proposed) still says backups/exports encrypted "in Phase 2"
  while the Phase 1 M1-05 baseline exists; flag for owner/architect when accepting ADR-0011.

---

## 12. Git commit information

- Branch `main`; local repository (ahead of `origin/main`); no push performed (GitHub
  credentials unavailable).
- Base commit `aa8b489` (`feat(m2): complete M2-01 inference runtime abstraction (WP-R1)`),
  preserving prior history `8ffe06c` (M0), `30bcd2d` (M0 closure docs), `c1ebbbf`
  (preserved interrupted M1 foundation). No reset, clean or history rewrite.
- WP-R2 commit (the commit containing this report) — conventional message:
  `feat(m1): complete M1-04/M1-05 provisional storage baseline (WP-R2)`
  - `crates/veyra-storage/` (`Cargo.toml`, `src/**`, `tests/**`)
  - `crates/veyra-core/src/export.rs`, `crates/veyra-core/src/lib.rs`
  - root `Cargo.toml`, `Cargo.lock`
  - documentation reconciliation: `docs/ARCHITECTURE.md`, `docs/SYSTEM_COMPONENTS.md`,
    `docs/STORAGE_DESIGN.md`, `docs/RUST_WORKSPACE_DESIGN.md`,
    `docs/SECURITY_RESEARCH.md`, `docs/DATA_FLOW.md`, `docs/status/CURRENT_STATUS.md`,
    `docs/PHASE_1_BACKLOG.md`, `docs/agent-context.md`, `AGENTS.md`, `docs/Home.md`,
    `docs/reviews/S-1_LLAMACPP_SIDECAR_SPIKE.md`,
    `docs/reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md`,
    `docs/reviews/S-3_ENCRYPTION_SPIKE.md`, and this report.
  - Excludes `.commandcode/` (untracked Command Code local state, intentionally uncommitted)
    and gitignored build/graph outputs.
  - The commit hash is recorded in `git log`/the session checkpoint (a report cannot embed
    its own commit hash without rewriting history).
- After the WP-R2 commit the working tree is clean except `.commandcode/`; HEAD compiles and
  passes 193 tests (default and `--no-default-features`).

---

## 13. Graphify and Obsidian synchronization

- **Obsidian:** this repository is the canonical `docs/` Obsidian vault (`.obsidian/app.json`
  present with `docs/` as the note folder; navigation in `docs/Home.md`). WP-R2 updated the
  vault in place: added this report, updated `docs/Home.md` (WP-R2 link), status/backlog/
  agent-context/AGENTS and all reconciled canonical notes; no duplicate note was created.
  **Environment note:** the Obsidian MCP bridge (via the Command Code codemode bridge)
  returned an environment error (`ENOENT .../emscripten-module.wasm`) during this session, so
  Obsidian MCP read/search could not be executed; vault synchronization was verified directly
  against the vault files in this repository. Retry MCP access once the extension environment
  is repaired.
- **Graphify:** `graphify update .` succeeded after the WP-R2 implementation, tests,
  documentation reconciliation, this report and this section: **2,981 nodes / 7,286 edges /
  174 communities** (Graphify warned that `tree_sitter_sql` is not installed, so the SQL
  migration file contributes no extracted symbols; it remains indexed as a file). Generated
  output stays in gitignored `graphify-out/` and was not hand-edited or copied into `docs/`.
  A WP-R2 milestone result was saved locally with `graphify save-result` to
  `graphify-out/memory/query_20261225_155648_0255e2f1_wp_r2_m1_04_m1_05_storage_baseline_status_and_cons.md`.
  The Graphify MCP `remember` call through the codemode bridge was blocked by the same
  environment WASM error; local Graphify memory was saved instead. Final stats are recorded
  in the session checkpoint.

---

## 14. Next recommended work package

**WP-R3 (not started; requires a separate authorized prompt): complete the S-2 spike
evidence** — execute the pairing/TLS/local-admin test vectors and produce the missing
go/no-go evidence for D-06/D-21/D-22 (research-only; must not implement M6 pairing or
decide owner decisions). Alternative: an owner decision brief for **D-07 (encryption at
rest)** and **D-15 (headless secure-storage fallback)**, which currently block schema v1
freeze/real user data and M1-06 completion respectively. Do not start Wave 1B/M3, M4, M6,
M7 or WP-R3 automatically.

---

### Final verdict

**WP-R2 COMPLETE** — P1-M1-04 and P1-M1-05 are complete as a provisional, unfrozen,
plaintext-at-rest storage foundation with passphrase-encrypted backup/export archive and
documentation reconciliation. **M1 is NOT complete** (M1-06 partial; D-15 open; schema v1
not frozen; D-07 open; no real user data). **M2 remains NOT complete.**
