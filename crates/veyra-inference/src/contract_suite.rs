//! Shared adapter contract suite for [`RuntimeBackend`] implementations.
//!
//! Exercises the adapter rules in `docs/INTERFACE_CONTRACTS.md` §3 (R1–R6) without
//! network access, operating-system services, a real model runtime or `veyra-core`
//! test utilities. Callers provide a [`ContractFixture`] and, for scripted/error
//! scenarios, [`ContractHooks`] that prepare the backend under test.
//!
//! The suite validates the runtime descriptor, canonical event replay (including
//! tool-call delta assembly and finish reasons), cancellation ordering, generic
//! stream error mapping and error mapping for every [`ContractErrorTarget`] operation.
//! [`run_contract_suite`] returns a [`ContractReport`] with one [`ContractCaseResult`]
//! per check. It never panics on adapter misbehavior.

use std::collections::BTreeMap;
use std::future::poll_fn;
use std::path::PathBuf;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use veyra_core::capabilities::{
    ModelHandle, RuntimeCapabilities, RuntimeDescriptor, RuntimeHealth,
};
use veyra_core::conversation::FinishReason;
use veyra_core::error::VeyraError;
use veyra_core::ids::{InstallationId, RequestId};
use veyra_core::inference::{
    ChatMessage, EmbedRequest, InferenceEvent, InferenceRequest, InferenceStream, SamplingParams,
    ToolChoice, ToolSchema,
};
use veyra_core::installation::{Installation, TaskProfile, VerificationState};
use veyra_core::model::{
    ArtifactRef, HashSource, ModelFormat, ModelIdentity, ModelRole, ModelSourceKind,
    canonical_manifest_sha256, compute_identity_id,
};
use veyra_core::time::Timestamp;

use crate::backend::RuntimeBackend;

/// Default maximum number of events consumed from one test stream before the case
/// fails. Callers can lower or raise the cooperative event budget per fixture with
/// [`ContractFixture::with_max_stream_events`].
///
/// This is a cooperative cap on yielded events, not a wall-clock deadline: a stream
/// that returns `Poll::Pending` forever is still bounded only by the caller's test
/// harness timeout.
const MAX_STREAM_EVENTS: usize = 1024;

/// Failure detail used when scripted scenarios need hooks that the fixture lacks.
const NO_HOOKS: &str = "fixture has no contract hooks for scenario setup";

/// Scripted backend scenarios defined by the shared contract suite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContractScenario {
    /// Text deltas, reported usage and a `Stop` finish.
    TextWithUsage,
    /// Reasoning deltas, final text, reported usage and a `Stop` finish.
    Reasoning,
    /// A valid JSON tool call with incremental argument deltas.
    ToolCallValid,
    /// Text with no usage event and a `Stop` finish.
    NoUsage,
    /// Multiple text chunks for mid-stream cancellation.
    MidStreamCancellation,
    /// A malformed `ToolCallCompleted` that must normalize to a protocol error.
    MalformedToolCall,
    /// A partial text delta followed by a generic mapped stream `Error` terminal.
    StreamError,
}

impl ContractScenario {
    /// Stable scenario name for reports and hooks.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::TextWithUsage => "text_with_usage",
            Self::Reasoning => "reasoning",
            Self::ToolCallValid => "tool_call_valid",
            Self::NoUsage => "no_usage",
            Self::MidStreamCancellation => "mid_stream_cancellation",
            Self::MalformedToolCall => "malformed_tool_call",
            Self::StreamError => "stream_error",
        }
    }
}

/// Returns the canonical scripted event sequence for `scenario`.
///
/// The sequence is validated by the mock backend's script validator: exactly one
/// explicit terminal event, last. A malformed tool call is still followed by a terminal
/// in the script; the adapter must stop at the malformed event and synthesize its own
/// terminal [`InferenceEvent::Error`].
#[must_use]
pub fn scenario_script(scenario: ContractScenario) -> Vec<InferenceEvent> {
    match scenario {
        ContractScenario::TextWithUsage => text_with_usage_script(),
        ContractScenario::Reasoning => reasoning_script(),
        ContractScenario::ToolCallValid => tool_call_valid_script(),
        ContractScenario::NoUsage => no_usage_script(),
        ContractScenario::MidStreamCancellation => mid_stream_cancellation_script(),
        ContractScenario::MalformedToolCall => malformed_tool_call_script(),
        ContractScenario::StreamError => stream_error_script(),
    }
}

/// Returns the mapped error expected from the [`ContractScenario::StreamError`] script.
#[must_use]
pub fn stream_error_expected() -> VeyraError {
    VeyraError::RuntimeUnavailable("contract stream failure".to_owned())
}

fn text_with_usage_script() -> Vec<InferenceEvent> {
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
    ]
}

fn reasoning_script() -> Vec<InferenceEvent> {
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
    ]
}

fn tool_call_valid_script() -> Vec<InferenceEvent> {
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
    ]
}

fn no_usage_script() -> Vec<InferenceEvent> {
    vec![
        InferenceEvent::TextDelta {
            text: "No usage reported".to_owned(),
        },
        InferenceEvent::Finished {
            reason: FinishReason::Stop,
        },
    ]
}

fn mid_stream_cancellation_script() -> Vec<InferenceEvent> {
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
    ]
}

fn malformed_tool_call_script() -> Vec<InferenceEvent> {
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
    ]
}

fn stream_error_script() -> Vec<InferenceEvent> {
    vec![
        InferenceEvent::TextDelta {
            text: "partial".to_owned(),
        },
        InferenceEvent::Error {
            error: stream_error_expected(),
        },
    ]
}

