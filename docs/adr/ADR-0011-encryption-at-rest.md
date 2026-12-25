# ADR-0011 — Encryption at Rest

- **Status:** **Proposed — owner conditionally approved the Option A (SQLCipher) direction on 2026-12-25 (D-07, subject to mandatory conditions); NOT Accepted; licensing/technical conditions outstanding**
- **Date:** 2026-12-24 (conditional owner direction recorded 2026-12-25)
- **Deciders:** Phase 0 architect + project owner
- **Related:** [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [S-3 encryption spike](../reviews/S-3_ENCRYPTION_SPIKE.md), [SECURITY_OWNER_DECISION_BRIEF.md](../reviews/SECURITY_OWNER_DECISION_BRIEF.md), [SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md), [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)

## Context

Conversations, memory, tool payloads and settings are sensitive. The brief requires
investigating encryption at rest. SQLite has no built-in encryption. Two realistic options:

- **A. SQLCipher Community Edition** (`bundled-sqlcipher` via `rusqlite`): full-database
  encryption including FTS and WAL; BSD-style license with attribution required in an
  accessible app location; builds against OpenSSL (cross-platform build/cross-compile cost).
- **B. Application-level AEAD** (XChaCha20-Poly1305 via RustCrypto): encrypt sensitive fields
  with a per-host data key; no native dependency; encrypted fields cannot be searched/indexed
  and vectors/metadata may leak.
- **C. Hybrid:** SQLCipher where available plus AEAD for the most sensitive blobs as fallback.

A per-host random 256-bit data key is required in all options, stored in OS secure storage;
if unavailable, D-15 (approved by the owner 2026-12-25, superseding the open options above)
requires a versioned Argon2id + XChaCha20-Poly1305 passphrase-wrapped key in an owner-only
file outside the database (production fails closed; plaintext is not an ordinary production
fallback; any development-only unencrypted mode must be explicitly configured and clearly
separated from production builds; pairing secrets remain memory-only).

## Owner conditional direction (2026-12-25 — recorded; ADR NOT accepted)

The project owner **conditionally approved** the Option A direction for D-07, subject to
mandatory conditions. This is a recorded conditional direction, **not acceptance of this
ADR**:

- **SQLCipher Community Edition** using `rusqlite`'s `bundled-sqlcipher` integration.
- **XChaCha20-Poly1305** for future retained audio and attachments.
- The existing `VYRARCH1` passphrase-encrypted backup/export archive remains **separate** from
  database encryption.
- **Mandatory conditions:** (1) verify exact SQLCipher and `sqlcipher-src` dependency
  licensing; (2) inventory bundled components and individual licenses; (3) include required
  copyright notices, complete license text, conditions and disclaimers; (4) record additional
  dependency notices; (5) establish a narrowly scoped `cargo-deny` licensing policy; (6) pin
  the selected dependency version; (7) complete key-check and cryptographic hardening design;
  (8) resolve D-15 and D-22 before real user data is stored; (9) preserve Windows/macOS build
  verification and M7 native evidence requirements.
- Licensing must not be treated as compliant merely because a copyright line was added. Any
  unresolved licensing conflict is reported for owner review; do not silently switch to
  Option B.
- **Related owner decisions recorded 2026-12-25:** D-15 approved (OS secure storage primary;
  versioned Argon2id + XChaCha20-Poly1305 passphrase-wrapped fallback in owner-only file
  outside the DB; production fails closed; plaintext is not an ordinary production fallback;
  dev-only unencrypted mode must be explicit and separated from production builds) and D-22
  approved (no central escrow/backdoor; host key mismatch fails closed; explicit local-admin
  reset creates new key/HostId/SPKI, revokes prior paired devices and requires re-pairing;
  optional user-controlled encrypted identity backup is a future capability; keep data,
  host-identity, device-identity and backup keys separate; distinguish data restoration from
  host identity restoration).
- **Licensing verification recorded (2026-12-25):** candidate chain `rusqlite 0.44.0` →
  `libsqlite3-sys 0.41.0` → `sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`
  (pinned `=421.0.0` by `libsqlite3-sys`; SQLCipher 4.21.0, SQLite 3.54.1, LibTomCrypt
  1.18.2); package license expression `MIT AND BSD-3-Clause AND blessing AND WTFPL`.
  Verbatim notices/texts are in [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) and
  `licenses/`; `deny.toml` has a version-scoped `sqlcipher-src =421.0.0` exception for
  `blessing` and `WTFPL` only. **Still outstanding:** key-check/hardening design; actual
  dependency activation/lockfile pin; local `cargo-deny` verification (tool unavailable
  locally; CI required); Windows/macOS builds and M7-06 native evidence. D-15/D-22 decisions
  are resolved but their implementation remains pending. Schema v1 remains **unfrozen** and
  the live database remains plaintext at rest; no encryption implementation is authorized by
  this record.

## Original proposed decision (2026-12-24 — historical, preserved)

> Preserved from the Phase 0 baseline. Spike S-3 is now complete and the 2026-12-25
> conditional owner direction above supersedes the "do not choose yet" posture while leaving
> this ADR Proposed and unaccepted.

Do not choose yet. Phase 1 isolates a `StorageCipher` boundary so repositories are unaffected
by the choice. Spike S-3 evaluates A, B and C on Windows, Linux and macOS for build
complexity, performance, migration/backup/restore, key recovery and FTS/memory retrieval
impact; then this ADR is accepted with the chosen option. Development in Phase 1 uses
non-sensitive data until then.

Initial leaning: **Option A or C** if cross-platform builds are manageable, because full-DB
encryption protects FTS, embeddings and metadata consistently; otherwise **Option B** with
sensitive-field encryption and documented search limitations.

## Consequences

- Phase 1 cannot ship real user data storage until this ADR is accepted. The 2026-12-25
  conditional owner direction does not accept this ADR; mandatory conditions remain
  outstanding and **schema v1 is not frozen**.
- SQLCipher adds attribution/notice obligations (SQLCipher BSD-3-Clause, SQLite public
  domain/blessing, LibTomCrypt dual public-domain/WTFPL, `sqlcipher-src` wrapper MIT, and
  provider-specific OpenSSL/CommonCrypto handling) and a native build dependency. The
  third-party repackaging crate `sqlcipher-src` is pinned to `=421.0.0` by
  `libsqlite3-sys 0.41.0`; `sqlcipher-src 422.0.0` (SQLCipher 4.22.0/SQLite 3.55.0) exists
  but is not selected and would require a re-audit. AEAD adds application complexity and
  weakens searchable encryption.
- Backups/exports are encrypted with a user passphrase from Phase 1 onward (the `VYRARCH1`
  v1 archive baseline is implemented, WP-R2) and remain isolated from database at-rest
  encryption. Fresh-host data-key recovery/restore semantics are governed by D-22 (approved
  2026-12-25; implementation pending in M7-02).
- D-15 and D-22 implementation remains gated: OS secure storage and passphrase-wrapped key
  fallback (M1-06/M6-02), host reset/revocation/re-pair and separation of data, host,
  device and backup keys (M6/M7), and key-check/hardening design before activation.

## Compliance

Tests: protected data is not present as plaintext in the database file; wrong key fails
cleanly and is distinguishable via key-check metadata; key rotation preserves data; export
excludes keys and tokens. The M7-01/M7-02 implementation must add encryption/wrong-key/
rotation/backup/restore and file-level retained-audio/attachment encryption tests, verify
key-check and hardening behavior, include the complete third-party notices in binary
distributions, and record real Windows/macOS evidence. Decision status and mandatory
conditions are recorded in [OPEN_DECISIONS.md](../OPEN_DECISIONS.md) D-07 and
[SECURITY_DECISIONS_APPROVAL_RECORD.md](../reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)
before storage of real user data.
