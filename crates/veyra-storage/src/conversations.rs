//! `ConversationStore` implementation over `SQLite` (`M1-04`).

use async_trait::async_trait;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};
use veyra_core::conversation::{
    ContentPart, Conversation, ConversationFilter, FinishReason, InputModality, Message,
    MessageRole, NewConversation, NewMessage, Turn, TurnStatus, Usage,
};
use veyra_core::error::{VeyraError, WireError};
use veyra_core::ids::{ConversationId, InstallationId, MessageId, ProfileId, TurnId};
use veyra_core::ports::ConversationStore;
use veyra_core::time::Timestamp;

use crate::error::{invalid_stored_row, json_decode_failed, json_encode_failed, map_sqlite};
use crate::row;
use crate::storage::SqliteStorage;

const MAX_READ_LIMIT: usize = 1_000;

fn read_limit(limit: usize) -> i64 {
    i64::try_from(limit.min(MAX_READ_LIMIT)).unwrap_or(1_000)
}

fn input_modality_str(modality: InputModality) -> &'static str {
    match modality {
        InputModality::Text => "text",
        InputModality::Voice => "voice",
    }
}

fn parse_input_modality(value: &str) -> Result<InputModality, VeyraError> {
    match value {
        "text" => Ok(InputModality::Text),
        "voice" => Ok(InputModality::Voice),
        _ => Err(invalid_stored_row()),
    }
}

fn role_str(role: MessageRole) -> &'static str {
    match role {
        MessageRole::User => "user",
        MessageRole::Assistant => "assistant",
        MessageRole::Tool => "tool",
        MessageRole::System => "system",
    }
}

fn parse_role(value: &str) -> Result<MessageRole, VeyraError> {
    match value {
        "user" => Ok(MessageRole::User),
        "assistant" => Ok(MessageRole::Assistant),
        "tool" => Ok(MessageRole::Tool),
        "system" => Ok(MessageRole::System),
        _ => Err(invalid_stored_row()),
    }
}

fn parse_turn_status(value: &str) -> Result<TurnStatus, VeyraError> {
    match value {
        "queued" => Ok(TurnStatus::Queued),
        "running" => Ok(TurnStatus::Running),
        "completed" => Ok(TurnStatus::Completed),
        "cancelled" => Ok(TurnStatus::Cancelled),
        "failed" => Ok(TurnStatus::Failed),
        "interrupted" => Ok(TurnStatus::Interrupted),
        _ => Err(invalid_stored_row()),
    }
}

fn finish_reason_str(reason: FinishReason) -> &'static str {
    match reason {
        FinishReason::Stop => "stop",
        FinishReason::Length => "length",
        FinishReason::ToolCalls => "tool_calls",
        FinishReason::Cancelled => "cancelled",
        FinishReason::ContentFilter => "content_filter",
    }
}

fn parse_finish_reason(value: &str) -> Result<FinishReason, VeyraError> {
    match value {
        "stop" => Ok(FinishReason::Stop),
        "length" => Ok(FinishReason::Length),
        "tool_calls" => Ok(FinishReason::ToolCalls),
        "cancelled" => Ok(FinishReason::Cancelled),
        "content_filter" => Ok(FinishReason::ContentFilter),
        _ => Err(invalid_stored_row()),
    }
}

fn conversation_from_row(row: &Row<'_>) -> Result<Conversation, VeyraError> {
    Ok(Conversation {
        id: row::id::<ConversationId>(row, 0)?,
        title: row::optional_string(row, 1)?,
        profile_id: row::optional_id(row, 2)?,
        last_seq: row::u64_value(row, 3)?,
        created_at: row::timestamp(row, 4)?,
        updated_at: row::timestamp(row, 5)?,
        deleted_at: row::optional_timestamp(row, 6)?,
    })
}

