//! Operational storage repositories: settings, audit log, idempotency records, host
//! identity, devices, permission grants and pairing-session housekeeping (`M1-04`).
//!
//! Append-only audit triggers are application-integrity controls, not tamper-proof
//! logging: a direct database writer can drop or modify triggers.

use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};
use veyra_core::error::VeyraError;
use veyra_core::export::ExportSetting;
use veyra_core::ids::{ConversationId, DeviceId, EventId, HostId, TurnId};
use veyra_core::model::validate_sha256;
use veyra_core::permissions::{PermissionGrant, PermissionScope, RiskLevel};
use veyra_core::time::Timestamp;

use crate::error::{invalid_stored_row, map_sqlite};
use crate::json;
use crate::row;
use crate::storage::SqliteStorage;

const MAX_SETTING_JSON_BYTES: usize = 64 * 1024;
const MAX_AUDIT_SUMMARY_BYTES: usize = 64 * 1024;
const MAX_IDEMPOTENCY_RESPONSE_BYTES: usize = 256 * 1024;
const SETTING_SECRET_SEGMENTS: &[&str] = &[
    "token",
    "secret",
    "password",
    "passwd",
    "authorization",
    "cookie",
    "credential",
    "passphrase",
    "bearer",
];
const SETTING_SECRET_COMPOUNDS: &[&str] = &["api_key", "apikey", "private_key"];

/// Allowed `tool_audit_log.decision` values (`STORAGE_DESIGN` §3.3).
pub const TOOL_AUDIT_DECISIONS: &[&str] = &["allow_once", "allow_scope", "deny"];
/// Allowed `tool_audit_log.outcome` values (`STORAGE_DESIGN` §3.3).
pub const TOOL_AUDIT_OUTCOMES: &[&str] = &["success", "error", "denied"];
const MAX_READ_LIMIT: usize = 1_000;

/// Known host-level audit event kinds (`STORAGE_DESIGN` §3.5).
pub const AUDIT_EVENT_KINDS: &[&str] = &[
    "device_paired",
    "device_revoked",
    "model_installed",
    "model_imported",
    "model_removed",
    "model_download_started",
    "model_download_completed",
    "model_download_failed",
    "model_download_cancelled",
    "verification_succeeded",
    "verification_failed",
    "installation_blocked",
    "license_accepted",
    "selection_confirmed",
    "data_exported",
    "data_deleted",
    "settings_changed",
];

/// A host-level audit event record (append-only).
#[derive(Debug, Clone, PartialEq)]
pub struct AuditEventRecord {
    /// Event identifier.
    pub id: EventId,
    /// When the event was recorded.
    pub ts: Timestamp,
    /// Actor label (`local_admin` or a device id).
    pub actor: String,
    /// Known audit event kind.
    pub kind: String,
    /// Identifier-only summary JSON (no message content or secrets).
    pub summary: serde_json::Value,
}

/// Input for appending a bounded, redacted tool audit entry.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolAuditEntry {
    /// Conversation containing the turn, if any.
    pub conversation_id: Option<ConversationId>,
    /// Turn executing the tool, if any.
    pub turn_id: Option<TurnId>,
    /// Originating device, if any.
    pub device_id: Option<DeviceId>,
    /// Tool name.
    pub tool: String,
    /// Action identifier.
    pub action: String,
    /// Permission scope granted/requested, if any.
    pub scope: Option<PermissionScope>,
    /// Decision (`allow_once`, `allow_scope`, `deny`).
    pub decision: String,
    /// Outcome (`success`, `error`, `denied`).
    pub outcome: String,
    /// Redacted, bounded summary (no raw tool payloads or content).
    pub summary: String,
}

/// A persisted append-only tool audit record.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolAuditRecord {
    /// Audit record identifier.
    pub id: EventId,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Conversation containing the turn, if any.
    pub conversation_id: Option<ConversationId>,
    /// Turn executing the tool, if any.
    pub turn_id: Option<TurnId>,
    /// Originating device, if any.
    pub device_id: Option<DeviceId>,
    /// Tool name.
    pub tool: String,
    /// Action identifier.
    pub action: String,
    /// Permission scope granted/requested, if any.
    pub scope: Option<PermissionScope>,
    /// Decision (`allow_once`, `allow_scope`, `deny`).
    pub decision: String,
    /// Outcome (`success`, `error`, `denied`).
    pub outcome: String,
    /// Redacted, bounded summary.
    pub summary: String,
}

/// Persisted idempotency record scoped to device + endpoint + key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdempotencyRecord {
    /// Device scope.
    pub device_id: DeviceId,
    /// Endpoint scope.
    pub endpoint: String,
    /// Idempotency key.
    pub key: String,
    /// SHA-256 of the original request payload (64 lowercase hex).
    pub request_hash: String,
    /// Cached response JSON when available (bounded).
    pub response_json: Option<String>,
    /// Turn identifier for duplicate turn POST handling.
    pub turn_id: Option<TurnId>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Expiry timestamp (expired rows are treated as absent and purged).
    pub expires_at: Timestamp,
}

/// Result of recording an idempotency entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdempotencyOutcome {
    /// A new record was stored.
    Inserted,
    /// An existing non-expired record with the same request hash was found.
    Replay(IdempotencyRecord),
}

