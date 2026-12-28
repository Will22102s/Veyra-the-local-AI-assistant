//! Integration coverage from persisted storage installation to the inference port
//! (`SqliteStorage` -> core `ModelRegistry`/`Installation` -> `RuntimeManager` ->
//! testing-only `MockBackend`).

use std::sync::Arc;

use futures::StreamExt;
use tokio_util::sync::CancellationToken;
use veyra_core::capabilities::RuntimeCapabilities;
use veyra_core::conversation::FinishReason;
use veyra_core::error::VeyraError;
use veyra_core::ids::{InstallationId, RequestId};
use veyra_core::inference::{ChatMessage, InferenceRequest, SamplingParams, ToolChoice};
use veyra_core::ports::{Clock, InferenceRuntime, ModelRegistry};
use veyra_core::selection::{VerifiedArtifact, VerifiedRegistration};
use veyra_core::testing::{
    FakeClock, FakeIdGenerator, fixture_installation, fixture_license_acceptance,
    fixture_model_identity,
};
use veyra_inference::{MockBackend, MockScript, RuntimeManager, mock_descriptor};
use veyra_storage::SqliteStorage;

#[allow(clippy::expect_used)]
fn request() -> InferenceRequest {
    InferenceRequest {
        request_id: RequestId::parse("req_00000000-0000-7000-8000-000000000001")
            .expect("request id"),
        messages: vec![ChatMessage::user("hello from stored installation")],
        tools: Vec::new(),
        tool_choice: ToolChoice::Auto,
        response_format: None,
        sampling: SamplingParams::default(),
        context_window: None,
    }
}

#[tokio::test]
async fn stored_installation_loads_generates_and_unloads_through_runtime_manager()
-> Result<(), VeyraError> {
    let clock = Arc::new(FakeClock::new(
        std::time::UNIX_EPOCH + std::time::Duration::from_hours(490_896),
    ));
    let ids = Arc::new(FakeIdGenerator::new("hosttest"));
    let storage = SqliteStorage::open_in_memory(clock.clone(), ids.clone())?;
    let now = Clock::now(clock.as_ref());

    let identity = fixture_model_identity(now);
    let installation = fixture_installation(
        InstallationId::new_v7(ids.as_ref()),
        identity.id.clone(),
        now,
    );
    let verified_artifact = VerifiedArtifact {
        path: identity.artifact_path.clone(),
        size_bytes: identity.artifact_size_bytes,
        sha256: identity.artifact_sha256.clone(),
        hash_source: identity.hash_source,
    };
    let registration = VerifiedRegistration {
        identity: identity.clone(),
        installation: installation.clone(),
        license_acceptance: Some(fixture_license_acceptance(now)),
        verified_artifact,
    };
    let registered = storage.register(registration).await?;
    assert_eq!(registered, installation);

    let persisted = storage
        .get_installation(&installation.id)
        .await?
        .expect("persisted installation");
    assert_eq!(persisted, installation);

    let backend = Arc::new(MockBackend::new(mock_descriptor()));
    let capabilities = RuntimeCapabilities::minimal(8192);
    backend.set_capabilities(identity.id.clone(), capabilities.clone());
    let script = MockScript::new()
        .text_delta("Hello")
        .text_delta(", stored model")
        .usage(4, 3, 7)
        .finished(FinishReason::Stop);
    backend.enqueue_script(script.clone())?;

    let runtime: Arc<dyn InferenceRuntime> = Arc::new(RuntimeManager::new(backend.clone()));
    assert_eq!(runtime.descriptor(), mock_descriptor());
    assert!(runtime.probe().await?.healthy);
    assert_eq!(runtime.capabilities(&identity).await?, capabilities);

    let handle = runtime.ensure_loaded(&persisted).await?;
    assert_eq!(handle.installation_id, persisted.id);
    assert_eq!(handle.model_identity_id, identity.id);
    assert_eq!(backend.loaded_handles(), vec![handle.clone()]);

    let expected_request = request();
    let mut stream = runtime
        .generate(&handle, expected_request.clone(), CancellationToken::new())
        .await?;
    let mut events = Vec::new();
    while let Some(event) = stream.next().await {
        events.push(event);
    }
    assert_eq!(events, script.events().to_vec());
    assert_eq!(backend.last_request(), Some(expected_request));
    assert_eq!(backend.generate_call_count(), 1);
    assert_eq!(backend.queued_script_count(), 0);

    runtime.unload(&handle).await?;
    assert_eq!(backend.loaded_handles(), Vec::new());
    assert!(matches!(
        runtime
            .generate(&handle, request(), CancellationToken::new())
            .await,
        Err(VeyraError::ModelNotFound(_))
    ));
    assert_eq!(
        storage.get_installation(&installation.id).await?,
        Some(installation)
    );
    Ok(())
}
