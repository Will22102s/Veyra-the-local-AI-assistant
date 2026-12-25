//! Model identities, installations, profiles and license acceptances over `SQLite`
//! (`M1-04`).

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};
use veyra_core::error::VeyraError;
use veyra_core::export::ExportLicenseAcceptance;
use veyra_core::ids::{DeviceId, InstallationId, ModelIdentityId, ProfileId};
use veyra_core::installation::{
    Installation, TaskProfile, VerificationState, validate_display_name, validate_relative_path,
};
use veyra_core::model::{
    ArtifactRef, GatedState, HashSource, LicenseInfo, ModelFormat, ModelIdentity, ModelRole,
    ModelSourceKind,
};
use veyra_core::permissions::ToolPolicy;
use veyra_core::ports::ModelRegistry;
use veyra_core::profile::{
    AssistantProfile, ProfileKind, RoleBindings, VoiceInputSettings, VoiceOutputSettings,
};
use veyra_core::selection::{AcceptanceVia, Actor, LicenseAcceptance, VerifiedRegistration};

use crate::error::{invalid_stored_row, json_decode_failed, json_encode_failed, map_sqlite};
use crate::row;
use crate::storage::SqliteStorage;

fn parse_source(value: &str) -> Result<ModelSourceKind, VeyraError> {
    match value {
        "huggingface" => Ok(ModelSourceKind::HuggingFace),
        "local_file" => Ok(ModelSourceKind::LocalFile),
        _ => Err(invalid_stored_row()),
    }
}

fn parse_hash_source(value: &str) -> Result<HashSource, VeyraError> {
    match value {
        "publisher_lfs" => Ok(HashSource::PublisherLfs),
        "locally_computed" => Ok(HashSource::LocallyComputed),
        _ => Err(invalid_stored_row()),
    }
}

fn parse_format(value: &str) -> Result<ModelFormat, VeyraError> {
    match value {
        "gguf" => Ok(ModelFormat::Gguf),
        "safetensors" => Ok(ModelFormat::Safetensors),
        "onnx" => Ok(ModelFormat::Onnx),
        _ => Err(invalid_stored_row()),
    }
}

fn parse_role(value: &str) -> Result<ModelRole, VeyraError> {
    match value {
        "llm" => Ok(ModelRole::Llm),
        "stt" => Ok(ModelRole::Stt),
        "tts" => Ok(ModelRole::Tts),
        "embedding" => Ok(ModelRole::Embedding),
        "vision_projector" => Ok(ModelRole::VisionProjector),
        _ => Err(invalid_stored_row()),
    }
}

fn parse_gated(value: &str) -> Result<GatedState, VeyraError> {
    match value {
        "not_gated" => Ok(GatedState::NotGated),
        "auto" => Ok(GatedState::Auto),
        "manual" => Ok(GatedState::Manual),
        _ => Err(invalid_stored_row()),
    }
}

fn parse_profile_kind(value: &str) -> Result<ProfileKind, VeyraError> {
    match value {
        "general" => Ok(ProfileKind::General),
        "coding" => Ok(ProfileKind::Coding),
        "custom" => Ok(ProfileKind::Custom),
        _ => Err(invalid_stored_row()),
    }
}

fn profile_kind_str(kind: ProfileKind) -> &'static str {
    match kind {
        ProfileKind::General => "general",
        ProfileKind::Coding => "coding",
        ProfileKind::Custom => "custom",
    }
}

fn actor_to_storage(actor: &Actor) -> String {
    match actor {
        Actor::LocalAdmin => "local_admin".to_owned(),
        Actor::Device(id) => id.as_str().to_owned(),
    }
}

fn parse_actor(value: &str) -> Result<Actor, VeyraError> {
    if value == "local_admin" {
        return Ok(Actor::LocalAdmin);
    }
    let id = DeviceId::parse(value).map_err(|_| invalid_stored_row())?;
    Ok(Actor::Device(id))
}

fn accepted_via_str(via: AcceptanceVia) -> &'static str {
    match via {
        AcceptanceVia::Onboarding => "onboarding",
        AcceptanceVia::ManualSearch => "manual_search",
        AcceptanceVia::LocalImport => "local_import",
    }
}

