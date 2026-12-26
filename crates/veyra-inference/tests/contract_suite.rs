//! Shared adapter contract suite executed against the testing-only `MockBackend`.

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use async_trait::async_trait;
use futures_core::Stream;
use tokio_util::sync::CancellationToken;
use veyra_core::capabilities::{
    ModelHandle, RuntimeCapabilities, RuntimeDescriptor, RuntimeHealth,
};
use veyra_core::conversation::FinishReason;
use veyra_core::error::VeyraError;
use veyra_core::ids::ModelHandleId;
use veyra_core::inference::{InferenceEvent, InferenceRequest, InferenceStream};
use veyra_core::installation::Installation;
use veyra_core::model::ModelIdentity;
use veyra_inference::{
    ContractCase, ContractFixture, ContractScenario, MockBackend, RuntimeBackend,
    run_contract_suite, scenario_script, validate_script,
};

fn configured_fixture()
-> Result<(Arc<MockBackend>, ContractFixture, RuntimeCapabilities), VeyraError> {
    let fixture = ContractFixture::standard()?;
    let mut capabilities = RuntimeCapabilities::minimal(4096);
    capabilities.streaming = true;
    let backend = Arc::new(MockBackend::default());
    backend.set_capabilities(fixture.model.id.clone(), capabilities.clone());
    backend.set_health(RuntimeHealth::healthy());
    let fixture = fixture.with_hooks(backend.clone());
    Ok((backend, fixture, capabilities))
}

fn canonical_scenarios() -> Vec<(ContractScenario, Vec<InferenceEvent>)> {
    let mut scenarios = text_and_tool_scenarios();
    scenarios.extend(stream_scenarios());
    scenarios
}

fn text_and_tool_scenarios() -> Vec<(ContractScenario, Vec<InferenceEvent>)> {
    vec![
        (
            ContractScenario::TextWithUsage,
            vec![
                InferenceEvent::TextDelta {
                    text: "Hello".to_owned(),
                },
                InferenceEvent::TextDelta {
                    text: ", world".to_owned(),
                },
                InferenceEvent::Usage {
                    prompt_tokens: 3,
                    completion_tokens: 2,
                    total_tokens: 5,
                },
                InferenceEvent::Finished {
                    reason: FinishReason::Stop,
                },
            ],
        ),
        (
            ContractScenario::Reasoning,
            vec![
                InferenceEvent::ReasoningDelta {
                    text: "Thinking".to_owned(),
                },
                InferenceEvent::ReasoningDelta {
                    text: " carefully.".to_owned(),
                },
                InferenceEvent::TextDelta {
                    text: "42".to_owned(),
                },
                InferenceEvent::Usage {
                    prompt_tokens: 4,
                    completion_tokens: 3,
                    total_tokens: 7,
                },
                InferenceEvent::Finished {
                    reason: FinishReason::Stop,
                },
            ],
        ),
        (
            ContractScenario::ToolCallValid,
            vec![
                InferenceEvent::ToolCallDelta {
                    index: 0,
                    id: Some("call_1".to_owned()),
                    name: Some("time.now".to_owned()),
                    arguments_delta: "{\"tz\":".to_owned(),
                },
                InferenceEvent::ToolCallDelta {
                    index: 0,
                    id: None,
                    name: None,
                    arguments_delta: "\"UTC\"}".to_owned(),
                },
                InferenceEvent::ToolCallCompleted {
                    index: 0,
                    id: "call_1".to_owned(),
                    name: "time.now".to_owned(),
                    arguments_json: "{\"tz\":\"UTC\"}".to_owned(),
                },
                InferenceEvent::Usage {
                    prompt_tokens: 8,
                    completion_tokens: 4,
                    total_tokens: 12,
                },
                InferenceEvent::Finished {
                    reason: FinishReason::ToolCalls,
                },
            ],
        ),
    ]
}

fn stream_scenarios() -> Vec<(ContractScenario, Vec<InferenceEvent>)> {
    vec![
        (
            ContractScenario::NoUsage,
            vec![
                InferenceEvent::TextDelta {
                    text: "No usage reported".to_owned(),
                },
                InferenceEvent::Finished {
                    reason: FinishReason::Stop,
                },
            ],
        ),
        (
            ContractScenario::MidStreamCancellation,
            vec![
                InferenceEvent::TextDelta {
                    text: "chunk-1".to_owned(),
                },
                InferenceEvent::TextDelta {
                    text: "chunk-2".to_owned(),
                },
                InferenceEvent::TextDelta {
                    text: "chunk-3".to_owned(),
                },
                InferenceEvent::Finished {
                    reason: FinishReason::Stop,
                },
            ],
        ),
        (
            ContractScenario::MalformedToolCall,
            vec![
                InferenceEvent::TextDelta {
                    text: "calling tool".to_owned(),
                },
                InferenceEvent::ToolCallCompleted {
                    index: 0,
                    id: "call_bad".to_owned(),
                    name: "time.now".to_owned(),
                    arguments_json: "{\"tz\":".to_owned(),
                },
                InferenceEvent::Usage {
                    prompt_tokens: 2,
                    completion_tokens: 1,
                    total_tokens: 3,
                },
                InferenceEvent::Finished {
                    reason: FinishReason::ToolCalls,
                },
            ],
        ),
    ]
}

#[test]
fn canonical_scenario_scripts_match_documented_sequences() {
    for (scenario, expected) in canonical_scenarios() {
        let actual = scenario_script(scenario);
        assert_eq!(actual, expected, "scenario {}", scenario.name());
        assert!(
            validate_script(&actual).is_ok(),
            "scenario {} must satisfy script validation",
            scenario.name()
        );
    }
}

