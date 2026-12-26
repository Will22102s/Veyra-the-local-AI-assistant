//! Export bundle, encrypted export, encrypted backup and delete cascade tests.

mod common;

use std::fs;
use std::path::PathBuf;

use serde_json::json;
use tempfile::tempdir;
use veyra_core::conversation::{
    FinishReason, InputModality, MessageRole, NewConversation, NewMessage, Turn, TurnStatus,
};
use veyra_core::error::VeyraError;
use veyra_core::export::{EXPORT_VERSION, ExportBundle};
use veyra_core::ids::{
    ConversationId, DeviceId, HostId, InstallationId, MemoryId, ModelIdentityId, ProfileId, TurnId,
};
use veyra_core::memory::{MemoryKind, MemoryScope, NewMemoryItem, Sensitivity};
use veyra_core::ports::{ConversationStore, MemoryStore, ModelRegistry};
use veyra_core::profile::{AssistantProfile, ProfileKind};
use veyra_core::selection::VerifiedRegistration;
use veyra_core::testing::{
    FakeClock, FakeIdGenerator, fixture_installation, fixture_license_acceptance,
    fixture_model_identity,
};
use veyra_core::time::Timestamp;
use veyra_storage::{
    DeviceRecord, ExportOptions, HostIdentityRecord, IdempotencyRecord, KeyStorage, SqliteStorage,
    ToolAuditEntry, decrypt_export_archive, verify_encrypted_backup,
};