/// Storage label for the host identity private key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStorage {
    /// OS keychain/secure storage.
    OsKeychain,
    /// Documented D-15 passphrase-wrapped file fallback storage label (D-15 approved
    /// 2026-12-25; secret-store implementation lives in `veyra-platform`; host-identity
    /// usage and D-22 reset/recovery remain M6/M7 work).
    FileFallback,
}

impl KeyStorage {
    /// Returns the canonical storage label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OsKeychain => "os_keychain",
            Self::FileFallback => "file_fallback",
        }
    }
}

fn parse_key_storage(value: &str) -> Result<KeyStorage, VeyraError> {
    match value {
        "os_keychain" => Ok(KeyStorage::OsKeychain),
        "file_fallback" => Ok(KeyStorage::FileFallback),
        _ => Err(invalid_stored_row()),
    }
}

/// Non-secret host identity metadata (private key is never stored in `SQLite`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostIdentityRecord {
    /// Host identifier.
    pub host_id: HostId,
    /// Host public key (public material only).
    pub public_key: String,
    /// Host key fingerprint.
    pub key_fingerprint: String,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Where the host private key is stored.
    pub key_storage: KeyStorage,
}

/// Persisted device record (device management logic lives in M6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRecord {
    /// Device identifier.
    pub id: DeviceId,
    /// User-visible device name.
    pub name: String,
    /// Device public key.
    pub public_key: String,
    /// Granted scopes.
    pub scopes: Vec<String>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last seen timestamp.
    pub last_seen_at: Option<Timestamp>,
    /// Revocation timestamp.
    pub revoked_at: Option<Timestamp>,
    /// How the device was paired (for example `local_admin`).
    pub paired_by: String,
}

fn validate_text(value: &str, max: usize, what: &'static str) -> Result<(), VeyraError> {
    if value.is_empty() || value.len() > max || value.chars().any(char::is_control) {
        return Err(VeyraError::Validation(format!("{what} is invalid")));
    }
    Ok(())
}

fn validate_setting_key(key: &str) -> Result<(), VeyraError> {
    if key.is_empty()
        || key.len() > 128
        || !key.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-' | b'.')
        })
    {
        return Err(VeyraError::Validation(
            "setting key must be 1..=128 chars of [a-z0-9_.-]".to_owned(),
        ));
    }
    if SETTING_SECRET_COMPOUNDS
        .iter()
        .any(|marker| key.contains(marker))
        || key
            .split(['.', '_', '-'])
            .any(|segment| SETTING_SECRET_SEGMENTS.contains(&segment))
    {
        return Err(VeyraError::Validation(
            "setting keys must not name secrets; settings are non-secret only".to_owned(),
        ));
    }
    Ok(())
}

fn validate_actor(actor: &str) -> Result<(), VeyraError> {
    if actor == "local_admin" || DeviceId::parse(actor).is_ok() {
        Ok(())
    } else {
        Err(VeyraError::Validation(
            "audit actor must be `local_admin` or a device id".to_owned(),
        ))
    }
}

fn setting_from_row(row: &Row<'_>) -> Result<ExportSetting, VeyraError> {
    let value_json = row::string(row, 1)?;
    Ok(ExportSetting {
        key: row::string(row, 0)?,
        value: json::decode(&value_json, "setting value")?,
        updated_at: row::timestamp(row, 2)?,
    })
}

pub(crate) fn list_settings_sync(conn: &Connection) -> Result<Vec<ExportSetting>, VeyraError> {
    let mut statement = conn
        .prepare("SELECT key, value_json, updated_at FROM setting ORDER BY key ASC")
        .map_err(|error| map_sqlite(&error, "list settings"))?;
    let mut rows = statement
        .query([])
        .map_err(|error| map_sqlite(&error, "list settings"))?;
    let mut settings = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list settings"))?
    {
        settings.push(setting_from_row(row)?);
    }
    Ok(settings)
}

fn tool_audit_from_row(row: &Row<'_>) -> Result<ToolAuditRecord, VeyraError> {
    let scope = match row::optional_string(row, 7)? {
        Some(scope_json) => Some(json::decode(&scope_json, "tool audit scope")?),
        None => None,
    };
    Ok(ToolAuditRecord {
        id: row::id::<EventId>(row, 0)?,
        created_at: row::timestamp(row, 1)?,
        conversation_id: row::optional_id(row, 2)?,
        turn_id: row::optional_id(row, 3)?,
        device_id: row::optional_id(row, 4)?,
        tool: row::string(row, 5)?,
        action: row::string(row, 6)?,
        scope,
        decision: row::string(row, 8)?,
        outcome: row::string(row, 9)?,
        summary: row::string(row, 10)?,
    })
}

fn audit_from_row(row: &Row<'_>) -> Result<AuditEventRecord, VeyraError> {
    let summary_json = row::string(row, 4)?;
    Ok(AuditEventRecord {
        id: row::id::<EventId>(row, 0)?,
        ts: row::timestamp(row, 1)?,
        actor: row::string(row, 2)?,
        kind: row::string(row, 3)?,
        summary: json::decode(&summary_json, "audit summary")?,
    })
}

fn idempotency_from_row(row: &Row<'_>) -> Result<IdempotencyRecord, VeyraError> {
    Ok(IdempotencyRecord {
        device_id: row::id::<DeviceId>(row, 0)?,
        endpoint: row::string(row, 1)?,
        key: row::string(row, 2)?,
        request_hash: row::string(row, 3)?,
        response_json: row::optional_string(row, 4)?,
        turn_id: row::optional_id(row, 5)?,
        created_at: row::timestamp(row, 6)?,
        expires_at: row::timestamp(row, 7)?,
    })
}

