//! `SQLite` system of record, migrations, repositories, export and encrypted archive
//! baseline (`M1-04` / `M1-05`).
//!
//! **Provisional plaintext store — not encrypted at rest.** Database at-rest encryption is
//! **not** implemented; D-07 is conditionally approved (Option A `SQLCipher` direction,
//! 2026-12-25) but **NOT closed**, ADR-0011 remains Proposed, and schema v1 is provisional
//! and unfrozen. No real user data may be stored until D-07 conditions are closed and
//! ADR-0011 is accepted. No `SQLCipher` dependency or `sqlcipher` feature exists, and no
//! `StorageCipher` implementation is provided (the boundary is planned/pending D-07
//! closure / M7-01).
//!
//! The passphrase-encrypted backup/export archive protects only archive files with a
//! user-supplied passphrase and is deliberately isolated from database at-rest encryption.
//! Restore, scheduled rotation and key recovery/escrow (D-22) are not implemented.
//!
//! Concurrency baseline: a single `std::sync::Mutex`-guarded `rusqlite::Connection` with
//! synchronous SQL helpers; the lock is never held across an `.await`. The host (M6) owns
//! any blocking worker or read pool.

mod backup;
mod conversations;
mod error;
mod export;
mod json;
mod memory_store;
mod migrations;
mod models;
mod operations;
mod row;
mod selection_store;
mod storage;

pub use backup::{ArchiveManifest, ArchiveModelIdentity, verify_encrypted_backup};
pub use export::{ExportOptions, decrypt_export_archive};
pub use operations::{
    AUDIT_EVENT_KINDS, AuditEventRecord, DeviceRecord, HostIdentityRecord, IdempotencyOutcome,
    IdempotencyRecord, KeyStorage, TOOL_AUDIT_DECISIONS, TOOL_AUDIT_OUTCOMES, ToolAuditEntry,
    ToolAuditRecord,
};
pub use storage::SqliteStorage;