struct Seed {
    identity: ModelIdentityId,
    installation: InstallationId,
    normal_memory: MemoryId,
    sensitive_memory: MemoryId,
    conversation: ConversationId,
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

#[allow(clippy::too_many_lines)]
async fn seed(
    storage: &SqliteStorage,
    clock: &FakeClock,
    ids: &FakeIdGenerator,
) -> Result<Seed, VeyraError> {
    let now = common::now(clock);
    let identity = fixture_model_identity(now);
    let mut installation =
        fixture_installation(InstallationId::new_v7(ids), identity.id.clone(), now);
    installation.local_path = PathBuf::from("models/private-local-only");
    installation.display_name = String::from("Exported Model");
    let registration = VerifiedRegistration {
        identity: identity.clone(),
        installation: installation.clone(),
        license_acceptance: Some(fixture_license_acceptance(now)),
        verified_artifact: common::verified_artifact(&identity),
    };
    storage.register(registration).await?;

    let profile = AssistantProfile::new_default(
        ProfileId::new_v7(ids),
        ProfileKind::General,
        "General Assistant",
        now,
    );
    storage.upsert_profile(&profile)?;

    let conversation = storage
        .create_conversation(NewConversation {
            title: Some("Exported conversation".to_owned()),
            profile_id: Some(profile.id.clone()),
        })
        .await?;
    let turn_id = TurnId::new_v7(ids);
    let turn = Turn {
        id: turn_id.clone(),
        conversation_id: conversation.id.clone(),
        seq: 0,
        model_identity_id: identity.id.clone(),
        installation_id: Some(installation.id.clone()),
        profile_id: Some(profile.id.clone()),
        input_modality: InputModality::Text,
        status: TurnStatus::Completed,
        finish_reason: Some(FinishReason::Stop),
        error: None,
        usage: None,
        created_at: now,
        started_at: Some(now),
        completed_at: Some(now),
    };
    storage.upsert_turn(turn).await?;
    storage
        .append_message(NewMessage::text(
            conversation.id.clone(),
            turn_id.clone(),
            MessageRole::User,
            "EXPORT_MESSAGE_CANARY",
        ))
        .await?;

    let normal_memory = storage
        .remember(NewMemoryItem {
            scope: MemoryScope::Global,
            kind: MemoryKind::Fact,
            content: "NORMAL_MEMORY_CANARY".to_owned(),
            source_conversation_id: Some(conversation.id.clone()),
            source_turn_id: Some(turn_id.clone()),
            confidence: None,
            sensitivity: Sensitivity::Normal,
        })
        .await?;
    let sensitive_memory = storage
        .remember(NewMemoryItem {
            scope: MemoryScope::Global,
            kind: MemoryKind::Fact,
            content: "SENSITIVE_MEMORY_CANARY".to_owned(),
            source_conversation_id: None,
            source_turn_id: None,
            confidence: None,
            sensitivity: Sensitivity::Sensitive,
        })
        .await?;

    storage.set_setting("ui.theme", &json!("dark"))?;
    let host_id = HostId::parse("host_0123456789abcdef0123456789abcdef")?;
    storage.put_host_identity(&HostIdentityRecord {
        host_id,
        public_key: "HOST_PUBLIC_KEY".to_owned(),
        key_fingerprint: "HOST_FINGERPRINT".to_owned(),
        created_at: now,
        key_storage: KeyStorage::OsKeychain,
    })?;
    let device_id = DeviceId::parse("dev_0123456789abcdef0123456789abcdef")?;
    storage.insert_device(&DeviceRecord {
        id: device_id.clone(),
        name: "Phone".to_owned(),
        public_key: "DEVICE_PUBLIC_KEY_CANARY".to_owned(),
        scopes: vec!["chat".to_owned()],
        created_at: now,
        last_seen_at: None,
        revoked_at: None,
        paired_by: "local_admin".to_owned(),
    })?;
    storage.record_idempotency(&IdempotencyRecord {
        device_id,
        endpoint: "POST /v1/turns".to_owned(),
        key: "key-1".to_owned(),
        request_hash: "a".repeat(64),
        response_json: Some("IDEMPOTENCY_CANARY".to_owned()),
        turn_id: None,
        created_at: now,
        expires_at: Timestamp::from_unix_millis(now.unix_millis() + 60_000),
    })?;
    storage.put_metadata_cache(
        "huggingface",
        "Qwen/Qwen3-8B-GGUF",
        "0123456789abcdef0123456789abcdef01234567",
        &json!({"note": "METADATA_CANARY"}),
        now,
        Timestamp::from_unix_millis(now.unix_millis() + 60_000),
    )?;
    storage.append_audit_event(
        "local_admin",
        "model_installed",
        &json!({"identity_id": identity.id.as_str()}),
    )?;
    storage.append_tool_audit_entry(ToolAuditEntry {
        conversation_id: Some(conversation.id.clone()),
        turn_id: Some(turn_id),
        device_id: None,
        tool: "time.now".to_owned(),
        action: "read".to_owned(),
        scope: None,
        decision: "allow_once".to_owned(),
        outcome: "success".to_owned(),
        summary: "TOOL_AUDIT_CANARY".to_owned(),
    })?;

    Ok(Seed {
        identity: identity.id,
        installation: installation.id,
        normal_memory: normal_memory.id,
        sensitive_memory: sensitive_memory.id,
        conversation: conversation.id,
    })
}

#[allow(clippy::too_many_lines)]
#[tokio::test]
async fn export_bundle_contents_and_exclusions() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let seed = seed(&storage, &clock, &ids).await?;
    let options = ExportOptions::default();
    let bundle = storage.export_bundle(&options)?;
    assert_eq!(bundle.export_version, EXPORT_VERSION);
    assert_eq!(bundle.exported_at, common::now(&clock));
    assert!(
        bundle
            .host_info
            .as_ref()
            .is_some_and(|host| host.public_key == "HOST_PUBLIC_KEY")
    );
    assert_eq!(bundle.conversations.len(), 1);
    let exported_conversation = &bundle.conversations[0];
    assert_eq!(exported_conversation.conversation.id, seed.conversation);
    assert_eq!(exported_conversation.turns.len(), 1);
    assert_eq!(exported_conversation.messages.len(), 1);
    assert_eq!(
        exported_conversation.messages[0].content[0].as_text(),
        "EXPORT_MESSAGE_CANARY"
    );
    assert_eq!(bundle.memory.len(), 1);
    assert_eq!(bundle.memory[0].id, seed.normal_memory);
    assert_eq!(bundle.profiles.len(), 1);
    assert_eq!(bundle.installations.len(), 1);
    assert_eq!(bundle.installations[0].id, seed.installation);
    assert_eq!(bundle.installations[0].display_name, "Exported Model");
    assert_eq!(bundle.installations[0].identity.id, seed.identity);
    assert_eq!(bundle.settings.len(), 1);
    assert_eq!(bundle.settings[0].key, "ui.theme");
    assert_eq!(bundle.license_acceptances.len(), 1);
    assert_eq!(bundle.benchmark_results, Vec::<serde_json::Value>::new());

