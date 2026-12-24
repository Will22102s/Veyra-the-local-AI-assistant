# ADR-0011 — Encryption at Rest

- **Status:** Proposed — open between SQLCipher and application-level AEAD; decided by spike S-3 (D-07)
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect + project owner
- **Related:** [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md)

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
if unavailable, a passphrase-wrapped key (Argon2id) or explicit documented unencrypted mode
with warning (D-15).

## Proposed decision (pending spike S-3)

Do not choose yet. Phase 1 isolates a `StorageCipher` boundary so repositories are unaffected
by the choice. Spike S-3 evaluates A, B and C on Windows, Linux and macOS for build
complexity, performance, migration/backup/restore, key recovery and FTS/memory retrieval
impact; then this ADR is accepted with the chosen option. Development in Phase 1 uses
non-sensitive data until then.

Initial leaning: **Option A or C** if cross-platform builds are manageable, because full-DB
encryption protects FTS, embeddings and metadata consistently; otherwise **Option B** with
sensitive-field encryption and documented search limitations.

## Consequences

- Phase 1 cannot ship real user data storage until this ADR is accepted.
- SQLCipher adds an attribution obligation and a native build dependency; AEAD adds
  application complexity and weakens searchable encryption.
- Backups/exports must be encrypted with a user passphrase in Phase 2 regardless of option.

## Compliance

Tests: protected data is not present as plaintext in the database file; wrong key fails
cleanly; key rotation preserves data; export excludes keys and tokens. Decision recorded here
and in OPEN_DECISIONS D-07 before storage of real user data.