const IDEMPOTENCY_SELECT: &str = "SELECT device_id, endpoint, key, request_hash, \
    response_json, turn_id, created_at, expires_at FROM idempotency_key";

fn load_idempotency(
    conn: &Connection,
    device_id: &DeviceId,
    endpoint: &str,
    key: &str,
) -> Result<Option<IdempotencyRecord>, VeyraError> {
    let mut statement = conn
        .prepare(&format!(
            "{IDEMPOTENCY_SELECT} WHERE device_id = ?1 AND endpoint = ?2 AND key = ?3"
        ))
        .map_err(|error| map_sqlite(&error, "get idempotency record"))?;
    let mut rows = statement
        .query(params![device_id.as_str(), endpoint, key])
        .map_err(|error| map_sqlite(&error, "get idempotency record"))?;
    match rows
        .next()
        .map_err(|error| map_sqlite(&error, "get idempotency record"))?
    {
        Some(row) => Ok(Some(idempotency_from_row(row)?)),
        None => Ok(None),
    }
}

fn insert_idempotency(conn: &Connection, entry: &IdempotencyRecord) -> Result<(), VeyraError> {
    conn.execute(
        "INSERT INTO idempotency_key (device_id, endpoint, key, request_hash, response_json, \
         turn_id, created_at, expires_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            entry.device_id.as_str(),
            entry.endpoint.as_str(),
            entry.key.as_str(),
            entry.request_hash.as_str(),
            entry.response_json.as_deref(),
            entry.turn_id.as_ref().map(TurnId::as_str),
            entry.created_at.unix_millis(),
            entry.expires_at.unix_millis(),
        ],
    )
    .map_err(|error| map_sqlite(&error, "insert idempotency record"))?;
    Ok(())
}

fn host_identity_from_row(row: &Row<'_>) -> Result<HostIdentityRecord, VeyraError> {
    Ok(HostIdentityRecord {
        host_id: row::id::<HostId>(row, 0)?,
        public_key: row::string(row, 1)?,
        key_fingerprint: row::string(row, 2)?,
        created_at: row::timestamp(row, 3)?,
        key_storage: parse_key_storage(&row::string(row, 4)?)?,
    })
}

pub(crate) fn get_host_identity_sync(
    conn: &Connection,
) -> Result<Option<HostIdentityRecord>, VeyraError> {
    let mut statement = conn
        .prepare(
            "SELECT host_id, public_key, key_fingerprint, created_at, key_storage \
             FROM host_identity WHERE id = 1",
        )
        .map_err(|error| map_sqlite(&error, "get host identity"))?;
    let mut rows = statement
        .query([])
        .map_err(|error| map_sqlite(&error, "get host identity"))?;
    match rows
        .next()
        .map_err(|error| map_sqlite(&error, "get host identity"))?
    {
        Some(row) => Ok(Some(host_identity_from_row(row)?)),
        None => Ok(None),
    }
}

fn device_from_row(row: &Row<'_>) -> Result<DeviceRecord, VeyraError> {
    let scopes_json = row::string(row, 3)?;
    Ok(DeviceRecord {
        id: row::id::<DeviceId>(row, 0)?,
        name: row::string(row, 1)?,
        public_key: row::string(row, 2)?,
        scopes: json::decode(&scopes_json, "device scopes")?,
        created_at: row::timestamp(row, 4)?,
        last_seen_at: row::optional_timestamp(row, 5)?,
        revoked_at: row::optional_timestamp(row, 6)?,
        paired_by: row::string(row, 7)?,
    })
}

fn permission_grant_from_row(row: &Row<'_>) -> Result<PermissionGrant, VeyraError> {
    let scope_json = row::string(row, 4)?;
    let scope: PermissionScope = json::decode(&scope_json, "permission scope")?;
    let risk = match row::string(row, 5)?.as_str() {
        "low" => RiskLevel::Low,
        "medium" => RiskLevel::Medium,
        "high" => RiskLevel::High,
        _ => return Err(invalid_stored_row()),
    };
    Ok(PermissionGrant {
        id: row::id(row, 0)?,
        device_id: row::id(row, 1)?,
        tool: row::string(row, 2)?,
        action: row::string(row, 3)?,
        scope,
        risk,
        granted_at: row::timestamp(row, 6)?,
        expires_at: row::optional_timestamp(row, 7)?,
        revoked_at: row::optional_timestamp(row, 8)?,
        granted_by_device_id: row::optional_id(row, 9)?,
    })
}

impl SqliteStorage {
    /// Stores or replaces a non-secret setting value. Secret-like key names and oversized
    /// values are rejected; settings are non-secret by contract.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid keys or values exceeding 64 KiB.
    pub fn set_setting(&self, key: &str, value: &serde_json::Value) -> Result<(), VeyraError> {
        validate_setting_key(key)?;
        let value_json = json::encode(value, "setting value")?;
        if value_json.len() > MAX_SETTING_JSON_BYTES {
            return Err(VeyraError::Validation(
                "setting value exceeds maximum size".to_owned(),
            ));
        }
        let conn = self.lock();
        conn.execute(
            "INSERT INTO setting (key, value_json, updated_at) VALUES (?1, ?2, ?3) \
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, \
             updated_at = excluded.updated_at",
            params![key, value_json, self.clock.now().unix_millis()],
        )
        .map_err(|error| map_sqlite(&error, "set setting"))?;
        Ok(())
    }

