//! Integration tests for settings, audit, caches, host identity, devices and idempotency.

mod common;

use serde_json::json;
use tempfile::tempdir;
use veyra_core::conversation::NewConversation;
use veyra_core::error::VeyraError;
use veyra_core::ids::{DeviceId, GrantId, HostId, TurnId};
use veyra_core::permissions::{PermissionGrant, PermissionScope, RiskLevel};
use veyra_core::ports::ConversationStore;
use veyra_core::time::Timestamp;
use veyra_storage::{
    DeviceRecord, HostIdentityRecord, IdempotencyOutcome, IdempotencyRecord, KeyStorage,
};

#[tokio::test]
async fn settings_and_audit_contract() -> Result<(), VeyraError> {
    let (storage, _clock, _ids) = common::memory_storage()?;

    storage.set_setting("ui.theme", &json!("dark"))?;
    assert_eq!(storage.get_setting("ui.theme")?, Some(json!("dark")));
    storage.set_setting("ui.theme", &json!({"mode": "light"}))?;
    assert_eq!(
        storage.get_setting("ui.theme")?,
        Some(json!({"mode": "light"}))
    );
    assert_eq!(storage.list_settings()?.len(), 1);
    assert!(storage.delete_setting("ui.theme")?);
    assert!(!storage.delete_setting("ui.theme")?);
    for invalid in [
        "",
        "Bad",
        "hf_token",
        "api_key",
        "user_password",
        "auth_credential",
        "service.passphrase",
        "private_key",
        "bearer.value",
    ] {
        assert!(
            matches!(
                storage.set_setting(invalid, &json!("x")),
                Err(VeyraError::Validation(_))
            ),
            "setting key `{invalid}` must be rejected"
        );
    }
    assert!(matches!(
        storage.set_setting("big.value", &json!("x".repeat(70_000))),
        Err(VeyraError::Validation(_))
    ));
    storage.set_setting("model.tokenizer_path", &json!("models/tokenizer.json"))?;
    assert!(storage.delete_setting("model.tokenizer_path")?);

    let first = storage.append_audit_event(
        "local_admin",
        "settings_changed",
        &json!({"key": "ui.theme"}),
    )?;
    let second = storage.append_audit_event(
        "dev_0123456789abcdef0123456789abcdef",
        "model_installed",
        &json!({}),
    )?;
    let events = storage.list_audit_events(10)?;
    assert_eq!(events, vec![first.clone(), second]);
    assert!(matches!(
        storage.append_audit_event("local_admin", "unknown_kind", &json!({})),
        Err(VeyraError::Validation(_))
    ));
    assert!(matches!(
        storage.append_audit_event("", "settings_changed", &json!({})),
        Err(VeyraError::Validation(_))
    ));
    assert!(matches!(
        storage.append_audit_event("not-an-actor", "settings_changed", &json!({})),
        Err(VeyraError::Validation(_))
    ));
    assert_eq!(storage.list_audit_events(0)?, Vec::new());
    assert!(matches!(
        storage.append_audit_event(
            "local_admin",
            "settings_changed",
            &json!("x".repeat(70_000))
        ),
        Err(VeyraError::Validation(_))
    ));

    let conversation = storage
        .create_conversation(NewConversation::default())
        .await?;
    storage.delete_conversation(&conversation.id).await?;
    assert_eq!(
        storage.list_audit_events(10)?.len(),
        2,
        "audit events survive conversation deletion"
    );
    Ok(())
}