    let json = storage.export_bundle_json(&options)?;
    assert!(json.contains("EXPORT_MESSAGE_CANARY"));
    assert!(json.contains("NORMAL_MEMORY_CANARY"));
    assert!(!json.contains("SENSITIVE_MEMORY_CANARY"));
    assert!(!json.contains("private-local-only"));
    assert!(!json.contains("local_path"));
    assert!(!json.contains("DEVICE_PUBLIC_KEY_CANARY"));
    assert!(!json.contains("IDEMPOTENCY_CANARY"));
    assert!(!json.contains("METADATA_CANARY"));
    assert!(!json.contains("TOOL_AUDIT_CANARY"));
    let roundtrip: ExportBundle = serde_json::from_str(&json).expect("parse export json");
    assert_eq!(roundtrip, bundle);

    let with_sensitive = storage.export_bundle(&ExportOptions {
        include_sensitive_memory: true,
    })?;
    assert_eq!(with_sensitive.memory.len(), 2);
    assert!(
        with_sensitive
            .memory
            .iter()
            .any(|memory| memory.id == seed.sensitive_memory)
    );
    Ok(())
}

#[tokio::test]
async fn encrypted_export_archive_roundtrip_and_tamper() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let _seed = seed(&storage, &clock, &ids).await?;
    let options = ExportOptions::default();
    let bundle = storage.export_bundle(&options)?;
    let archive = storage.create_encrypted_export(&options, "archive-passphrase")?;
    assert!(!contains_bytes(&archive, b"SQLite format 3\0"));
    assert!(!contains_bytes(&archive, b"EXPORT_MESSAGE_CANARY"));
    assert!(!contains_bytes(&archive, b"archive-passphrase"));
    assert_eq!(
        decrypt_export_archive(&archive, "archive-passphrase")?,
        bundle
    );
    let Err(wrong_error) = decrypt_export_archive(&archive, "WRONG_PASSPHRASE_CANARY") else {
        panic!("wrong passphrase must fail");
    };
    assert!(matches!(wrong_error, VeyraError::Storage(_)));
    assert!(!format!("{wrong_error}").contains("WRONG_PASSPHRASE_CANARY"));
    let mut tampered = archive.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    assert!(matches!(
        decrypt_export_archive(&tampered, "archive-passphrase"),
        Err(VeyraError::Storage(_))
    ));
    assert!(matches!(
        decrypt_export_archive(&archive, ""),
        Err(VeyraError::Validation(_))
    ));
    Ok(())
}

