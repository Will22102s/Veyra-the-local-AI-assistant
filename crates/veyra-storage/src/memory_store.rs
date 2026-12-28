//! `MemoryStore` implementation over `SQLite` (`M1-04`).
//!
//! Memory remains off by default and its product scope (D-09) is open. Retrieval is a
//! bounded Phase 1 keyword baseline (case-insensitive substring match) with no FTS5
//! virtual table, keeping schema choices reversible while schema v1 remains unfrozen
//! (D-07 conditionally approved but not closed; ADR-0011 Proposed).

use async_trait::async_trait;
use rusqlite::{Connection, Row, params};
use veyra_core::error::VeyraError;
use veyra_core::ids::{ConversationId, MemoryId, TurnId};
use veyra_core::memory::{
    MemoryFilter, MemoryItem, MemoryKind, MemoryPatch, MemoryScope, NewMemoryItem,
    RetrievalRequest, ScoredMemoryItem, Sensitivity,
};
use veyra_core::ports::MemoryStore;
use veyra_core::time::Timestamp;

use crate::error::{invalid_stored_row, map_sqlite};
use crate::row;
use crate::storage::SqliteStorage;

const MAX_RETRIEVE_LIMIT: usize = 1_000;

fn kind_str(kind: MemoryKind) -> &'static str {
    match kind {
        MemoryKind::Fact => "fact",
        MemoryKind::Preference => "preference",
        MemoryKind::Summary => "summary",
    }
}

fn parse_kind(value: &str) -> Result<MemoryKind, VeyraError> {
    match value {
        "fact" => Ok(MemoryKind::Fact),
        "preference" => Ok(MemoryKind::Preference),
        "summary" => Ok(MemoryKind::Summary),
        _ => Err(invalid_stored_row()),
    }
}

fn sensitivity_str(sensitivity: Sensitivity) -> &'static str {
    match sensitivity {
        Sensitivity::Normal => "normal",
        Sensitivity::Sensitive => "sensitive",
    }
}

fn parse_sensitivity(value: &str) -> Result<Sensitivity, VeyraError> {
    match value {
        "normal" => Ok(Sensitivity::Normal),
        "sensitive" => Ok(Sensitivity::Sensitive),
        _ => Err(invalid_stored_row()),
    }
}

#[allow(clippy::cast_possible_truncation)]
fn confidence_from_f64(value: f64) -> Result<f32, VeyraError> {
    if !value.is_finite() {
        return Err(invalid_stored_row());
    }
    Ok(value as f32)
}

fn memory_from_row(row: &Row<'_>) -> Result<MemoryItem, VeyraError> {
    let scope = row::parse_stored::<MemoryScope>(&row::string(row, 1)?)?;
    let confidence = row::optional_f64(row, 6)?
        .map(confidence_from_f64)
        .transpose()?;
    Ok(MemoryItem {
        id: row::id::<MemoryId>(row, 0)?,
        scope,
        kind: parse_kind(&row::string(row, 2)?)?,
        content: row::string(row, 3)?,
        source_conversation_id: row::optional_id(row, 4)?,
        source_turn_id: row::optional_id(row, 5)?,
        confidence,
        sensitivity: parse_sensitivity(&row::string(row, 7)?)?,
        created_at: row::timestamp(row, 8)?,
        updated_at: row::timestamp(row, 9)?,
        last_accessed_at: row::optional_timestamp(row, 10)?,
    })
}

const MEMORY_SELECT: &str = "SELECT id, scope, kind, content, source_conversation_id, \
    source_turn_id, confidence, sensitivity, created_at, updated_at, last_accessed_at \
    FROM memory_item";

fn select_memory(
    conn: &Connection,
    where_clause: &'static str,
    parameters: &[&dyn rusqlite::ToSql],
) -> Result<Vec<MemoryItem>, VeyraError> {
    let mut statement = conn
        .prepare(&format!("{MEMORY_SELECT} {where_clause}"))
        .map_err(|error| map_sqlite(&error, "list memory"))?;
    let mut rows = statement
        .query(parameters)
        .map_err(|error| map_sqlite(&error, "list memory"))?;
    let mut items = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list memory"))?
    {
        items.push(memory_from_row(row)?);
    }
    Ok(items)
}

pub(crate) fn list_memory_sync(
    conn: &Connection,
    include_sensitive: bool,
) -> Result<Vec<MemoryItem>, VeyraError> {
    let items = select_memory(conn, "ORDER BY created_at ASC, id ASC", &[])?;
    Ok(items
        .into_iter()
        .filter(|item| include_sensitive || item.sensitivity == Sensitivity::Normal)
        .collect())
}

fn load_memory(conn: &Connection, id: &MemoryId) -> Result<Option<MemoryItem>, VeyraError> {
    let mut statement = conn
        .prepare(&format!("{MEMORY_SELECT} WHERE id = ?1"))
        .map_err(|error| map_sqlite(&error, "get memory"))?;
    let mut rows = statement
        .query(params![id.as_str()])
        .map_err(|error| map_sqlite(&error, "get memory"))?;
    match rows
        .next()
        .map_err(|error| map_sqlite(&error, "get memory"))?
    {
        Some(row) => Ok(Some(memory_from_row(row)?)),
        None => Ok(None),
    }
}