fn turn_from_row(row: &Row<'_>) -> Result<Turn, VeyraError> {
    let input_modality = parse_input_modality(&row::string(row, 6)?)?;
    let status = parse_turn_status(&row::string(row, 7)?)?;
    let finish_reason = row::optional_string(row, 8)?
        .map(|value| parse_finish_reason(&value))
        .transpose()?;
    let error_code = row::optional_string(row, 9)?;
    let error_message = row::optional_string(row, 10)?;
    let error_retryable = row::optional_i64(row, 11)?;
    let error_details_json = row::optional_string(row, 12)?;
    let error = error_code
        .map(|code| -> Result<WireError, VeyraError> {
            let details = error_details_json
                .as_deref()
                .map(|value| {
                    serde_json::from_str::<serde_json::Value>(value)
                        .map_err(|_| json_decode_failed("turn error details"))
                })
                .transpose()?;
            Ok(WireError {
                code,
                message: error_message.unwrap_or_default(),
                retryable: error_retryable.unwrap_or(0) != 0,
                details,
            })
        })
        .transpose()?;
    let prompt_tokens = row::optional_u32(row, 13)?;
    let completion_tokens = row::optional_u32(row, 14)?;
    let total_tokens = row::optional_u32(row, 15)?;
    let usage = if prompt_tokens.is_some() || completion_tokens.is_some() || total_tokens.is_some()
    {
        Some(Usage {
            prompt_tokens: prompt_tokens.unwrap_or(0),
            completion_tokens: completion_tokens.unwrap_or(0),
            total_tokens: total_tokens.unwrap_or(0),
        })
    } else {
        None
    };
    Ok(Turn {
        id: row::id::<TurnId>(row, 0)?,
        conversation_id: row::id(row, 1)?,
        seq: row::u64_value(row, 2)?,
        installation_id: row::optional_id(row, 3)?,
        model_identity_id: row::id(row, 4)?,
        profile_id: row::optional_id(row, 5)?,
        input_modality,
        status,
        finish_reason,
        error,
        usage,
        created_at: row::timestamp(row, 16)?,
        started_at: row::optional_timestamp(row, 17)?,
        completed_at: row::optional_timestamp(row, 18)?,
    })
}

fn message_from_row(row: &Row<'_>) -> Result<Message, VeyraError> {
    let content_json = row::string(row, 5)?;
    let content: Vec<ContentPart> =
        serde_json::from_str(&content_json).map_err(|_| json_decode_failed("message content"))?;
    Ok(Message {
        id: row::id::<MessageId>(row, 0)?,
        conversation_id: row::id(row, 1)?,
        turn_id: row::id(row, 2)?,
        seq: row::u64_value(row, 3)?,
        role: parse_role(&row::string(row, 4)?)?,
        content,
        reasoning: row::optional_string(row, 6)?,
        tool_call_id: row::optional_string(row, 7)?,
        tool_name: row::optional_string(row, 8)?,
        created_at: row::timestamp(row, 9)?,
    })
}

struct SerializedTurn<'a> {
    error_code: Option<&'a str>,
    error_message: Option<&'a str>,
    error_retryable: Option<i64>,
    error_details_json: Option<String>,
    prompt_tokens: Option<i64>,
    completion_tokens: Option<i64>,
    total_tokens: Option<i64>,
}

fn serialize_turn(turn: &Turn) -> Result<SerializedTurn<'_>, VeyraError> {
    let error_details_json = turn
        .error
        .as_ref()
        .and_then(|error| error.details.as_ref())
        .map(serde_json::to_string)
        .transpose()
        .map_err(|_| json_encode_failed("turn error details"))?;
    let (error_code, error_message, error_retryable) = match &turn.error {
        Some(error) => (
            Some(error.code.as_str()),
            Some(error.message.as_str()),
            Some(i64::from(error.retryable)),
        ),
        None => (None, None, None),
    };
    let (prompt_tokens, completion_tokens, total_tokens) = match turn.usage {
        Some(usage) => (
            Some(i64::from(usage.prompt_tokens)),
            Some(i64::from(usage.completion_tokens)),
            Some(i64::from(usage.total_tokens)),
        ),
        None => (None, None, None),
    };
    Ok(SerializedTurn {
        error_code,
        error_message,
        error_retryable,
        error_details_json,
        prompt_tokens,
        completion_tokens,
        total_tokens,
    })
}