fn parse_accepted_via(value: &str) -> Result<AcceptanceVia, VeyraError> {
    match value {
        "onboarding" => Ok(AcceptanceVia::Onboarding),
        "manual_search" => Ok(AcceptanceVia::ManualSearch),
        "local_import" => Ok(AcceptanceVia::LocalImport),
        _ => Err(invalid_stored_row()),
    }
}

fn model_identity_from_row(row: &Row<'_>) -> Result<ModelIdentity, VeyraError> {
    let manifest_json = row::string(row, 7)?;
    let manifest: Vec<ArtifactRef> = serde_json::from_str(&manifest_json)
        .map_err(|_| json_decode_failed("artifact manifest"))?;
    let license_id = row::optional_string(row, 16)?;
    let license = license_id
        .map(|id| -> Result<LicenseInfo, VeyraError> {
            Ok(LicenseInfo {
                id,
                name: row::optional_string(row, 17)?,
                url: row::optional_string(row, 18)?,
                gated: parse_gated(&row::string(row, 19)?)?,
            })
        })
        .transpose()?;
    Ok(ModelIdentity {
        id: row::id::<ModelIdentityId>(row, 0)?,
        source: parse_source(&row::string(row, 1)?)?,
        repo_id: row::optional_string(row, 2)?,
        revision: row::optional_string(row, 3)?,
        artifact_path: row::string(row, 4)?,
        artifact_sha256: row::string(row, 5)?,
        artifact_size_bytes: row::u64_value(row, 6)?,
        artifact_manifest: manifest,
        artifact_manifest_sha256: row::string(row, 8)?,
        hash_source: parse_hash_source(&row::string(row, 9)?)?,
        format: parse_format(&row::string(row, 10)?)?,
        role: parse_role(&row::string(row, 11)?)?,
        architecture: row::optional_string(row, 12)?,
        quantization: row::optional_string(row, 13)?,
        parameter_count: row::optional_u64(row, 14)?,
        context_length: row::optional_u32(row, 15)?,
        license,
        created_at: row::timestamp(row, 20)?,
    })
}

fn installation_from_row(row: &Row<'_>) -> Result<Installation, VeyraError> {
    let default_for_json = row::string(row, 4)?;
    let default_for: Vec<TaskProfile> = serde_json::from_str(&default_for_json)
        .map_err(|_| json_decode_failed("installation default_for"))?;
    let state = row::string(row, 6)?;
    let verification = match state.as_str() {
        "verified" => VerificationState::Verified {
            sha256: row::optional_string(row, 7)?.ok_or_else(invalid_stored_row)?,
            verified_at: row::optional_timestamp(row, 8)?.ok_or_else(invalid_stored_row)?,
        },
        "missing" => VerificationState::Missing,
        "corrupt" => VerificationState::Corrupt,
        _ => return Err(invalid_stored_row()),
    };
    let installation = Installation {
        id: row::id::<InstallationId>(row, 0)?,
        identity_id: row::id(row, 1)?,
        display_name: row::string(row, 2)?,
        enabled: row::bool_from_int(row, 3)?,
        default_for,
        local_path: PathBuf::from(row::string(row, 5)?),
        verification,
        installed_at: row::timestamp(row, 9)?,
        updated_at: row::timestamp(row, 10)?,
    };
    installation.validate().map_err(|_| invalid_stored_row())?;
    Ok(installation)
}

