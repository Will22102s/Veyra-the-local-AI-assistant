//! Testing-only `MockBackend` integrity and behavior tests.
#![cfg(feature = "mock")]

use std::collections::VecDeque;
use std::future::poll_fn;

use tokio_util::sync::CancellationToken;
use veyra_core::capabilities::{ModelHandle, RuntimeCapabilities, RuntimeHealth, RuntimeKind};
use veyra_core::conversation::FinishReason;
use veyra_core::error::VeyraError;
use veyra_core::ids::{ModelHandleId, ModelIdentityId};
use veyra_core::inference::{EmbedRequest, EmbedResponse, InferenceEvent, InferenceStream};
use veyra_inference::{
    ContractErrorTarget, ContractFixture, ContractHooks, MockBackend, MockLoadBehavior, MockScript,
    RuntimeBackend, mock_descriptor, validate_script,
};

fn standard_fixture() -> Result<ContractFixture, VeyraError> {
    ContractFixture::standard()
}

fn model_handle(fixture: &ContractFixture, suffix: &str) -> Result<ModelHandle, VeyraError> {
    Ok(ModelHandle {
        id: ModelHandleId::parse(format!("mh_00000000-0000-7000-8000-{suffix:0>12}"))?,
        installation_id: fixture.installation.id.clone(),
        model_identity_id: fixture.model.id.clone(),
    })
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

async fn collect_events(stream: &mut InferenceStream) -> Vec<InferenceEvent> {
    let mut events = Vec::new();
    while let Some(event) = poll_fn(|context| stream.as_mut().poll_next(context)).await {
        events.push(event);
    }
    events
}

#[test]
fn descriptor_marks_mock_as_testing_runtime() {
    let descriptor = mock_descriptor();
    assert_eq!(descriptor.id, "mock");
    assert_eq!(descriptor.kind, RuntimeKind::Mock);
    assert_eq!(MockBackend::default().descriptor(), descriptor);
}

#[tokio::test]
async fn mock_does_not_fabricate_capabilities() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = MockBackend::default();
    let error = backend
        .capabilities(&fixture.model)
        .await
        .expect_err("unconfigured capabilities must fail");
    assert!(matches!(error, VeyraError::ModelNotFound(_)));

    let configured = RuntimeCapabilities::minimal(2048);
    backend.set_capabilities(fixture.model.id.clone(), configured.clone());
    assert_eq!(
        backend
            .capabilities(&fixture.model)
            .await
            .expect("configured capabilities"),
        configured
    );

    let mut unknown = fixture.model.clone();
    unknown.id = ModelIdentityId::parse(format!("mid_{}", "c".repeat(64))).expect("unknown id");
    let error = backend
        .capabilities(&unknown)
        .await
        .expect_err("unknown model capabilities must fail");
    assert!(matches!(error, VeyraError::ModelNotFound(_)));
    Ok(())
}

#[tokio::test]
async fn mock_count_tokens_and_embed_defaults_are_honest() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = MockBackend::default();
    let handle = backend.load(&fixture.installation).await.expect("load");

    let counted = backend
        .count_tokens(&handle, &fixture.request.messages, &fixture.request.tools)
        .await
        .expect("count_tokens default");
    assert_eq!(counted, None);
    let error = backend
        .embed(
            &handle,
            EmbedRequest {
                input: vec!["x".to_owned()],
            },
        )
        .await
        .expect_err("embed default");
    assert!(matches!(error, VeyraError::Unsupported(_)));

    backend.set_count_tokens_result(Ok(Some(7)));
    let counted = backend
        .count_tokens(&handle, &fixture.request.messages, &fixture.request.tools)
        .await
        .expect("configured count_tokens");
    assert_eq!(counted, Some(7));

    let unknown = model_handle(&fixture, "aa")?;
    let error = backend
        .count_tokens(&unknown, &fixture.request.messages, &fixture.request.tools)
        .await
        .expect_err("unknown handle count");
    assert!(matches!(error, VeyraError::ModelNotFound(_)));
    let error = backend
        .embed(&unknown, EmbedRequest { input: vec![] })
        .await
        .expect_err("unknown handle embed");
    assert!(matches!(error, VeyraError::ModelNotFound(_)));
    Ok(())
}

