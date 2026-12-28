//! `RuntimeManager` delegation tests through the engine-facing `InferenceRuntime` port.
#![cfg(feature = "mock")]

use std::future::poll_fn;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use veyra_core::capabilities::{
    RuntimeCapabilities, RuntimeHealth, RuntimeKind, ToolCallingSupport,
};
use veyra_core::conversation::FinishReason;
use veyra_core::error::VeyraError;
use veyra_core::ids::ModelIdentityId;
use veyra_core::inference::{EmbedRequest, EmbedResponse, InferenceEvent, InferenceStream};
use veyra_core::model::ModelIdentity;
use veyra_core::ports::InferenceRuntime;
use veyra_inference::{
    ContractFixture, MALFORMED_TOOL_ARGUMENTS_MESSAGE, MockBackend, MockLoadBehavior, MockScript,
    RuntimeBackend, RuntimeManager, mock_descriptor,
};

fn standard_fixture() -> Result<ContractFixture, VeyraError> {
    ContractFixture::standard()
}

fn configured_backend(
    model: &ModelIdentity,
    capabilities: RuntimeCapabilities,
) -> Arc<MockBackend> {
    let backend = Arc::new(MockBackend::default());
    backend.set_capabilities(model.id.clone(), capabilities);
    backend
}

fn runtime(backend: Arc<MockBackend>) -> Arc<dyn InferenceRuntime> {
    Arc::new(RuntimeManager::new(backend))
}

async fn collect_events(stream: &mut InferenceStream) -> Vec<InferenceEvent> {
    let mut events = Vec::new();
    while let Some(event) = poll_fn(|context| stream.as_mut().poll_next(context)).await {
        events.push(event);
    }
    events
}

fn expect_generate_error<T>(
    result: Result<T, VeyraError>,
    context: &str,
) -> Result<VeyraError, VeyraError> {
    match result {
        Ok(_) => Err(VeyraError::Internal(format!(
            "{context}: expected generate to fail"
        ))),
        Err(error) => Ok(error),
    }
}

#[tokio::test]
async fn manager_delegates_descriptor_probe_and_capabilities() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let mut capabilities = RuntimeCapabilities::minimal(8192);
    capabilities.streaming = true;
    capabilities.tool_calling = ToolCallingSupport::Native { parallel: false };
    let backend = configured_backend(&fixture.model, capabilities.clone());
    backend.set_health(RuntimeHealth::healthy());
    let runtime = runtime(backend);

    assert_eq!(runtime.descriptor(), mock_descriptor());
    assert_eq!(runtime.descriptor().kind, RuntimeKind::Mock);
    assert_eq!(
        runtime.probe().await.expect("probe"),
        RuntimeHealth::healthy()
    );
    assert_eq!(
        runtime
            .capabilities(&fixture.model)
            .await
            .expect("capabilities"),
        capabilities
    );

    let mut unknown_model = fixture.model.clone();
    unknown_model.id =
        ModelIdentityId::parse(format!("mid_{}", "b".repeat(64))).expect("unknown model id");
    let error = runtime
        .capabilities(&unknown_model)
        .await
        .expect_err("unknown model must fail capability lookup");
    assert!(matches!(error, VeyraError::ModelNotFound(_)));
    assert_eq!(error.code(), "model_not_found");
    Ok(())
}

#[tokio::test]
async fn manager_delegates_load_unload_and_wraps_single_backend() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = configured_backend(&fixture.model, RuntimeCapabilities::minimal(4096));
    let manager = RuntimeManager::new(backend.clone());
    let backend_dyn: Arc<dyn RuntimeBackend> = backend.clone();
    assert!(Arc::ptr_eq(manager.backend(), &backend_dyn));
    let runtime: Arc<dyn InferenceRuntime> = Arc::new(manager);

    let handle = runtime
        .ensure_loaded(&fixture.installation)
        .await
        .expect("load");
    assert_eq!(handle.installation_id, fixture.installation.id);
    assert_eq!(handle.model_identity_id, fixture.model.id);
    assert_eq!(backend.loaded_handles(), vec![handle.clone()]);

    runtime.unload(&handle).await.expect("unload");
    assert_eq!(backend.loaded_handles(), Vec::new());
    let error = runtime.unload(&handle).await.expect_err("second unload");
    assert!(matches!(error, VeyraError::ModelNotFound(_)));

    let error = expect_generate_error(
        runtime
            .generate(&handle, fixture.request.clone(), CancellationToken::new())
            .await,
        "generate on unloaded handle",
    )?;
    assert!(matches!(error, VeyraError::ModelNotFound(_)));
    Ok(())
}

#[tokio::test]
async fn manager_delegates_generate_stream_and_request() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = configured_backend(&fixture.model, RuntimeCapabilities::minimal(4096));
    let runtime = runtime(backend.clone());
    let handle = runtime
        .ensure_loaded(&fixture.installation)
        .await
        .expect("load");

    let script = MockScript::new()
        .text_delta("Hello")
        .text_delta(", world")
        .usage(3, 2, 5)
        .finished(FinishReason::Stop);
    backend
        .enqueue_script(script.clone())
        .expect("enqueue script");

    let mut stream = runtime
        .generate(&handle, fixture.request.clone(), CancellationToken::new())
        .await
        .expect("generate");
    let events = collect_events(&mut stream).await;

    assert_eq!(events, script.into_events());
    assert_eq!(backend.last_request(), Some(fixture.request.clone()));
    assert_eq!(backend.generate_call_count(), 1);
    assert_eq!(backend.queued_script_count(), 0);
    Ok(())
}