    /// Reads a setting value.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid keys or [`VeyraError::Storage`] when
    /// stored JSON is invalid.
    pub fn get_setting(&self, key: &str) -> Result<Option<serde_json::Value>, VeyraError> {
        validate_setting_key(key)?;
        let conn = self.lock();
        let value: Option<String> = conn
            .query_row(
                "SELECT value_json FROM setting WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "get setting"))?;
        json::decode_optional(value, "setting value")
    }

    /// Deletes a setting; returns whether a row existed.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid keys.
    pub fn delete_setting(&self, key: &str) -> Result<bool, VeyraError> {
        validate_setting_key(key)?;
        let conn = self.lock();
        let changed = conn
            .execute("DELETE FROM setting WHERE key = ?1", params![key])
            .map_err(|error| map_sqlite(&error, "delete setting"))?;
        Ok(changed > 0)
    }

    /// Lists non-secret settings ordered by key.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored JSON is invalid.
    pub fn list_settings(&self) -> Result<Vec<ExportSetting>, VeyraError> {
        let conn = self.lock();
        list_settings_sync(&conn)
    }

    /// Appends a host-level audit event (append-only table enforced by triggers).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for an unknown kind, invalid actor or oversized
    /// summary.
    pub fn append_audit_event(
        &self,
        actor: &str,
        kind: &str,
        summary: &serde_json::Value,
    ) -> Result<AuditEventRecord, VeyraError> {
        validate_actor(actor)?;
        if !AUDIT_EVENT_KINDS.contains(&kind) {
            return Err(VeyraError::Validation(
                "unknown audit event kind".to_owned(),
            ));
        }
        let summary_json = json::encode(summary, "audit summary")?;
        if summary_json.len() > MAX_AUDIT_SUMMARY_BYTES {
            return Err(VeyraError::Validation(
                "audit summary exceeds maximum size".to_owned(),
            ));
        }
        let record = AuditEventRecord {
            id: EventId::new_v7(self.ids.as_ref()),
            ts: self.clock.now(),
            actor: actor.to_owned(),
            kind: kind.to_owned(),
            summary: summary.clone(),
        };
        let conn = self.lock();
        conn.execute(
            "INSERT INTO audit_event (id, ts, actor, kind, summary_json) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                record.id.as_str(),
                record.ts.unix_millis(),
                record.actor,
                record.kind,
                summary_json,
            ],
        )
        .map_err(|error| map_sqlite(&error, "append audit event"))?;
        Ok(record)
    }

