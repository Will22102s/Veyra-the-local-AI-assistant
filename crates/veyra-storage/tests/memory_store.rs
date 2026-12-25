//! `MemoryStore` contract, keyword retrieval and provenance tests.

mod common;

use tempfile::tempdir;
use veyra_core::conversation::{InputModality, NewConversation, Turn, TurnStatus};
use veyra_core::error::VeyraError;
use veyra_core::ids::{MemoryId, ProfileId, TurnId};
use veyra_core::memory::{
    MemoryFilter, MemoryKind, MemoryPatch, MemoryScope, NewMemoryItem, RetrievalRequest,
    Sensitivity,
};
use veyra_core::ports::{ConversationStore, MemoryStore};
use veyra_core::testing::{FakeClock, FakeIdGenerator, fixture_model_identity};
use veyra_storage::SqliteStorage;

fn item(scope: MemoryScope, kind: MemoryKind, content: &str) -> NewMemoryItem {
    NewMemoryItem {
        scope,
        kind,
        content: content.to_owned(),
        source_conversation_id: None,
        source_turn_id: None,
        confidence: None,
        sensitivity: Sensitivity::Normal,
    }
}

#[allow(clippy::too_many_lines)]
async fn memory_contract(
    storage: &SqliteStorage,
    clock: &FakeClock,
    ids: &FakeIdGenerator,
) -> Result<(), VeyraError> {
    let stored = storage
        .remember(item(
            MemoryScope::Global,
            MemoryKind::Fact,
            "The user prefers dark mode",
        ))
        .await?;
    assert_eq!(stored.sensitivity, Sensitivity::Normal);
    assert!(stored.last_accessed_at.is_none());

    for invalid in ["", "   "] {
        assert!(matches!(
            storage
                .remember(item(MemoryScope::Global, MemoryKind::Fact, invalid))
                .await,
            Err(VeyraError::Validation(_))
        ));
    }
    for confidence in [f32::NAN, f32::INFINITY, 1.5] {
        let mut bad = item(MemoryScope::Global, MemoryKind::Fact, "Bad confidence");
        bad.confidence = Some(confidence);
        assert!(matches!(
            storage.remember(bad).await,
            Err(VeyraError::Validation(_))
        ));
    }
    let oversized = "x".repeat(64 * 1024 + 1);
    assert!(matches!(
        storage
            .remember(item(MemoryScope::Global, MemoryKind::Fact, &oversized))
            .await,
        Err(VeyraError::Validation(_))
    ));

    let results = storage
        .retrieve(RetrievalRequest {
            query: "DARK".to_owned(),
            scope: None,
            limit: 5,
            threshold: Some(0.5),
            embedding_model: None,
        })
        .await?;
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].item.id, stored.id);
    assert_eq!(results[0].provenance, "keyword");
    assert!((results[0].score - 1.0).abs() < f32::EPSILON);
    assert!(
        storage
            .retrieve(RetrievalRequest {
                query: "does not match".to_owned(),
                scope: None,
                limit: 5,
                threshold: None,
                embedding_model: None,
            })
            .await?
            .is_empty()
    );
    assert!(
        storage
            .retrieve(RetrievalRequest {
                query: "dark".to_owned(),
                scope: None,
                limit: 5,
                threshold: Some(2.0),
                embedding_model: None,
            })
            .await?
            .is_empty()
    );
    assert_eq!(
        storage
            .retrieve(RetrievalRequest {
                query: String::new(),
                scope: None,
                limit: 5,
                threshold: None,
                embedding_model: None,
            })
            .await?
            .len(),
        1
    );

    let profile_id = ProfileId::new_v7(ids);
    let profile_scope = MemoryScope::Profile(profile_id.clone());
    let mut profile_item = item(
        profile_scope.clone(),
        MemoryKind::Preference,
        "Prefers concise answers",
    );
    profile_item.confidence = Some(0.5);
    profile_item.sensitivity = Sensitivity::Sensitive;
    let profile_stored = storage.remember(profile_item).await?;
    assert_eq!(profile_stored.confidence, Some(0.5));
    assert_eq!(profile_stored.sensitivity, Sensitivity::Sensitive);
    assert_eq!(
        storage
            .retrieve(RetrievalRequest {
                query: "concise".to_owned(),
                scope: Some(profile_scope.clone()),
                limit: 5,
                threshold: None,
                embedding_model: None,
            })
            .await?
            .len(),
        1
    );
    let profile_list = storage
        .list(MemoryFilter {
            scope: Some(profile_scope),
            kind: Some(MemoryKind::Preference),
        })
        .await?;
    assert_eq!(profile_list.len(), 1);
    assert_eq!(profile_list[0].id, profile_stored.id);
    assert_eq!(
        storage
            .list(MemoryFilter {
                scope: Some(MemoryScope::Global),
                kind: Some(MemoryKind::Fact),
            })
            .await?
            .len(),
        1
    );

    let updated = storage
        .update(
            &stored.id,
            MemoryPatch {
                content: Some("The user prefers light mode".to_owned()),
                sensitivity: Some(Sensitivity::Sensitive),
            },
        )
        .await?;
    assert_eq!(updated.sensitivity, Sensitivity::Sensitive);
    assert_eq!(updated.content, "The user prefers light mode");
    assert!(matches!(
        storage
            .update(
                &stored.id,
                MemoryPatch {
                    content: Some("   ".to_owned()),
                    sensitivity: None,
                },
            )
            .await,
        Err(VeyraError::Validation(_))
    ));
    assert!(matches!(
        storage
            .update(
                &MemoryId::new_v7(ids),
                MemoryPatch {
                    content: Some("missing".to_owned()),
                    sensitivity: None,
                },
            )
            .await,
        Err(VeyraError::NotFound(_))
    ));

    let now = common::now(clock);
    let identity = fixture_model_identity(now);
    let conversation = storage
        .create_conversation(NewConversation::default())
        .await?;
    let turn_id = TurnId::new_v7(ids);
    let turn = Turn {
        id: turn_id.clone(),
        conversation_id: conversation.id.clone(),
        seq: 0,
        model_identity_id: identity.id,
        installation_id: None,
        profile_id: None,
        input_modality: InputModality::Text,
        status: TurnStatus::Completed,
        finish_reason: None,
        error: None,
        usage: None,
        created_at: now,
        started_at: None,
        completed_at: None,
    };
    storage.upsert_turn(turn).await?;
    let mut with_provenance = item(MemoryScope::Global, MemoryKind::Summary, "Provenance item");
    with_provenance.source_conversation_id = Some(conversation.id.clone());
    with_provenance.source_turn_id = Some(turn_id);
    let provenance_item = storage.remember(with_provenance).await?;
    storage.delete_conversation(&conversation.id).await?;
    let remaining = storage
        .list(MemoryFilter {
            scope: Some(MemoryScope::Global),
            kind: Some(MemoryKind::Summary),
        })
        .await?;
    let kept = remaining
        .iter()
        .find(|entry| entry.id == provenance_item.id)
        .ok_or_else(|| VeyraError::NotFound("memory".to_owned()))?;
    assert!(
        kept.source_conversation_id.is_none() && kept.source_turn_id.is_none(),
        "deleting a conversation must keep memory and clear provenance references"
    );

    storage.delete(&stored.id).await?;
    assert!(matches!(
        storage.delete(&stored.id).await,
        Err(VeyraError::NotFound(_))
    ));
    assert!(matches!(
        storage.delete(&MemoryId::new_v7(ids)).await,
        Err(VeyraError::NotFound(_))
    ));
    Ok(())
}

#[tokio::test]
async fn memory_store_contract_in_memory() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    memory_contract(&storage, &clock, &ids).await
}

#[tokio::test]
async fn memory_store_contract_file() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let (storage, clock, ids) = common::file_storage(&dir)?;
    memory_contract(&storage, &clock, &ids).await
}

#[tokio::test]
async fn memory_persists_across_reopen() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let id = {
        let (storage, _clock, _ids) = common::file_storage(&dir)?;
        storage
            .remember(item(
                MemoryScope::Global,
                MemoryKind::Fact,
                "Persisted memory",
            ))
            .await?
            .id
    };
    let (storage, _clock, _ids) = common::file_storage(&dir)?;
    let listed = storage.list(MemoryFilter::default()).await?;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, id);
    assert_eq!(listed[0].content, "Persisted memory");
    Ok(())
}
