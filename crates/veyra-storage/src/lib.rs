//! `SQLite` system of record, migrations, repositories, backup, export and deletion.
//!
//! M0 skeleton only. Schema v1, migrations and repository contracts are implemented in
//! M1-04/M1-05. Schema v1 must not be frozen before spike S-3 and D-07 are resolved.
//! Encryption at rest (`sqlcipher` or AEAD) is gated by ADR-0011/D-07.