    /// Lists host-level audit events ordered by time (bounded to 0..=1000 rows).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored JSON is invalid.
    pub fn list_audit_events(&self, limit: usize) -> Result<Vec<AuditEventRecord>, VeyraError> {
        let limit = i64::try_from(limit.min(MAX_READ_LIMIT)).unwrap_or(1_000);
        let conn = self.lock();
        let mut statement = conn
            .prepare(
                "SELECT id, ts, actor, kind, summary_json FROM audit_event \
                 ORDER BY ts ASC, id ASC LIMIT ?1",
            )
            .map_err(|error| map_sqlite(&error, "list audit events"))?;
        let mut rows = statement
            .query(params![limit])
            .map_err(|error| map_sqlite(&error, "list audit events"))?;
        let mut events = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|error| map_sqlite(&error, "list audit events"))?
        {
            events.push(audit_from_row(row)?);
        }
        Ok(events)
    }

    /// Appends a bounded, redacted tool audit entry (append-only table enforced by
    /// triggers; direct database writers can still drop/modify triggers).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid tool/action/decision/outcome or an
    /// oversized summary.
    pub fn append_tool_audit_entry(
        &self,
        entry: ToolAuditEntry,
    ) -> Result<ToolAuditRecord, VeyraError> {
        validate_text(&entry.tool, 128, "tool audit tool")?;
        validate_text(&entry.action, 128, "tool audit action")?;
        if !TOOL_AUDIT_DECISIONS.contains(&entry.decision.as_str()) {
            return Err(VeyraError::Validation(
                "invalid tool audit decision".to_owned(),
            ));
        }
        if !TOOL_AUDIT_OUTCOMES.contains(&entry.outcome.as_str()) {
            return Err(VeyraError::Validation(
                "invalid tool audit outcome".to_owned(),
            ));
        }
        if entry.summary.len() > MAX_AUDIT_SUMMARY_BYTES {
            return Err(VeyraError::Validation(
                "tool audit summary exceeds maximum size".to_owned(),
            ));
        }
        let scope_json = json::encode_optional(entry.scope.as_ref(), "tool audit scope")?;
        let record = ToolAuditRecord {
            id: EventId::new_v7(self.ids.as_ref()),
            created_at: self.clock.now(),
            conversation_id: entry.conversation_id,
            turn_id: entry.turn_id,
            device_id: entry.device_id,
            tool: entry.tool,
            action: entry.action,
            scope: entry.scope,
            decision: entry.decision,
            outcome: entry.outcome,
            summary: entry.summary,
        };
        let conn = self.lock();
        conn.execute(
            "INSERT INTO tool_audit_log (id, conversation_id, turn_id, device_id, tool, action, \
             scope_json, decision, outcome, summary, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                record.id.as_str(),
                record.conversation_id.as_ref().map(ConversationId::as_str),
                record.turn_id.as_ref().map(TurnId::as_str),
                record.device_id.as_ref().map(DeviceId::as_str),
                record.tool,
                record.action,
                scope_json,
                record.decision,
                record.outcome,
                record.summary,
                record.created_at.unix_millis(),
            ],
        )
        .map_err(|error| map_sqlite(&error, "append tool audit entry"))?;
        Ok(record)
    }

    /// Lists tool audit entries ordered by creation time (bounded to 0..=1000 rows).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored rows are invalid.
    pub fn list_tool_audit_entries(
        &self,
        limit: usize,
    ) -> Result<Vec<ToolAuditRecord>, VeyraError> {
        let limit = i64::try_from(limit.min(MAX_READ_LIMIT)).unwrap_or(1_000);
        let conn = self.lock();
        let mut statement = conn
            .prepare(
                "SELECT id, created_at, conversation_id, turn_id, device_id, tool, action, \
                 scope_json, decision, outcome, summary FROM tool_audit_log \
                 ORDER BY created_at ASC, id ASC LIMIT ?1",
            )
            .map_err(|error| map_sqlite(&error, "list tool audit entries"))?;
        let mut rows = statement
            .query(params![limit])
            .map_err(|error| map_sqlite(&error, "list tool audit entries"))?;
        let mut entries = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|error| map_sqlite(&error, "list tool audit entries"))?
        {
            entries.push(tool_audit_from_row(row)?);
        }
        Ok(entries)
    }

    /// Records an idempotency entry transactionally. A non-expired duplicate with the
    /// same request hash replays the stored record; a different hash conflicts (409).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid fields and
    /// [`VeyraError::Conflict`] on a conflicting payload for an existing key.
    pub fn record_idempotency(
        &self,
        entry: &IdempotencyRecord,
    ) -> Result<IdempotencyOutcome, VeyraError> {
        validate_text(&entry.endpoint, 128, "idempotency endpoint")?;
        validate_text(&entry.key, 256, "idempotency key")?;
        validate_sha256(&entry.request_hash)?;
        if let Some(response) = &entry.response_json
            && response.len() > MAX_IDEMPOTENCY_RESPONSE_BYTES
        {
            return Err(VeyraError::Validation(
                "idempotency response exceeds maximum size".to_owned(),
            ));
        }
        if entry.expires_at.unix_millis() <= entry.created_at.unix_millis() {
            return Err(VeyraError::Validation(
                "idempotency expiry must be after creation".to_owned(),
            ));
        }
        let mut conn = self.lock();
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| map_sqlite(&error, "begin idempotency record"))?;
        let existing =
            load_idempotency(&transaction, &entry.device_id, &entry.endpoint, &entry.key)?;
        let now = self.clock.now();
        if let Some(existing) = existing {
            if existing.expires_at.unix_millis() <= now.unix_millis() {
                transaction
                    .execute(
                        "DELETE FROM idempotency_key WHERE device_id = ?1 AND endpoint = ?2 AND key = ?3",
                        params![entry.device_id.as_str(), entry.endpoint.as_str(), entry.key.as_str()],
                    )
                    .map_err(|error| map_sqlite(&error, "expire idempotency record"))?;
            } else if existing.request_hash == entry.request_hash {
                return Ok(IdempotencyOutcome::Replay(existing));
            } else {
                return Err(VeyraError::Conflict("idempotency key conflict".to_owned()));
            }
        }
        insert_idempotency(&transaction, entry)?;
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "commit idempotency record"))?;
        Ok(IdempotencyOutcome::Inserted)
    }

    /// Looks up a non-expired idempotency record.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the stored row is invalid.
    pub fn lookup_idempotency(
        &self,
        device_id: &DeviceId,
        endpoint: &str,
        key: &str,
        now: Timestamp,
    ) -> Result<Option<IdempotencyRecord>, VeyraError> {
        let conn = self.lock();
        let record = load_idempotency(&conn, device_id, endpoint, key)?;
        Ok(record.filter(|record| record.expires_at.unix_millis() > now.unix_millis()))
    }

    /// Deletes expired idempotency records and returns the deleted count.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the delete fails.
    pub fn cleanup_expired_idempotency(&self, now: Timestamp) -> Result<usize, VeyraError> {
        let conn = self.lock();
        conn.execute(
            "DELETE FROM idempotency_key WHERE expires_at <= ?1",
            params![now.unix_millis()],
        )
        .map_err(|error| map_sqlite(&error, "cleanup idempotency records"))
    }

    /// Stores or replaces the singleton non-secret host identity metadata row.
    ///
    /// **Implementation note (WP-R4 I-02):** this is currently an UPSERT. D-22's approved
    /// create-only/fail-closed host identity and reset/re-pairing semantics are not yet
    /// implemented; replacing the host identity row without an explicit reset flow would
    /// violate D-22 and remains gated (WP-R9/M6/M7).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid field bounds.
    pub fn put_host_identity(&self, record: &HostIdentityRecord) -> Result<(), VeyraError> {
        validate_text(&record.public_key, 512, "host public key")?;
        validate_text(&record.key_fingerprint, 128, "host key fingerprint")?;
        let conn = self.lock();
        conn.execute(
            "INSERT INTO host_identity (id, host_id, public_key, key_fingerprint, created_at, key_storage) \
             VALUES (1, ?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(id) DO UPDATE SET \
                host_id = excluded.host_id, \
                public_key = excluded.public_key, \
                key_fingerprint = excluded.key_fingerprint, \
                created_at = excluded.created_at, \
                key_storage = excluded.key_storage",
            params![
                record.host_id.as_str(),
                record.public_key,
                record.key_fingerprint,
                record.created_at.unix_millis(),
                record.key_storage.as_str(),
            ],
        )
        .map_err(|error| map_sqlite(&error, "put host identity"))?;
        Ok(())
    }

    /// Reads the singleton host identity metadata row.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the stored row is invalid.
    pub fn get_host_identity(&self) -> Result<Option<HostIdentityRecord>, VeyraError> {
        let conn = self.lock();
        get_host_identity_sync(&conn)
    }

    /// Inserts a device record.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid field bounds or
    /// [`VeyraError::Conflict`] for a duplicate device id.
    pub fn insert_device(&self, device: &DeviceRecord) -> Result<(), VeyraError> {
        validate_text(&device.name, 128, "device name")?;
        validate_text(&device.public_key, 512, "device public key")?;
        validate_text(&device.paired_by, 64, "device paired_by")?;
        let scopes_json = json::encode(&device.scopes, "device scopes")?;
        let conn = self.lock();
        conn.execute(
            "INSERT INTO device (id, name, public_key, scopes_json, created_at, last_seen_at, \
             revoked_at, paired_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                device.id.as_str(),
                device.name,
                device.public_key,
                scopes_json,
                device.created_at.unix_millis(),
                device.last_seen_at.map(Timestamp::unix_millis),
                device.revoked_at.map(Timestamp::unix_millis),
                device.paired_by,
            ],
        )
        .map_err(|error| map_sqlite(&error, "insert device"))?;
        Ok(())
    }

    /// Fetches a device record by id.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the stored row is invalid.
    pub fn get_device(&self, id: &DeviceId) -> Result<Option<DeviceRecord>, VeyraError> {
        let conn = self.lock();
        let mut statement = conn
            .prepare(
                "SELECT id, name, public_key, scopes_json, created_at, last_seen_at, \
                 revoked_at, paired_by FROM device WHERE id = ?1",
            )
            .map_err(|error| map_sqlite(&error, "get device"))?;
        let mut rows = statement
            .query(params![id.as_str()])
            .map_err(|error| map_sqlite(&error, "get device"))?;
        match rows
            .next()
            .map_err(|error| map_sqlite(&error, "get device"))?
        {
            Some(row) => Ok(Some(device_from_row(row)?)),
            None => Ok(None),
        }
    }

    /// Inserts a permission grant row (grant policy logic lives in M5/M6).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid fields or
    /// [`VeyraError::Conflict`] for a duplicate grant id.
    pub fn insert_permission_grant(&self, grant: &PermissionGrant) -> Result<(), VeyraError> {
        validate_text(&grant.tool, 128, "permission tool")?;
        validate_text(&grant.action, 128, "permission action")?;
        let scope_json = json::encode(&grant.scope, "permission scope")?;
        let conn = self.lock();
        conn.execute(
            "INSERT INTO permission_grant (id, device_id, tool, action, scope_json, risk, \
             granted_at, expires_at, revoked_at, granted_by_device_id) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                grant.id.as_str(),
                grant.device_id.as_str(),
                grant.tool,
                grant.action,
                scope_json,
                grant.risk.as_str(),
                grant.granted_at.unix_millis(),
                grant.expires_at.map(Timestamp::unix_millis),
                grant.revoked_at.map(Timestamp::unix_millis),
                grant.granted_by_device_id.as_ref().map(DeviceId::as_str),
            ],
        )
        .map_err(|error| map_sqlite(&error, "insert permission grant"))?;
        Ok(())
    }

    /// Lists permission grants for a device ordered by grant time.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored rows are invalid.
    pub fn list_permission_grants_for_device(
        &self,
        device_id: &DeviceId,
    ) -> Result<Vec<PermissionGrant>, VeyraError> {
        let conn = self.lock();
        let mut statement = conn
            .prepare(
                "SELECT id, device_id, tool, action, scope_json, risk, granted_at, \
                 expires_at, revoked_at, granted_by_device_id FROM permission_grant \
                 WHERE device_id = ?1 ORDER BY granted_at ASC, id ASC",
            )
            .map_err(|error| map_sqlite(&error, "list permission grants"))?;
        let mut rows = statement
            .query(params![device_id.as_str()])
            .map_err(|error| map_sqlite(&error, "list permission grants"))?;
        let mut grants = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|error| map_sqlite(&error, "list permission grants"))?
        {
            grants.push(permission_grant_from_row(row)?);
        }
        Ok(grants)
    }

    /// Marks a device revoked and revokes its sessions and permission grants in one
    /// transaction. Keeps the device row and grants for audit; returns whether the device
    /// existed.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the transaction fails.
    pub fn revoke_device(&self, device_id: &DeviceId, now: Timestamp) -> Result<bool, VeyraError> {
        let mut conn = self.lock();
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| map_sqlite(&error, "begin device revocation"))?;
        let exists: Option<i64> = transaction
            .query_row(
                "SELECT 1 FROM device WHERE id = ?1",
                params![device_id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "look up device"))?;
        if exists.is_none() {
            return Ok(false);
        }
        let now = now.unix_millis();
        transaction
            .execute(
                "UPDATE device SET revoked_at = COALESCE(revoked_at, ?1) WHERE id = ?2",
                params![now, device_id.as_str()],
            )
            .map_err(|error| map_sqlite(&error, "revoke device"))?;
        transaction
            .execute(
                "UPDATE session SET revoked_at = COALESCE(revoked_at, ?1) \
                 WHERE device_id = ?2 AND revoked_at IS NULL",
                params![now, device_id.as_str()],
            )
            .map_err(|error| map_sqlite(&error, "revoke device sessions"))?;
        transaction
            .execute(
                "UPDATE permission_grant SET revoked_at = COALESCE(revoked_at, ?1) \
                 WHERE device_id = ?2 AND revoked_at IS NULL",
                params![now, device_id.as_str()],
            )
            .map_err(|error| map_sqlite(&error, "revoke device grants"))?;
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "commit device revocation"))?;
        Ok(true)
    }

    /// Purges expired pairing sessions and returns the deleted count.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the delete fails.
    pub fn purge_expired_pairing_sessions(&self, now: Timestamp) -> Result<usize, VeyraError> {
        let conn = self.lock();
        conn.execute(
            "DELETE FROM pairing_session WHERE expires_at <= ?1",
            params![now.unix_millis()],
        )
        .map_err(|error| map_sqlite(&error, "purge pairing sessions"))
    }
}

