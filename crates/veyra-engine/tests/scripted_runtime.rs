//! Engine-level port tests using the core `ScriptedInferenceRuntime` fake.
//!
//! `veyra-engine` may depend only on `veyra-core`; these tests prove that M5 engine
//! tests can exercise streaming, cancellation, tool calls and mapped stream errors
//! through the `InferenceRuntime` port without depending on `veyra-inference` or
//! `MockBackend`.

use std::sync::Arc;

use futures::StreamExt;
use futures::executor::block_on;
use tokio_util::sync::CancellationToken;
use veyra_core::capabilities::RuntimeKind;
use veyra_core::conversation::FinishReason;
use veyra_core::error::VeyraError;
use veyra_core::ids::{InstallationId, RequestId};
use veyra_core::inference::{
    ChatMessage, InferenceEvent, InferenceRequest, SamplingParams, ToolChoice,
};
use veyra_core::ports::InferenceRuntime;
use veyra_core::testing::{
    FakeIdGenerator, ScriptedInferenceRuntime, fixture_installation, fixture_model_identity,
    fixture_runtime_descriptor,
};
use veyra_core::time::Timestamp;

#[allow(clippy::expect_used)]
fn request() -> InferenceRequest {
    InferenceRequest {
        request_id: RequestId::parse("req_00000000-0000-7000-8000-000000000001")
            .expect("request id"),
        messages: vec![ChatMessage::user("engine port test")],
        tools: Vec::new(),
        tool_choice: ToolChoice::Auto,
        response_format: None,
        sampling: SamplingParams::default(),
        context_window: None,
    }
}

async fn loaded_runtime() -> Result<
    (
        Arc<dyn InferenceRuntime>,
        ScriptedInferenceRuntime,
        veyra_core::capabilities::ModelHandle,
    ),
    VeyraError,
> {
    let runtime = ScriptedInferenceRuntime::new(fixture_runtime_descriptor());
    let now = Timestamp::from_unix_millis(1_000);
    let identity = fixture_model_identity(now);
    let installation = fixture_installation(
        InstallationId::new_v7(&FakeIdGenerator::new("inst")),
        identity.id,
        now,
    );
    let handle = runtime.ensure_loaded(&installation).await?;
    Ok((Arc::new(runtime.clone()), runtime, handle))
}

#[test]
fn engine_port_consumes_scripted_stream_and_tool_call_scenario() -> Result<(), VeyraError> {
    block_on(async {
        let (port, runtime, handle) = loaded_runtime().await?;
        assert_eq!(port.descriptor().kind, RuntimeKind::Mock);
        runtime.enqueue_events(vec![
            InferenceEvent::ToolCallDelta {
                index: 0,
                id: Some("call_1".to_owned()),
                name: Some("time.now".to_owned()),
                arguments_delta: "{\"tz\":\"UTC\"}".to_owned(),
            },
            InferenceEvent::ToolCallCompleted {
                index: 0,
                id: "call_1".to_owned(),
                name: "time.now".to_owned(),
                arguments_json: "{\"tz\":\"UTC\"}".to_owned(),
            },
            InferenceEvent::Usage {
                prompt_tokens: 4,
                completion_tokens: 2,
                total_tokens: 6,
            },
            InferenceEvent::Finished {
                reason: FinishReason::ToolCalls,
            },
        ])?;
        let stream = port
            .generate(&handle, request(), CancellationToken::new())
            .await?;
        let events: Vec<InferenceEvent> = stream.collect().await;
        assert_eq!(
            events,
            vec![
                InferenceEvent::ToolCallDelta {
                    index: 0,
                    id: Some("call_1".to_owned()),
                    name: Some("time.now".to_owned()),
                    arguments_delta: "{\"tz\":\"UTC\"}".to_owned(),
                },
                InferenceEvent::ToolCallCompleted {
                    index: 0,
                    id: "call_1".to_owned(),
                    name: "time.now".to_owned(),
                    arguments_json: "{\"tz\":\"UTC\"}".to_owned(),
                },
                InferenceEvent::Usage {
                    prompt_tokens: 4,
                    completion_tokens: 2,
                    total_tokens: 6,
                },
                InferenceEvent::Finished {
                    reason: FinishReason::ToolCalls,
                },
            ]
        );
        assert_eq!(runtime.generate_call_count(), 1);
        assert_eq!(runtime.last_request(), Some(request()));
        port.unload(&handle).await?;
        Ok(())
    })
}

#[test]
fn engine_port_cancels_streams_and_sees_mapped_errors() -> Result<(), VeyraError> {
    block_on(async {
        let (port, runtime, handle) = loaded_runtime().await?;
        runtime.enqueue_events(vec![
            InferenceEvent::TextDelta {
                text: "first".to_owned(),
            },
            InferenceEvent::TextDelta {
                text: "buffered".to_owned(),
            },
            InferenceEvent::Finished {
                reason: FinishReason::Stop,
            },
        ])?;
        let cancel = CancellationToken::new();
        let mut stream = port.generate(&handle, request(), cancel.clone()).await?;
        assert_eq!(
            stream.next().await,
            Some(InferenceEvent::TextDelta {
                text: "first".to_owned(),
            })
        );
        cancel.cancel();
        assert_eq!(
            stream.next().await,
            Some(InferenceEvent::Finished {
                reason: FinishReason::Cancelled,
            })
        );
        assert_eq!(stream.next().await, None);

        runtime.enqueue_error(VeyraError::RuntimeUnavailable("engine offline".to_owned()))?;
        let stream = port
            .generate(&handle, request(), CancellationToken::new())
            .await?;
        let events: Vec<InferenceEvent> = stream.collect().await;
        match events.as_slice() {
            [InferenceEvent::Error { error }] => {
                assert_eq!(error.code(), "runtime_unavailable");
                assert!(error.retryable());
            }
            other => panic!("unexpected events: {other:?}"),
        }
        Ok(())
    })
}