/// Operation targeted by the R5 error-mapping checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContractErrorTarget {
    /// Backend [`RuntimeBackend::probe`] must fail with a mapped error.
    Probe,
    /// Backend [`RuntimeBackend::generate`] must fail with a mapped error.
    Generate,
    /// Backend [`RuntimeBackend::capabilities`] must fail with a mapped error.
    Capabilities,
    /// Backend [`RuntimeBackend::load`] must fail with a mapped error.
    Load,
    /// Backend [`RuntimeBackend::unload`] must fail with a mapped error.
    Unload,
    /// Backend [`RuntimeBackend::count_tokens`] must fail with a mapped error.
    CountTokens,
    /// Backend [`RuntimeBackend::embed`] must fail with a mapped error.
    Embed,
}

impl ContractErrorTarget {
    /// Stable target identifier for failure details and hooks.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Probe => "probe",
            Self::Generate => "generate",
            Self::Capabilities => "capabilities",
            Self::Load => "load",
            Self::Unload => "unload",
            Self::CountTokens => "count_tokens",
            Self::Embed => "embed",
        }
    }
}

/// Test hook that prepares scripted responses and injected failures for a backend.
///
/// Implementations should configure the adapter under test without performing network
/// access. The mock backend (enabled by default via the `mock` feature) implements this
/// trait directly. Adapters without hook support can still rely on the lifecycle and
/// descriptor checks, but the scripted and error cases report failures until hooks are
/// supplied.
pub trait ContractHooks: Send + Sync {
    /// Installs `script` as the next generation response for `scenario`.
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when the backend cannot be configured.
    fn prepare_script(
        &self,
        scenario: ContractScenario,
        script: Vec<InferenceEvent>,
    ) -> Result<(), VeyraError>;

    /// Configures `target` to fail. The operation must then return an error with the
    /// exact stable `code()` and `retryable()` value of `error` (the R5 exact-mapping
    /// rule documented in `docs/INTERFACE_CONTRACTS.md` §3).
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when the failure cannot be injected.
    fn configure_error(
        &self,
        target: ContractErrorTarget,
        error: &VeyraError,
    ) -> Result<(), VeyraError>;

    /// Clears previously injected failures before or after an error-mapping check.
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when the backend cannot be restored.
    fn reset_errors(&self) -> Result<(), VeyraError> {
        Ok(())
    }
}

/// Checks exercised by [`run_contract_suite`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContractCase {
    /// Probe, capabilities, load and handle binding.
    Setup,
    /// Runtime descriptor is well-formed and matches `expected_descriptor` when set.
    Descriptor,
    /// Rule 1/R6: text deltas with usage and a single terminal.
    R1TextWithUsage,
    /// Rule 1/R6: reasoning deltas with text, usage and a single terminal.
    R1Reasoning,
    /// Rule 1/R3: valid tool-call assembly and a `ToolCalls` finish.
    R1ToolCallValid,
    /// Rule 1/R4: text-only stream with no fabricated usage.
    R1NoUsage,
    /// Rule 2: already-cancelled token yields only `Finished(Cancelled)`.
    R2PreCancelled,
    /// Rule 2: cancelling after one event discards buffered events, yields
    /// `Finished(Cancelled)` next and stops.
    R2MidStreamCancellation,
    /// Rule 3: malformed tool arguments become a protocol error terminal.
    R3MalformedToolCall,
    /// Rule 4: missing usage emits no `Usage` event.
    R4MissingUsage,
    /// Rule 5: probe failure maps to the exact expected [`VeyraError`] code.
    R5ProbeError,
    /// Rule 5: generate failure maps to the exact expected [`VeyraError`] code.
    R5GenerateError,
    /// Rule 5: capabilities failure maps to the exact expected error code.
    R5CapabilitiesError,
    /// Rule 5: load failure maps to the exact expected error code.
    R5LoadError,
    /// Rule 5: unload failure maps to the exact expected error code.
    R5UnloadError,
    /// Rule 5: `count_tokens` failure maps to the exact expected error code.
    R5CountTokensError,
    /// Rule 5: embed failure maps to the exact expected error code.
    R5EmbedError,
    /// Rule 5: a scripted stream `Error` terminal preserves the mapped error code.
    R5StreamError,
    /// Rule 6: text + usage + finished replays exactly as scripted.
    R6TextReplay,
    /// Rule 6: reasoning replay matches the scripted sequence exactly.
    R6ReasoningReplay,
    /// Rule 6: tool-call replay matches the scripted sequence exactly.
    R6ToolCallReplay,
    /// Unload succeeds for the handle returned by the setup load.
    Unload,
}

impl ContractCase {
    /// All cases recorded by a completed suite run.
    ///
    /// Entries are in canonical grouping order; [`ContractReport`] records cases in
    /// execution order. Use [`ContractReport::case`] to look up a case by identity.
    pub const ALL: [Self; 22] = [
        Self::Setup,
        Self::Descriptor,
        Self::R1TextWithUsage,
        Self::R1Reasoning,
        Self::R1ToolCallValid,
        Self::R1NoUsage,
        Self::R2PreCancelled,
        Self::R2MidStreamCancellation,
        Self::R3MalformedToolCall,
        Self::R4MissingUsage,
        Self::R5ProbeError,
        Self::R5GenerateError,
        Self::R5CapabilitiesError,
        Self::R5LoadError,
        Self::R5UnloadError,
        Self::R5CountTokensError,
        Self::R5EmbedError,
        Self::R5StreamError,
        Self::R6TextReplay,
        Self::R6ReasoningReplay,
        Self::R6ToolCallReplay,
        Self::Unload,
    ];

    /// Stable case identifier for reports.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Descriptor => "descriptor",
            Self::R1TextWithUsage => "r1_text_with_usage",
            Self::R1Reasoning => "r1_reasoning",
            Self::R1ToolCallValid => "r1_tool_call_valid",
            Self::R1NoUsage => "r1_no_usage",
            Self::R2PreCancelled => "r2_pre_cancelled",
            Self::R2MidStreamCancellation => "r2_mid_stream_cancellation",
            Self::R3MalformedToolCall => "r3_malformed_tool_call",
            Self::R4MissingUsage => "r4_missing_usage",
            Self::R5ProbeError => "r5_probe_error",
            Self::R5GenerateError => "r5_generate_error",
            Self::R5CapabilitiesError => "r5_capabilities_error",
            Self::R5LoadError => "r5_load_error",
            Self::R5UnloadError => "r5_unload_error",
            Self::R5CountTokensError => "r5_count_tokens_error",
            Self::R5EmbedError => "r5_embed_error",
            Self::R5StreamError => "r5_stream_error",
            Self::R6TextReplay => "r6_text_replay",
            Self::R6ReasoningReplay => "r6_reasoning_replay",
            Self::R6ToolCallReplay => "r6_tool_call_replay",
            Self::Unload => "unload",
        }
    }
}

