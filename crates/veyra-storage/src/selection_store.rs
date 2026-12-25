//! Persistence for model selection sessions, confirmed install plans, estimate snapshots,
//! hardware profile cache and metadata cache (`M1-04`).
//!
//! These are storage primitives only: selection state-machine logic, preflight, download
//! and verification pipelines remain Wave 1B/M3+ work.

use rusqlite::{OptionalExtension, Row, TransactionBehavior, params};
use serde_json::Value;
use veyra_core::error::VeyraError;
use veyra_core::ids::{
    DeviceId, HostId, InstallationId, ProfileId, ProfileSnapshotId, SelectionSessionId,
};
use veyra_core::model::ModelRole;
use veyra_core::selection::{
    CandidateRef, EstimateInputsSnapshot, HardwareProfile, InstallPlan, InstallPreflight,
    Recommendation, ResourceEstimate, SelectionMode, SelectionSession, SelectionState,
    TargetDeviceId, TargetDeviceRef,
};

use crate::error::{invalid_stored_row, map_sqlite};
use crate::json;
use crate::row;
use crate::storage::SqliteStorage;

const MAX_METADATA_JSON_BYTES: usize = 256 * 1024;

fn role_str(role: ModelRole) -> &'static str {
    role.as_str()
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

fn mode_str(mode: SelectionMode) -> &'static str {
    match mode {
        SelectionMode::HardwareRecommended => "hardware_recommended",
        SelectionMode::ManualSearch => "manual_search",
        SelectionMode::LocalImport => "local_import",
    }
}

fn parse_mode(value: &str) -> Result<SelectionMode, VeyraError> {
    match value {
        "hardware_recommended" => Ok(SelectionMode::HardwareRecommended),
        "manual_search" => Ok(SelectionMode::ManualSearch),
        "local_import" => Ok(SelectionMode::LocalImport),
        _ => Err(invalid_stored_row()),
    }
}

fn state_str(state: SelectionState) -> &'static str {
    match state {
        SelectionState::Draft => "draft",
        SelectionState::CandidatesReady => "candidates_ready",
        SelectionState::CandidateChosen => "candidate_chosen",
        SelectionState::PreflightPassed => "preflight_passed",
        SelectionState::Confirmed => "confirmed",
        SelectionState::Downloading => "downloading",
        SelectionState::Verifying => "verifying",
        SelectionState::Installed => "installed",
        SelectionState::Cancelled => "cancelled",
        SelectionState::Failed => "failed",
    }
}

fn parse_state(value: &str) -> Result<SelectionState, VeyraError> {
    match value {
        "draft" => Ok(SelectionState::Draft),
        "candidates_ready" => Ok(SelectionState::CandidatesReady),
        "candidate_chosen" => Ok(SelectionState::CandidateChosen),
        "preflight_passed" => Ok(SelectionState::PreflightPassed),
        "confirmed" => Ok(SelectionState::Confirmed),
        "downloading" => Ok(SelectionState::Downloading),
        "verifying" => Ok(SelectionState::Verifying),
        "installed" => Ok(SelectionState::Installed),
        "cancelled" => Ok(SelectionState::Cancelled),
        "failed" => Ok(SelectionState::Failed),
        _ => Err(invalid_stored_row()),
    }
}

fn target_device_parts(target: &TargetDeviceId) -> (String, String) {
    match target {
        TargetDeviceId::Host(id) => ("host".to_owned(), id.as_str().to_owned()),
        TargetDeviceId::Device(id) => ("device".to_owned(), id.as_str().to_owned()),
    }
}

fn parse_target_device(kind: &str, id: &str) -> Result<TargetDeviceId, VeyraError> {
    match kind {
        "host" => Ok(TargetDeviceId::Host(
            HostId::parse(id).map_err(|_| invalid_stored_row())?,
        )),
        "device" => Ok(TargetDeviceId::Device(
            DeviceId::parse(id).map_err(|_| invalid_stored_row())?,
        )),
        _ => Err(invalid_stored_row()),
    }
}

fn target_device_id_string(target: &TargetDeviceId) -> String {
    match target {
        TargetDeviceId::Host(id) => id.as_str().to_owned(),
        TargetDeviceId::Device(id) => id.as_str().to_owned(),
    }
}