#[test]
fn script_validation_enforces_single_terminal_event() {
    let valid = MockScript::new()
        .text_delta("x")
        .finished(FinishReason::Stop)
        .into_events();
    assert!(validate_script(&valid).is_ok());

    let invalid_cases = vec![
        vec![],
        vec![InferenceEvent::TextDelta {
            text: "x".to_owned(),
        }],
        vec![
            InferenceEvent::Finished {
                reason: FinishReason::Stop,
            },
            InferenceEvent::Finished {
                reason: FinishReason::Stop,
            },
        ],
        vec![
            InferenceEvent::Finished {
                reason: FinishReason::Stop,
            },
            InferenceEvent::TextDelta {
                text: "x".to_owned(),
            },
        ],
    ];
    for events in invalid_cases {
        let error = validate_script(&events).expect_err("invalid script must be rejected");
        assert!(matches!(error, VeyraError::Validation(_)));
    }

    let backend = MockBackend::default();
    let error = backend
        .enqueue_events(vec![InferenceEvent::TextDelta {
            text: "x".to_owned(),
        }])
        .expect_err("invalid script must not enqueue");
    assert!(matches!(error, VeyraError::Validation(_)));
    assert_eq!(backend.queued_script_count(), 0);
}

#[tokio::test]
async fn load_handles_are_deterministic_unique_and_bound_to_installation() -> Result<(), VeyraError>
{
    let fixture = standard_fixture()?;
    let backend = MockBackend::default();
    let first = backend
        .load(&fixture.installation)
        .await
        .expect("first load");
    let second = backend
        .load(&fixture.installation)
        .await
        .expect("second load");
    assert_eq!(first.id.as_str(), "mh_00000000-0000-7000-8000-000000000001");
    assert_eq!(
        second.id.as_str(),
        "mh_00000000-0000-7000-8000-000000000002"
    );
    assert_eq!(first.installation_id, fixture.installation.id);
    assert_eq!(first.model_identity_id, fixture.model.id);
    assert_eq!(
        backend.loaded_handles(),
        vec![first.clone(), second.clone()]
    );

    backend.unload(&first).await.expect("unload first");
    assert_eq!(backend.loaded_handles(), vec![second]);
    let error = backend
        .unload(&first)
        .await
        .expect_err("unload first a second time");
    assert!(matches!(error, VeyraError::ModelNotFound(_)));

    backend.set_load_behavior(MockLoadBehavior::Fail(VeyraError::ResourceExhausted(
        "no memory".to_owned(),
    )));
    let error = backend
        .load(&fixture.installation)
        .await
        .expect_err("configured load failure");
    assert!(matches!(error, VeyraError::ResourceExhausted(_)));

    let fixed = model_handle(&fixture, "ff")?;
    backend.set_load_behavior(MockLoadBehavior::Fixed(fixed.clone()));
    assert_eq!(
        backend
            .load(&fixture.installation)
            .await
            .expect("fixed load"),
        fixed
    );

    let sequence_handle = model_handle(&fixture, "ee")?;
    let mut sequence = VecDeque::new();
    sequence.push_back(Ok(sequence_handle.clone()));
    backend.set_load_behavior(MockLoadBehavior::Sequence(sequence));
    assert_eq!(
        backend
            .load(&fixture.installation)
            .await
            .expect("sequence load"),
        sequence_handle
    );
    let fallback = backend
        .load(&fixture.installation)
        .await
        .expect("fallback load");
    assert_eq!(
        fallback.id.as_str(),
        "mh_00000000-0000-7000-8000-000000000003"
    );
    Ok(())
}

#[tokio::test]
async fn generate_consumes_queued_scripts_and_validates_handles() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = MockBackend::default();
    let handle = backend.load(&fixture.installation).await.expect("load");

    let error = expect_generate_error(
        backend
            .generate(&handle, fixture.request.clone(), CancellationToken::new())
            .await,
        "no script queued",
    )?;
    assert!(matches!(error, VeyraError::Internal(_)));
    assert_eq!(backend.generate_call_count(), 1);

    backend
        .enqueue_script(
            MockScript::new()
                .text_delta("first")
                .finished(FinishReason::Stop),
        )
        .expect("enqueue first");
    backend
        .enqueue_script(
            MockScript::new()
                .text_delta("second")
                .finished(FinishReason::Stop),
        )
        .expect("enqueue second");
    assert_eq!(backend.queued_script_count(), 2);

    let mut first = backend
        .generate(&handle, fixture.request.clone(), CancellationToken::new())
        .await
        .expect("first generate");
    assert_eq!(
        collect_events(&mut first).await,
        vec![
            InferenceEvent::TextDelta {
                text: "first".to_owned(),
            },
            InferenceEvent::Finished {
                reason: FinishReason::Stop,
            },
        ]
    );
    assert_eq!(backend.queued_script_count(), 1);
    assert_eq!(backend.generate_call_count(), 2);

    backend.set_generate_error(Some(VeyraError::RuntimeUnavailable("busy".to_owned())));
    let error = expect_generate_error(
        backend
            .generate(&handle, fixture.request.clone(), CancellationToken::new())
            .await,
        "configured generate error",
    )?;
    assert!(matches!(error, VeyraError::RuntimeUnavailable(_)));
    assert_eq!(backend.queued_script_count(), 1);

    backend.set_generate_error(None);
    let cancel = CancellationToken::new();
    cancel.cancel();
    let mut cancelled = backend
        .generate(&handle, fixture.request.clone(), cancel)
        .await
        .expect("pre-cancelled generate");
    assert_eq!(
        collect_events(&mut cancelled).await,
        vec![InferenceEvent::Finished {
            reason: FinishReason::Cancelled,
        }]
    );
    assert_eq!(
        backend.queued_script_count(),
        1,
        "pre-cancelled generate must not consume a script"
    );

    let unknown = model_handle(&fixture, "aa")?;
    let error = expect_generate_error(
        backend
            .generate(&unknown, fixture.request.clone(), CancellationToken::new())
            .await,
        "unknown handle generate",
    )?;
    assert!(matches!(error, VeyraError::ModelNotFound(_)));
    assert_eq!(backend.last_request(), Some(fixture.request));
    Ok(())
}