/// Result of one [`ContractCase`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractCaseResult {
    /// Which contract check ran.
    pub case: ContractCase,
    /// Whether the check passed.
    pub passed: bool,
    /// Short failure detail when `passed` is `false`.
    pub detail: Option<String>,
}

/// Aggregate result of [`run_contract_suite`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContractReport {
    /// One result per executed case, in execution order.
    pub cases: Vec<ContractCaseResult>,
}

impl ContractReport {
    /// Returns `true` when every recorded case passed and at least one case ran.
    #[must_use]
    pub fn all_passed(&self) -> bool {
        !self.cases.is_empty() && self.cases.iter().all(|case| case.passed)
    }

    /// Returns references to all failed cases.
    #[must_use]
    pub fn failed_cases(&self) -> Vec<&ContractCaseResult> {
        self.cases.iter().filter(|case| !case.passed).collect()
    }

    /// Looks up the result for `case`, if it ran.
    #[must_use]
    pub fn case(&self, case: ContractCase) -> Option<&ContractCaseResult> {
        self.cases.iter().find(|result| result.case == case)
    }
}

/// Inputs and expectations for one [`run_contract_suite`] invocation.
///
/// Construct with [`ContractFixture::standard`] for valid core-domain fixture values
/// (no `test-util` feature required), or [`ContractFixture::new`] with caller-provided
/// values. Attach [`ContractHooks`] with [`ContractFixture::with_hooks`] so the suite
/// can install the scripted scenarios and injected failures used by rules 2, 3, 5 and 6.
pub struct ContractFixture {
    /// Valid local installation loaded by the suite setup case.
    pub installation: Installation,
    /// Valid immutable model identity matching `installation.identity_id`.
    pub model: ModelIdentity,
    /// Normalized inference request used for generation cases.
    pub request: InferenceRequest,
    /// Optional exact handle expected from the setup load (including id).
    pub expected_handle: Option<ModelHandle>,
    /// Optional exact descriptor expected from the backend.
    pub expected_descriptor: Option<RuntimeDescriptor>,
    /// Optional exact runtime health expected from setup probe.
    pub expected_health: Option<RuntimeHealth>,
    /// Optional exact capabilities expected for `model`.
    pub expected_capabilities: Option<RuntimeCapabilities>,
    /// Cooperative maximum event count consumed from one stream (default 1024).
    ///
    /// This bounds yielded events, not wall-clock time; a stream that stays
    /// `Poll::Pending` forever still relies on the caller's harness timeout.
    pub max_stream_events: usize,
    /// Mapped error injected for the R5 probe failure check.
    pub probe_error: VeyraError,
    /// Mapped error injected for the R5 generate failure check.
    pub generate_error: VeyraError,
    /// Mapped error injected for the R5 capabilities failure check.
    pub capabilities_error: VeyraError,
    /// Mapped error injected for the R5 load failure check.
    pub load_error: VeyraError,
    /// Mapped error injected for the R5 unload failure check.
    pub unload_error: VeyraError,
    /// Mapped error injected for the R5 `count_tokens` failure check.
    pub count_tokens_error: VeyraError,
    /// Mapped error injected for the R5 embed failure check.
    pub embed_error: VeyraError,
    /// Optional hooks configuring scripts and errors on the backend under test.
    pub hooks: Option<Arc<dyn ContractHooks>>,
}

impl ContractFixture {
    /// Creates a fixture from caller-provided core values with no expected responses
    /// and no hooks.
    #[must_use]
    pub fn new(
        installation: Installation,
        model: ModelIdentity,
        request: InferenceRequest,
    ) -> Self {
        Self {
            installation,
            model,
            request,
            expected_handle: None,
            expected_descriptor: None,
            expected_health: None,
            expected_capabilities: None,
            max_stream_events: MAX_STREAM_EVENTS,
            probe_error: VeyraError::RuntimeUnavailable("contract probe failure".to_owned()),
            generate_error: VeyraError::Internal("contract generate failure".to_owned()),
            capabilities_error: VeyraError::ModelNotFound(
                "contract capabilities failure".to_owned(),
            ),
            load_error: VeyraError::ResourceExhausted("contract load failure".to_owned()),
            unload_error: VeyraError::Internal("contract unload failure".to_owned()),
            count_tokens_error: VeyraError::Timeout("contract count_tokens failure".to_owned()),
            embed_error: VeyraError::Validation("contract embed failure".to_owned()),
            hooks: None,
        }
    }