#[tokio::test]
async fn metadata_cache_contract() -> Result<(), VeyraError> {
    let (storage, clock, _ids) = common::memory_storage()?;
    let now = common::now(&clock);

    storage.put_metadata_cache(
        "huggingface",
        "Qwen/Qwen3-8B-GGUF",
        "0123456789abcdef0123456789abcdef01234567",
        &json!({"tags": ["gguf"]}),
        now,
        Timestamp::from_unix_millis(now.unix_millis() + 60_000),
    )?;
    assert_eq!(
        storage.get_metadata_cache(
            "huggingface",
            "Qwen/Qwen3-8B-GGUF",
            "0123456789abcdef0123456789abcdef01234567",
            now,
        )?,
        Some(json!({"tags": ["gguf"]}))
    );
    let expired = Timestamp::from_unix_millis(now.unix_millis() + 61_000);
    assert_eq!(
        storage.get_metadata_cache(
            "huggingface",
            "Qwen/Qwen3-8B-GGUF",
            "0123456789abcdef0123456789abcdef01234567",
            expired,
        )?,
        None
    );
    assert_eq!(storage.purge_expired_metadata(expired)?, 1);
    assert!(matches!(
        storage.put_metadata_cache(
            "",
            "repo",
            "rev",
            &json!({}),
            now,
            Timestamp::from_unix_millis(now.unix_millis() + 1),
        ),
        Err(VeyraError::Validation(_))
    ));
    assert!(matches!(
        storage.put_metadata_cache(
            "bad\nsource",
            "repo",
            "rev",
            &json!({}),
            now,
            Timestamp::from_unix_millis(now.unix_millis() + 1),
        ),
        Err(VeyraError::Validation(_))
    ));
    assert!(matches!(
        storage.put_metadata_cache(
            "huggingface",
            "repo",
            "rev",
            &json!("x".repeat(300_000)),
            now,
            Timestamp::from_unix_millis(now.unix_millis() + 1),
        ),
        Err(VeyraError::Validation(_))
    ));
    Ok(())
}

#[tokio::test]
async fn host_device_and_grants_contract() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let now = common::now(&clock);

    let host_id = HostId::parse("host_0123456789abcdef0123456789abcdef").expect("host id");
    assert!(storage.get_host_identity()?.is_none());
    let host = HostIdentityRecord {
        host_id,
        public_key: "host-public-key".to_owned(),
        key_fingerprint: "fingerprint".to_owned(),
        created_at: now,
        key_storage: KeyStorage::OsKeychain,
    };
    storage.put_host_identity(&host)?;
    assert_eq!(storage.get_host_identity()?, Some(host));

    let device_id = DeviceId::parse("dev_0123456789abcdef0123456789abcdef").expect("device id");
    let device = DeviceRecord {
        id: device_id.clone(),
        name: "Phone".to_owned(),
        public_key: "device-public-key".to_owned(),
        scopes: vec!["chat".to_owned()],
        created_at: now,
        last_seen_at: None,
        revoked_at: None,
        paired_by: "local_admin".to_owned(),
    };
    storage.insert_device(&device)?;
    assert_eq!(storage.get_device(&device_id)?, Some(device.clone()));
    assert!(matches!(
        storage.insert_device(&device),
        Err(VeyraError::Conflict(_))
    ));
    let grant = PermissionGrant {
        id: GrantId::new_v7(ids.as_ref()),
        device_id: device_id.clone(),
        tool: "time.now".to_owned(),
        action: "read".to_owned(),
        scope: PermissionScope::ClipboardRead,
        risk: RiskLevel::Low,
        granted_at: now,
        expires_at: None,
        revoked_at: None,
        granted_by_device_id: None,
    };
    storage.insert_permission_grant(&grant)?;
    assert_eq!(
        storage.list_permission_grants_for_device(&device_id)?.len(),
        1
    );
    let later = Timestamp::from_unix_millis(now.unix_millis() + 1_000);
    assert!(storage.revoke_device(&device_id, later)?);
    assert_eq!(
        storage
            .get_device(&device_id)?
            .and_then(|device| device.revoked_at),
        Some(later)
    );
    let grants = storage.list_permission_grants_for_device(&device_id)?;
    assert_eq!(grants[0].revoked_at, Some(later));
    let unknown_device =
        DeviceId::parse("dev_ffffffffffffffffffffffffffffffff").expect("device id");
    assert!(!storage.revoke_device(&unknown_device, later)?);

    let missing_device_grant = PermissionGrant {
        id: GrantId::new_v7(ids.as_ref()),
        device_id: unknown_device,
        tool: "time.now".to_owned(),
        action: "read".to_owned(),
        scope: PermissionScope::ClipboardRead,
        risk: RiskLevel::Low,
        granted_at: now,
        expires_at: None,
        revoked_at: None,
        granted_by_device_id: None,
    };
    assert!(matches!(
        storage.insert_permission_grant(&missing_device_grant),
        Err(VeyraError::Conflict(_))
    ));
    Ok(())
}

