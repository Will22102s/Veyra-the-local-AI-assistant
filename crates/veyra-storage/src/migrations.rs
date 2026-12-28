//! Forward-only embedded migrations and checksum validation.
//!
//! Schema v1 is **provisional and unfrozen** (D-07 conditionally approved but NOT closed;
//! ADR-0011 remains Proposed). Migrations are applied in order inside `BEGIN IMMEDIATE`
//! transactions and recorded with a SHA-256 checksum in `schema_migrations`. Opening
//! refuses databases newer than the binary and databases whose applied checksum does not
//! match the embedded migration.

use rusqlite::{Connection, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use veyra_core::error::VeyraError;
use veyra_core::ports::Clock;

use crate::error::map_sqlite;

pub(crate) struct Migration {
    pub(crate) version: u32,
    pub(crate) sql: &'static str,
}

pub(crate) const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    sql: include_str!("migrations/0001_initial.sql"),
}];

pub(crate) fn migration_checksum(sql: &str) -> String {
    hex::encode(Sha256::digest(sql.as_bytes()))
}

fn has_other_schema_objects(conn: &Connection) -> Result<bool, VeyraError> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name NOT LIKE 'sqlite_%' \
             AND type IN ('table', 'view', 'trigger') \
             AND NOT (type = 'table' AND name = 'schema_migrations')",
            [],
            |row| row.get(0),
        )
        .map_err(|error| map_sqlite(&error, "inspect schema"))?;
    Ok(count > 0)
}

fn read_applied(conn: &Connection) -> Result<Vec<(u32, String)>, VeyraError> {
    let has_table: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'schema_migrations'",
            [],
            |row| row.get(0),
        )
        .map_err(|error| map_sqlite(&error, "inspect schema"))?;
    if has_table == 0 {
        if has_other_schema_objects(conn)? {
            return Err(VeyraError::Storage(
                "unrecognized non-empty database without schema_migrations".to_owned(),
            ));
        }
        return Ok(Vec::new());
    }
    let mut statement = conn
        .prepare("SELECT version, checksum FROM schema_migrations ORDER BY version ASC")
        .map_err(|error| map_sqlite(&error, "read migrations"))?;
    let mut rows = statement
        .query([])
        .map_err(|error| map_sqlite(&error, "read migrations"))?;
    let mut applied = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "read migrations"))?
    {
        let version = row
            .get::<_, i64>(0)
            .map_err(|error| map_sqlite(&error, "read migrations"))?;
        let checksum = row
            .get::<_, String>(1)
            .map_err(|error| map_sqlite(&error, "read migrations"))?;
        let version = u32::try_from(version)
            .map_err(|_| VeyraError::Storage("invalid schema migration version".to_owned()))?;
        applied.push((version, checksum));
    }
    Ok(applied)
}

pub(crate) fn apply_migrations(conn: &mut Connection, clock: &dyn Clock) -> Result<(), VeyraError> {
    apply_migrations_with(conn, clock, MIGRATIONS)
}