    /// Builds a deterministic, valid fixture using only public `veyra-core` APIs.
    ///
    /// # Errors
    ///
    /// Returns a [`VeyraError::Validation`] error if the static fixture values fail
    /// core validation.
    pub fn standard() -> Result<Self, VeyraError> {
        let created_at = Timestamp::from_unix_millis(1_767_225_600_000);
        let sha256 = "a".repeat(64);
        let manifest = vec![ArtifactRef {
            path: "model-Q4_K_M.gguf".to_owned(),
            sha256: sha256.clone(),
            size_bytes: 1024,
            hash_source: HashSource::LocallyComputed,
        }];
        let manifest_sha = canonical_manifest_sha256(&manifest)?;
        let id = compute_identity_id(
            ModelSourceKind::LocalFile,
            None,
            None,
            "model-Q4_K_M.gguf",
            &sha256,
            &manifest_sha,
            ModelFormat::Gguf,
            ModelRole::Llm,
            Some("qwen3"),
        )?;
        let model = ModelIdentity {
            id,
            source: ModelSourceKind::LocalFile,
            repo_id: None,
            revision: None,
            artifact_path: "model-Q4_K_M.gguf".to_owned(),
            artifact_sha256: sha256.clone(),
            artifact_size_bytes: 1024,
            artifact_manifest: manifest,
            artifact_manifest_sha256: manifest_sha,
            hash_source: HashSource::LocallyComputed,
            format: ModelFormat::Gguf,
            role: ModelRole::Llm,
            architecture: Some("qwen3".to_owned()),
            quantization: Some("Q4_K_M".to_owned()),
            parameter_count: Some(8_000_000_000),
            context_length: Some(32_768),
            license: None,
            created_at,
        };
        model.validate()?;
        let installation = Installation {
            id: InstallationId::parse("inst_00000000-0000-7000-8000-000000000001")?,
            identity_id: model.id.clone(),
            display_name: "Contract Fixture".to_owned(),
            enabled: true,
            default_for: vec![TaskProfile::Chat],
            local_path: PathBuf::from("sha256/aa/bb"),
            verification: VerificationState::Verified {
                sha256,
                verified_at: created_at,
            },
            installed_at: created_at,
            updated_at: created_at,
        };
        installation.validate()?;
        let request = InferenceRequest {
            request_id: RequestId::parse("req_00000000-0000-7000-8000-000000000001")?,
            messages: vec![
                ChatMessage::system("You are a contract test fixture."),
                ChatMessage::user("Hello"),
            ],
            tools: vec![ToolSchema {
                name: "time.now".to_owned(),
                description: "Return the current time for a timezone.".to_owned(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": { "tz": { "type": "string" } }
                }),
            }],
            tool_choice: ToolChoice::Auto,
            response_format: None,
            sampling: SamplingParams::default(),
            context_window: Some(4096),
        };
        Ok(Self::new(installation, model, request))
    }

    /// Attaches hooks that configure the backend under test.
    #[must_use]
    pub fn with_hooks(mut self, hooks: Arc<dyn ContractHooks>) -> Self {
        self.hooks = Some(hooks);
        self
    }

    /// Sets the exact handle expected from the setup load.
    #[must_use]
    pub fn with_expected_handle(mut self, handle: ModelHandle) -> Self {
        self.expected_handle = Some(handle);
        self
    }

    /// Sets the exact runtime descriptor expected from the backend.
    #[must_use]
    pub fn with_expected_descriptor(mut self, descriptor: RuntimeDescriptor) -> Self {
        self.expected_descriptor = Some(descriptor);
        self
    }

    /// Sets the cooperative per-stream event cap used by stream collection cases.
    ///
    /// Values that a scenario legitimately needs (for example 4 events for
    /// text-with-usage) must not be lowered below that scenario's length.
    #[must_use]
    pub fn with_max_stream_events(mut self, max_stream_events: usize) -> Self {
        self.max_stream_events = max_stream_events;
        self
    }

    /// Sets the exact health expected from the setup probe.
    #[must_use]
    pub fn with_expected_health(mut self, health: RuntimeHealth) -> Self {
        self.expected_health = Some(health);
        self
    }

    /// Sets the exact capabilities expected for the fixture model.
    #[must_use]
    pub fn with_expected_capabilities(mut self, capabilities: RuntimeCapabilities) -> Self {
        self.expected_capabilities = Some(capabilities);
        self
    }
}

struct Recorder {
    report: ContractReport,
}

impl Recorder {
    fn new() -> Self {
        Self {
            report: ContractReport::default(),
        }
    }

    fn record(&mut self, case: ContractCase, result: Result<(), String>) {
        let (passed, detail) = match result {
            Ok(()) => (true, None),
            Err(detail) => (false, Some(detail)),
        };
        self.report.cases.push(ContractCaseResult {
            case,
            passed,
            detail,
        });
    }
}

/// Runs the shared adapter contract suite against `backend`.
///
/// Lifecycle checks probe the runtime, request capabilities and load the fixture
/// installation before scripted cases run. Each R1–R6 check is recorded independently;
/// a failing case does not abort the remaining cases (unless setup fails, in which case
/// the remaining cases are recorded as not run). The suite unloads its loaded handle at
/// the end, including when post-load setup validation fails.
///
/// The suite imposes no wall-clock deadline on stream polling; callers should run it
/// under their test harness timeout.
pub async fn run_contract_suite(
    backend: Arc<dyn RuntimeBackend>,
    fixture: &ContractFixture,
) -> ContractReport {
    let mut recorder = Recorder::new();
    let backend_ref = backend.as_ref();
    let handle = match setup(backend_ref, fixture).await {
        Ok(handle) => {
            recorder.record(ContractCase::Setup, Ok(()));
            handle
        }
        Err(detail) => {
            record_setup_failure(&mut recorder, &detail);
            return recorder.report;
        }
    };

    recorder.record(
        ContractCase::Descriptor,
        check_descriptor(
            &backend_ref.descriptor(),
            fixture.expected_descriptor.as_ref(),
        ),
    );
    record_scripted_cases(backend_ref, fixture, &handle, &mut recorder).await;
    recorder.record(
        ContractCase::R2PreCancelled,
        check_pre_cancelled(backend_ref, fixture, &handle).await,
    );
    recorder.record(
        ContractCase::R2MidStreamCancellation,
        check_mid_stream_cancellation(backend_ref, fixture, &handle).await,
    );
    recorder.record(
        ContractCase::R3MalformedToolCall,
        check_malformed_tool_call(backend_ref, fixture, &handle).await,
    );
    record_error_mapping_cases(backend_ref, fixture, &handle, &mut recorder).await;
    recorder.record(
        ContractCase::R5StreamError,
        check_stream_error_case(backend_ref, fixture, &handle).await,
    );
    let unload = backend_ref
        .unload(&handle)
        .await
        .map_err(|error| format!("unload failed with {}", error.code()));
    recorder.record(ContractCase::Unload, unload);
    recorder.report
}