#[cfg(test)]
mod tests {
    use super::{DeviceRecord, IdempotencyOutcome, IdempotencyRecord, KeyStorage};
    use crate::storage::SqliteStorage;
    use std::sync::Arc;
    use veyra_core::error::VeyraError;
    use veyra_core::ids::{DeviceId, GrantId};
    use veyra_core::permissions::{PermissionGrant, PermissionScope, RiskLevel};
    use veyra_core::ports::Clock;
    use veyra_core::testing::{FakeClock, FakeIdGenerator};
    use veyra_core::time::Timestamp;

    struct Fixture {
        storage: SqliteStorage,
        clock: Arc<FakeClock>,
        ids: Arc<FakeIdGenerator>,
    }

    fn fixture() -> Fixture {
        let clock = Arc::new(FakeClock::new(
            std::time::UNIX_EPOCH + std::time::Duration::from_hours(490_896),
        ));
        let ids = Arc::new(FakeIdGenerator::new("test"));
        let storage = SqliteStorage::open_in_memory(clock.clone(), ids.clone()).expect("storage");
        Fixture {
            storage,
            clock,
            ids,
        }
    }

    #[test]
    fn revoke_device_cascades_sessions_and_grants_in_one_transaction() {
        let fixture = fixture();
        let device_id = DeviceId::parse("dev_0123456789abcdef0123456789abcdef").expect("device");
        let now = Clock::now(fixture.clock.as_ref());
        fixture
            .storage
            .insert_device(&DeviceRecord {
                id: device_id.clone(),
                name: "Phone".to_owned(),
                public_key: "device-key".to_owned(),
                scopes: vec!["chat".to_owned()],
                created_at: now,
                last_seen_at: None,
                revoked_at: None,
                paired_by: "local_admin".to_owned(),
            })
            .expect("insert device");
        {
            let conn = fixture.storage.lock();
            conn.execute(
                "INSERT INTO session (id, device_id, issued_at, expires_at) \
                 VALUES ('sess-1', ?1, ?2, ?3)",
                rusqlite::params![
                    device_id.as_str(),
                    now.unix_millis(),
                    now.unix_millis() + 60_000
                ],
            )
            .expect("insert session");
        }
        let grant_id = GrantId::new_v7(fixture.ids.as_ref());
        fixture
            .storage
            .insert_permission_grant(&PermissionGrant {
                id: grant_id,
                device_id: device_id.clone(),
                tool: "time.now".to_owned(),
                action: "read".to_owned(),
                scope: PermissionScope::ClipboardRead,
                risk: RiskLevel::Low,
                granted_at: now,
                expires_at: None,
                revoked_at: None,
                granted_by_device_id: None,
            })
            .expect("insert grant");

        let later = Timestamp::from_unix_millis(now.unix_millis() + 1_000);
        assert!(
            fixture
                .storage
                .revoke_device(&device_id, later)
                .expect("revoke")
        );
        let device = fixture
            .storage
            .get_device(&device_id)
            .expect("get device")
            .expect("device exists");
        assert_eq!(device.revoked_at, Some(later));
        let grants = fixture
            .storage
            .list_permission_grants_for_device(&device_id)
            .expect("grants");
        assert_eq!(grants.len(), 1);
        assert_eq!(grants[0].revoked_at, Some(later));
        {
            let conn = fixture.storage.lock();
            let session_revoked: Option<i64> = conn
                .query_row(
                    "SELECT revoked_at FROM session WHERE id = 'sess-1'",
                    [],
                    |row| row.get(0),
                )
                .expect("session row");
            assert_eq!(session_revoked, Some(later.unix_millis()));
        }
        let unknown = DeviceId::parse("dev_ffffffffffffffffffffffffffffffff").expect("device");
        assert!(
            !fixture
                .storage
                .revoke_device(&unknown, later)
                .expect("unknown")
        );
    }

