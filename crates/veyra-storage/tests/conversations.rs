//! `ConversationStore` contract, sequence, transition and cascade tests.

mod common;

use std::sync::Arc;

use rusqlite::Connection;
use serde_json::json;
use tempfile::tempdir;
use veyra_core::conversation::{
    ConversationFilter, FinishReason, InputModality, MessageRole, NewConversation, NewMessage,
    Turn, TurnStatus, Usage,
};
use veyra_core::error::{VeyraError, WireError};
use veyra_core::ids::{ConversationId, ModelIdentityId, TurnId};
use veyra_core::ports::ConversationStore;
use veyra_core::testing::{FakeClock, FakeIdGenerator, fixture_model_identity};
use veyra_core::time::Timestamp;
use veyra_storage::SqliteStorage;

#[allow(clippy::too_many_arguments)]
fn sample_turn(
    conversation_id: ConversationId,
    turn_id: TurnId,
    model_identity_id: ModelIdentityId,
    now: Timestamp,
    seq: u64,
    status: TurnStatus,
    input_modality: InputModality,
) -> Turn {
    Turn {
        id: turn_id,
        conversation_id,
        seq,
        model_identity_id,
        installation_id: None,
        profile_id: None,
        input_modality,
        status,
        finish_reason: None,
        error: None,
        usage: None,
        created_at: now,
        started_at: None,
        completed_at: None,
    }
}