#[tokio::test]
async fn contract_hooks_inject_and_reset_target_errors_without_clobbering_state()
-> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let backend = MockBackend::default();
    let capabilities = RuntimeCapabilities::minimal(4096);
    backend.set_capabilities(fixture.model.id.clone(), capabilities.clone());
    backend.enqueue_script(
        MockScript::new()
            .text_delta("ok")
            .finished(FinishReason::Stop),
    )?;

    backend.configure_error(
        ContractErrorTarget::Probe,
        &VeyraError::RuntimeUnavailable("injected probe".to_owned()),
    )?;
    let error = backend.probe().await.expect_err("injected probe error");
    assert_eq!(error.code(), "runtime_unavailable");
    assert_eq!(
        backend
            .capabilities(&fixture.model)
            .await
            .expect("capabilities unaffected"),
        capabilities
    );
    let handle = backend.load(&fixture.installation).await.expect("load");
    let mut stream = backend
        .generate(&handle, fixture.request.clone(), CancellationToken::new())
        .await
        .expect("generate unaffected by probe injection");
    assert_eq!(
        collect_events(&mut stream).await,
        vec![
            InferenceEvent::TextDelta {
                text: "ok".to_owned(),
            },
            InferenceEvent::Finished {
                reason: FinishReason::Stop,
            },
        ]
    );

    backend.configure_error(
        ContractErrorTarget::Unload,
        &VeyraError::Internal("injected unload".to_owned()),
    )?;
    assert!(matches!(
        backend.unload(&handle).await,
        Err(VeyraError::Internal(_))
    ));
    assert_eq!(backend.loaded_handles(), vec![handle.clone()]);

    backend.reset_errors()?;
    assert_eq!(
        backend.probe().await.expect("reset probe"),
        RuntimeHealth::healthy()
    );
    assert_eq!(
        backend
            .capabilities(&fixture.model)
            .await
            .expect("capabilities survive reset"),
        capabilities
    );
    backend.unload(&handle).await.expect("unload after reset");
    assert_eq!(backend.loaded_handles(), Vec::new());
    Ok(())
}

#[allow(clippy::expect_used)]
async fn assert_target_error(
    backend: &MockBackend,
    target: ContractErrorTarget,
    fixture: &ContractFixture,
    preloaded: Option<&ModelHandle>,
    expected_code: &str,
) -> Result<(), VeyraError> {
    match target {
        ContractErrorTarget::Probe => {
            let error = backend.probe().await.expect_err("injected probe");
            assert_eq!(error.code(), expected_code);
        }
        ContractErrorTarget::Capabilities => {
            let error = backend
                .capabilities(&fixture.model)
                .await
                .expect_err("injected capabilities");
            assert_eq!(error.code(), expected_code);
        }
        ContractErrorTarget::Load => {
            let error = backend
                .load(&fixture.installation)
                .await
                .expect_err("injected load");
            assert_eq!(error.code(), expected_code);
        }
        ContractErrorTarget::Generate => {
            let handle = preloaded.expect("preloaded handle");
            let error = expect_generate_error(
                backend
                    .generate(handle, fixture.request.clone(), CancellationToken::new())
                    .await,
                "injected generate",
            )?;
            assert_eq!(error.code(), expected_code);
        }
        ContractErrorTarget::Unload => {
            let handle = preloaded.expect("preloaded handle");
            let error = backend.unload(handle).await.expect_err("injected unload");
            assert_eq!(error.code(), expected_code);
        }
        ContractErrorTarget::CountTokens => {
            let handle = preloaded.expect("preloaded handle");
            let error = backend
                .count_tokens(handle, &fixture.request.messages, &fixture.request.tools)
                .await
                .expect_err("injected count_tokens");
            assert_eq!(error.code(), expected_code);
        }
        ContractErrorTarget::Embed => {
            let handle = preloaded.expect("preloaded handle");
            let error = backend
                .embed(
                    handle,
                    EmbedRequest {
                        input: vec!["x".to_owned()],
                    },
                )
                .await
                .expect_err("injected embed");
            assert_eq!(error.code(), expected_code);
        }
    }
    Ok(())
}

