//! Model registry, installation management and profile tests.

mod common;

use rusqlite::Connection;
use tempfile::tempdir;
use veyra_core::conversation::{InputModality, NewConversation, Turn, TurnStatus};
use veyra_core::error::VeyraError;
use veyra_core::ids::{InstallationId, ProfileId, TurnId};
use veyra_core::installation::{Installation, VerificationState};
use veyra_core::model::{ModelIdentity, ModelRole};
use veyra_core::ports::{ConversationStore, ModelRegistry};
use veyra_core::profile::{AssistantProfile, ProfileKind};
use veyra_core::selection::{LicenseAcceptance, VerifiedRegistration};
use veyra_core::testing::{
    fixture_installation, fixture_license_acceptance, fixture_model_identity,
};
use veyra_core::time::Timestamp;

fn registration(
    identity: &ModelIdentity,
    installation: &Installation,
    license: Option<LicenseAcceptance>,
) -> VerifiedRegistration {
    VerifiedRegistration {
        identity: identity.clone(),
        installation: installation.clone(),
        license_acceptance: license,
        verified_artifact: common::verified_artifact(identity),
    }
}

fn role_identity(base: &ModelIdentity, role: ModelRole) -> Result<ModelIdentity, VeyraError> {
    let mut identity = base.clone();
    identity.role = role;
    identity.id = identity.compute_id()?;
    Ok(identity)
}

#[allow(clippy::too_many_lines)]
#[tokio::test]
async fn registration_license_installations_and_profiles_contract() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let now = common::now(&clock);
    let identity = fixture_model_identity(now);
    let installation = fixture_installation(
        InstallationId::new_v7(ids.as_ref()),
        identity.id.clone(),
        now,
    );
    let license = fixture_license_acceptance(now);
    let registered = storage
        .register(registration(
            &identity,
            &installation,
            Some(license.clone()),
        ))
        .await?;
    assert_eq!(registered, installation);
    assert_eq!(
        storage.get_installation(&installation.id).await?,
        Some(installation.clone())
    );
    assert_eq!(
        storage.get_model_identity(&identity.id)?,
        Some(identity.clone())
    );
    assert_eq!(storage.list_model_identities()?, vec![identity.clone()]);
    assert_eq!(storage.list_installations()?, vec![installation.clone()]);
    let acceptances = storage.list_license_acceptances()?;
    assert_eq!(acceptances.len(), 1);
    assert_eq!(acceptances[0].identity_id, identity.id);
    assert_eq!(acceptances[0].acceptance, license);

    let mut wrong_identity = identity.clone();
    wrong_identity.role = ModelRole::Stt;
    wrong_identity.id = wrong_identity.compute_id()?;
    assert!(matches!(
        storage
            .register(registration(&wrong_identity, &installation, None))
            .await,
        Err(VeyraError::Validation(_))
    ));
    assert_eq!(storage.list_installations()?.len(), 1);
    assert_eq!(storage.list_model_identities()?.len(), 1);

    let second = fixture_installation(
        InstallationId::new_v7(ids.as_ref()),
        identity.id.clone(),
        now,
    );
    let mut variant = identity.clone();
    variant.license = None;
    variant.created_at = Timestamp::from_unix_millis(now.unix_millis() + 1);
    storage
        .register(registration(&variant, &second, None))
        .await?;
    assert_eq!(
        storage.get_model_identity(&identity.id)?,
        Some(identity.clone()),
        "model_identity rows are insert-only"
    );
    assert_eq!(storage.list_installations()?.len(), 2);

    let third = fixture_installation(
        InstallationId::new_v7(ids.as_ref()),
        identity.id.clone(),
        now,
    );
    storage
        .register(registration(&identity, &third, Some(license.clone())))
        .await?;
    assert_eq!(storage.list_installations()?.len(), 3);
    assert_eq!(
        storage.list_license_acceptances()?.len(),
        1,
        "an identical finalized acceptance is idempotent on re-registration"
    );

    let mut different_license = license.clone();
    different_license.license_id = "mit".to_owned();
    assert!(matches!(
        storage
            .register(registration(&identity, &second, Some(different_license)))
            .await,
        Err(VeyraError::Conflict(_))
    ));
    assert_eq!(
        storage.list_license_acceptances()?.len(),
        1,
        "failed registration must roll back the new acceptance"
    );
    assert_eq!(storage.list_installations()?.len(), 3);

    let stt_identity = role_identity(&identity, ModelRole::Stt)?;
    let stt_installation = fixture_installation(
        InstallationId::new_v7(ids.as_ref()),
        stt_identity.id.clone(),
        now,
    );
    storage
        .register(registration(&stt_identity, &stt_installation, None))
        .await?;
    assert_eq!(storage.list_installations()?.len(), 4);

    let profile_id = ProfileId::new_v7(ids.as_ref());
    let profile = AssistantProfile::new_default(
        profile_id.clone(),
        ProfileKind::General,
        "General Assistant",
        now,
    );
    storage.upsert_profile(&profile)?;
    assert_eq!(
        storage.get_profile(&profile_id).await?,
        Some(profile.clone())
    );
    assert_eq!(storage.list_profiles()?, vec![profile.clone()]);

    let mut updated = profile.clone();
    updated.bindings.llm = Some(installation.id.clone());
    updated.voice_input.enabled = true;
    updated.voice_input.stt_installation_id = Some(stt_installation.id.clone());
    updated.updated_at = Timestamp::from_unix_millis(now.unix_millis() + 1_000);
    updated.memory_enabled = true;
    updated.tool_policy.allowed_tools = vec!["time.now".to_owned()];
    storage.upsert_profile(&updated)?;
    let stored = storage.get_profile(&profile_id).await?;
    assert_eq!(stored, Some(updated.clone()));
    assert!(
        stored
            .as_ref()
            .is_some_and(|profile| !profile.voice_output.enabled)
    );

    let mut invalid = updated.clone();
    invalid.voice_input.stt_installation_id = None;
    assert!(matches!(
        storage.upsert_profile(&invalid),
        Err(VeyraError::Validation(_))
    ));

    let mut wrong_role = updated.clone();
    wrong_role.voice_input.stt_installation_id = Some(installation.id.clone());
    assert!(matches!(
        storage.upsert_profile(&wrong_role),
        Err(VeyraError::Validation(_))
    ));

    let mut missing_binding = updated.clone();
    missing_binding.bindings.llm = Some(InstallationId::new_v7(ids.as_ref()));
    assert!(matches!(
        storage.upsert_profile(&missing_binding),
        Err(VeyraError::Validation(_))
    ));

    clock.advance(std::time::Duration::from_secs(2));
    storage.rename_installation(&second.id, "Fixture Model")?;
    let renamed = storage
        .get_installation(&second.id)
        .await?
        .ok_or_else(|| VeyraError::NotFound("installation".to_owned()))?;
    assert_eq!(renamed.display_name, "Fixture Model");
    assert_eq!(renamed.updated_at, common::now(&clock));
    assert!(matches!(
        storage.rename_installation(&second.id, ""),
        Err(VeyraError::Validation(_))
    ));
    assert_eq!(
        storage.get_model_identity(&identity.id)?,
        Some(identity.clone())
    );

    storage.remove_installation(&second.id)?;
    assert_eq!(storage.get_installation(&second.id).await?, None);
    assert_eq!(storage.list_installations()?.len(), 3);
    assert!(matches!(
        storage.remove_installation(&second.id),
        Err(VeyraError::NotFound(_))
    ));

    storage.remove_installation(&installation.id)?;
    storage.remove_installation(&stt_installation.id)?;
    let after_remove = storage.get_profile(&profile_id).await?;
    assert!(after_remove.as_ref().is_some_and(|profile| {
        profile.bindings.llm == Some(installation.id.clone())
            && profile.voice_input.stt_installation_id == Some(stt_installation.id.clone())
            && profile.voice_input.enabled
    }));
    Ok(())
}