#[allow(clippy::too_many_lines)]
async fn conversation_contract(
    storage: &SqliteStorage,
    clock: &FakeClock,
    ids: &FakeIdGenerator,
) -> Result<(), VeyraError> {
    let conversation = storage
        .create_conversation(NewConversation {
            title: Some("Test".to_owned()),
            profile_id: None,
        })
        .await?;
    assert_eq!(conversation.last_seq, 0);
    assert_eq!(
        storage.get_conversation(&conversation.id).await?,
        Some(conversation.clone())
    );

    let now = common::now(clock);
    let identity = fixture_model_identity(now);
    let turn_id = TurnId::new_v7(ids);
    let turn = sample_turn(
        conversation.id.clone(),
        turn_id.clone(),
        identity.id.clone(),
        now,
        0,
        TurnStatus::Queued,
        InputModality::Text,
    );
    storage.upsert_turn(turn.clone()).await?;
    let mut expected_turn = turn.clone();
    expected_turn.seq = 1;
    assert_eq!(
        storage.get_turn(&turn_id).await?,
        Some(expected_turn.clone())
    );
    assert_eq!(
        storage
            .get_conversation(&conversation.id)
            .await?
            .map(|record| record.last_seq),
        Some(1)
    );

    let message = storage
        .append_message(NewMessage::text(
            conversation.id.clone(),
            turn_id.clone(),
            MessageRole::User,
            "Hello",
        ))
        .await?;
    assert_eq!(message.seq, 2);
    assert_eq!(message.content[0].as_text(), "Hello");
    let second = storage
        .append_message(NewMessage::text(
            conversation.id.clone(),
            turn_id.clone(),
            MessageRole::Assistant,
            "World",
        ))
        .await?;
    assert_eq!(second.seq, 3);

    assert!(
        storage
            .transition_turn(&turn_id, &[TurnStatus::Queued], TurnStatus::Running)
            .await?
    );
    assert!(
        storage
            .transition_turn(&turn_id, &[TurnStatus::Running], TurnStatus::Completed)
            .await?
    );
    assert!(
        !storage
            .transition_turn(&turn_id, &[TurnStatus::Completed], TurnStatus::Cancelled)
            .await?
    );
    let stored_turn = storage.get_turn(&turn_id).await?;
    assert!(stored_turn.as_ref().is_some_and(|turn| {
        turn.status == TurnStatus::Completed
            && turn.started_at == Some(now)
            && turn.completed_at == Some(now)
    }));
    assert!(
        !storage
            .transition_turn(
                &TurnId::new_v7(ids),
                &[TurnStatus::Queued],
                TurnStatus::Running,
            )
            .await?
    );

    let mut invalid_update = expected_turn;
    invalid_update.status = TurnStatus::Cancelled;
    assert!(matches!(
        storage.upsert_turn(invalid_update).await,
        Err(VeyraError::Conflict(_))
    ));

    let first_page = storage.messages_after(&conversation.id, 0, 1).await?;
    assert_eq!(first_page.len(), 1);
    assert_eq!(first_page[0].seq, 2);
    let next_page = storage.messages_after(&conversation.id, 2, 10).await?;
    assert_eq!(next_page.len(), 1);
    assert_eq!(next_page[0].seq, 3);
    assert!(
        storage
            .messages_after(&conversation.id, 3, 10)
            .await?
            .is_empty()
    );

    let missing_turn = storage
        .append_message(NewMessage::text(
            conversation.id.clone(),
            TurnId::new_v7(ids),
            MessageRole::User,
            "x",
        ))
        .await;
    assert!(matches!(missing_turn, Err(VeyraError::NotFound(_))));
    let missing_conv = storage
        .append_message(NewMessage::text(
            ConversationId::new_v7(ids),
            turn_id.clone(),
            MessageRole::User,
            "x",
        ))
        .await;
    assert!(matches!(missing_conv, Err(VeyraError::NotFound(_))));
    assert_eq!(
        storage
            .get_conversation(&conversation.id)
            .await?
            .map(|record| record.last_seq),
        Some(3),
        "failed appends must not advance last_seq"
    );

    let second_conv = storage
        .create_conversation(NewConversation::default())
        .await?;
    let mismatched = storage
        .append_message(NewMessage::text(
            second_conv.id.clone(),
            turn_id.clone(),
            MessageRole::User,
            "x",
        ))
        .await;
    assert!(matches!(mismatched, Err(VeyraError::Validation(_))));

    let second_turn_id = TurnId::new_v7(ids);
    let mut rich_turn = sample_turn(
        second_conv.id.clone(),
        second_turn_id.clone(),
        identity.id.clone(),
        now,
        0,
        TurnStatus::Failed,
        InputModality::Voice,
    );
    rich_turn.finish_reason = Some(FinishReason::Stop);
    rich_turn.error = Some(WireError {
        code: "permission_denied".to_owned(),
        message: "denied".to_owned(),
        retryable: false,
        details: Some(json!({"request_id": "req_1"})),
    });
    rich_turn.usage = Some(Usage {
        prompt_tokens: 3,
        completion_tokens: 4,
        total_tokens: 7,
    });
    rich_turn.started_at = Some(now);
    rich_turn.completed_at = Some(now);
    storage.upsert_turn(rich_turn.clone()).await?;
    let mut expected_rich = rich_turn;
    expected_rich.seq = 1;
    assert_eq!(
        storage.get_turn(&second_turn_id).await?,
        Some(expected_rich)
    );
    assert_eq!(
        storage
            .list_turns_by_status(TurnStatus::Failed)
            .await?
            .len(),
        1
    );
    assert_eq!(
        storage
            .list_turns_by_status(TurnStatus::Completed)
            .await?
            .len(),
        1
    );

    clock.advance(std::time::Duration::from_secs(1));
    storage
        .rename_conversation(&conversation.id, Some("Renamed".to_owned()))
        .await?;
    let renamed = storage.get_conversation(&conversation.id).await?;
    assert!(renamed.as_ref().is_some_and(|record| {
        record.title.as_deref() == Some("Renamed") && record.updated_at == common::now(clock)
    }));
    let listed = storage
        .list_conversations(ConversationFilter::default())
        .await?;
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].id, conversation.id);
    let limited = storage
        .list_conversations(ConversationFilter {
            include_deleted: false,
            limit: Some(1),
        })
        .await?;
    assert_eq!(limited.len(), 1);
    assert_eq!(limited[0].id, conversation.id);
    assert!(matches!(
        storage
            .rename_conversation(&ConversationId::new_v7(ids), None)
            .await,
        Err(VeyraError::NotFound(_))
    ));

    storage.delete_conversation(&conversation.id).await?;
    assert!(storage.get_conversation(&conversation.id).await?.is_none());
    assert!(
        storage
            .messages_after(&conversation.id, 0, 10)
            .await?
            .is_empty()
    );
    assert!(storage.get_turn(&turn_id).await?.is_none());
    assert!(
        storage
            .list_turns_by_status(TurnStatus::Completed)
            .await?
            .is_empty()
    );
    assert!(matches!(
        storage.delete_conversation(&conversation.id).await,
        Err(VeyraError::NotFound(_))
    ));
    Ok(())
}

#[tokio::test]
async fn conversation_store_contract_in_memory() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    conversation_contract(&storage, &clock, &ids).await
}

#[tokio::test]
async fn conversation_store_contract_file() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let (storage, clock, ids) = common::file_storage(&dir)?;
    conversation_contract(&storage, &clock, &ids).await
}