#[allow(clippy::expect_used)]
async fn assert_target_reset(
    backend: &MockBackend,
    target: ContractErrorTarget,
    fixture: &ContractFixture,
    preloaded: Option<&ModelHandle>,
    capabilities: &RuntimeCapabilities,
    embed_response: &EmbedResponse,
) -> Result<(), VeyraError> {
    match target {
        ContractErrorTarget::Probe => {
            assert_eq!(backend.probe().await?, RuntimeHealth::healthy());
        }
        ContractErrorTarget::Capabilities => {
            assert_eq!(backend.capabilities(&fixture.model).await?, *capabilities);
        }
        ContractErrorTarget::Load => {
            let handle = backend.load(&fixture.installation).await?;
            backend.unload(&handle).await?;
        }
        ContractErrorTarget::Generate => {
            let handle = preloaded.expect("preloaded handle");
            let mut stream = backend
                .generate(handle, fixture.request.clone(), CancellationToken::new())
                .await?;
            assert_eq!(
                collect_events(&mut stream).await,
                vec![
                    InferenceEvent::TextDelta {
                        text: "ok".to_owned(),
                    },
                    InferenceEvent::Finished {
                        reason: FinishReason::Stop,
                    },
                ]
            );
        }
        ContractErrorTarget::Unload => {
            let handle = preloaded.expect("preloaded handle");
            backend.unload(handle).await?;
        }
        ContractErrorTarget::CountTokens => {
            let handle = preloaded.expect("preloaded handle");
            assert_eq!(
                backend
                    .count_tokens(handle, &fixture.request.messages, &fixture.request.tools)
                    .await?,
                Some(3)
            );
        }
        ContractErrorTarget::Embed => {
            let handle = preloaded.expect("preloaded handle");
            assert_eq!(
                backend
                    .embed(
                        handle,
                        EmbedRequest {
                            input: vec!["x".to_owned()],
                        }
                    )
                    .await?,
                *embed_response
            );
        }
    }
    Ok(())
}

#[tokio::test]
async fn contract_hooks_cover_all_error_targets_and_reset_each_one() -> Result<(), VeyraError> {
    let fixture = standard_fixture()?;
    let targets = [
        ContractErrorTarget::Probe,
        ContractErrorTarget::Capabilities,
        ContractErrorTarget::Load,
        ContractErrorTarget::Generate,
        ContractErrorTarget::Unload,
        ContractErrorTarget::CountTokens,
        ContractErrorTarget::Embed,
    ];
    for target in targets {
        let backend = MockBackend::default();
        let capabilities = RuntimeCapabilities::minimal(4096);
        backend.set_capabilities(fixture.model.id.clone(), capabilities.clone());
        backend.set_count_tokens_result(Ok(Some(3)));
        let embed_response = EmbedResponse {
            vectors: vec![vec![0.1]],
            usage: None,
        };
        backend.set_embed_result(Ok(embed_response.clone()));
        backend.enqueue_script(
            MockScript::new()
                .text_delta("ok")
                .finished(FinishReason::Stop),
        )?;
        let injected = VeyraError::RuntimeUnavailable(format!("injected {}", target.name()));
        backend.configure_error(target, &injected)?;
        let preloaded = match target {
            ContractErrorTarget::Probe
            | ContractErrorTarget::Capabilities
            | ContractErrorTarget::Load => None,
            _ => Some(backend.load(&fixture.installation).await?),
        };
        assert_target_error(
            &backend,
            target,
            &fixture,
            preloaded.as_ref(),
            injected.code(),
        )
        .await?;
        backend.reset_errors()?;
        assert_target_reset(
            &backend,
            target,
            &fixture,
            preloaded.as_ref(),
            &capabilities,
            &embed_response,
        )
        .await?;
    }
    Ok(())
}