fn selection_session_from_row(row: &Row<'_>) -> Result<SelectionSession, VeyraError> {
    let target = TargetDeviceRef {
        target: parse_target_device(&row::string(row, 1)?, &row::string(row, 2)?)?,
        hardware_profile_id: row::parse_stored::<ProfileSnapshotId>(&row::string(row, 3)?)?,
        hardware_fingerprint: row::string(row, 4)?,
    };
    let candidates: Vec<Recommendation> =
        json::decode(&row::string(row, 9)?, "selection candidates")?;
    Ok(SelectionSession {
        id: row::id::<SelectionSessionId>(row, 0)?,
        target,
        profile_id: row::optional_id::<ProfileId>(row, 5)?,
        role: parse_role(&row::string(row, 6)?)?,
        mode: parse_mode(&row::string(row, 7)?)?,
        state: parse_state(&row::string(row, 8)?)?,
        candidates,
        chosen: json::decode_optional::<CandidateRef>(
            row::optional_string(row, 10)?,
            "selection chosen",
        )?,
        estimate: json::decode_optional::<ResourceEstimate>(
            row::optional_string(row, 11)?,
            "selection estimate",
        )?,
        estimate_inputs: json::decode_optional::<EstimateInputsSnapshot>(
            row::optional_string(row, 12)?,
            "selection estimate inputs",
        )?,
        preflight: json::decode_optional::<InstallPreflight>(
            row::optional_string(row, 13)?,
            "selection preflight",
        )?,
        created_at: row::timestamp(row, 14)?,
        updated_at: row::timestamp(row, 15)?,
        expires_at: row::timestamp(row, 16)?,
    })
}

fn validate_cache_part(value: &str, max: usize, what: &'static str) -> Result<(), VeyraError> {
    if value.is_empty() || value.len() > max || value.chars().any(char::is_control) {
        return Err(VeyraError::Validation(format!("{what} is invalid")));
    }
    Ok(())
}

