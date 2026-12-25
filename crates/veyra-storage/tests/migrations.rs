//! Migration harness, schema inventory and append-only trigger tests.

mod common;

use std::fs;

use rusqlite::Connection;
use tempfile::tempdir;
use veyra_core::conversation::NewConversation;
use veyra_core::error::VeyraError;
use veyra_core::ids::ProfileId;
use veyra_core::ports::ConversationStore;
use veyra_storage::SqliteStorage;

const EXPECTED_TABLES: &[&str] = &[
    "model_identity",
    "installation",
    "hardware_profile_cache",
    "host_identity",
    "device",
    "pairing_session",
    "session",
    "device_sync_state",
    "assistant_profile",
    "conversation",
    "turn",
    "message",
    "memory_item",
    "permission_grant",
    "tool_audit_log",
    "setting",
    "audit_event",
    "license_acceptance",
    "selection_session",
    "installation_estimate_snapshot",
    "idempotency_key",
    "metadata_cache",
];

fn table_exists(conn: &Connection, name: &str) -> Result<bool, rusqlite::Error> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [name],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

fn open_result(path: &std::path::Path) -> Result<SqliteStorage, VeyraError> {
    SqliteStorage::open(path, common::clock(), common::ids())
}

#[test]
fn fresh_file_database_applies_provisional_v1_schema() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    let _storage = SqliteStorage::open(&path, common::clock(), common::ids()).expect("open");
    let conn = Connection::open(&path).expect("raw connection");
    let journal: String = conn
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .expect("journal mode");
    assert_eq!(journal, "wal");
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM schema_migrations WHERE version = 1",
            [],
            |row| row.get(0),
        )
        .expect("migration row");
    assert_eq!(count, 1);
    let checksum: String = conn
        .query_row(
            "SELECT checksum FROM schema_migrations WHERE version = 1",
            [],
            |row| row.get(0),
        )
        .expect("checksum");
    assert_eq!(checksum.len(), 64);
    assert!(
        checksum
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "checksum must be lowercase hex"
    );
    let mut names: Vec<String> = {
        let mut statement = conn
            .prepare(
                "SELECT name FROM sqlite_master WHERE type = 'table' \
                 AND name NOT LIKE 'sqlite_%' ORDER BY name",
            )
            .expect("prepare table list");
        let rows = statement
            .query_map([], |row| row.get(0))
            .expect("query tables");
        rows.collect::<Result<Vec<String>, _>>()
            .expect("table names")
    };
    names.sort();
    let mut expected: Vec<String> = EXPECTED_TABLES
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    expected.push("schema_migrations".to_owned());
    expected.sort();
    assert_eq!(
        names, expected,
        "schema table set must match the provisional v1 set"
    );
    let virtual_tables: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE sql LIKE 'CREATE VIRTUAL%'",
            [],
            |row| row.get(0),
        )
        .expect("virtual table count");
    assert_eq!(virtual_tables, 0, "no FTS/virtual tables in schema v1");
    let triggers: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger'",
            [],
            |row| row.get(0),
        )
        .expect("trigger count");
    assert_eq!(triggers, 6);
}

#[tokio::test]
async fn in_memory_database_applies_schema() {
    let (storage, _clock, _ids) = common::memory_storage().expect("storage");
    let conversation = storage
        .create_conversation(NewConversation::default())
        .await
        .expect("create");
    assert_eq!(conversation.last_seq, 0);
}

#[tokio::test]
async fn foreign_keys_are_enforced_on_storage_connections() {
    let (storage, _clock, ids) = common::memory_storage().expect("storage");
    let missing_profile = ProfileId::new_v7(ids.as_ref());
    let result = storage
        .create_conversation(NewConversation {
            title: None,
            profile_id: Some(missing_profile),
        })
        .await;
    assert!(
        matches!(result, Err(VeyraError::Conflict(_))),
        "a missing referenced profile must be rejected by the foreign key"
    );
}

#[test]
fn v0_empty_file_migrates_to_v1() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("empty.db");
    fs::write(&path, b"").expect("write empty file");
    let _storage = SqliteStorage::open(&path, common::clock(), common::ids()).expect("open");
    let conn = Connection::open(&path).expect("raw connection");
    assert!(table_exists(&conn, "conversation").expect("table check"));
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .expect("migration rows");
    assert_eq!(count, 1);
}

#[test]
fn v0_empty_schema_migrations_table_migrates_to_v1() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("v0.db");
    {
        let conn = Connection::open(&path).expect("raw connection");
        conn.execute_batch(
            "CREATE TABLE schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at INTEGER NOT NULL,
                checksum TEXT NOT NULL
            );",
        )
        .expect("create v0 migrations table");
    }
    let _storage = SqliteStorage::open(&path, common::clock(), common::ids()).expect("open");
    let conn = Connection::open(&path).expect("raw connection");
    let version: i64 = conn
        .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .expect("version");
    assert_eq!(version, 1);
    assert!(table_exists(&conn, "conversation").expect("table check"));
}

#[test]
fn reopen_is_idempotent() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    drop(SqliteStorage::open(&path, common::clock(), common::ids()).expect("first open"));
    drop(SqliteStorage::open(&path, common::clock(), common::ids()).expect("second open"));
    let conn = Connection::open(&path).expect("raw connection");
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .expect("migration rows");
    assert_eq!(count, 1);
}