fn profile_from_row(row: &Row<'_>) -> Result<AssistantProfile, VeyraError> {
    let bindings_json = row::string(row, 4)?;
    let bindings: RoleBindings =
        serde_json::from_str(&bindings_json).map_err(|_| json_decode_failed("profile bindings"))?;
    let voice_input_json = row::string(row, 5)?;
    let voice_input: VoiceInputSettings = serde_json::from_str(&voice_input_json)
        .map_err(|_| json_decode_failed("profile voice input"))?;
    let voice_output_json = row::string(row, 6)?;
    let voice_output: VoiceOutputSettings = serde_json::from_str(&voice_output_json)
        .map_err(|_| json_decode_failed("profile voice output"))?;
    let tool_policy_json = row::string(row, 7)?;
    let tool_policy: ToolPolicy = serde_json::from_str(&tool_policy_json)
        .map_err(|_| json_decode_failed("profile tool policy"))?;
    let profile = AssistantProfile {
        id: row::id::<ProfileId>(row, 0)?,
        name: row::string(row, 1)?,
        kind: parse_profile_kind(&row::string(row, 2)?)?,
        system_instructions: row::optional_string(row, 3)?,
        bindings,
        voice_input,
        voice_output,
        tool_policy,
        memory_enabled: row::bool_from_int(row, 8)?,
        created_at: row::timestamp(row, 9)?,
        updated_at: row::timestamp(row, 10)?,
    };
    profile.validate().map_err(|_| invalid_stored_row())?;
    Ok(profile)
}

const IDENTITY_SELECT: &str = "SELECT id, source, repo_id, revision, artifact_path, \
    artifact_sha256, artifact_size_bytes, artifact_manifest_json, artifact_manifest_sha256, \
    hash_source, format, role, architecture, quantization, parameter_count, context_length, \
    license_id, license_name, license_url, license_gated, created_at FROM model_identity";

const INSTALLATION_SELECT: &str = "SELECT id, identity_id, display_name, enabled, \
    default_for_json, local_rel_path, verification_state, verified_sha256, verified_at, \
    installed_at, updated_at FROM installation";

const PROFILE_SELECT: &str = "SELECT id, name, kind, system_instructions, bindings_json, \
    voice_input_json, voice_output_json, tool_policy_json, memory_enabled, created_at, \
    updated_at FROM assistant_profile";

fn insert_identity(conn: &Connection, identity: &ModelIdentity) -> Result<(), VeyraError> {
    let manifest_json = serde_json::to_string(&identity.artifact_manifest)
        .map_err(|_| json_encode_failed("artifact manifest"))?;
    let (license_id, license_name, license_url, license_gated) = match &identity.license {
        Some(license) => (
            Some(license.id.as_str()),
            license.name.as_deref(),
            license.url.as_deref(),
            match license.gated {
                GatedState::NotGated => "not_gated",
                GatedState::Auto => "auto",
                GatedState::Manual => "manual",
            },
        ),
        None => (None, None, None, "not_gated"),
    };
    let parameter_count = identity
        .parameter_count
        .map(|value| {
            i64::try_from(value)
                .map_err(|_| VeyraError::Validation("parameter_count out of range".to_owned()))
        })
        .transpose()?;
    conn.execute(
        "INSERT INTO model_identity (
            id, source, repo_id, revision, artifact_path, artifact_sha256,
            artifact_size_bytes, artifact_manifest_json, artifact_manifest_sha256,
            hash_source, format, role, architecture, quantization, parameter_count,
            context_length, license_id, license_name, license_url, license_gated,
            metadata_json, created_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
            ?17, ?18, ?19, ?20, ?21, ?22
        )",
        params![
            identity.id.as_str(),
            identity.source.as_str(),
            identity.repo_id.as_deref(),
            identity.revision.as_deref(),
            identity.artifact_path,
            identity.artifact_sha256,
            i64::try_from(identity.artifact_size_bytes).map_err(|_| {
                VeyraError::Validation("artifact_size_bytes out of range".to_owned())
            })?,
            manifest_json,
            identity.artifact_manifest_sha256,
            identity.hash_source.as_str(),
            identity.format.as_str(),
            identity.role.as_str(),
            identity.architecture.as_deref(),
            identity.quantization.as_deref(),
            parameter_count,
            identity.context_length.map(i64::from),
            license_id,
            license_name,
            license_url,
            license_gated,
            "{}",
            identity.created_at.unix_millis(),
        ],
    )
    .map_err(|error| map_sqlite(&error, "insert model identity"))?;
    Ok(())
}