    #[test]
    fn purge_expired_pairing_sessions_removes_only_expired_rows() {
        let fixture = fixture();
        let now = Clock::now(fixture.clock.as_ref()).unix_millis();
        {
            let conn = fixture.storage.lock();
            for (id, expires) in [("pair-old", now - 1), ("pair-new", now + 60_000)] {
                conn.execute(
                    "INSERT INTO pairing_session (id, secret_hash, state, attempts, created_at, expires_at) \
                     VALUES (?1, 'hash', 'open', 0, ?2, ?3)",
                    rusqlite::params![id, now - 1_000, expires],
                )
                .expect("insert pairing session");
            }
        }
        let purged = fixture
            .storage
            .purge_expired_pairing_sessions(Clock::now(fixture.clock.as_ref()))
            .expect("purge");
        assert_eq!(purged, 1);
        let conn = fixture.storage.lock();
        let remaining: i64 = conn
            .query_row("SELECT COUNT(*) FROM pairing_session", [], |row| row.get(0))
            .expect("count");
        assert_eq!(remaining, 1);
    }

    #[test]
    fn host_identity_roundtrips_without_private_key() {
        let fixture = fixture();
        let now = Clock::now(fixture.clock.as_ref());
        let host_id = veyra_core::ids::HostId::parse("host_0123456789abcdef0123456789abcdef")
            .expect("host id");
        assert!(fixture.storage.get_host_identity().expect("get").is_none());
        let record = super::HostIdentityRecord {
            host_id: host_id.clone(),
            public_key: "public-key".to_owned(),
            key_fingerprint: "fingerprint".to_owned(),
            created_at: now,
            key_storage: KeyStorage::OsKeychain,
        };
        fixture.storage.put_host_identity(&record).expect("put");
        assert_eq!(
            fixture.storage.get_host_identity().expect("get"),
            Some(record)
        );
    }