#[test]
fn checksum_mismatch_is_refused() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    drop(SqliteStorage::open(&path, common::clock(), common::ids()).expect("open"));
    {
        let conn = Connection::open(&path).expect("raw connection");
        conn.execute(
            "UPDATE schema_migrations SET checksum = ?1 WHERE version = 1",
            ["0".repeat(64)],
        )
        .expect("tamper checksum");
    }
    let Err(error) = open_result(&path) else {
        panic!("expected open to fail");
    };
    assert_eq!(error.code(), "storage_error");
    assert!(format!("{error}").contains("checksum"));
}

#[test]
fn newer_schema_version_is_refused_without_mutation() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    drop(SqliteStorage::open(&path, common::clock(), common::ids()).expect("open"));
    {
        let conn = Connection::open(&path).expect("raw connection");
        conn.execute(
            "INSERT INTO schema_migrations (version, applied_at, checksum) VALUES (2, 0, 'x')",
            [],
        )
        .expect("insert future version");
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .expect("checkpoint");
    }
    let before = fs::read(&path).expect("read before");
    let Err(error) = open_result(&path) else {
        panic!("expected open to fail");
    };
    assert_eq!(error.code(), "storage_error");
    assert!(format!("{error}").contains("too new"));
    let after = fs::read(&path).expect("read after");
    assert_eq!(before, after, "refused open must not mutate the database");
}

#[test]
fn unrecognized_non_empty_database_is_refused() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("foreign.db");
    {
        let conn = Connection::open(&path).expect("raw connection");
        conn.execute_batch("CREATE TABLE foreign_data (id INTEGER PRIMARY KEY);")
            .expect("create foreign table");
    }
    let Err(error) = open_result(&path) else {
        panic!("expected open to fail");
    };
    assert_eq!(error.code(), "storage_error");
    assert!(format!("{error}").contains("unrecognized"));
}

#[test]
fn append_only_triggers_block_audit_mutation() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    let storage = SqliteStorage::open(&path, common::clock(), common::ids()).expect("open");
    let event = storage
        .append_audit_event(
            "local_admin",
            "settings_changed",
            &serde_json::json!({"key": "language"}),
        )
        .expect("append audit event");
    let conn = Connection::open(&path).expect("raw connection");
    assert!(
        conn.execute(
            "UPDATE audit_event SET actor = 'x' WHERE id = ?1",
            [event.id.as_str()],
        )
        .is_err()
    );
    assert!(
        conn.execute("DELETE FROM audit_event WHERE id = ?1", [event.id.as_str()],)
            .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO audit_event (id, ts, actor, kind, summary_json) \
             VALUES (?1, 0, 'x', 'settings_changed', '{}')",
            [event.id.as_str()],
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "INSERT INTO audit_event (id, ts, actor, kind, summary_json) \
             VALUES (?1, 0, 'x', 'settings_changed', '{}') \
             ON CONFLICT(id) DO UPDATE SET actor = 'x'",
            [event.id.as_str()],
        )
        .is_err()
    );

    conn.execute(
        "INSERT INTO tool_audit_log (id, tool, action, decision, outcome, summary, created_at) \
         VALUES ('ta_1', 'time.now', 'read', 'allow_once', 'success', 'ok', 0)",
        [],
    )
    .expect("insert tool audit row");
    assert!(
        conn.execute(
            "UPDATE tool_audit_log SET summary = 'changed' WHERE id = 'ta_1'",
            [],
        )
        .is_err()
    );
    assert!(
        conn.execute("DELETE FROM tool_audit_log WHERE id = 'ta_1'", [])
            .is_err()
    );
    assert!(
        conn.execute(
            "INSERT OR REPLACE INTO tool_audit_log \
             (id, tool, action, decision, outcome, summary, created_at) \
             VALUES ('ta_1', 'time.now', 'read', 'deny', 'denied', 'x', 0)",
            [],
        )
        .is_err()
    );
}

#[test]
fn view_only_and_stray_foreign_databases_are_refused() {
    let dir = tempdir().expect("tempdir");
    let view_path = dir.path().join("view.db");
    {
        let conn = Connection::open(&view_path).expect("raw connection");
        conn.execute_batch("CREATE VIEW foreign_view AS SELECT 1 AS x;")
            .expect("create view");
    }
    let Err(error) = open_result(&view_path) else {
        panic!("view-only database must be refused");
    };
    assert!(format!("{error}").contains("unrecognized"));

    let stray_path = dir.path().join("stray.db");
    {
        let conn = Connection::open(&stray_path).expect("raw connection");
        conn.execute_batch(
            "CREATE TABLE schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at INTEGER NOT NULL,
                checksum TEXT NOT NULL
            );
            CREATE TABLE foreign_data (id INTEGER PRIMARY KEY);",
        )
        .expect("create stray database");
    }
    let Err(error) = open_result(&stray_path) else {
        panic!("foreign database with empty migrations must be refused");
    };
    assert!(format!("{error}").contains("unrecognized"));
}

#[test]
fn tool_audit_log_upsert_trigger_blocks_update() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    let _storage = SqliteStorage::open(&path, common::clock(), common::ids()).expect("open");
    let conn = Connection::open(&path).expect("raw connection");
    conn.execute(
        "INSERT INTO tool_audit_log (id, tool, action, decision, outcome, summary, created_at) \
         VALUES ('ta_upsert', 'time.now', 'read', 'allow_once', 'success', 'ok', 0)",
        [],
    )
    .expect("insert tool audit row");
    assert!(
        conn.execute(
            "INSERT INTO tool_audit_log (id, tool, action, decision, outcome, summary, created_at) \
             VALUES ('ta_upsert', 'time.now', 'read', 'deny', 'denied', 'x', 0) \
             ON CONFLICT(id) DO UPDATE SET summary = 'x'",
            [],
        )
        .is_err()
    );
}