#[allow(clippy::too_many_lines)]
#[tokio::test]
async fn encrypted_backup_roundtrip_and_verification() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let (storage, clock, ids) = common::file_storage(&dir)?;
    let seed = seed(&storage, &clock, &ids).await?;
    let backup_path = dir.path().join("backup.veyra");
    let manifest = storage.create_encrypted_backup(&backup_path, "backup-passphrase")?;
    assert_eq!(manifest.schema_version, 1);
    assert_eq!(manifest.app_version, env!("CARGO_PKG_VERSION"));
    assert!(manifest.payload_size_bytes > 0);
    assert_eq!(manifest.payload_sha256.len(), 64);
    assert_eq!(manifest.model_identities.len(), 1);
    assert_eq!(manifest.model_identities[0].id, seed.identity);

    let bytes = fs::read(&backup_path).expect("read archive");
    assert!(!contains_bytes(&bytes, b"SQLite format 3\0"));
    assert!(!contains_bytes(&bytes, b"EXPORT_MESSAGE_CANARY"));
    assert!(!contains_bytes(&bytes, b"SENSITIVE_MEMORY_CANARY"));
    assert!(!contains_bytes(&bytes, b"backup-passphrase"));
    assert_eq!(
        verify_encrypted_backup(&backup_path, "backup-passphrase")?,
        manifest
    );
    let Err(wrong_error) = verify_encrypted_backup(&backup_path, "WRONG_PASSPHRASE_CANARY") else {
        panic!("wrong passphrase must fail");
    };
    assert_eq!(wrong_error.code(), "storage_error");
    assert!(!format!("{wrong_error}").contains("WRONG_PASSPHRASE_CANARY"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(&backup_path)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
    assert!(matches!(
        verify_encrypted_backup(&backup_path, ""),
        Err(VeyraError::Validation(_))
    ));
    assert!(matches!(
        storage.create_encrypted_backup(&backup_path, "backup-passphrase"),
        Err(VeyraError::Conflict(_))
    ));
    assert!(matches!(
        storage.create_encrypted_backup(&dir.path().join("empty.veyra"), ""),
        Err(VeyraError::Validation(_))
    ));

    let tampered_path = dir.path().join("tampered.veyra");
    let mut tampered = bytes;
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    fs::write(&tampered_path, tampered).expect("write tampered archive");
    let Err(tampered_error) = verify_encrypted_backup(&tampered_path, "backup-passphrase") else {
        panic!("tampered archive must fail");
    };
    assert_eq!(format!("{wrong_error}"), format!("{tampered_error}"));
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn oversized_archive_is_rejected_before_reading() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("oversized.veyra");
    let file = std::fs::File::create(&path).expect("create file");
    file.set_len(300 * 1024 * 1024).expect("set sparse length");
    drop(file);
    let Err(error) = verify_encrypted_backup(&path, "passphrase") else {
        panic!("oversized archive must be rejected");
    };
    assert!(matches!(error, VeyraError::ResourceExhausted(_)));
}

#[tokio::test]
async fn delete_cascades_leave_audit_and_identity() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let seed = seed(&storage, &clock, &ids).await?;
    let audit_before = storage.list_audit_events(10)?.len();
    storage.delete_conversation(&seed.conversation).await?;
    assert_eq!(
        storage.list_tool_audit_entries(10)?.len(),
        1,
        "tool audit entries survive conversation deletion"
    );
    let bundle = storage.export_bundle(&ExportOptions {
        include_sensitive_memory: true,
    })?;
    assert_eq!(bundle.conversations, Vec::new());
    assert_eq!(bundle.memory.len(), 2);
    assert!(bundle.memory.iter().any(|memory| {
        memory.id == seed.normal_memory
            && memory.source_conversation_id.is_none()
            && memory.source_turn_id.is_none()
    }));
    assert_eq!(storage.list_audit_events(10)?.len(), audit_before);
    storage.delete(&seed.normal_memory).await?;
    storage.delete(&seed.sensitive_memory).await?;
    assert_eq!(
        storage
            .export_bundle(&ExportOptions {
                include_sensitive_memory: true,
            })?
            .memory,
        Vec::new()
    );
    storage.remove_installation(&seed.installation)?;
    let after = storage.export_bundle(&ExportOptions::default())?;
    assert_eq!(after.installations, Vec::new());
    assert!(storage.get_model_identity(&seed.identity)?.is_some());
    Ok(())
}

#[tokio::test]
async fn io_errors_do_not_leak_paths() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("CANARY_PATH_MISSING.veyra");
    let Err(error) = verify_encrypted_backup(&path, "passphrase") else {
        panic!("missing archive must fail");
    };
    assert!(!format!("{error}").contains("CANARY_PATH"));
}