#[tokio::test]
async fn idempotency_records_persist_across_reopen() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let device_id = DeviceId::parse("dev_0123456789abcdef0123456789abcdef").expect("device id");
    let entry = {
        let (storage, clock, _ids) = common::file_storage(&dir)?;
        let now = common::now(&clock);
        let entry = IdempotencyRecord {
            device_id: device_id.clone(),
            endpoint: "POST /v1/turns".to_owned(),
            key: "key-1".to_owned(),
            request_hash: "a".repeat(64),
            response_json: Some(json!({"turn_id": "t1"}).to_string()),
            turn_id: Some(TurnId::parse("00000000-0000-7000-8000-000000000001").expect("turn")),
            created_at: now,
            expires_at: Timestamp::from_unix_millis(now.unix_millis() + 60_000),
        };
        assert_eq!(
            storage.record_idempotency(&entry)?,
            IdempotencyOutcome::Inserted
        );
        entry
    };
    let (storage, clock, _ids) = common::file_storage(&dir)?;
    let now = common::now(&clock);
    assert_eq!(
        storage.lookup_idempotency(&device_id, "POST /v1/turns", "key-1", now)?,
        Some(entry.clone())
    );
    assert_eq!(
        storage.record_idempotency(&entry)?,
        IdempotencyOutcome::Replay(entry.clone())
    );
    let mut conflicting = entry;
    conflicting.request_hash = "b".repeat(64);
    assert!(matches!(
        storage.record_idempotency(&conflicting),
        Err(VeyraError::Conflict(_))
    ));
    let expired = Timestamp::from_unix_millis(now.unix_millis() + 61_000);
    assert_eq!(storage.cleanup_expired_idempotency(expired)?, 1);
    Ok(())
}

#[tokio::test]
async fn tool_audit_entries_are_bounded_and_survive_deletion() -> Result<(), VeyraError> {
    use veyra_storage::{TOOL_AUDIT_DECISIONS, TOOL_AUDIT_OUTCOMES, ToolAuditEntry};

    let (storage, _clock, _ids) = common::memory_storage()?;
    assert_eq!(TOOL_AUDIT_DECISIONS, &["allow_once", "allow_scope", "deny"]);
    assert_eq!(TOOL_AUDIT_OUTCOMES, &["success", "error", "denied"]);
    let conversation = storage
        .create_conversation(NewConversation::default())
        .await?;
    let record = storage.append_tool_audit_entry(ToolAuditEntry {
        conversation_id: Some(conversation.id.clone()),
        turn_id: None,
        device_id: None,
        tool: "time.now".to_owned(),
        action: "read".to_owned(),
        scope: Some(PermissionScope::ClipboardRead),
        decision: "allow_once".to_owned(),
        outcome: "success".to_owned(),
        summary: "redacted summary".to_owned(),
    })?;
    assert_eq!(record.scope, Some(PermissionScope::ClipboardRead));
    assert_eq!(storage.list_tool_audit_entries(10)?, vec![record]);
    assert_eq!(storage.list_tool_audit_entries(0)?, Vec::new());

    let mut invalid = ToolAuditEntry {
        conversation_id: None,
        turn_id: None,
        device_id: None,
        tool: "time.now".to_owned(),
        action: "read".to_owned(),
        scope: None,
        decision: "maybe".to_owned(),
        outcome: "success".to_owned(),
        summary: "ok".to_owned(),
    };
    assert!(matches!(
        storage.append_tool_audit_entry(invalid.clone()),
        Err(VeyraError::Validation(_))
    ));
    invalid.decision = "allow_once".to_owned();
    invalid.outcome = "unknown".to_owned();
    assert!(matches!(
        storage.append_tool_audit_entry(invalid.clone()),
        Err(VeyraError::Validation(_))
    ));
    invalid.outcome = "success".to_owned();
    invalid.summary = "x".repeat(70_000);
    assert!(matches!(
        storage.append_tool_audit_entry(invalid.clone()),
        Err(VeyraError::Validation(_))
    ));
    invalid.summary = "ok".to_owned();
    invalid.tool = String::new();
    assert!(matches!(
        storage.append_tool_audit_entry(invalid),
        Err(VeyraError::Validation(_))
    ));

    storage.delete_conversation(&conversation.id).await?;
    let entries = storage.list_tool_audit_entries(10)?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].conversation_id, Some(conversation.id));
    Ok(())
}