fn insert_turn(conn: &Connection, turn: &Turn) -> Result<(), VeyraError> {
    let serialized = serialize_turn(turn)?;
    let seq = i64::try_from(turn.seq)
        .map_err(|_| VeyraError::Validation("turn seq out of range".to_owned()))?;
    conn.execute(
        "INSERT INTO turn (
            id, conversation_id, seq, installation_id, model_identity_id, profile_id,
            input_modality, status, finish_reason, error_code, error_message,
            error_retryable, error_details_json, prompt_tokens, completion_tokens,
            total_tokens, created_at, started_at, completed_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19
        )",
        params![
            turn.id.as_str(),
            turn.conversation_id.as_str(),
            seq,
            turn.installation_id.as_ref().map(InstallationId::as_str),
            turn.model_identity_id.as_str(),
            turn.profile_id.as_ref().map(ProfileId::as_str),
            input_modality_str(turn.input_modality),
            turn.status.as_str(),
            turn.finish_reason.map(finish_reason_str),
            serialized.error_code,
            serialized.error_message,
            serialized.error_retryable,
            serialized.error_details_json,
            serialized.prompt_tokens,
            serialized.completion_tokens,
            serialized.total_tokens,
            turn.created_at.unix_millis(),
            turn.started_at.map(Timestamp::unix_millis),
            turn.completed_at.map(Timestamp::unix_millis),
        ],
    )
    .map_err(|error| map_sqlite(&error, "insert turn"))?;
    Ok(())
}

fn update_turn(conn: &Connection, turn: &Turn) -> Result<usize, VeyraError> {
    let serialized = serialize_turn(turn)?;
    let seq = i64::try_from(turn.seq)
        .map_err(|_| VeyraError::Validation("turn seq out of range".to_owned()))?;
    conn.execute(
        "UPDATE turn SET
            seq = ?1, installation_id = ?2, model_identity_id = ?3, profile_id = ?4,
            input_modality = ?5, status = ?6, finish_reason = ?7, error_code = ?8,
            error_message = ?9, error_retryable = ?10, error_details_json = ?11,
            prompt_tokens = ?12, completion_tokens = ?13, total_tokens = ?14,
            created_at = ?15, started_at = ?16, completed_at = ?17
         WHERE id = ?18",
        params![
            seq,
            turn.installation_id.as_ref().map(InstallationId::as_str),
            turn.model_identity_id.as_str(),
            turn.profile_id.as_ref().map(ProfileId::as_str),
            input_modality_str(turn.input_modality),
            turn.status.as_str(),
            turn.finish_reason.map(finish_reason_str),
            serialized.error_code,
            serialized.error_message,
            serialized.error_retryable,
            serialized.error_details_json,
            serialized.prompt_tokens,
            serialized.completion_tokens,
            serialized.total_tokens,
            turn.created_at.unix_millis(),
            turn.started_at.map(Timestamp::unix_millis),
            turn.completed_at.map(Timestamp::unix_millis),
            turn.id.as_str(),
        ],
    )
    .map_err(|error| map_sqlite(&error, "update turn"))
}

const TURN_SELECT: &str = "SELECT id, conversation_id, seq, installation_id, model_identity_id, \
    profile_id, input_modality, status, finish_reason, error_code, error_message, \
    error_retryable, error_details_json, prompt_tokens, completion_tokens, total_tokens, \
    created_at, started_at, completed_at FROM turn";

const MESSAGE_SELECT: &str = "SELECT id, conversation_id, turn_id, seq, role, content_json, \
    reasoning_text, tool_call_id, tool_name, created_at FROM message";

pub(crate) fn load_conversation(
    conn: &Connection,
    id: &ConversationId,
) -> Result<Option<Conversation>, VeyraError> {
    let mut statement = conn
        .prepare(
            "SELECT id, title, profile_id, last_seq, created_at, updated_at, deleted_at \
             FROM conversation WHERE id = ?1",
        )
        .map_err(|error| map_sqlite(&error, "get conversation"))?;
    let mut rows = statement
        .query(params![id.as_str()])
        .map_err(|error| map_sqlite(&error, "get conversation"))?;
    match rows
        .next()
        .map_err(|error| map_sqlite(&error, "get conversation"))?
    {
        Some(row) => Ok(Some(conversation_from_row(row)?)),
        None => Ok(None),
    }
}

pub(crate) fn list_conversations_sync(
    conn: &Connection,
    filter: &ConversationFilter,
) -> Result<Vec<Conversation>, VeyraError> {
    let mut statement = conn
        .prepare(
            "SELECT id, title, profile_id, last_seq, created_at, updated_at, deleted_at \
             FROM conversation WHERE (?1 = 1 OR deleted_at IS NULL) \
             ORDER BY updated_at DESC, id ASC LIMIT ?2",
        )
        .map_err(|error| map_sqlite(&error, "list conversations"))?;
    let limit = filter.limit.map_or(-1_i64, read_limit);
    let mut rows = statement
        .query(params![i64::from(filter.include_deleted), limit])
        .map_err(|error| map_sqlite(&error, "list conversations"))?;
    let mut items = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list conversations"))?
    {
        items.push(conversation_from_row(row)?);
    }
    Ok(items)
}