#[async_trait]
impl MemoryStore for SqliteStorage {
    async fn remember(&self, item: NewMemoryItem) -> Result<MemoryItem, VeyraError> {
        if item.content.trim().is_empty() {
            return Err(VeyraError::Validation(
                "memory content must not be empty".to_owned(),
            ));
        }
        if item.content.len() > 64 * 1024 {
            return Err(VeyraError::Validation(
                "memory content exceeds maximum size".to_owned(),
            ));
        }
        if let Some(confidence) = item.confidence
            && (!confidence.is_finite() || !(0.0..=1.0).contains(&confidence))
        {
            return Err(VeyraError::Validation(
                "memory confidence must be a finite value between 0 and 1".to_owned(),
            ));
        }
        let conn = self.lock();
        let now = self.clock.now();
        let record = MemoryItem {
            id: MemoryId::new_v7(self.ids.as_ref()),
            scope: item.scope,
            kind: item.kind,
            content: item.content,
            source_conversation_id: item.source_conversation_id,
            source_turn_id: item.source_turn_id,
            confidence: item.confidence,
            sensitivity: item.sensitivity,
            created_at: now,
            updated_at: now,
            last_accessed_at: None,
        };
        let confidence = record.confidence.map(f64::from);
        conn.execute(
            "INSERT INTO memory_item (id, scope, kind, content, source_conversation_id, \
             source_turn_id, confidence, sensitivity, created_at, updated_at, last_accessed_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                record.id.as_str(),
                record.scope.to_string(),
                kind_str(record.kind),
                record.content,
                record
                    .source_conversation_id
                    .as_ref()
                    .map(ConversationId::as_str),
                record.source_turn_id.as_ref().map(TurnId::as_str),
                confidence,
                sensitivity_str(record.sensitivity),
                record.created_at.unix_millis(),
                record.updated_at.unix_millis(),
                record.last_accessed_at.map(Timestamp::unix_millis),
            ],
        )
        .map_err(|error| map_sqlite(&error, "insert memory"))?;
        Ok(record)
    }

    async fn retrieve(
        &self,
        request: RetrievalRequest,
    ) -> Result<Vec<ScoredMemoryItem>, VeyraError> {
        let conn = self.lock();
        let scope_filter = request.scope.as_ref().map(MemoryScope::to_string);
        let items = select_memory(
            &conn,
            "WHERE (?1 IS NULL OR scope = ?1) ORDER BY created_at ASC, id ASC",
            &[&scope_filter],
        )?;
        let query = request.query.to_lowercase();
        let mut scored: Vec<ScoredMemoryItem> = items
            .into_iter()
            .filter_map(|item| {
                let score = if query.is_empty() || item.content.to_lowercase().contains(&query) {
                    1.0_f32
                } else {
                    0.0_f32
                };
                if score == 0.0 || request.threshold.is_some_and(|threshold| score < threshold) {
                    return None;
                }
                Some(ScoredMemoryItem {
                    item,
                    score,
                    provenance: "keyword".to_owned(),
                })
            })
            .collect();
        scored.sort_by(|left, right| {
            right
                .score
                .partial_cmp(&left.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.item.created_at.cmp(&right.item.created_at))
        });
        scored.truncate(request.limit.min(MAX_RETRIEVE_LIMIT));
        Ok(scored)
    }

    async fn list(&self, filter: MemoryFilter) -> Result<Vec<MemoryItem>, VeyraError> {
        let conn = self.lock();
        let scope_filter = filter.scope.as_ref().map(MemoryScope::to_string);
        let kind_filter = filter.kind.map(|kind| kind_str(kind).to_owned());
        select_memory(
            &conn,
            "WHERE (?1 IS NULL OR scope = ?1) AND (?2 IS NULL OR kind = ?2) \
             ORDER BY created_at ASC, id ASC",
            &[&scope_filter, &kind_filter],
        )
    }

    async fn update(&self, id: &MemoryId, patch: MemoryPatch) -> Result<MemoryItem, VeyraError> {
        let conn = self.lock();
        let Some(mut item) = load_memory(&conn, id)? else {
            return Err(VeyraError::NotFound("memory".to_owned()));
        };
        if let Some(content) = patch.content {
            if content.trim().is_empty() {
                return Err(VeyraError::Validation(
                    "memory content must not be empty".to_owned(),
                ));
            }
            if content.len() > 64 * 1024 {
                return Err(VeyraError::Validation(
                    "memory content exceeds maximum size".to_owned(),
                ));
            }
            item.content = content;
        }
        if let Some(sensitivity) = patch.sensitivity {
            item.sensitivity = sensitivity;
        }
        item.updated_at = self.clock.now();
        conn.execute(
            "UPDATE memory_item SET content = ?1, sensitivity = ?2, updated_at = ?3 \
             WHERE id = ?4",
            params![
                item.content,
                sensitivity_str(item.sensitivity),
                item.updated_at.unix_millis(),
                item.id.as_str(),
            ],
        )
        .map_err(|error| map_sqlite(&error, "update memory"))?;
        Ok(item)
    }

    async fn delete(&self, id: &MemoryId) -> Result<(), VeyraError> {
        let conn = self.lock();
        let changed = conn
            .execute(
                "DELETE FROM memory_item WHERE id = ?1",
                params![id.as_str()],
            )
            .map_err(|error| map_sqlite(&error, "delete memory"))?;
        SqliteStorage::require_changed(changed, "memory")
    }
}