fn insert_installation(
    conn: &Connection,
    installation: &Installation,
    identity_role: ModelRole,
) -> Result<(), VeyraError> {
    let default_for_json = serde_json::to_string(&installation.default_for)
        .map_err(|_| json_encode_failed("installation default_for"))?;
    let local_path = installation
        .local_path
        .to_str()
        .ok_or_else(|| VeyraError::Validation("local_path must be valid UTF-8".to_owned()))?;
    let (verification_state, verified_sha256, verified_at) = match &installation.verification {
        VerificationState::Verified {
            sha256,
            verified_at,
        } => (
            "verified",
            Some(sha256.as_str()),
            Some(verified_at.unix_millis()),
        ),
        VerificationState::Missing => ("missing", None, None),
        VerificationState::Corrupt => ("corrupt", None, None),
    };
    conn.execute(
        "INSERT INTO installation (
            id, identity_id, role, display_name, enabled, default_for_json,
            local_rel_path, verification_state, verified_sha256, verified_at,
            installed_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            installation.id.as_str(),
            installation.identity_id.as_str(),
            identity_role.as_str(),
            installation.display_name,
            i64::from(installation.enabled),
            default_for_json,
            local_path,
            verification_state,
            verified_sha256,
            verified_at,
            installation.installed_at.unix_millis(),
            installation.updated_at.unix_millis(),
        ],
    )
    .map_err(|error| map_sqlite(&error, "insert installation"))?;
    Ok(())
}

fn insert_license_acceptance(
    conn: &Connection,
    identity_id: &ModelIdentityId,
    acceptance: &LicenseAcceptance,
    id: &str,
) -> Result<(), VeyraError> {
    conn.execute(
        "INSERT INTO license_acceptance (
            id, identity_id, revision, license_id, license_name, license_url,
            accepted_at, accepted_by_actor, accepted_via, license_text_hash
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            id,
            identity_id.as_str(),
            acceptance.revision.as_deref(),
            acceptance.license_id,
            acceptance.license_name.as_deref(),
            acceptance.license_url.as_deref(),
            acceptance.accepted_at.unix_millis(),
            actor_to_storage(&acceptance.accepted_by),
            accepted_via_str(acceptance.accepted_via),
            acceptance.license_text_hash.as_deref(),
        ],
    )
    .map_err(|error| map_sqlite(&error, "insert license acceptance"))?;
    Ok(())
}