#[tokio::test]
async fn contract_suite_passes_on_mock_backend() -> Result<(), VeyraError> {
    let (backend, fixture, _) = configured_fixture()?;
    let report = run_contract_suite(backend, &fixture).await;

    assert_eq!(report.cases.len(), ContractCase::ALL.len());
    for case in ContractCase::ALL {
        let result = report
            .case(case)
            .unwrap_or_else(|| panic!("contract case {} missing from report", case.name()));
        assert!(
            result.passed,
            "contract case {} failed: {:?}",
            case.name(),
            result.detail
        );
    }
    assert!(report.all_passed());
    assert_eq!(report.failed_cases().len(), 0);
    Ok(())
}

#[tokio::test]
async fn contract_suite_accepts_expected_setup_values() -> Result<(), VeyraError> {
    let (backend, fixture, capabilities) = configured_fixture()?;
    let expected_handle = ModelHandle {
        id: ModelHandleId::parse("mh_00000000-0000-7000-8000-000000000001")?,
        installation_id: fixture.installation.id.clone(),
        model_identity_id: fixture.model.id.clone(),
    };
    let fixture = fixture
        .with_expected_health(RuntimeHealth::healthy())
        .with_expected_capabilities(capabilities)
        .with_expected_handle(expected_handle);

    let report = run_contract_suite(backend, &fixture).await;

    assert!(
        report.all_passed(),
        "failed contract cases: {:?}",
        report.failed_cases()
    );
    Ok(())
}

#[tokio::test]
async fn contract_suite_reports_setup_failure_when_capabilities_are_missing()
-> Result<(), VeyraError> {
    let fixture = ContractFixture::standard()?;
    let backend = Arc::new(MockBackend::default());
    let fixture = fixture.with_hooks(backend.clone());

    let report = run_contract_suite(backend, &fixture).await;

    assert_eq!(report.cases.len(), ContractCase::ALL.len());
    let setup = report.case(ContractCase::Setup).expect("setup result");
    assert!(!setup.passed);
    for case in ContractCase::ALL {
        if case == ContractCase::Setup {
            continue;
        }
        let result = report.case(case).expect("not-run case result");
        assert!(!result.passed);
        assert!(
            result
                .detail
                .as_deref()
                .is_some_and(|detail| detail.starts_with("not run: setup failed:"))
        );
    }
    assert!(!report.all_passed());
    Ok(())
}

#[tokio::test]
async fn contract_suite_unloads_model_when_expected_handle_mismatches() -> Result<(), VeyraError> {
    let (backend, fixture, _) = configured_fixture()?;
    let wrong_handle = ModelHandle {
        id: ModelHandleId::parse("mh_00000000-0000-7000-8000-000000000099")?,
        installation_id: fixture.installation.id.clone(),
        model_identity_id: fixture.model.id.clone(),
    };
    let fixture = fixture.with_expected_handle(wrong_handle);

    let report = run_contract_suite(backend.clone(), &fixture).await;

    let setup = report.case(ContractCase::Setup).expect("setup result");
    assert!(!setup.passed);
    assert!(
        setup
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("expected_handle"))
    );
    assert_eq!(
        backend.loaded_handles(),
        Vec::new(),
        "suite must unload the model after post-load setup validation failure"
    );
    Ok(())
}

struct TrailingEventBackend {
    inner: Arc<MockBackend>,
}

#[async_trait]
impl RuntimeBackend for TrailingEventBackend {
    fn descriptor(&self) -> RuntimeDescriptor {
        self.inner.descriptor()
    }

    async fn probe(&self) -> Result<RuntimeHealth, VeyraError> {
        self.inner.probe().await
    }

    async fn capabilities(&self, model: &ModelIdentity) -> Result<RuntimeCapabilities, VeyraError> {
        self.inner.capabilities(model).await
    }

    async fn load(&self, installation: &Installation) -> Result<ModelHandle, VeyraError> {
        self.inner.load(installation).await
    }

    async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError> {
        self.inner.unload(handle).await
    }

    async fn generate(
        &self,
        handle: &ModelHandle,
        request: InferenceRequest,
        cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError> {
        let inner = self.inner.generate(handle, request, cancel).await?;
        Ok(Box::pin(TrailingStream {
            inner,
            trailing: Some(InferenceEvent::TextDelta {
                text: "late".to_owned(),
            }),
        }))
    }
}

struct TrailingStream {
    inner: InferenceStream,
    trailing: Option<InferenceEvent>,
}

impl Stream for TrailingStream {
    type Item = InferenceEvent;

    fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        match this.inner.as_mut().poll_next(context) {
            Poll::Ready(Some(event)) => Poll::Ready(Some(event)),
            Poll::Ready(None) => Poll::Ready(this.trailing.take()),
            Poll::Pending => Poll::Pending,
        }
    }
}

#[tokio::test]
async fn contract_suite_detects_events_after_terminal() -> Result<(), VeyraError> {
    let fixture = ContractFixture::standard()?;
    let mock = Arc::new(MockBackend::default());
    mock.set_capabilities(fixture.model.id.clone(), RuntimeCapabilities::minimal(4096));
    let fixture = fixture.with_hooks(mock.clone());
    let faulty = Arc::new(TrailingEventBackend { inner: mock });

    let report = run_contract_suite(faulty, &fixture).await;

    let setup = report.case(ContractCase::Setup).expect("setup result");
    assert!(setup.passed, "setup should succeed for the faulty adapter");
    let text = report
        .case(ContractCase::R1TextWithUsage)
        .expect("text case result");
    assert!(!text.passed);
    assert!(
        text.detail
            .as_deref()
            .is_some_and(|detail| detail.contains("events followed the terminal"))
    );
    let replay = report
        .case(ContractCase::R6TextReplay)
        .expect("replay case result");
    assert!(!replay.passed);
    assert!(!report.all_passed());
    Ok(())
}