    #[test]
    fn idempotency_replay_conflict_and_expiry() {
        let fixture = fixture();
        let device_id = DeviceId::parse("dev_0123456789abcdef0123456789abcdef").expect("device");
        let now = Clock::now(fixture.clock.as_ref());
        let entry = IdempotencyRecord {
            device_id: device_id.clone(),
            endpoint: "POST /v1/turns".to_owned(),
            key: "key-1".to_owned(),
            request_hash: "a".repeat(64),
            response_json: Some("{\"turn_id\":\"t1\"}".to_owned()),
            turn_id: None,
            created_at: now,
            expires_at: Timestamp::from_unix_millis(now.unix_millis() + 60_000),
        };
        assert!(matches!(
            fixture.storage.record_idempotency(&entry).expect("insert"),
            IdempotencyOutcome::Inserted
        ));
        let replay = fixture.storage.record_idempotency(&entry).expect("replay");
        match replay {
            IdempotencyOutcome::Replay(record) => assert_eq!(record, entry),
            IdempotencyOutcome::Inserted => panic!("expected replay"),
        }
        let mut conflicting = entry.clone();
        conflicting.request_hash = "b".repeat(64);
        assert!(matches!(
            fixture.storage.record_idempotency(&conflicting),
            Err(VeyraError::Conflict(_))
        ));
        let before_expiry = Timestamp::from_unix_millis(now.unix_millis() + 1_000);
        assert!(
            fixture
                .storage
                .lookup_idempotency(&device_id, "POST /v1/turns", "key-1", before_expiry)
                .expect("lookup")
                .is_some()
        );
        let after_expiry = Timestamp::from_unix_millis(now.unix_millis() + 61_000);
        assert!(
            fixture
                .storage
                .lookup_idempotency(&device_id, "POST /v1/turns", "key-1", after_expiry)
                .expect("lookup")
                .is_none()
        );
        assert_eq!(
            fixture
                .storage
                .cleanup_expired_idempotency(after_expiry)
                .expect("cleanup"),
            1
        );
        assert_eq!(
            fixture
                .storage
                .lookup_idempotency(&device_id, "POST /v1/turns", "key-1", before_expiry)
                .expect("lookup"),
            None
        );
    }

    #[test]
    fn idempotency_expired_entry_can_be_replaced_and_expiry_is_validated() {
        let fixture = fixture();
        let device_id = DeviceId::parse("dev_0123456789abcdef0123456789abcdef").expect("device");
        let now = Clock::now(fixture.clock.as_ref());
        let invalid = IdempotencyRecord {
            device_id: device_id.clone(),
            endpoint: "POST /v1/turns".to_owned(),
            key: "key-expired".to_owned(),
            request_hash: "a".repeat(64),
            response_json: None,
            turn_id: None,
            created_at: now,
            expires_at: now,
        };
        assert!(matches!(
            fixture.storage.record_idempotency(&invalid),
            Err(VeyraError::Validation(_))
        ));
        let first = IdempotencyRecord {
            expires_at: Timestamp::from_unix_millis(now.unix_millis() + 1_000),
            ..invalid.clone()
        };
        assert!(matches!(
            fixture
                .storage
                .record_idempotency(&first)
                .expect("first insert"),
            IdempotencyOutcome::Inserted
        ));
        fixture.clock.advance(std::time::Duration::from_secs(2));
        let later = Clock::now(fixture.clock.as_ref());
        let second = IdempotencyRecord {
            device_id: device_id.clone(),
            endpoint: "POST /v1/turns".to_owned(),
            key: "key-expired".to_owned(),
            request_hash: "b".repeat(64),
            response_json: Some("{}".to_owned()),
            turn_id: None,
            created_at: later,
            expires_at: Timestamp::from_unix_millis(later.unix_millis() + 1_000),
        };
        assert!(matches!(
            fixture
                .storage
                .record_idempotency(&second)
                .expect("replace expired"),
            IdempotencyOutcome::Inserted
        ));
        assert_eq!(
            fixture
                .storage
                .lookup_idempotency(&device_id, "POST /v1/turns", "key-expired", later)
                .expect("lookup"),
            Some(second)
        );
    }
}
