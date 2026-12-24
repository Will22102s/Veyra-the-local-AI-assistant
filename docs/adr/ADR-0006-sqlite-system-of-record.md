# ADR-0006 — SQLite as the Host System of Record

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect
- **Related:** [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [DATA_FLOW.md](../DATA_FLOW.md)

## Context

The host needs durable local storage for conversations, turns, messages, profiles, memory,
model identities/installations, devices, permission grants, audit entries, settings and
benchmark results. It must work on Windows, Linux and macOS (and later mobile if hosting),
with backups, migrations and export, without adding a server dependency.

## Decision

Use **embedded SQLite via `rusqlite` (bundled SQLite)** as the single system of record on the
host:

- WAL mode, foreign keys, busy timeout.
- One writer connection/task with a bounded command channel; pooled read connections; no
  network or model calls inside transactions.
- Forward-only, versioned, transactional migrations with checksum tracking; tests from every
  released schema; refuse newer schema.
- Model weight files live in the model store (content-addressed files), not in SQLite.
- Secrets/keys live in OS secure storage, not in SQLite.
- At-rest encryption is isolated behind a `StorageCipher` abstraction and decided separately
  (ADR-0011 / D-07).
- Backup via SQLite backup API / `VACUUM INTO`; export in open JSON/JSONL; explicit delete
  cascades with documented limits.

## Alternatives considered

- PostgreSQL/MySQL server — rejected: extra service, ops burden, not local-first.
- Embedded KV stores (sled/redb/RocksDB) — rejected: weaker relational query/migration/
  tooling story; sled maintenance concerns.
- JSON files — rejected: no transactions, corruption risk, poor querying.
- In-memory only — rejected: violates persistence requirement.

## Consequences

- Positive: ACID, mature tooling, FTS5, single file, cross-platform, simple backups.
- Negative: single-writer concurrency; encryption requires SQLCipher or app-level AEAD
  (D-07); mobile hosting would need platform-specific SQLite bundling later.
- Schema changes require migrations and tests.

## Compliance

No raw SQL string concatenation with untrusted input. All schema changes ship with a
migration, a test from each prior schema and an update to STORAGE_DESIGN.md.