fn check_descriptor(
    descriptor: &RuntimeDescriptor,
    expected: Option<&RuntimeDescriptor>,
) -> Result<(), String> {
    if descriptor.id.trim().is_empty() {
        return Err("runtime descriptor id is empty".to_owned());
    }
    if descriptor.name.trim().is_empty() {
        return Err("runtime descriptor name is empty".to_owned());
    }
    if descriptor.version.trim().is_empty() {
        return Err("runtime descriptor version is empty".to_owned());
    }
    if let Some(expected) = expected
        && descriptor != expected
    {
        return Err(format!(
            "runtime descriptor `{}` did not match expected descriptor `{}`",
            descriptor.id, expected.id
        ));
    }
    Ok(())
}

fn record_setup_failure(recorder: &mut Recorder, detail: &str) {
    recorder.record(ContractCase::Setup, Err(detail.to_owned()));
    for case in ContractCase::ALL {
        if case != ContractCase::Setup {
            recorder.record(case, Err(format!("not run: setup failed: {detail}")));
        }
    }
}

async fn record_scripted_cases(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
    recorder: &mut Recorder,
) {
    let text_with_usage =
        run_scripted(backend, fixture, handle, ContractScenario::TextWithUsage).await;
    let reasoning = run_scripted(backend, fixture, handle, ContractScenario::Reasoning).await;
    let tool_call_valid =
        run_scripted(backend, fixture, handle, ContractScenario::ToolCallValid).await;
    let no_usage = run_scripted(backend, fixture, handle, ContractScenario::NoUsage).await;

    recorder.record(
        ContractCase::R1TextWithUsage,
        with_events(&text_with_usage, validate_terminal_invariants),
    );
    recorder.record(
        ContractCase::R6TextReplay,
        with_events(&text_with_usage, |events| {
            let expected = scenario_script(ContractScenario::TextWithUsage);
            check_exact_events(events, &expected)
        }),
    );
    recorder.record(
        ContractCase::R1Reasoning,
        with_events(&reasoning, |events| {
            let terminal = validate_terminal_invariants(events);
            let has_reasoning = events
                .iter()
                .any(|event| matches!(event, InferenceEvent::ReasoningDelta { .. }));
            terminal?;
            if has_reasoning {
                Ok(())
            } else {
                Err("reasoning scenario emitted no ReasoningDelta event".to_owned())
            }
        }),
    );
    recorder.record(
        ContractCase::R6ReasoningReplay,
        with_events(&reasoning, |events| {
            let expected = scenario_script(ContractScenario::Reasoning);
            check_exact_events(events, &expected)
        }),
    );
    recorder.record(
        ContractCase::R1ToolCallValid,
        with_events(&tool_call_valid, validate_positive_tool_call),
    );
    recorder.record(
        ContractCase::R1NoUsage,
        with_events(&no_usage, validate_terminal_invariants),
    );
    recorder.record(
        ContractCase::R4MissingUsage,
        with_events(&no_usage, validate_no_usage),
    );
    recorder.record(
        ContractCase::R6ToolCallReplay,
        with_events(&tool_call_valid, |events| {
            let expected = scenario_script(ContractScenario::ToolCallValid);
            check_exact_events(events, &expected)
        }),
    );
}

async fn record_error_mapping_cases(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
    recorder: &mut Recorder,
) {
    recorder.record(
        ContractCase::R5ProbeError,
        check_probe_error(backend, fixture).await,
    );
    recorder.record(
        ContractCase::R5GenerateError,
        check_generate_error(backend, fixture, handle).await,
    );
    recorder.record(
        ContractCase::R5CapabilitiesError,
        check_capabilities_error(backend, fixture).await,
    );
    recorder.record(
        ContractCase::R5LoadError,
        check_load_error(backend, fixture).await,
    );
    recorder.record(
        ContractCase::R5UnloadError,
        check_unload_error(backend, fixture, handle).await,
    );
    recorder.record(
        ContractCase::R5CountTokensError,
        check_count_tokens_error(backend, fixture, handle).await,
    );
    recorder.record(
        ContractCase::R5EmbedError,
        check_embed_error(backend, fixture, handle).await,
    );
}

async fn check_stream_error_case(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
) -> Result<(), String> {
    let events = run_scripted(backend, fixture, handle, ContractScenario::StreamError).await?;
    validate_terminal_invariants(&events)?;
    let scripted = scenario_script(ContractScenario::StreamError);
    let expected_prefix = &scripted[..scripted.len().saturating_sub(1)];
    let actual_prefix = &events[..events.len().saturating_sub(1)];
    if actual_prefix != expected_prefix {
        return Err(
            "stream-error scenario did not preserve the scripted prefix before its terminal"
                .to_owned(),
        );
    }
    let expected = stream_error_expected();
    match events.last() {
        Some(InferenceEvent::Error { error }) => check_mapped_error(error, &expected),
        Some(other) => Err(format!(
            "stream-error scenario ended with {} instead of Error",
            event_kind(other)
        )),
        None => Err("stream-error scenario produced no events".to_owned()),
    }
}