#[tokio::test]
async fn manager_delegates_cancellation_and_preserves_script() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = configured_backend(&fixture.model, RuntimeCapabilities::minimal(4096));
    let runtime = runtime(backend.clone());
    let handle = runtime
        .ensure_loaded(&fixture.installation)
        .await
        .expect("load");

    backend
        .enqueue_script(
            MockScript::new()
                .text_delta("chunk-1")
                .finished(FinishReason::Stop),
        )
        .expect("enqueue script");

    let cancelled = CancellationToken::new();
    cancelled.cancel();
    let mut stream = runtime
        .generate(&handle, fixture.request.clone(), cancelled)
        .await
        .expect("pre-cancelled generate");
    assert_eq!(
        collect_events(&mut stream).await,
        vec![InferenceEvent::Finished {
            reason: FinishReason::Cancelled,
        }]
    );
    assert_eq!(backend.queued_script_count(), 1);

    let cancel = CancellationToken::new();
    let mut stream = runtime
        .generate(&handle, fixture.request.clone(), cancel.clone())
        .await
        .expect("generate");
    let first = poll_fn(|context| stream.as_mut().poll_next(context))
        .await
        .expect("first event");
    assert_eq!(
        first,
        InferenceEvent::TextDelta {
            text: "chunk-1".to_owned(),
        }
    );
    cancel.cancel();
    let terminal = poll_fn(|context| stream.as_mut().poll_next(context))
        .await
        .expect("cancellation terminal");
    assert_eq!(
        terminal,
        InferenceEvent::Finished {
            reason: FinishReason::Cancelled,
        }
    );
    assert!(
        poll_fn(|context| stream.as_mut().poll_next(context))
            .await
            .is_none()
    );
    Ok(())
}

#[tokio::test]
async fn manager_propagates_backend_errors_and_reports_missing_scripts() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = configured_backend(&fixture.model, RuntimeCapabilities::minimal(4096));
    let runtime = runtime(backend.clone());
    let handle = runtime
        .ensure_loaded(&fixture.installation)
        .await
        .expect("load");

    backend.set_probe_result(Err(VeyraError::RuntimeUnavailable("down".to_owned())));
    let error = runtime.probe().await.expect_err("probe failure");
    assert!(matches!(error, VeyraError::RuntimeUnavailable(_)));
    assert_eq!(error.code(), "runtime_unavailable");
    assert!(error.retryable());

    backend.set_generate_error(Some(VeyraError::Timeout("slow".to_owned())));
    let error = expect_generate_error(
        runtime
            .generate(&handle, fixture.request.clone(), CancellationToken::new())
            .await,
        "generate failure",
    )?;
    assert!(matches!(error, VeyraError::Timeout(_)));

    backend.set_generate_error(None);
    let error = expect_generate_error(
        runtime
            .generate(&handle, fixture.request.clone(), CancellationToken::new())
            .await,
        "no queued script",
    )?;
    assert!(matches!(error, VeyraError::Internal(_)));

    backend.set_load_behavior(MockLoadBehavior::Fail(VeyraError::ResourceExhausted(
        "model memory".to_owned(),
    )));
    let error = runtime
        .ensure_loaded(&fixture.installation)
        .await
        .expect_err("load failure");
    assert!(matches!(error, VeyraError::ResourceExhausted(_)));
    Ok(())
}

#[tokio::test]
async fn manager_surfaces_protocol_error_for_malformed_tool_arguments() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = configured_backend(&fixture.model, RuntimeCapabilities::minimal(4096));
    let runtime = runtime(backend.clone());
    let handle = runtime
        .ensure_loaded(&fixture.installation)
        .await
        .expect("load");

    backend
        .enqueue_script(
            MockScript::new()
                .text_delta("calling tool")
                .tool_call_completed(0, "call_bad", "time.now", "{\"tz\":")
                .finished(FinishReason::ToolCalls),
        )
        .expect("enqueue script");

    let mut stream = runtime
        .generate(&handle, fixture.request.clone(), CancellationToken::new())
        .await
        .expect("generate");
    let events = collect_events(&mut stream).await;

    assert_eq!(
        events,
        vec![
            InferenceEvent::TextDelta {
                text: "calling tool".to_owned(),
            },
            InferenceEvent::Error {
                error: VeyraError::Protocol(MALFORMED_TOOL_ARGUMENTS_MESSAGE.to_owned()),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn manager_delegates_count_tokens_and_embed() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = configured_backend(&fixture.model, RuntimeCapabilities::minimal(4096));
    let runtime = runtime(backend.clone());
    let handle = runtime
        .ensure_loaded(&fixture.installation)
        .await
        .expect("load");

    let counted = runtime
        .count_tokens(&handle, &fixture.request.messages, &fixture.request.tools)
        .await
        .expect("count_tokens");
    assert_eq!(counted, None);
    backend.set_count_tokens_result(Ok(Some(42)));
    let counted = runtime
        .count_tokens(&handle, &fixture.request.messages, &fixture.request.tools)
        .await
        .expect("count_tokens");
    assert_eq!(counted, Some(42));

    let embed_request = EmbedRequest {
        input: vec!["hello".to_owned()],
    };
    let error = runtime
        .embed(&handle, embed_request.clone())
        .await
        .expect_err("embeddings unsupported by default");
    assert!(matches!(error, VeyraError::Unsupported(_)));

    let response = EmbedResponse {
        vectors: vec![vec![0.5, 0.25]],
        usage: None,
    };
    backend.set_embed_result(Ok(response.clone()));
    assert_eq!(
        runtime.embed(&handle, embed_request).await.expect("embed"),
        response
    );
    Ok(())
}