impl SqliteStorage {
    /// Inserts or updates a selection session snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid identifiers or serialization bounds.
    pub fn upsert_selection_session(&self, session: &SelectionSession) -> Result<(), VeyraError> {
        let (target_kind, target_id) = target_device_parts(&session.target.target);
        let candidates_json = json::encode(&session.candidates, "selection candidates")?;
        let chosen_json = json::encode_optional(session.chosen.as_ref(), "selection chosen")?;
        let estimate_json = json::encode_optional(session.estimate.as_ref(), "selection estimate")?;
        let estimate_inputs_json = json::encode_optional(
            session.estimate_inputs.as_ref(),
            "selection estimate inputs",
        )?;
        let preflight_json =
            json::encode_optional(session.preflight.as_ref(), "selection preflight")?;
        let conn = self.lock();
        conn.execute(
            "INSERT INTO selection_session (
                id, target_device_kind, target_device_id, target_hardware_profile_id,
                target_hardware_fingerprint, profile_id, role, mode, state,
                candidates_json, chosen_json, estimate_json, estimate_inputs_json,
                preflight_json, created_at, updated_at, expires_at
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17
            )
            ON CONFLICT(id) DO UPDATE SET
                target_device_kind = excluded.target_device_kind,
                target_device_id = excluded.target_device_id,
                target_hardware_profile_id = excluded.target_hardware_profile_id,
                target_hardware_fingerprint = excluded.target_hardware_fingerprint,
                profile_id = excluded.profile_id,
                role = excluded.role,
                mode = excluded.mode,
                state = excluded.state,
                candidates_json = excluded.candidates_json,
                chosen_json = excluded.chosen_json,
                estimate_json = excluded.estimate_json,
                estimate_inputs_json = excluded.estimate_inputs_json,
                preflight_json = excluded.preflight_json,
                updated_at = excluded.updated_at,
                expires_at = excluded.expires_at",
            params![
                session.id.as_str(),
                target_kind,
                target_id,
                session.target.hardware_profile_id.as_str(),
                session.target.hardware_fingerprint,
                session.profile_id.as_ref().map(ProfileId::as_str),
                role_str(session.role),
                mode_str(session.mode),
                state_str(session.state),
                candidates_json,
                chosen_json,
                estimate_json,
                estimate_inputs_json,
                preflight_json,
                session.created_at.unix_millis(),
                session.updated_at.unix_millis(),
                session.expires_at.unix_millis(),
            ],
        )
        .map_err(|error| map_sqlite(&error, "upsert selection session"))?;
        Ok(())
    }

    /// Fetches a selection session snapshot by id.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the stored row is invalid.
    pub fn get_selection_session(
        &self,
        id: &SelectionSessionId,
    ) -> Result<Option<SelectionSession>, VeyraError> {
        let conn = self.lock();
        let mut statement = conn
            .prepare(
                "SELECT id, target_device_kind, target_device_id, target_hardware_profile_id, \
                 target_hardware_fingerprint, profile_id, role, mode, state, candidates_json, \
                 chosen_json, estimate_json, estimate_inputs_json, preflight_json, \
                 created_at, updated_at, expires_at \
                 FROM selection_session WHERE id = ?1",
            )
            .map_err(|error| map_sqlite(&error, "get selection session"))?;
        let mut rows = statement
            .query(params![id.as_str()])
            .map_err(|error| map_sqlite(&error, "get selection session"))?;
        match rows
            .next()
            .map_err(|error| map_sqlite(&error, "get selection session"))?
        {
            Some(row) => Ok(Some(selection_session_from_row(row)?)),
            None => Ok(None),
        }
    }

    /// Persists a confirmed install plan onto its selection session and marks the session
    /// `confirmed`. A session's confirmed plan is write-once and cannot be overwritten.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::NotFound`] when the referenced selection session is missing or
    /// [`VeyraError::Conflict`] when the session already has a confirmed plan.
    pub fn save_install_plan(&self, plan: &InstallPlan) -> Result<(), VeyraError> {
        let plan_json = json::encode(plan, "install plan")?;
        let mut conn = self.lock();
        let transaction = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| map_sqlite(&error, "begin install plan save"))?;
        let changed = transaction
            .execute(
                "UPDATE selection_session SET install_plan_json = ?1, state = 'confirmed', \
                 updated_at = ?2 WHERE id = ?3 AND install_plan_json IS NULL",
                params![
                    plan_json,
                    self.clock.now().unix_millis(),
                    plan.selection_session_id.as_str(),
                ],
            )
            .map_err(|error| map_sqlite(&error, "save install plan"))?;
        if changed == 0 {
            let exists: Option<i64> = transaction
                .query_row(
                    "SELECT 1 FROM selection_session WHERE id = ?1",
                    params![plan.selection_session_id.as_str()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| map_sqlite(&error, "check selection session"))?;
            if exists.is_some() {
                return Err(VeyraError::Conflict(
                    "selection session already has a confirmed install plan".to_owned(),
                ));
            }
            return Err(VeyraError::NotFound("selection_session".to_owned()));
        }
        transaction
            .commit()
            .map_err(|error| map_sqlite(&error, "commit install plan"))?;
        Ok(())
    }

    /// Loads the persisted install plan for a selection session, if any.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the stored plan JSON is invalid.
    pub fn get_install_plan(
        &self,
        session_id: &SelectionSessionId,
    ) -> Result<Option<InstallPlan>, VeyraError> {
        let conn = self.lock();
        let value: Option<String> = conn
            .query_row(
                "SELECT install_plan_json FROM selection_session WHERE id = ?1",
                params![session_id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "get install plan"))?;
        json::decode_optional(value, "install plan")
    }

    /// Saves an estimate snapshot for an installation and/or selection session.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when neither owner is provided.
    pub fn save_estimate_snapshot(
        &self,
        estimate: &ResourceEstimate,
        inputs: &EstimateInputsSnapshot,
        installation_id: Option<&InstallationId>,
        selection_session_id: Option<&SelectionSessionId>,
    ) -> Result<(), VeyraError> {
        if installation_id.is_none() && selection_session_id.is_none() {
            return Err(VeyraError::Validation(
                "estimate snapshot requires an installation or selection session".to_owned(),
            ));
        }
        let estimate_json = json::encode(estimate, "estimate snapshot")?;
        let inputs_json = json::encode(inputs, "estimate inputs snapshot")?;
        let assumptions_json = json::encode(&estimate.assumptions, "estimate assumptions")?;
        let id = self.new_uuid();
        let conn = self.lock();
        conn.execute(
            "INSERT INTO installation_estimate_snapshot (
                id, installation_id, selection_session_id, estimator_version,
                policy_version, estimate_json, estimate_inputs_json, assumptions_json,
                created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                installation_id.map(InstallationId::as_str),
                selection_session_id.map(SelectionSessionId::as_str),
                estimate.estimator_version,
                estimate.policy_version,
                estimate_json,
                inputs_json,
                assumptions_json,
                self.clock.now().unix_millis(),
            ],
        )
        .map_err(|error| map_sqlite(&error, "save estimate snapshot"))?;
        Ok(())
    }

    /// Loads the latest estimate snapshot recorded for a selection session.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored JSON is invalid.
    pub fn get_estimate_snapshot_for_session(
        &self,
        session_id: &SelectionSessionId,
    ) -> Result<Option<ResourceEstimate>, VeyraError> {
        let conn = self.lock();
        let value: Option<String> = conn
            .query_row(
                "SELECT estimate_json FROM installation_estimate_snapshot \
                 WHERE selection_session_id = ?1 ORDER BY created_at DESC, id DESC LIMIT 1",
                params![session_id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "get estimate snapshot"))?;
        json::decode_optional(value, "estimate snapshot")
    }

    /// Loads the latest estimate snapshot recorded for an installation.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored JSON is invalid.
    pub fn get_estimate_snapshot_for_installation(
        &self,
        installation_id: &InstallationId,
    ) -> Result<Option<ResourceEstimate>, VeyraError> {
        let conn = self.lock();
        let value: Option<String> = conn
            .query_row(
                "SELECT estimate_json FROM installation_estimate_snapshot \
                 WHERE installation_id = ?1 ORDER BY created_at DESC, id DESC LIMIT 1",
                params![installation_id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "get estimate snapshot"))?;
        json::decode_optional(value, "estimate snapshot")
    }

    /// Saves a hardware profile snapshot for a target device.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Internal`] when serialization fails.
    pub fn save_hardware_profile(
        &self,
        target: &TargetDeviceId,
        profile: &HardwareProfile,
    ) -> Result<(), VeyraError> {
        let profile_json = json::encode(profile, "hardware profile")?;
        let conn = self.lock();
        conn.execute(
            "INSERT INTO hardware_profile_cache (
                id, target_device_id, profile_version, profile_json, captured_at, fingerprint
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(id) DO UPDATE SET
                target_device_id = excluded.target_device_id,
                profile_version = excluded.profile_version,
                profile_json = excluded.profile_json,
                captured_at = excluded.captured_at,
                fingerprint = excluded.fingerprint",
            params![
                profile.profile_snapshot_id.as_str(),
                target_device_id_string(target),
                i64::from(profile.profile_version),
                profile_json,
                profile.captured_at.unix_millis(),
                profile.fingerprint,
            ],
        )
        .map_err(|error| map_sqlite(&error, "save hardware profile"))?;
        Ok(())
    }

    /// Loads a cached hardware profile snapshot by id.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored JSON is invalid.
    pub fn get_hardware_profile(
        &self,
        id: &ProfileSnapshotId,
    ) -> Result<Option<HardwareProfile>, VeyraError> {
        let conn = self.lock();
        let value: Option<String> = conn
            .query_row(
                "SELECT profile_json FROM hardware_profile_cache WHERE id = ?1",
                params![id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "get hardware profile"))?;
        json::decode_optional(value, "hardware profile")
    }

    /// Stores (or replaces) a cached model-repository metadata entry.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid keys or oversized metadata.
    pub fn put_metadata_cache(
        &self,
        source: &str,
        repo_id: &str,
        revision: &str,
        metadata: &Value,
        fetched_at: veyra_core::time::Timestamp,
        expires_at: veyra_core::time::Timestamp,
    ) -> Result<(), VeyraError> {
        validate_cache_part(source, 64, "metadata cache source")?;
        validate_cache_part(repo_id, 256, "metadata cache repository")?;
        validate_cache_part(revision, 64, "metadata cache revision")?;
        let metadata_json = json::encode(metadata, "metadata cache")?;
        if metadata_json.len() > MAX_METADATA_JSON_BYTES {
            return Err(VeyraError::Validation(
                "metadata cache entry exceeds maximum size".to_owned(),
            ));
        }
        let conn = self.lock();
        conn.execute(
            "INSERT INTO metadata_cache (source, repo_id, revision, metadata_json, fetched_at, expires_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
             ON CONFLICT(source, repo_id, revision) DO UPDATE SET \
                metadata_json = excluded.metadata_json, \
                fetched_at = excluded.fetched_at, \
                expires_at = excluded.expires_at",
            params![
                source,
                repo_id,
                revision,
                metadata_json,
                fetched_at.unix_millis(),
                expires_at.unix_millis(),
            ],
        )
        .map_err(|error| map_sqlite(&error, "put metadata cache"))?;
        Ok(())
    }

    /// Loads a non-expired cached metadata entry.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when stored JSON is invalid.
    pub fn get_metadata_cache(
        &self,
        source: &str,
        repo_id: &str,
        revision: &str,
        now: veyra_core::time::Timestamp,
    ) -> Result<Option<Value>, VeyraError> {
        let conn = self.lock();
        let row_value: Option<(String, i64)> = conn
            .query_row(
                "SELECT metadata_json, expires_at FROM metadata_cache \
                 WHERE source = ?1 AND repo_id = ?2 AND revision = ?3",
                params![source, repo_id, revision],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|error| map_sqlite(&error, "get metadata cache"))?;
        let Some((metadata_json, expires_at)) = row_value else {
            return Ok(None);
        };
        if expires_at <= now.unix_millis() {
            return Ok(None);
        }
        Ok(Some(json::decode(&metadata_json, "metadata cache")?))
    }

    /// Deletes expired metadata cache entries and returns the deleted count.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Storage`] when the delete fails.
    pub fn purge_expired_metadata(
        &self,
        now: veyra_core::time::Timestamp,
    ) -> Result<usize, VeyraError> {
        let conn = self.lock();
        conn.execute(
            "DELETE FROM metadata_cache WHERE expires_at <= ?1",
            params![now.unix_millis()],
        )
        .map_err(|error| map_sqlite(&error, "purge metadata cache"))
    }
}