fn apply_migrations_with(
    conn: &mut Connection,
    clock: &dyn Clock,
    migrations: &[Migration],
) -> Result<(), VeyraError> {
    let applied = read_applied(conn)?;
    if applied.is_empty() && has_other_schema_objects(conn)? {
        return Err(VeyraError::Storage(
            "unrecognized non-empty database without applied migrations".to_owned(),
        ));
    }
    let latest = migrations.last().map_or(0, |migration| migration.version);

    for (version, checksum) in &applied {
        if *version > latest {
            return Err(VeyraError::Storage(format!(
                "schema version too new: database version {version} exceeds supported version {latest}"
            )));
        }
        let Some(migration) = migrations
            .iter()
            .find(|migration| migration.version == *version)
        else {
            return Err(VeyraError::Storage(format!(
                "unknown schema migration version {version}"
            )));
        };
        if migration_checksum(migration.sql) != *checksum {
            return Err(VeyraError::Storage(format!(
                "migration checksum mismatch for version {version}"
            )));
        }
    }

    for (index, (version, _)) in applied.iter().enumerate() {
        let expected = u32::try_from(index + 1)
            .map_err(|_| VeyraError::Storage("invalid schema migration version".to_owned()))?;
        if *version != expected {
            return Err(VeyraError::Storage(
                "non-contiguous schema migrations".to_owned(),
            ));
        }
    }

    let applied_count = applied.len();
    if applied_count > migrations.len() {
        return Err(VeyraError::Storage(
            "schema version too new for embedded migrations".to_owned(),
        ));
    }

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL,
            checksum TEXT NOT NULL
        )",
    )
    .map_err(|error| map_sqlite(&error, "bootstrap migrations"))?;

    for migration in &migrations[applied_count..] {
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| map_sqlite(&error, "begin migration"))?;
        transaction
            .execute_batch(migration.sql)
            .map_err(|error| map_sqlite(&error, "apply migration"))?;
        transaction
            .execute(
                "INSERT INTO schema_migrations (version, applied_at, checksum) VALUES (?1, ?2, ?3)",
                params![
                    i64::from(migration.version),
                    clock.now().unix_millis(),
                    migration_checksum(migration.sql),
                ],
            )
            .map_err(|error| map_sqlite(&error, "record migration"))?;
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "commit migration"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Migration, apply_migrations_with};
    use veyra_core::ports::Clock;
    use veyra_core::testing::FakeClock;

    fn clock() -> FakeClock {
        FakeClock::new(std::time::UNIX_EPOCH + std::time::Duration::from_hours(490_896))
    }

    #[test]
    fn failing_migration_rolls_back_its_partial_schema() {
        let mut conn = rusqlite::Connection::open_in_memory().expect("memory db");
        let clock = clock();
        let migrations = [Migration {
            version: 1,
            sql: "CREATE TABLE partial_table (id INTEGER); THIS IS NOT SQL;",
        }];
        let error = apply_migrations_with(&mut conn, &clock, &migrations)
            .expect_err("invalid migration must fail");
        assert_eq!(error.code(), "storage_error");
        let partial: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'partial_table'",
                [],
                |row| row.get(0),
            )
            .expect("inspect schema");
        assert_eq!(partial, 0, "partial DDL must be rolled back");
        let recorded: i64 = conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("migration rows");
        assert_eq!(recorded, 0);
    }

    #[test]
    fn clock_is_used_for_applied_at() {
        let mut conn = rusqlite::Connection::open_in_memory().expect("memory db");
        let clock = clock();
        let migrations = [Migration {
            version: 1,
            sql: "CREATE TABLE one (id INTEGER PRIMARY KEY);",
        }];
        apply_migrations_with(&mut conn, &clock, &migrations).expect("apply");
        let applied_at: i64 = conn
            .query_row(
                "SELECT applied_at FROM schema_migrations WHERE version = 1",
                [],
                |row| row.get(0),
            )
            .expect("applied_at");
        assert_eq!(applied_at, Clock::now(&clock).unix_millis());
    }

    #[test]
    fn non_contiguous_and_unknown_migration_versions_are_rejected() {
        let mut conn = rusqlite::Connection::open_in_memory().expect("memory db");
        let clock = clock();
        let migrations = [
            Migration {
                version: 1,
                sql: "CREATE TABLE one (id INTEGER PRIMARY KEY);",
            },
            Migration {
                version: 2,
                sql: "CREATE TABLE two (id INTEGER PRIMARY KEY);",
            },
        ];
        apply_migrations_with(&mut conn, &clock, &migrations).expect("apply");
        conn.execute("DELETE FROM schema_migrations WHERE version = 1", [])
            .expect("make non-contiguous");
        let error = apply_migrations_with(&mut conn, &clock, &migrations)
            .expect_err("non-contiguous must fail");
        assert!(format!("{error}").contains("non-contiguous"));

        conn.execute(
            "UPDATE schema_migrations SET version = 0 WHERE version = 2",
            [],
        )
        .expect("make unknown version");
        let error = apply_migrations_with(&mut conn, &clock, &migrations)
            .expect_err("unknown version must fail");
        assert!(format!("{error}").contains("unknown schema migration version"));
    }

    #[test]
    fn empty_migrations_table_with_foreign_objects_is_refused() {
        let mut conn = rusqlite::Connection::open_in_memory().expect("memory db");
        conn.execute_batch(
            "CREATE TABLE schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at INTEGER NOT NULL,
                checksum TEXT NOT NULL
            );
            CREATE TABLE foreign_data (id INTEGER PRIMARY KEY);",
        )
        .expect("fixture");
        let error = apply_migrations_with(&mut conn, &clock(), super::MIGRATIONS)
            .expect_err("foreign objects must be refused");
        assert!(format!("{error}").contains("unrecognized"));
    }
}