async fn setup(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
) -> Result<ModelHandle, String> {
    fixture
        .model
        .validate()
        .map_err(|error| format!("fixture model invalid: {}", error.code()))?;
    fixture
        .installation
        .validate()
        .map_err(|error| format!("fixture installation invalid: {}", error.code()))?;
    if fixture.installation.identity_id != fixture.model.id {
        return Err("fixture installation identity_id must equal fixture model id".to_owned());
    }
    let health = backend
        .probe()
        .await
        .map_err(|error| format!("probe failed with {}", error.code()))?;
    if let Some(expected) = &fixture.expected_health
        && &health != expected
    {
        return Err("probe health did not match expected_health".to_owned());
    }
    let capabilities = backend
        .capabilities(&fixture.model)
        .await
        .map_err(|error| format!("capabilities failed with {}", error.code()))?;
    if let Some(expected) = &fixture.expected_capabilities
        && &capabilities != expected
    {
        return Err("capabilities did not match expected_capabilities".to_owned());
    }
    let handle = backend
        .load(&fixture.installation)
        .await
        .map_err(|error| format!("load failed with {}", error.code()))?;
    if handle.installation_id != fixture.installation.id
        || handle.model_identity_id != fixture.model.id
    {
        return fail_after_load(
            backend,
            &handle,
            "loaded handle does not reference the fixture installation/model",
        )
        .await;
    }
    if let Some(expected) = &fixture.expected_handle
        && &handle != expected
    {
        return fail_after_load(
            backend,
            &handle,
            "loaded handle did not match expected_handle",
        )
        .await;
    }
    Ok(handle)
}

async fn fail_after_load(
    backend: &dyn RuntimeBackend,
    handle: &ModelHandle,
    detail: &str,
) -> Result<ModelHandle, String> {
    match backend.unload(handle).await {
        Ok(()) => Err(detail.to_owned()),
        Err(error) => Err(format!(
            "{detail}; cleanup unload failed with {}",
            error.code()
        )),
    }
}

async fn run_scripted(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
    scenario: ContractScenario,
) -> Result<Vec<InferenceEvent>, String> {
    let hooks = fixture.hooks.as_ref().ok_or_else(|| NO_HOOKS.to_owned())?;
    hooks
        .prepare_script(scenario, scenario_script(scenario))
        .map_err(|error| format!("prepare_script failed with {}", error.code()))?;
    let mut stream = backend
        .generate(handle, fixture.request.clone(), CancellationToken::new())
        .await
        .map_err(|error| format!("generate failed with {}", error.code()))?;
    collect_stream(&mut stream, fixture.max_stream_events).await
}

async fn check_pre_cancelled(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
) -> Result<(), String> {
    let cancel = CancellationToken::new();
    cancel.cancel();
    let mut stream = backend
        .generate(handle, fixture.request.clone(), cancel)
        .await
        .map_err(|error| {
            format!(
                "pre-cancelled generate returned an error ({}) instead of a stream",
                error.code()
            )
        })?;
    let events = collect_stream(&mut stream, fixture.max_stream_events).await?;
    let expected = vec![InferenceEvent::Finished {
        reason: FinishReason::Cancelled,
    }];
    check_exact_events(&events, &expected)
}

async fn check_mid_stream_cancellation(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
) -> Result<(), String> {
    let hooks = fixture.hooks.as_ref().ok_or_else(|| NO_HOOKS.to_owned())?;
    hooks
        .prepare_script(
            ContractScenario::MidStreamCancellation,
            scenario_script(ContractScenario::MidStreamCancellation),
        )
        .map_err(|error| format!("prepare_script failed with {}", error.code()))?;
    let cancel = CancellationToken::new();
    let mut stream = backend
        .generate(handle, fixture.request.clone(), cancel.clone())
        .await
        .map_err(|error| format!("generate failed with {}", error.code()))?;
    let expected_first = scenario_script(ContractScenario::MidStreamCancellation)
        .into_iter()
        .next()
        .ok_or_else(|| "mid-stream cancellation script is empty".to_owned())?;
    let first = next_event(&mut stream)
        .await
        .ok_or_else(|| "stream ended before a cancellable event".to_owned())?;
    if is_terminal(&first) {
        return Err("stream reached a terminal event before cancellation".to_owned());
    }
    if first != expected_first {
        return Err(format!(
            "first event before cancellation mismatch: expected {}, got {}",
            event_kind(&expected_first),
            event_kind(&first)
        ));
    }
    cancel.cancel();
    let terminal = next_event(&mut stream)
        .await
        .ok_or_else(|| "stream ended without a cancellation terminal".to_owned())?;
    let expected_terminal = InferenceEvent::Finished {
        reason: FinishReason::Cancelled,
    };
    if terminal != expected_terminal {
        return Err(format!(
            "expected Finished(Cancelled) after cancellation, got {}",
            event_kind(&terminal)
        ));
    }
    let leftover = collect_stream(&mut stream, fixture.max_stream_events).await?;
    if !leftover.is_empty() {
        return Err("events followed the cancellation terminal".to_owned());
    }
    Ok(())
}

async fn check_malformed_tool_call(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
) -> Result<(), String> {
    let events = run_scripted(
        backend,
        fixture,
        handle,
        ContractScenario::MalformedToolCall,
    )
    .await?;
    validate_terminal_invariants(&events)?;
    for event in &events {
        if matches!(event, InferenceEvent::ToolCallCompleted { .. }) {
            return Err(
                "malformed tool-call scenario emitted a ToolCallCompleted event".to_owned(),
            );
        }
    }
    match events.last() {
        Some(InferenceEvent::Error {
            error: VeyraError::Protocol(_),
        }) => Ok(()),
        Some(InferenceEvent::Error { error }) => Err(format!(
            "malformed tool call mapped to {} instead of a protocol error",
            error.code()
        )),
        Some(other) => Err(format!(
            "malformed tool call ended with {} instead of Error",
            event_kind(other)
        )),
        None => Err("malformed tool-call stream produced no events".to_owned()),
    }
}

fn hooks_for(fixture: &ContractFixture) -> Result<&dyn ContractHooks, String> {
    fixture.hooks.as_deref().ok_or_else(|| NO_HOOKS.to_owned())
}

fn prepare_injected_error(
    hooks: &dyn ContractHooks,
    target: ContractErrorTarget,
    expected: &VeyraError,
) -> Result<(), String> {
    hooks
        .reset_errors()
        .map_err(|error| format!("reset_errors failed with {}", error.code()))?;
    hooks
        .configure_error(target, expected)
        .map_err(|error| format!("configure_error failed with {}", error.code()))
}