fn validate_profile_binding(
    conn: &Connection,
    installation_id: &InstallationId,
    expected_role: ModelRole,
    what: &'static str,
) -> Result<(), VeyraError> {
    let row: Option<(String, String)> = conn
        .query_row(
            "SELECT i.verification_state, m.role FROM installation i \
             JOIN model_identity m ON m.id = i.identity_id WHERE i.id = ?1",
            params![installation_id.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|error| map_sqlite(&error, "validate profile binding"))?;
    let Some((state, role)) = row else {
        return Err(VeyraError::Validation(format!(
            "{what} installation does not exist"
        )));
    };
    if role != expected_role.as_str() {
        return Err(VeyraError::Validation(format!(
            "{what} installation role mismatch"
        )));
    }
    if state != "verified" {
        return Err(VeyraError::Validation(format!(
            "{what} installation is not verified"
        )));
    }
    Ok(())
}

fn validate_profile_bindings(
    conn: &Connection,
    profile: &AssistantProfile,
) -> Result<(), VeyraError> {
    if let Some(id) = &profile.bindings.llm {
        validate_profile_binding(conn, id, ModelRole::Llm, "llm binding")?;
    }
    if let Some(id) = &profile.bindings.embedding {
        validate_profile_binding(conn, id, ModelRole::Embedding, "embedding binding")?;
    }
    if let Some(id) = &profile.voice_input.stt_installation_id {
        validate_profile_binding(conn, id, ModelRole::Stt, "stt binding")?;
    }
    if let Some(id) = &profile.voice_output.tts_installation_id {
        validate_profile_binding(conn, id, ModelRole::Tts, "tts binding")?;
    }
    Ok(())
}

pub(crate) fn load_identity(
    conn: &Connection,
    id: &ModelIdentityId,
) -> Result<Option<ModelIdentity>, VeyraError> {
    let mut statement = conn
        .prepare(&format!("{IDENTITY_SELECT} WHERE id = ?1"))
        .map_err(|error| map_sqlite(&error, "get model identity"))?;
    let mut rows = statement
        .query(params![id.as_str()])
        .map_err(|error| map_sqlite(&error, "get model identity"))?;
    match rows
        .next()
        .map_err(|error| map_sqlite(&error, "get model identity"))?
    {
        Some(row) => Ok(Some(model_identity_from_row(row)?)),
        None => Ok(None),
    }
}

pub(crate) fn list_identities_sync(conn: &Connection) -> Result<Vec<ModelIdentity>, VeyraError> {
    let mut statement = conn
        .prepare(&format!(
            "{IDENTITY_SELECT} ORDER BY created_at ASC, id ASC"
        ))
        .map_err(|error| map_sqlite(&error, "list model identities"))?;
    let mut rows = statement
        .query([])
        .map_err(|error| map_sqlite(&error, "list model identities"))?;
    let mut identities = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list model identities"))?
    {
        identities.push(model_identity_from_row(row)?);
    }
    Ok(identities)
}

pub(crate) fn load_installation(
    conn: &Connection,
    id: &InstallationId,
) -> Result<Option<Installation>, VeyraError> {
    let mut statement = conn
        .prepare(&format!("{INSTALLATION_SELECT} WHERE id = ?1"))
        .map_err(|error| map_sqlite(&error, "get installation"))?;
    let mut rows = statement
        .query(params![id.as_str()])
        .map_err(|error| map_sqlite(&error, "get installation"))?;
    match rows
        .next()
        .map_err(|error| map_sqlite(&error, "get installation"))?
    {
        Some(row) => Ok(Some(installation_from_row(row)?)),
        None => Ok(None),
    }
}

pub(crate) fn list_installations_sync(conn: &Connection) -> Result<Vec<Installation>, VeyraError> {
    let mut statement = conn
        .prepare(&format!(
            "{INSTALLATION_SELECT} ORDER BY installed_at ASC, id ASC"
        ))
        .map_err(|error| map_sqlite(&error, "list installations"))?;
    let mut rows = statement
        .query([])
        .map_err(|error| map_sqlite(&error, "list installations"))?;
    let mut installations = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list installations"))?
    {
        installations.push(installation_from_row(row)?);
    }
    Ok(installations)
}

pub(crate) fn load_profile(
    conn: &Connection,
    id: &ProfileId,
) -> Result<Option<AssistantProfile>, VeyraError> {
    let mut statement = conn
        .prepare(&format!("{PROFILE_SELECT} WHERE id = ?1"))
        .map_err(|error| map_sqlite(&error, "get profile"))?;
    let mut rows = statement
        .query(params![id.as_str()])
        .map_err(|error| map_sqlite(&error, "get profile"))?;
    match rows
        .next()
        .map_err(|error| map_sqlite(&error, "get profile"))?
    {
        Some(row) => Ok(Some(profile_from_row(row)?)),
        None => Ok(None),
    }
}

pub(crate) fn list_profiles_sync(conn: &Connection) -> Result<Vec<AssistantProfile>, VeyraError> {
    let mut statement = conn
        .prepare(&format!("{PROFILE_SELECT} ORDER BY created_at ASC, id ASC"))
        .map_err(|error| map_sqlite(&error, "list profiles"))?;
    let mut rows = statement
        .query([])
        .map_err(|error| map_sqlite(&error, "list profiles"))?;
    let mut profiles = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list profiles"))?
    {
        profiles.push(profile_from_row(row)?);
    }
    Ok(profiles)
}

pub(crate) fn license_acceptances_sync(
    conn: &Connection,
) -> Result<Vec<ExportLicenseAcceptance>, VeyraError> {
    let mut statement = conn
        .prepare(
            "SELECT identity_id, revision, license_id, license_name, license_url, \
             accepted_at, accepted_by_actor, accepted_via, license_text_hash \
             FROM license_acceptance ORDER BY accepted_at ASC, id ASC",
        )
        .map_err(|error| map_sqlite(&error, "list license acceptances"))?;
    let mut rows = statement
        .query([])
        .map_err(|error| map_sqlite(&error, "list license acceptances"))?;
    let mut records = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| map_sqlite(&error, "list license acceptances"))?
    {
        let acceptance = LicenseAcceptance {
            revision: row::optional_string(row, 1)?,
            license_id: row::string(row, 2)?,
            license_name: row::optional_string(row, 3)?,
            license_url: row::optional_string(row, 4)?,
            accepted_at: row::timestamp(row, 5)?,
            accepted_by: parse_actor(&row::string(row, 6)?)?,
            accepted_via: parse_accepted_via(&row::string(row, 7)?)?,
            license_text_hash: row::optional_string(row, 8)?,
        };
        records.push(ExportLicenseAcceptance {
            identity_id: row::id::<ModelIdentityId>(row, 0)?,
            acceptance,
        });
    }
    Ok(records)
}