pub(crate) fn list_turns_for_conversation(
    conn: &Connection,
    conversation_id: &ConversationId,
) -> Result<Vec<Turn>, VeyraError> {
    let mut statement = conn
        .prepare(&format!(
            "{TURN_SELECT} WHERE conversation_id = ?1 ORDER BY seq ASC, id ASC"
        ))
        .map_err(|error| map_sqlite(&error, "list turns"))?;
    let mut rows = statement
        .query(params![conversation_id.as_str()])
        .map_err(|error| map_sqlite(&error, "list turns"))?;
    let mut turns = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list turns"))?
    {
        turns.push(turn_from_row(row)?);
    }
    Ok(turns)
}

pub(crate) fn list_messages_for_conversation(
    conn: &Connection,
    conversation_id: &ConversationId,
) -> Result<Vec<Message>, VeyraError> {
    let mut statement = conn
        .prepare(&format!(
            "{MESSAGE_SELECT} WHERE conversation_id = ?1 ORDER BY seq ASC, id ASC"
        ))
        .map_err(|error| map_sqlite(&error, "list messages"))?;
    let mut rows = statement
        .query(params![conversation_id.as_str()])
        .map_err(|error| map_sqlite(&error, "list messages"))?;
    let mut messages = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list messages"))?
    {
        messages.push(message_from_row(row)?);
    }
    Ok(messages)
}

fn load_turn(conn: &Connection, id: &TurnId) -> Result<Option<Turn>, VeyraError> {
    let mut statement = conn
        .prepare(&format!("{TURN_SELECT} WHERE id = ?1"))
        .map_err(|error| map_sqlite(&error, "get turn"))?;
    let mut rows = statement
        .query(params![id.as_str()])
        .map_err(|error| map_sqlite(&error, "get turn"))?;
    match rows
        .next()
        .map_err(|error| map_sqlite(&error, "get turn"))?
    {
        Some(row) => Ok(Some(turn_from_row(row)?)),
        None => Ok(None),
    }
}

fn conversation_last_seq(
    conn: &Connection,
    id: &ConversationId,
) -> Result<Option<u64>, VeyraError> {
    let value: Option<i64> = conn
        .query_row(
            "SELECT last_seq FROM conversation WHERE id = ?1",
            params![id.as_str()],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| map_sqlite(&error, "read conversation sequence"))?;
    value
        .map(|value| u64::try_from(value).map_err(|_| invalid_stored_row()))
        .transpose()
}

