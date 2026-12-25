//! Selection session, install plan, estimate snapshot and hardware cache tests.

mod common;

use std::sync::Arc;

use veyra_core::error::VeyraError;
use veyra_core::ids::{InstallationId, SelectionSessionId};
use veyra_core::ports::SelectionService;
use veyra_core::selection::{Actor, FitClass, SelectionState};
use veyra_core::testing::{
    FakeResourceEstimator, InMemorySelectionService, fixture_candidate, fixture_hardware_profile,
    fixture_license_acceptance, fixture_runtime_capabilities, fixture_runtime_descriptor,
    fixture_selection_session_request, fixture_target,
};

#[tokio::test]
async fn selection_session_plan_estimate_and_hardware_cache_roundtrip() -> Result<(), VeyraError> {
    let (storage, clock, ids) = common::memory_storage()?;
    let hardware = fixture_hardware_profile(clock.as_ref(), ids.as_ref());
    let target = fixture_target(ids.as_ref(), &hardware);
    let estimator = Arc::new(FakeResourceEstimator::new(
        "est-test-v1",
        FitClass::Comfortable,
    ));
    let selection = Arc::new(InMemorySelectionService::new(
        clock.clone(),
        ids.clone(),
        estimator,
        hardware.clone(),
        fixture_runtime_capabilities(),
        fixture_runtime_descriptor(),
        "policy-v1",
    ));
    let session = selection
        .create_session(fixture_selection_session_request(target.clone()))
        .await?;
    selection.choose(&session.id, fixture_candidate()).await?;
    let preflight = selection.preflight(&session.id).await?;
    assert!(preflight.ok);
    let license = fixture_license_acceptance(common::now(&clock));
    let plan = selection
        .confirm(&session.id, Actor::LocalAdmin, Some(license))
        .await?;
    let final_session = selection.session(&session.id).await?;

    storage.upsert_selection_session(&final_session)?;
    assert_eq!(
        storage.get_selection_session(&final_session.id)?,
        Some(final_session.clone())
    );

    storage.save_install_plan(&plan)?;
    assert_eq!(storage.get_install_plan(&session.id)?, Some(plan.clone()));
    assert!(matches!(
        storage.save_install_plan(&plan),
        Err(VeyraError::Conflict(_))
    ));
    assert_eq!(storage.get_install_plan(&session.id)?, Some(plan.clone()));
    let confirmed = storage
        .get_selection_session(&session.id)?
        .ok_or_else(|| VeyraError::NotFound("selection_session".to_owned()))?;
    assert_eq!(confirmed.state, SelectionState::Confirmed);

    storage.save_estimate_snapshot(
        &plan.estimate_snapshot,
        &plan.estimate_inputs,
        None,
        Some(&session.id),
    )?;
    assert_eq!(
        storage.get_estimate_snapshot_for_session(&session.id)?,
        Some(plan.estimate_snapshot.clone())
    );
    let installation_id = InstallationId::new_v7(ids.as_ref());
    storage.save_estimate_snapshot(
        &plan.estimate_snapshot,
        &plan.estimate_inputs,
        Some(&installation_id),
        None,
    )?;
    assert_eq!(
        storage.get_estimate_snapshot_for_installation(&installation_id)?,
        Some(plan.estimate_snapshot.clone())
    );
    assert!(matches!(
        storage.save_estimate_snapshot(&plan.estimate_snapshot, &plan.estimate_inputs, None, None),
        Err(VeyraError::Validation(_))
    ));

    let mut missing_plan = plan.clone();
    missing_plan.selection_session_id = SelectionSessionId::new_v7(ids.as_ref());
    assert!(matches!(
        storage.save_install_plan(&missing_plan),
        Err(VeyraError::NotFound(_))
    ));
    let unknown_session = SelectionSessionId::new_v7(ids.as_ref());
    assert_eq!(storage.get_selection_session(&unknown_session)?, None);
    assert_eq!(storage.get_install_plan(&unknown_session)?, None);

    storage.save_hardware_profile(&target.target, &hardware)?;
    assert_eq!(
        storage.get_hardware_profile(&hardware.profile_snapshot_id)?,
        Some(hardware.clone())
    );
    let mut updated = hardware.clone();
    updated.fingerprint = "updated-fingerprint".to_owned();
    storage.save_hardware_profile(&target.target, &updated)?;
    assert_eq!(
        storage.get_hardware_profile(&hardware.profile_snapshot_id)?,
        Some(updated)
    );
    Ok(())
}
