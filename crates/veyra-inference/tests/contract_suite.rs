//! Shared adapter contract suite executed against the testing-only `MockBackend`.
#![cfg(feature = "mock")]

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
use veyra_core::inference::{
    ChatMessage, EmbedRequest, EmbedResponse, InferenceEvent, InferenceRequest, InferenceStream,
    ToolSchema,
};
use veyra_core::installation::Installation;
use veyra_core::model::ModelIdentity;
use veyra_inference::{
    ContractCase, ContractFixture, ContractScenario, MockBackend, RuntimeBackend, mock_descriptor,
    run_contract_suite, scenario_script, stream_error_expected, validate_script,
};

fn configured_fixture()
-> Result<(Arc<MockBackend>, ContractFixture, RuntimeCapabilities), VeyraError> {
    let fixture = ContractFixture::standard()?;
    let mut capabilities = RuntimeCapabilities::minimal(4096);
    capabilities.streaming = true;
    let backend = Arc::new(MockBackend::default());
    backend.set_capabilities(fixture.model.id.clone(), capabilities.clone());
    backend.set_health(RuntimeHealth::healthy());
    let fixture = fixture
        .with_hooks(backend.clone())
        .with_expected_descriptor(mock_descriptor());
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
        (
            ContractScenario::StreamError,
            vec![
                InferenceEvent::TextDelta {
                    text: "partial".to_owned(),
                },
                InferenceEvent::Error {
                    error: stream_error_expected(),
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

#[derive(Debug, Clone, Copy)]
enum Fault {
    DescriptorMismatch,
    DescriptorEmptyId,
    DescriptorEmptyName,
    DescriptorEmptyVersion,
    ToolCallFinishStop,
    ToolCallIdMismatch,
    ToolCallNameMismatch,
    ToolCallArgumentsMismatch,
    ToolCallMissingDeltaIdName,
    ProbeErrorVariant,
    GenerateErrorVariant,
    StreamErrorVariant,
    BufferedEventAfterCancel,
}

struct FaultyBackend {
    inner: Arc<MockBackend>,
    fault: Fault,
}

#[async_trait]
impl RuntimeBackend for FaultyBackend {
    fn descriptor(&self) -> RuntimeDescriptor {
        let mut descriptor = self.inner.descriptor();
        match self.fault {
            Fault::DescriptorMismatch => "9.9.9".clone_into(&mut descriptor.version),
            Fault::DescriptorEmptyId => descriptor.id.clear(),
            Fault::DescriptorEmptyName => descriptor.name.clear(),
            Fault::DescriptorEmptyVersion => descriptor.version.clear(),
            _ => {}
        }
        descriptor
    }

    async fn probe(&self) -> Result<RuntimeHealth, VeyraError> {
        let result = self.inner.probe().await;
        match (self.fault, result) {
            (Fault::ProbeErrorVariant, Err(_)) => {
                Err(VeyraError::Timeout("rewritten probe failure".to_owned()))
            }
            (_, other) => other,
        }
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
        let cancel_for_stream = cancel.clone();
        let result = self.inner.generate(handle, request, cancel).await;
        let result = match (self.fault, result) {
            (Fault::GenerateErrorVariant, Err(_)) => {
                Err(VeyraError::Timeout("rewritten generate failure".to_owned()))
            }
            (_, other) => other,
        };
        result.map(|inner| {
            Box::pin(FaultyStream {
                inner,
                fault: self.fault,
                cancel: cancel_for_stream,
                emitted: 0,
                injected_buffered: false,
                terminal_seen: false,
            }) as InferenceStream
        })
    }

    async fn count_tokens(
        &self,
        handle: &ModelHandle,
        messages: &[ChatMessage],
        tools: &[ToolSchema],
    ) -> Result<Option<u32>, VeyraError> {
        self.inner.count_tokens(handle, messages, tools).await
    }

    async fn embed(
        &self,
        handle: &ModelHandle,
        request: EmbedRequest,
    ) -> Result<EmbedResponse, VeyraError> {
        self.inner.embed(handle, request).await
    }
}

struct FaultyStream {
    inner: InferenceStream,
    fault: Fault,
    cancel: CancellationToken,
    emitted: usize,
    injected_buffered: bool,
    terminal_seen: bool,
}

impl Stream for FaultyStream {
    type Item = InferenceEvent;

    fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if matches!(this.fault, Fault::BufferedEventAfterCancel)
            && this.cancel.is_cancelled()
            && this.emitted == 1
            && !this.injected_buffered
            && !this.terminal_seen
        {
            this.injected_buffered = true;
            return Poll::Ready(Some(InferenceEvent::TextDelta {
                text: "buffered-after-cancel".to_owned(),
            }));
        }
        match this.inner.as_mut().poll_next(context) {
            Poll::Ready(Some(event)) => {
                this.emitted = this.emitted.saturating_add(1);
                if matches!(
                    event,
                    InferenceEvent::Finished { .. } | InferenceEvent::Error { .. }
                ) {
                    this.terminal_seen = true;
                }
                Poll::Ready(Some(mutate_event(this.fault, event)))
            }
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

fn mutate_event(fault: Fault, event: InferenceEvent) -> InferenceEvent {
    match (fault, event) {
        (
            Fault::ToolCallFinishStop,
            InferenceEvent::Finished {
                reason: FinishReason::ToolCalls,
            },
        ) => InferenceEvent::Finished {
            reason: FinishReason::Stop,
        },
        (
            Fault::ToolCallIdMismatch,
            InferenceEvent::ToolCallCompleted {
                index,
                id: _,
                name,
                arguments_json,
            },
        ) => InferenceEvent::ToolCallCompleted {
            index,
            id: "call_other".to_owned(),
            name,
            arguments_json,
        },
        (
            Fault::ToolCallNameMismatch,
            InferenceEvent::ToolCallCompleted {
                index,
                id,
                name: _,
                arguments_json,
            },
        ) => InferenceEvent::ToolCallCompleted {
            index,
            id,
            name: "time.other".to_owned(),
            arguments_json,
        },
        (
            Fault::ToolCallArgumentsMismatch,
            InferenceEvent::ToolCallCompleted {
                index,
                id,
                name,
                arguments_json: _,
            },
        ) => InferenceEvent::ToolCallCompleted {
            index,
            id,
            name,
            arguments_json: "{\"tz\":\"PST\"}".to_owned(),
        },
        (
            Fault::ToolCallMissingDeltaIdName,
            InferenceEvent::ToolCallDelta {
                index,
                id: _,
                name: _,
                arguments_delta,
            },
        ) => InferenceEvent::ToolCallDelta {
            index,
            id: None,
            name: None,
            arguments_delta,
        },
        (
            Fault::StreamErrorVariant,
            InferenceEvent::Error {
                error: VeyraError::RuntimeUnavailable(_),
            },
        ) => InferenceEvent::Error {
            error: VeyraError::Timeout("rewritten stream failure".to_owned()),
        },
        (_, event) => event,
    }
}

fn faulty_fixture(fault: Fault) -> Result<(Arc<FaultyBackend>, ContractFixture), VeyraError> {
    let (backend, fixture, _) = configured_fixture()?;
    Ok((
        Arc::new(FaultyBackend {
            inner: backend,
            fault,
        }),
        fixture,
    ))
}

#[tokio::test]
async fn contract_suite_detects_descriptor_faults() -> Result<(), VeyraError> {
    for (fault, expected_detail) in [
        (
            Fault::DescriptorMismatch,
            "did not match expected descriptor",
        ),
        (Fault::DescriptorEmptyId, "descriptor id is empty"),
        (Fault::DescriptorEmptyName, "descriptor name is empty"),
        (Fault::DescriptorEmptyVersion, "descriptor version is empty"),
    ] {
        let (backend, fixture) = faulty_fixture(fault)?;
        let report = run_contract_suite(backend, &fixture).await;
        assert!(
            report
                .case(ContractCase::Setup)
                .is_some_and(|case| case.passed)
        );
        let descriptor = report
            .case(ContractCase::Descriptor)
            .expect("descriptor case result");
        assert!(
            !descriptor.passed,
            "fault {fault:?} must fail descriptor case"
        );
        assert!(
            descriptor
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains(expected_detail)),
            "unexpected descriptor detail: {:?}",
            descriptor.detail
        );
        assert!(
            !report.all_passed(),
            "report with descriptor fault must not pass"
        );
    }
    Ok(())
}

#[tokio::test]
async fn contract_suite_detects_tool_call_assembly_faults() -> Result<(), VeyraError> {
    for (fault, expected_detail) in [
        (Fault::ToolCallFinishStop, "instead of ToolCalls"),
        (
            Fault::ToolCallIdMismatch,
            "id `call_1` did not match completed id `call_other`",
        ),
        (
            Fault::ToolCallNameMismatch,
            "name `time.now` did not match completed name `time.other`",
        ),
        (
            Fault::ToolCallArgumentsMismatch,
            "assembled arguments for tool-call index 0 did not match",
        ),
        (
            Fault::ToolCallMissingDeltaIdName,
            "tool-call delta index 0 never supplied a call id",
        ),
    ] {
        let (backend, fixture) = faulty_fixture(fault)?;
        let report = run_contract_suite(backend, &fixture).await;
        let tool_call = report
            .case(ContractCase::R1ToolCallValid)
            .expect("tool-call case result");
        assert!(!tool_call.passed, "fault {fault:?} must fail R3 checks");
        assert!(
            tool_call
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains(expected_detail)),
            "unexpected tool-call detail: {:?}",
            tool_call.detail
        );
        let replay = report
            .case(ContractCase::R6ToolCallReplay)
            .expect("tool-call replay result");
        assert!(!replay.passed);
    }
    Ok(())
}

#[tokio::test]
async fn contract_suite_enforces_exact_error_mapping() -> Result<(), VeyraError> {
    let (backend, mut fixture) = faulty_fixture(Fault::GenerateErrorVariant)?;
    fixture.generate_error = VeyraError::RuntimeUnavailable("contract expected failure".to_owned());
    let report = run_contract_suite(backend, &fixture).await;
    let generate = report
        .case(ContractCase::R5GenerateError)
        .expect("generate error result");
    assert!(!generate.passed);
    assert!(
        generate.detail.as_deref().is_some_and(
            |detail| detail.contains("`timeout` did not match expected `runtime_unavailable`")
        ),
        "unexpected generate error detail: {:?}",
        generate.detail
    );

    let (backend, fixture) = faulty_fixture(Fault::ProbeErrorVariant)?;
    let report = run_contract_suite(backend, &fixture).await;
    let probe = report
        .case(ContractCase::R5ProbeError)
        .expect("probe error result");
    assert!(!probe.passed);
    assert!(
        probe.detail.as_deref().is_some_and(
            |detail| detail.contains("`timeout` did not match expected `runtime_unavailable`")
        ),
        "unexpected probe error detail: {:?}",
        probe.detail
    );
    Ok(())
}

#[tokio::test]
async fn contract_suite_detects_stream_error_and_buffered_cancellation_faults()
-> Result<(), VeyraError> {
    let (backend, fixture) = faulty_fixture(Fault::StreamErrorVariant)?;
    let report = run_contract_suite(backend, &fixture).await;
    let stream_error = report
        .case(ContractCase::R5StreamError)
        .expect("stream error case result");
    assert!(!stream_error.passed);
    assert!(
        stream_error.detail.as_deref().is_some_and(
            |detail| detail.contains("`timeout` did not match expected `runtime_unavailable`")
        ),
        "unexpected stream error detail: {:?}",
        stream_error.detail
    );

    let (backend, fixture) = faulty_fixture(Fault::BufferedEventAfterCancel)?;
    let report = run_contract_suite(backend, &fixture).await;
    let cancellation = report
        .case(ContractCase::R2MidStreamCancellation)
        .expect("cancellation case result");
    assert!(!cancellation.passed);
    assert!(
        cancellation.detail.as_deref().is_some_and(|detail| detail
            .contains("expected Finished(Cancelled) after cancellation, got TextDelta")),
        "unexpected cancellation detail: {:?}",
        cancellation.detail
    );
    let pre_cancelled = report
        .case(ContractCase::R2PreCancelled)
        .expect("pre-cancelled case result");
    assert!(
        pre_cancelled.passed,
        "pre-cancelled case should still pass: {:?}",
        pre_cancelled.detail
    );
    Ok(())
}

#[tokio::test]
async fn contract_suite_honors_cooperative_stream_event_budget() -> Result<(), VeyraError> {
    let (backend, fixture, _) = configured_fixture()?;
    let fixture = fixture.with_max_stream_events(5);
    let report = run_contract_suite(backend, &fixture).await;
    assert!(
        report.all_passed(),
        "five-event budget must accommodate all canonical scripts: {:?}",
        report.failed_cases()
    );

    let (backend, fixture, _) = configured_fixture()?;
    let fixture = fixture.with_max_stream_events(4);
    let report = run_contract_suite(backend, &fixture).await;
    let reasoning = report
        .case(ContractCase::R1Reasoning)
        .expect("reasoning result");
    assert!(!reasoning.passed);
    assert!(
        reasoning
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("exceeded the 4-event contract cap")),
        "unexpected cap detail: {:?}",
        reasoning.detail
    );
    Ok(())
}