#[tokio::test]
async fn file_database_persists_across_reopen() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let (conversation_id, turn_id) = {
        let (storage, clock, ids) = common::file_storage(&dir)?;
        let now = common::now(&clock);
        let identity = fixture_model_identity(now);
        let conversation = storage
            .create_conversation(NewConversation {
                title: Some("Persisted".to_owned()),
                profile_id: None,
            })
            .await?;
        let turn_id = TurnId::new_v7(ids.as_ref());
        storage
            .upsert_turn(sample_turn(
                conversation.id.clone(),
                turn_id.clone(),
                identity.id,
                now,
                0,
                TurnStatus::Queued,
                InputModality::Text,
            ))
            .await?;
        storage
            .append_message(NewMessage::text(
                conversation.id.clone(),
                turn_id.clone(),
                MessageRole::User,
                "Persisted message",
            ))
            .await?;
        (conversation.id, turn_id)
    };
    let (storage, _clock, _ids) = common::file_storage(&dir)?;
    assert!(storage.get_conversation(&conversation_id).await?.is_some());
    let messages = storage.messages_after(&conversation_id, 0, 10).await?;
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].content[0].as_text(), "Persisted message");
    assert!(storage.get_turn(&turn_id).await?.is_some());
    Ok(())
}

#[tokio::test]
async fn soft_deleted_conversations_are_filtered_by_default() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    let (storage, _clock, _ids) = common::file_storage(&dir)?;
    let conversation = storage
        .create_conversation(NewConversation::default())
        .await?;
    {
        let conn = Connection::open(&path).expect("raw connection");
        conn.execute(
            "UPDATE conversation SET deleted_at = 1 WHERE id = ?1",
            [conversation.id.as_str()],
        )
        .expect("soft delete");
    }
    assert!(
        storage
            .list_conversations(ConversationFilter::default())
            .await?
            .is_empty()
    );
    let all = storage
        .list_conversations(ConversationFilter {
            include_deleted: true,
            limit: None,
        })
        .await?;
    assert_eq!(all.len(), 1);
    Ok(())
}

#[allow(clippy::too_many_lines)]
#[tokio::test]
async fn turn_sequence_and_conversation_integrity() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let now = common::now(&clock);
    let identity = fixture_model_identity(now);
    let conversation_a = storage
        .create_conversation(NewConversation::default())
        .await?;
    let conversation_b = storage
        .create_conversation(NewConversation::default())
        .await?;
    let turn_id = TurnId::new_v7(ids.as_ref());
    let base = sample_turn(
        conversation_a.id.clone(),
        turn_id.clone(),
        identity.id.clone(),
        now,
        0,
        TurnStatus::Queued,
        InputModality::Text,
    );
    storage.upsert_turn(base.clone()).await?;

    let mut running = base.clone();
    running.status = TurnStatus::Running;
    storage.upsert_turn(running).await?;
    let stored = storage
        .get_turn(&turn_id)
        .await?
        .ok_or_else(|| VeyraError::NotFound("turn".to_owned()))?;
    assert_eq!(stored.seq, 1, "seq 0 update keeps the stored sequence");
    assert_eq!(stored.status, TurnStatus::Running);

    let mut changed_seq = base.clone();
    changed_seq.status = TurnStatus::Completed;
    changed_seq.seq = 5;
    assert!(matches!(
        storage.upsert_turn(changed_seq).await,
        Err(VeyraError::Conflict(_))
    ));

    let mut wrong_conversation = base.clone();
    wrong_conversation.status = TurnStatus::Completed;
    wrong_conversation.seq = 1;
    wrong_conversation.conversation_id = conversation_b.id.clone();
    assert!(matches!(
        storage.upsert_turn(wrong_conversation).await,
        Err(VeyraError::Validation(_))
    ));

    let mut skipped = base.clone();
    skipped.id = TurnId::new_v7(ids.as_ref());
    skipped.seq = 5;
    assert!(matches!(
        storage.upsert_turn(skipped).await,
        Err(VeyraError::Validation(_))
    ));

    let mut next = base.clone();
    next.id = TurnId::new_v7(ids.as_ref());
    next.seq = 0;
    storage.upsert_turn(next.clone()).await?;
    let assigned = storage
        .get_turn(&next.id)
        .await?
        .ok_or_else(|| VeyraError::NotFound("turn".to_owned()))?;
    assert_eq!(assigned.seq, 2);

    let mut explicit_next = base;
    explicit_next.id = TurnId::new_v7(ids.as_ref());
    explicit_next.seq = 3;
    storage.upsert_turn(explicit_next.clone()).await?;
    let stored_next = storage
        .get_turn(&explicit_next.id)
        .await?
        .ok_or_else(|| VeyraError::NotFound("turn".to_owned()))?;
    assert_eq!(stored_next.seq, 3);
    assert_eq!(
        storage
            .get_conversation(&conversation_a.id)
            .await?
            .map(|record| record.last_seq),
        Some(3)
    );
    Ok(())
}