#[async_trait]
impl ModelRegistry for SqliteStorage {
    async fn register(
        &self,
        registration: VerifiedRegistration,
    ) -> Result<Installation, VeyraError> {
        registration.identity.validate()?;
        validate_relative_path(Path::new(&registration.identity.artifact_path))?;
        for artifact in &registration.identity.artifact_manifest {
            validate_relative_path(Path::new(&artifact.path))?;
        }
        registration.installation.validate()?;
        if registration.installation.identity_id != registration.identity.id {
            return Err(VeyraError::Validation(
                "installation identity_id does not match identity".to_owned(),
            ));
        }
        if registration.verified_artifact.sha256 != registration.identity.artifact_sha256
            || registration.verified_artifact.size_bytes
                != registration.identity.artifact_size_bytes
        {
            return Err(VeyraError::Validation(
                "verified artifact does not match identity".to_owned(),
            ));
        }
        match &registration.installation.verification {
            VerificationState::Verified { sha256, .. }
                if *sha256 == registration.verified_artifact.sha256 => {}
            _ => {
                return Err(VeyraError::Validation(
                    "installation must record verified state matching the verified artifact"
                        .to_owned(),
                ));
            }
        }
        let mut conn = self.lock();
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| map_sqlite(&error, "begin registration"))?;
        let exists: Option<i64> = transaction
            .query_row(
                "SELECT 1 FROM model_identity WHERE id = ?1",
                params![registration.identity.id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "check model identity"))?;
        if exists.is_none() {
            insert_identity(&transaction, &registration.identity)?;
        }
        insert_installation(
            &transaction,
            &registration.installation,
            registration.identity.role,
        )?;
        if let Some(license) = &registration.license_acceptance {
            let actor = actor_to_storage(&license.accepted_by);
            let existing_license: Option<String> = transaction
                .query_row(
                    "SELECT id FROM license_acceptance WHERE identity_id = ?1 \
                     AND IFNULL(revision, '') = ?2 AND license_id = ?3 AND accepted_by_actor = ?4",
                    params![
                        registration.identity.id.as_str(),
                        license.revision.as_deref().unwrap_or(""),
                        license.license_id,
                        actor,
                    ],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| map_sqlite(&error, "check license acceptance"))?;
            if existing_license.is_none() {
                let license_id = self.ids.next_uuid_v7();
                insert_license_acceptance(
                    &transaction,
                    &registration.identity.id,
                    license,
                    &license_id,
                )?;
            }
        }
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "commit registration"))?;
        Ok(registration.installation)
    }

    async fn get_installation(
        &self,
        id: &InstallationId,
    ) -> Result<Option<Installation>, VeyraError> {
        let conn = self.lock();
        load_installation(&conn, id)
    }

    async fn get_profile(&self, id: &ProfileId) -> Result<Option<AssistantProfile>, VeyraError> {
        let conn = self.lock();
        load_profile(&conn, id)
    }
}

impl SqliteStorage {
    /// Renames an installation's display name, leaving model identity and other rows
    /// untouched.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for an invalid display name or
    /// [`VeyraError::NotFound`] when the installation does not exist.
    pub fn rename_installation(
        &self,
        id: &InstallationId,
        display_name: &str,
    ) -> Result<(), VeyraError> {
        validate_display_name(display_name)?;
        let conn = self.lock();
        let changed = conn
            .execute(
                "UPDATE installation SET display_name = ?1, updated_at = ?2 WHERE id = ?3",
                params![display_name, self.clock.now().unix_millis(), id.as_str()],
            )
            .map_err(|error| map_sqlite(&error, "rename installation"))?;
        SqliteStorage::require_changed(changed, "installation")
    }