fn mapped_failure<T>(
    result: Result<T, VeyraError>,
    expected: &VeyraError,
    operation: &str,
) -> Result<(), String> {
    match result {
        Ok(_) => Err(format!("{operation} succeeded despite an injected failure")),
        Err(error) => check_mapped_error(&error, expected),
    }
}

fn finish_error_check(hooks: &dyn ContractHooks, check: Result<(), String>) -> Result<(), String> {
    let reset = hooks
        .reset_errors()
        .map_err(|error| format!("reset_errors failed with {}", error.code()));
    check?;
    reset
}

async fn check_probe_error(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
) -> Result<(), String> {
    let hooks = hooks_for(fixture)?;
    prepare_injected_error(hooks, ContractErrorTarget::Probe, &fixture.probe_error)?;
    let check = mapped_failure(backend.probe().await, &fixture.probe_error, "probe");
    finish_error_check(hooks, check)
}

async fn check_generate_error(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
) -> Result<(), String> {
    let hooks = hooks_for(fixture)?;
    prepare_injected_error(
        hooks,
        ContractErrorTarget::Generate,
        &fixture.generate_error,
    )?;
    let result = backend
        .generate(handle, fixture.request.clone(), CancellationToken::new())
        .await;
    let check = mapped_failure(result, &fixture.generate_error, "generate");
    finish_error_check(hooks, check)
}

async fn check_capabilities_error(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
) -> Result<(), String> {
    let hooks = hooks_for(fixture)?;
    prepare_injected_error(
        hooks,
        ContractErrorTarget::Capabilities,
        &fixture.capabilities_error,
    )?;
    let check = mapped_failure(
        backend.capabilities(&fixture.model).await,
        &fixture.capabilities_error,
        "capabilities",
    );
    finish_error_check(hooks, check)
}

async fn check_load_error(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
) -> Result<(), String> {
    let hooks = hooks_for(fixture)?;
    prepare_injected_error(hooks, ContractErrorTarget::Load, &fixture.load_error)?;
    let check = mapped_failure(
        backend.load(&fixture.installation).await,
        &fixture.load_error,
        "load",
    );
    finish_error_check(hooks, check)
}

async fn check_unload_error(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
) -> Result<(), String> {
    let hooks = hooks_for(fixture)?;
    prepare_injected_error(hooks, ContractErrorTarget::Unload, &fixture.unload_error)?;
    let check = mapped_failure(
        backend.unload(handle).await,
        &fixture.unload_error,
        "unload",
    );
    finish_error_check(hooks, check)
}

async fn check_count_tokens_error(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
) -> Result<(), String> {
    let hooks = hooks_for(fixture)?;
    prepare_injected_error(
        hooks,
        ContractErrorTarget::CountTokens,
        &fixture.count_tokens_error,
    )?;
    let result = backend
        .count_tokens(handle, &fixture.request.messages, &fixture.request.tools)
        .await;
    let check = mapped_failure(result, &fixture.count_tokens_error, "count_tokens");
    finish_error_check(hooks, check)
}

async fn check_embed_error(
    backend: &dyn RuntimeBackend,
    fixture: &ContractFixture,
    handle: &ModelHandle,
) -> Result<(), String> {
    let hooks = hooks_for(fixture)?;
    prepare_injected_error(hooks, ContractErrorTarget::Embed, &fixture.embed_error)?;
    let result = backend
        .embed(
            handle,
            EmbedRequest {
                input: vec!["contract embedding".to_owned()],
            },
        )
        .await;
    let check = mapped_failure(result, &fixture.embed_error, "embed");
    finish_error_check(hooks, check)
}

/// R5 exact-mapping rule: the mapped error must carry the expected stable `snake_case`
/// `code()` and identical `retryable()`; a same-category error with a different code
/// fails the contract check (see `docs/INTERFACE_CONTRACTS.md` §3).
fn check_mapped_error(actual: &VeyraError, expected: &VeyraError) -> Result<(), String> {
    let code = actual.code();
    if code.is_empty()
        || !code
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
    {
        return Err(format!(
            "error code `{code}` is not a stable snake_case code"
        ));
    }
    if code != expected.code() {
        return Err(format!(
            "mapped error code `{code}` did not match expected `{}`",
            expected.code()
        ));
    }
    if actual.retryable() != expected.retryable() {
        return Err(format!(
            "mapped error retryable={} did not match expected={}",
            actual.retryable(),
            expected.retryable()
        ));
    }
    Ok(())
}

fn with_events<F>(result: &Result<Vec<InferenceEvent>, String>, check: F) -> Result<(), String>
where
    F: FnOnce(&[InferenceEvent]) -> Result<(), String>,
{
    match result {
        Ok(events) => check(events),
        Err(detail) => Err(detail.clone()),
    }
}

async fn next_event(stream: &mut InferenceStream) -> Option<InferenceEvent> {
    poll_fn(|context| stream.as_mut().poll_next(context)).await
}

async fn collect_stream(
    stream: &mut InferenceStream,
    max_events: usize,
) -> Result<Vec<InferenceEvent>, String> {
    let mut events = Vec::new();
    loop {
        match next_event(stream).await {
            Some(event) => {
                events.push(event);
                if events.len() > max_events {
                    return Err(format!(
                        "stream exceeded the {max_events}-event contract cap"
                    ));
                }
            }
            None => return Ok(events),
        }
    }
}

fn is_terminal(event: &InferenceEvent) -> bool {
    matches!(
        event,
        InferenceEvent::Finished { .. } | InferenceEvent::Error { .. }
    )
}

fn validate_terminal_invariants(events: &[InferenceEvent]) -> Result<(), String> {
    if events.is_empty() {
        return Err("stream produced no events".to_owned());
    }
    let terminal_count = events.iter().filter(|event| is_terminal(event)).count();
    if terminal_count == 0 {
        return Err("stream produced no Finished or Error terminal event".to_owned());
    }
    if terminal_count > 1 {
        return Err(format!(
            "stream produced {terminal_count} terminal events; expected exactly one"
        ));
    }
    match events.last() {
        Some(last) if is_terminal(last) => Ok(()),
        Some(_) => Err("events followed the terminal event".to_owned()),
        None => Err("stream produced no events".to_owned()),
    }
}