#[tokio::test]
async fn failed_message_insert_rolls_back_sequence_update() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    let (storage, clock, ids) = common::file_storage(&dir)?;
    let now = common::now(&clock);
    let identity = fixture_model_identity(now);
    let conversation = storage
        .create_conversation(NewConversation::default())
        .await?;
    let turn_id = TurnId::new_v7(ids.as_ref());
    storage
        .upsert_turn(sample_turn(
            conversation.id.clone(),
            turn_id.clone(),
            identity.id,
            now,
            0,
            TurnStatus::Queued,
            InputModality::Text,
        ))
        .await?;
    {
        let conn = Connection::open(&path).expect("raw connection");
        conn.execute(
            "INSERT INTO message (id, conversation_id, turn_id, seq, role, content_json, created_at) \
             VALUES ('00000000-0000-7000-8000-0000000000ff', ?1, ?2, 2, 'user', \
             '[{\"type\":\"text\",\"text\":\"raw\"}]', 0)",
            rusqlite::params![conversation.id.as_str(), turn_id.as_str()],
        )
        .expect("seed colliding message");
    }
    let result = storage
        .append_message(NewMessage::text(
            conversation.id.clone(),
            turn_id,
            MessageRole::User,
            "collides",
        ))
        .await;
    assert!(matches!(result, Err(VeyraError::Conflict(_))));
    assert_eq!(
        storage
            .get_conversation(&conversation.id)
            .await?
            .map(|record| record.last_seq),
        Some(1),
        "failed insert must roll back the conversation sequence update"
    );
    let messages = storage.messages_after(&conversation.id, 0, 10).await?;
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].seq, 2);
    Ok(())
}

#[tokio::test]
async fn concurrent_message_appends_use_unique_sequences() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let storage = Arc::new(storage);
    let now = common::now(&clock);
    let identity = fixture_model_identity(now);
    let conversation = storage
        .create_conversation(NewConversation::default())
        .await?;
    let turn_id = TurnId::new_v7(ids.as_ref());
    storage
        .upsert_turn(sample_turn(
            conversation.id.clone(),
            turn_id.clone(),
            identity.id,
            now,
            0,
            TurnStatus::Queued,
            InputModality::Text,
        ))
        .await?;
    let mut handles = Vec::new();
    for _ in 0..8 {
        let storage = Arc::clone(&storage);
        let conversation_id = conversation.id.clone();
        let turn_id = turn_id.clone();
        handles.push(tokio::spawn(async move {
            storage
                .append_message(NewMessage::text(
                    conversation_id,
                    turn_id,
                    MessageRole::User,
                    "concurrent",
                ))
                .await
        }));
    }
    let mut seqs = Vec::new();
    for handle in handles {
        let message = handle.await.expect("task join")?;
        seqs.push(message.seq);
    }
    seqs.sort_unstable();
    assert_eq!(seqs, (2..=9).collect::<Vec<u64>>());
    assert_eq!(
        storage
            .get_conversation(&conversation.id)
            .await?
            .map(|record| record.last_seq),
        Some(9)
    );
    let messages = storage.messages_after(&conversation.id, 0, 100).await?;
    assert_eq!(messages.len(), 8);
    assert_eq!(
        messages
            .iter()
            .map(|message| message.seq)
            .collect::<Vec<_>>(),
        (2..=9).collect::<Vec<_>>()
    );
    Ok(())
}

#[tokio::test]
async fn stored_json_errors_do_not_leak_content() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    let (storage, clock, ids) = common::file_storage(&dir)?;
    let now = common::now(&clock);
    let identity = fixture_model_identity(now);
    let conversation = storage
        .create_conversation(NewConversation::default())
        .await?;
    let turn_id = TurnId::new_v7(ids.as_ref());
    storage
        .upsert_turn(sample_turn(
            conversation.id.clone(),
            turn_id.clone(),
            identity.id,
            now,
            0,
            TurnStatus::Queued,
            InputModality::Text,
        ))
        .await?;
    storage
        .append_message(NewMessage::text(
            conversation.id.clone(),
            turn_id,
            MessageRole::User,
            "hello",
        ))
        .await?;
    {
        let conn = Connection::open(&path).expect("raw connection");
        conn.execute(
            "UPDATE message SET content_json = '{\"canary\":\"ERR_REDACTION_CANARY\"' \
             WHERE conversation_id = ?1",
            rusqlite::params![conversation.id.as_str()],
        )
        .expect("corrupt stored json");
    }
    let Err(error) = storage.messages_after(&conversation.id, 0, 10).await else {
        panic!("corrupt JSON must fail");
    };
    assert_eq!(error.code(), "storage_error");
    let rendered = format!("{error}");
    assert!(rendered.contains("stored JSON is invalid"));
    assert!(!rendered.contains("ERR_REDACTION_CANARY"));
    Ok(())
}