    /// Removes an installation row only; model identity, license acceptances and other
    /// installations referencing the same identity remain (no file I/O).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::NotFound`] when the installation does not exist.
    pub fn remove_installation(&self, id: &InstallationId) -> Result<(), VeyraError> {
        let conn = self.lock();
        let changed = conn
            .execute(
                "DELETE FROM installation WHERE id = ?1",
                params![id.as_str()],
            )
            .map_err(|error| map_sqlite(&error, "remove installation"))?;
        SqliteStorage::require_changed(changed, "installation")
    }

    /// Lists installations ordered by installation time.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored rows are invalid.
    pub fn list_installations(&self) -> Result<Vec<Installation>, VeyraError> {
        let conn = self.lock();
        list_installations_sync(&conn)
    }

    /// Fetches a model identity by id.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the stored row is invalid.
    pub fn get_model_identity(
        &self,
        id: &ModelIdentityId,
    ) -> Result<Option<ModelIdentity>, VeyraError> {
        let conn = self.lock();
        load_identity(&conn, id)
    }

    /// Lists model identities ordered by creation time.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored rows are invalid.
    pub fn list_model_identities(&self) -> Result<Vec<ModelIdentity>, VeyraError> {
        let conn = self.lock();
        list_identities_sync(&conn)
    }

    /// Inserts or updates an assistant profile after validating its invariants and that
    /// bound installations exist with the matching role and verified state.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the profile is invalid or a bound
    /// installation is missing, has the wrong role, or is not verified.
    pub fn upsert_profile(&self, profile: &AssistantProfile) -> Result<(), VeyraError> {
        profile.validate()?;
        let bindings_json = serde_json::to_string(&profile.bindings)
            .map_err(|_| json_encode_failed("profile bindings"))?;
        let voice_input_json = serde_json::to_string(&profile.voice_input)
            .map_err(|_| json_encode_failed("profile voice input"))?;
        let voice_output_json = serde_json::to_string(&profile.voice_output)
            .map_err(|_| json_encode_failed("profile voice output"))?;
        let tool_policy_json = serde_json::to_string(&profile.tool_policy)
            .map_err(|_| json_encode_failed("profile tool policy"))?;
        let conn = self.lock();
        validate_profile_bindings(&conn, profile)?;
        conn.execute(
            "INSERT INTO assistant_profile (
                id, name, kind, system_instructions, bindings_json, voice_input_json,
                voice_output_json, tool_policy_json, memory_enabled, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                kind = excluded.kind,
                system_instructions = excluded.system_instructions,
                bindings_json = excluded.bindings_json,
                voice_input_json = excluded.voice_input_json,
                voice_output_json = excluded.voice_output_json,
                tool_policy_json = excluded.tool_policy_json,
                memory_enabled = excluded.memory_enabled,
                updated_at = excluded.updated_at",
            params![
                profile.id.as_str(),
                profile.name,
                profile_kind_str(profile.kind),
                profile.system_instructions.as_deref(),
                bindings_json,
                voice_input_json,
                voice_output_json,
                tool_policy_json,
                i64::from(profile.memory_enabled),
                profile.created_at.unix_millis(),
                profile.updated_at.unix_millis(),
            ],
        )
        .map_err(|error| map_sqlite(&error, "upsert profile"))?;
        Ok(())
    }

    /// Lists assistant profiles ordered by creation time.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored rows are invalid.
    pub fn list_profiles(&self) -> Result<Vec<AssistantProfile>, VeyraError> {
        let conn = self.lock();
        list_profiles_sync(&conn)
    }

    /// Lists finalized license acceptances ordered by acceptance time.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored rows are invalid.
    pub fn list_license_acceptances(&self) -> Result<Vec<ExportLicenseAcceptance>, VeyraError> {
        let conn = self.lock();
        license_acceptances_sync(&conn)
    }
}
