//! Provisional `SQLite` connection management (`M1-04`).
//!
//! **Provisional plaintext store:** database at-rest encryption is **not** implemented.
//! D-07 is conditionally approved (Option A `SQLCipher` direction, 2026-12-25) but **NOT
//! closed**, ADR-0011 remains Proposed, schema v1 is provisional and unfrozen, and no real
//! user data may be stored until D-07 conditions are closed and ADR-0011 is accepted. The
//! passphrase-encrypted backup/export archive in [`crate::backup`] protects only archive
//! files and is independent of database at-rest encryption.
//!
//! Concurrency baseline: a single `std::sync::Mutex`-guarded `rusqlite::Connection`.
//! Synchronous helpers perform all SQL and the guard is never held across an `.await`;
//! the host (M6) owns any blocking worker or read pool.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rusqlite::Connection;
use veyra_core::error::VeyraError;
use veyra_core::ports::{Clock, IdGenerator};

use crate::error::map_sqlite;
use crate::migrations::apply_migrations;

/// Provisional, unfrozen `SQLite` storage baseline.
///
/// This type is **not** an encrypted store (D-07 conditionally approved but not closed;
/// schema v1 unfrozen). Repositories use `std::sync::Mutex`-serialized synchronous
/// `SQLite` calls and never hold the connection lock across an `.await`.
pub struct SqliteStorage {
    pub(crate) conn: Mutex<Connection>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) ids: Arc<dyn IdGenerator>,
}

impl SqliteStorage {
    /// Opens (or creates) a database file at `path`, validates/applies the provisional
    /// schema and configures connection pragmas (`foreign_keys=ON`, WAL, `busy_timeout`,
    /// `synchronous=NORMAL`).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the file is not a `SQLite` database, is newer
    /// than this binary, has an unrecognized non-empty schema, has a migration checksum
    /// mismatch, or fails to open/migrate.
    pub fn open(
        path: impl AsRef<Path>,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
    ) -> Result<Self, VeyraError> {
        let mut conn =
            Connection::open(path).map_err(|error| map_sqlite(&error, "open database"))?;
        configure_and_migrate(&mut conn, clock.as_ref())?;
        Ok(Self {
            conn: Mutex::new(conn),
            clock,
            ids,
        })
    }

    /// Opens a fresh in-memory database with the same provisional schema and pragmas.
    ///
    /// In-memory databases cannot use WAL; journal mode remains `memory`. Intended for
    /// tests and short-lived development use.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the database cannot be opened or migrated.
    pub fn open_in_memory(
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
    ) -> Result<Self, VeyraError> {
        let mut conn = Connection::open_in_memory()
            .map_err(|error| map_sqlite(&error, "open in-memory database"))?;
        configure_and_migrate(&mut conn, clock.as_ref())?;
        Ok(Self {
            conn: Mutex::new(conn),
            clock,
            ids,
        })
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn new_uuid(&self) -> String {
        self.ids.next_uuid_v7()
    }

    pub(crate) fn schema_version(conn: &Connection) -> Result<u32, VeyraError> {
        let version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|error| map_sqlite(&error, "read schema version"))?;
        u32::try_from(version).map_err(|_| VeyraError::Storage("invalid schema version".to_owned()))
    }

    pub(crate) fn require_changed(changed: usize, what: &'static str) -> Result<(), VeyraError> {
        if changed == 0 {
            Err(VeyraError::NotFound(what.to_owned()))
        } else {
            Ok(())
        }
    }
}

fn configure_and_migrate(conn: &mut Connection, clock: &dyn Clock) -> Result<(), VeyraError> {
    conn.busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|error| map_sqlite(&error, "configure busy timeout"))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|error| map_sqlite(&error, "configure foreign keys"))?;
    // Validate/apply migrations before changing the persisted journal mode so a refused
    // (newer or unknown) database is not mutated.
    apply_migrations(conn, clock)?;
    let journal_mode: String = conn
        .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
        .map_err(|error| map_sqlite(&error, "configure journal mode"))?;
    if journal_mode != "wal" && journal_mode != "memory" {
        return Err(VeyraError::Storage(
            "unable to enable WAL journal mode".to_owned(),
        ));
    }
    conn.execute_batch("PRAGMA synchronous = NORMAL;")
        .map_err(|error| map_sqlite(&error, "configure synchronous"))?;
    Ok(())
}