#[tokio::test]
async fn removing_installation_clears_turn_installation_reference() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let now = common::now(&clock);
    let identity = fixture_model_identity(now);
    let installation = fixture_installation(
        InstallationId::new_v7(ids.as_ref()),
        identity.id.clone(),
        now,
    );
    storage
        .register(registration(&identity, &installation, None))
        .await?;
    let conversation = storage
        .create_conversation(NewConversation::default())
        .await?;
    let turn_id = TurnId::new_v7(ids.as_ref());
    let turn = Turn {
        id: turn_id.clone(),
        conversation_id: conversation.id,
        seq: 0,
        model_identity_id: identity.id.clone(),
        installation_id: Some(installation.id.clone()),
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
    storage.remove_installation(&installation.id)?;
    let stored = storage
        .get_turn(&turn_id)
        .await?
        .ok_or_else(|| VeyraError::NotFound("turn".to_owned()))?;
    assert_eq!(stored.installation_id, None);
    assert_eq!(stored.model_identity_id, identity.id);
    Ok(())
}

#[tokio::test]
async fn verification_states_roundtrip() -> Result<(), VeyraError> {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("veyra.db");
    let (identity_id, installation_id) = {
        let (storage, clock, ids) = common::file_storage(&dir)?;
        let now = common::now(&clock);
        let identity = fixture_model_identity(now);
        let installation = fixture_installation(
            InstallationId::new_v7(ids.as_ref()),
            identity.id.clone(),
            now,
        );
        storage
            .register(registration(&identity, &installation, None))
            .await?;
        (identity.id, installation.id)
    };
    for (state, expected) in [
        ("missing", VerificationState::Missing),
        ("corrupt", VerificationState::Corrupt),
    ] {
        {
            let conn = Connection::open(&path).expect("raw connection");
            conn.execute(
                "UPDATE installation SET verification_state = ?1, verified_sha256 = NULL, \
                 verified_at = NULL WHERE id = ?2",
                rusqlite::params![state, installation_id.as_str()],
            )
            .expect("update verification state");
        }
        let (storage, _clock, _ids) = common::file_storage(&dir)?;
        let stored = storage
            .get_installation(&installation_id)
            .await?
            .ok_or_else(|| VeyraError::NotFound("installation".to_owned()))?;
        assert_eq!(stored.verification, expected);
        assert_eq!(stored.identity_id, identity_id);
    }
    Ok(())
}