#[derive(Default)]
struct ToolCallDeltaAccumulator {
    id: Option<String>,
    name: Option<String>,
    arguments: String,
}

#[allow(clippy::too_many_lines)]
fn validate_positive_tool_call(events: &[InferenceEvent]) -> Result<(), String> {
    validate_terminal_invariants(events)?;
    match events.last() {
        Some(InferenceEvent::Finished {
            reason: FinishReason::ToolCalls,
        }) => {}
        Some(InferenceEvent::Finished { reason }) => {
            return Err(format!(
                "valid tool-call scenario finished with {reason:?} instead of ToolCalls"
            ));
        }
        Some(other) => {
            return Err(format!(
                "valid tool-call scenario ended with {} instead of Finished(ToolCalls)",
                event_kind(other)
            ));
        }
        None => return Err("valid tool-call scenario produced no events".to_owned()),
    }

    let mut deltas: BTreeMap<u32, ToolCallDeltaAccumulator> = BTreeMap::new();
    let mut completed: BTreeMap<u32, (&str, &str, &str)> = BTreeMap::new();
    for event in events {
        match event {
            InferenceEvent::ToolCallDelta {
                index,
                id,
                name,
                arguments_delta,
            } => {
                let accumulator = deltas.entry(*index).or_default();
                if let Some(id) = id {
                    if id.is_empty() {
                        return Err("ToolCallDelta carried an empty call id".to_owned());
                    }
                    if let Some(existing) = &accumulator.id
                        && existing != id
                    {
                        return Err(format!(
                            "ToolCallDelta index {index} changed call id from `{existing}` to `{id}`"
                        ));
                    }
                    accumulator.id = Some(id.clone());
                }
                if let Some(name) = name {
                    if name.is_empty() {
                        return Err("ToolCallDelta carried an empty tool name".to_owned());
                    }
                    if let Some(existing) = &accumulator.name
                        && existing != name
                    {
                        return Err(format!(
                            "ToolCallDelta index {index} changed tool name from `{existing}` to `{name}`"
                        ));
                    }
                    accumulator.name = Some(name.clone());
                }
                accumulator.arguments.push_str(arguments_delta);
            }
            InferenceEvent::ToolCallCompleted {
                index,
                id,
                name,
                arguments_json,
            } => {
                if !deltas.contains_key(index) {
                    return Err(format!(
                        "ToolCallCompleted index {index} arrived without prior matching ToolCallDelta fragments"
                    ));
                }
                if id.is_empty() {
                    return Err("ToolCallCompleted carried an empty call id".to_owned());
                }
                if name.is_empty() {
                    return Err("ToolCallCompleted carried an empty tool name".to_owned());
                }
                if serde_json::from_str::<serde_json::Value>(arguments_json).is_err() {
                    return Err("ToolCallCompleted carried malformed JSON arguments".to_owned());
                }
                if completed
                    .insert(
                        *index,
                        (id.as_str(), name.as_str(), arguments_json.as_str()),
                    )
                    .is_some()
                {
                    return Err(format!(
                        "scenario emitted duplicate ToolCallCompleted for index {index}"
                    ));
                }
            }
            _ => {}
        }
    }
    if completed.is_empty() {
        return Err("valid tool-call scenario emitted no ToolCallCompleted event".to_owned());
    }
    for (index, accumulator) in &deltas {
        let Some((id, name, arguments_json)) = completed.get(index) else {
            return Err(format!(
                "tool-call delta index {index} had no matching ToolCallCompleted event"
            ));
        };
        if accumulator.arguments != *arguments_json {
            return Err(format!(
                "assembled arguments for tool-call index {index} did not match ToolCallCompleted"
            ));
        }
        let Some(delta_id) = &accumulator.id else {
            return Err(format!(
                "tool-call delta index {index} never supplied a call id"
            ));
        };
        if delta_id != id {
            return Err(format!(
                "tool-call index {index} id `{delta_id}` did not match completed id `{id}`"
            ));
        }
        let Some(delta_name) = &accumulator.name else {
            return Err(format!(
                "tool-call delta index {index} never supplied a tool name"
            ));
        };
        if delta_name != name {
            return Err(format!(
                "tool-call index {index} name `{delta_name}` did not match completed name `{name}`"
            ));
        }
    }
    Ok(())
}

fn validate_no_usage(events: &[InferenceEvent]) -> Result<(), String> {
    if events
        .iter()
        .any(|event| matches!(event, InferenceEvent::Usage { .. }))
    {
        Err("stream emitted a Usage event when the script had none".to_owned())
    } else {
        Ok(())
    }
}

fn check_exact_events(
    actual: &[InferenceEvent],
    expected: &[InferenceEvent],
) -> Result<(), String> {
    if actual == expected {
        return Ok(());
    }
    for (index, (actual_event, expected_event)) in actual.iter().zip(expected).enumerate() {
        if actual_event != expected_event {
            return Err(format!(
                "event {index} mismatch: expected {}, got {}",
                event_kind(expected_event),
                event_kind(actual_event)
            ));
        }
    }
    Err(format!(
        "event count mismatch: expected {}, got {}",
        expected.len(),
        actual.len()
    ))
}

fn event_kind(event: &InferenceEvent) -> &'static str {
    match event {
        InferenceEvent::TextDelta { .. } => "TextDelta",
        InferenceEvent::ReasoningDelta { .. } => "ReasoningDelta",
        InferenceEvent::ToolCallDelta { .. } => "ToolCallDelta",
        InferenceEvent::ToolCallCompleted { .. } => "ToolCallCompleted",
        InferenceEvent::Usage { .. } => "Usage",
        InferenceEvent::Finished { .. } => "Finished",
        InferenceEvent::Error { .. } => "Error",
    }
}