#[async_trait]
impl ConversationStore for SqliteStorage {
    async fn create_conversation(
        &self,
        conversation: NewConversation,
    ) -> Result<Conversation, VeyraError> {
        let conn = self.lock();
        let now = self.clock.now();
        let record = Conversation {
            id: ConversationId::new_v7(self.ids.as_ref()),
            title: conversation.title,
            profile_id: conversation.profile_id,
            created_at: now,
            updated_at: now,
            last_seq: 0,
            deleted_at: None,
        };
        conn.execute(
            "INSERT INTO conversation (id, title, profile_id, last_seq, created_at, updated_at, deleted_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                record.id.as_str(),
                record.title.as_deref(),
                record.profile_id.as_ref().map(ProfileId::as_str),
                i64::try_from(record.last_seq).unwrap_or(0),
                record.created_at.unix_millis(),
                record.updated_at.unix_millis(),
                record.deleted_at.map(Timestamp::unix_millis),
            ],
        )
        .map_err(|error| map_sqlite(&error, "create conversation"))?;
        Ok(record)
    }

    async fn get_conversation(
        &self,
        id: &ConversationId,
    ) -> Result<Option<Conversation>, VeyraError> {
        let conn = self.lock();
        load_conversation(&conn, id)
    }

    async fn list_conversations(
        &self,
        filter: ConversationFilter,
    ) -> Result<Vec<Conversation>, VeyraError> {
        let conn = self.lock();
        list_conversations_sync(&conn, &filter)
    }

    async fn rename_conversation(
        &self,
        id: &ConversationId,
        title: Option<String>,
    ) -> Result<(), VeyraError> {
        let conn = self.lock();
        let changed = conn
            .execute(
                "UPDATE conversation SET title = ?1, updated_at = ?2 WHERE id = ?3",
                params![
                    title.as_deref(),
                    self.clock.now().unix_millis(),
                    id.as_str()
                ],
            )
            .map_err(|error| map_sqlite(&error, "rename conversation"))?;
        SqliteStorage::require_changed(changed, "conversation")
    }

    async fn delete_conversation(&self, id: &ConversationId) -> Result<(), VeyraError> {
        let conn = self.lock();
        let changed = conn
            .execute(
                "DELETE FROM conversation WHERE id = ?1",
                params![id.as_str()],
            )
            .map_err(|error| map_sqlite(&error, "delete conversation"))?;
        SqliteStorage::require_changed(changed, "conversation")
    }

    async fn append_message(&self, message: NewMessage) -> Result<Message, VeyraError> {
        if message.content.is_empty() {
            return Err(VeyraError::Validation(
                "message content must not be empty".to_owned(),
            ));
        }
        let content_json = serde_json::to_string(&message.content)
            .map_err(|_| json_encode_failed("message content"))?;
        let mut conn = self.lock();
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| map_sqlite(&error, "begin message append"))?;
        let Some(last_seq) = conversation_last_seq(&transaction, &message.conversation_id)? else {
            return Err(VeyraError::NotFound("conversation".to_owned()));
        };
        let turn_conversation: Option<String> = transaction
            .query_row(
                "SELECT conversation_id FROM turn WHERE id = ?1",
                params![message.turn_id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "look up turn"))?;
        match turn_conversation {
            None => return Err(VeyraError::NotFound("turn".to_owned())),
            Some(found) if found != message.conversation_id.as_str() => {
                return Err(VeyraError::Validation(
                    "turn does not belong to conversation".to_owned(),
                ));
            }
            Some(_) => {}
        }
        let now = self.clock.now();
        let seq = last_seq.saturating_add(1);
        let seq_i64 = i64::try_from(seq)
            .map_err(|_| VeyraError::ResourceExhausted("message sequence exhausted".to_owned()))?;
        let record = Message {
            id: MessageId::new_v7(self.ids.as_ref()),
            conversation_id: message.conversation_id,
            turn_id: message.turn_id,
            seq,
            role: message.role,
            content: message.content,
            reasoning: message.reasoning,
            tool_call_id: message.tool_call_id,
            tool_name: message.tool_name,
            created_at: now,
        };
        transaction
            .execute(
                "UPDATE conversation SET last_seq = ?1, updated_at = ?2 WHERE id = ?3",
                params![seq_i64, now.unix_millis(), record.conversation_id.as_str()],
            )
            .map_err(|error| map_sqlite(&error, "update conversation sequence"))?;
        transaction
            .execute(
                "INSERT INTO message (id, conversation_id, turn_id, seq, role, content_json, \
                 reasoning_text, tool_call_id, tool_name, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    record.id.as_str(),
                    record.conversation_id.as_str(),
                    record.turn_id.as_str(),
                    seq_i64,
                    role_str(record.role),
                    content_json,
                    record.reasoning.as_deref(),
                    record.tool_call_id.as_deref(),
                    record.tool_name.as_deref(),
                    record.created_at.unix_millis(),
                ],
            )
            .map_err(|error| map_sqlite(&error, "insert message"))?;
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "commit message append"))?;
        Ok(record)
    }

    async fn messages_after(
        &self,
        id: &ConversationId,
        after_seq: u64,
        limit: usize,
    ) -> Result<Vec<Message>, VeyraError> {
        let conn = self.lock();
        let after = i64::try_from(after_seq).unwrap_or(i64::MAX);
        let mut statement = conn
            .prepare(&format!(
                "{MESSAGE_SELECT} WHERE conversation_id = ?1 AND seq > ?2 \
                 ORDER BY seq ASC, id ASC LIMIT ?3"
            ))
            .map_err(|error| map_sqlite(&error, "list messages"))?;
        let mut rows = statement
            .query(params![id.as_str(), after, read_limit(limit)])
            .map_err(|error| map_sqlite(&error, "list messages"))?;
        let mut messages = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|error| map_sqlite(&error, "list messages"))?
        {
            messages.push(message_from_row(row)?);
        }
        Ok(messages)
    }

    async fn upsert_turn(&self, turn: Turn) -> Result<(), VeyraError> {
        let mut conn = self.lock();
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| map_sqlite(&error, "begin turn upsert"))?;
        let Some(last_seq) = conversation_last_seq(&transaction, &turn.conversation_id)? else {
            return Err(VeyraError::NotFound("conversation".to_owned()));
        };
        let existing: Option<(String, String, i64)> = transaction
            .query_row(
                "SELECT status, conversation_id, seq FROM turn WHERE id = ?1",
                params![turn.id.as_str()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "look up turn"))?;
        if let Some((existing_status, existing_conversation, existing_seq)) = existing {
            if existing_conversation != turn.conversation_id.as_str() {
                return Err(VeyraError::Validation(
                    "turn does not belong to conversation".to_owned(),
                ));
            }
            let stored_seq = u64::try_from(existing_seq).map_err(|_| invalid_stored_row())?;
            if turn.seq != 0 && turn.seq != stored_seq {
                return Err(VeyraError::Conflict(
                    "turn sequence is immutable".to_owned(),
                ));
            }
            let current = parse_turn_status(&existing_status)?;
            if current != turn.status && !current.can_transition_to(turn.status) {
                return Err(VeyraError::Conflict("invalid turn transition".to_owned()));
            }
            let mut record = turn;
            record.seq = stored_seq;
            let changed = update_turn(&transaction, &record)?;
            SqliteStorage::require_changed(changed, "turn")?;
            transaction
                .commit()
                .map_err(|error| map_sqlite(&error, "commit turn upsert"))?;
            return Ok(());
        }
        let now = self.clock.now();
        let mut record = turn;
        let next_seq = last_seq.saturating_add(1);
        if record.seq == 0 {
            record.seq = next_seq;
        } else if record.seq != next_seq {
            return Err(VeyraError::Validation(
                "new turn seq must be 0 or the next conversation sequence".to_owned(),
            ));
        }
        let new_last_seq = last_seq.max(record.seq);
        let new_last_seq_i64 = i64::try_from(new_last_seq)
            .map_err(|_| VeyraError::ResourceExhausted("turn sequence exhausted".to_owned()))?;
        transaction
            .execute(
                "UPDATE conversation SET last_seq = ?1, updated_at = ?2 WHERE id = ?3",
                params![
                    new_last_seq_i64,
                    now.unix_millis(),
                    record.conversation_id.as_str()
                ],
            )
            .map_err(|error| map_sqlite(&error, "update conversation sequence"))?;
        insert_turn(&transaction, &record)?;
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "commit turn upsert"))?;
        Ok(())
    }

    async fn get_turn(&self, id: &TurnId) -> Result<Option<Turn>, VeyraError> {
        let conn = self.lock();
        load_turn(&conn, id)
    }

    async fn list_turns_by_status(&self, status: TurnStatus) -> Result<Vec<Turn>, VeyraError> {
        let conn = self.lock();
        let mut statement = conn
            .prepare(&format!(
                "{TURN_SELECT} WHERE status = ?1 ORDER BY created_at ASC, id ASC"
            ))
            .map_err(|error| map_sqlite(&error, "list turns"))?;
        let mut rows = statement
            .query(params![status.as_str()])
            .map_err(|error| map_sqlite(&error, "list turns"))?;
        let mut turns = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|error| map_sqlite(&error, "list turns"))?
        {
            turns.push(turn_from_row(row)?);
        }
        Ok(turns)
    }

    async fn transition_turn(
        &self,
        id: &TurnId,
        from: &[TurnStatus],
        to: TurnStatus,
    ) -> Result<bool, VeyraError> {
        let mut conn = self.lock();
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| map_sqlite(&error, "begin turn transition"))?;
        let current_status: Option<String> = transaction
            .query_row(
                "SELECT status FROM turn WHERE id = ?1",
                params![id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "look up turn"))?;
        let Some(current_status) = current_status else {
            return Ok(false);
        };
        let current = parse_turn_status(&current_status)?;
        if !from.contains(&current) || !current.can_transition_to(to) {
            return Ok(false);
        }
        let now = self.clock.now().unix_millis();
        let changed = transaction
            .execute(
                "UPDATE turn SET status = ?1, \
                 started_at = CASE WHEN ?2 = 1 THEN ?3 ELSE started_at END, \
                 completed_at = CASE WHEN ?4 = 1 THEN ?3 ELSE completed_at END \
                 WHERE id = ?5 AND status = ?6",
                params![
                    to.as_str(),
                    i64::from(to == TurnStatus::Running),
                    now,
                    i64::from(to.is_terminal()),
                    id.as_str(),
                    current.as_str(),
                ],
            )
            .map_err(|error| map_sqlite(&error, "transition turn"))?;
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "commit turn transition"))?;
        Ok(changed > 0)
    }
}
