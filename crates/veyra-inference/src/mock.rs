//! Deterministic testing-only mock inference backend and scripted event replay.
//!
//! [`MockBackend`] implements [`crate::RuntimeBackend`] with predictable behavior for
//! engine and adapter tests: per-model capabilities, configurable health, deterministic
//! load handles, token-count/embedding configuration and scripted event sequences
//! (adapter contract rule 6). It performs no I/O, loads no model and performs no real
//! inference; its descriptor reports [`RuntimeKind::Mock`].
//!
//! It never fabricates inference capabilities: capabilities exist only for models
//! explicitly configured with [`MockBackend::set_capabilities`], unknown models return
//! [`VeyraError::ModelNotFound`], token counting defaults to `Ok(None)` and embeddings
//! default to [`VeyraError::Unsupported`]. `MockBackend` must not be used as a
//! production runtime.

use std::collections::{BTreeMap, VecDeque};
use std::pin::Pin;
use std::sync::{Mutex, MutexGuard};
use std::task::{Context, Poll};

use async_trait::async_trait;
use futures_core::Stream;
use tokio_util::sync::CancellationToken;
use veyra_core::capabilities::{
    ModelHandle, RuntimeCapabilities, RuntimeDescriptor, RuntimeHealth, RuntimeKind,
};
use veyra_core::conversation::FinishReason;
use veyra_core::error::VeyraError;
use veyra_core::ids::{ModelHandleId, ModelIdentityId};
use veyra_core::inference::{
    ChatMessage, EmbedRequest, EmbedResponse, InferenceEvent, InferenceRequest, InferenceStream,
    ToolSchema,
};
use veyra_core::installation::Installation;
use veyra_core::model::ModelIdentity;

use crate::backend::RuntimeBackend;
use crate::contract_suite::{
    ContractErrorTarget, ContractHooks, ContractScenario, scenario_script,
};

/// Error message used when a scripted `ToolCallCompleted` carries malformed JSON
/// arguments.
///
/// Adapter contract rule 3 requires malformed tool arguments to become a terminal
/// [`VeyraError::Protocol`] error instead of a valid completion.
pub const MALFORMED_TOOL_ARGUMENTS_MESSAGE: &str = "malformed tool arguments";

/// Maximum deterministic mock handle sequence (12 lowercase hex digits).
const MAX_HANDLE_SEQUENCE: u64 = 0xffff_ffff_ffff;

/// Returns the default deterministic descriptor for a [`MockBackend`] (`kind: Mock`).
#[must_use]
pub fn mock_descriptor() -> RuntimeDescriptor {
    RuntimeDescriptor {
        id: "mock".to_owned(),
        name: "Mock Runtime".to_owned(),
        version: "0.1.0".to_owned(),
        kind: RuntimeKind::Mock,
    }
}

/// Behavior of [`MockBackend`] when `load` is called.
#[derive(Debug, Clone)]
pub enum MockLoadBehavior {
    /// Derive deterministic handles from a per-backend counter (default). Every load
    /// receives a fresh `mh_<uuidv7>` handle bound to the loaded installation.
    Deterministic,
    /// Return the same fixed handle on every successful load.
    Fixed(ModelHandle),
    /// Fail every load with the stored [`VeyraError`].
    Fail(VeyraError),
    /// Return the queued results in order; once exhausted, fall back to
    /// [`MockLoadBehavior::Deterministic`].
    Sequence(VecDeque<Result<ModelHandle, VeyraError>>),
}

/// Builder for a deterministic scripted event sequence replayed by [`MockBackend`].
///
/// The script is validated when enqueued: it must contain exactly one terminal
/// `Finished`/`Error` event and that terminal must be the last event.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MockScript {
    events: Vec<InferenceEvent>,
}

impl MockScript {
    /// Creates an empty script.
    #[must_use]
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Appends an arbitrary event.
    #[must_use]
    pub fn push(mut self, event: InferenceEvent) -> Self {
        self.events.push(event);
        self
    }

    /// Appends a text delta.
    #[must_use]
    pub fn text_delta(mut self, text: impl Into<String>) -> Self {
        self.events
            .push(InferenceEvent::TextDelta { text: text.into() });
        self
    }

    /// Appends a reasoning delta.
    #[must_use]
    pub fn reasoning_delta(mut self, text: impl Into<String>) -> Self {
        self.events
            .push(InferenceEvent::ReasoningDelta { text: text.into() });
        self
    }

    /// Appends a tool-call argument fragment.
    #[must_use]
    pub fn tool_call_delta(
        mut self,
        index: u32,
        id: Option<&str>,
        name: Option<&str>,
        arguments_delta: impl Into<String>,
    ) -> Self {
        self.events.push(InferenceEvent::ToolCallDelta {
            index,
            id: id.map(str::to_owned),
            name: name.map(str::to_owned),
            arguments_delta: arguments_delta.into(),
        });
        self
    }

    /// Appends a completed tool call. Malformed `arguments_json` is accepted at enqueue
    /// time and normalized to a terminal protocol error when replayed.
    #[must_use]
    pub fn tool_call_completed(
        mut self,
        index: u32,
        id: impl Into<String>,
        name: impl Into<String>,
        arguments_json: impl Into<String>,
    ) -> Self {
        self.events.push(InferenceEvent::ToolCallCompleted {
            index,
            id: id.into(),
            name: name.into(),
            arguments_json: arguments_json.into(),
        });
        self
    }

    /// Appends a usage event.
    #[must_use]
    pub fn usage(mut self, prompt_tokens: u32, completion_tokens: u32, total_tokens: u32) -> Self {
        self.events.push(InferenceEvent::Usage {
            prompt_tokens,
            completion_tokens,
            total_tokens,
        });
        self
    }

    /// Appends the terminal `Finished` event.
    #[must_use]
    pub fn finished(mut self, reason: FinishReason) -> Self {
        self.events.push(InferenceEvent::Finished { reason });
        self
    }

    /// Appends a terminal `Error` event.
    #[must_use]
    pub fn error(mut self, error: VeyraError) -> Self {
        self.events.push(InferenceEvent::Error { error });
        self
    }

    /// Returns the scripted events collected so far.
    #[must_use]
    pub fn events(&self) -> &[InferenceEvent] {
        &self.events
    }

    /// Consumes the script and returns the scripted events.
    #[must_use]
    pub fn into_events(self) -> Vec<InferenceEvent> {
        self.events
    }

    /// Validates the script with [`validate_script`].
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the script violates the single-terminal
    /// rule.
    pub fn validate(&self) -> Result<(), VeyraError> {
        validate_script(&self.events)
    }
}

/// Validates that a scripted event list is non-empty, contains exactly one terminal
/// `Finished`/`Error` event, and has no events after that terminal.
///
/// Malformed tool-call JSON is intentionally accepted here and normalized to a terminal
/// [`VeyraError::Protocol`] error when the stream reaches it.
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] when the script is empty, has no terminal event,
/// has multiple terminal events, or contains events after a terminal event.
pub fn validate_script(events: &[InferenceEvent]) -> Result<(), VeyraError> {
    if events.is_empty() {
        return Err(VeyraError::Validation(
            "mock script must contain at least one event".to_owned(),
        ));
    }
    let Some(first_terminal) = events.iter().position(is_terminal) else {
        return Err(VeyraError::Validation(
            "mock script must end with a Finished or Error terminal event".to_owned(),
        ));
    };
    let terminal_count = events.iter().filter(|event| is_terminal(event)).count();
    if terminal_count > 1 {
        return Err(VeyraError::Validation(
            "mock script must contain exactly one terminal event".to_owned(),
        ));
    }
    if first_terminal != events.len() - 1 {
        return Err(VeyraError::Validation(
            "mock script must not contain events after a terminal event".to_owned(),
        ));
    }
    Ok(())
}

fn is_terminal(event: &InferenceEvent) -> bool {
    matches!(
        event,
        InferenceEvent::Finished { .. } | InferenceEvent::Error { .. }
    )
}

struct MockState {
    capabilities: BTreeMap<ModelIdentityId, RuntimeCapabilities>,
    probe_result: Result<RuntimeHealth, VeyraError>,
    load_behavior: MockLoadBehavior,
    load_counter: u64,
    loaded: BTreeMap<ModelHandleId, ModelHandle>,
    scripts: VecDeque<Vec<InferenceEvent>>,
    last_request: Option<InferenceRequest>,
    count_tokens_result: Result<Option<u32>, VeyraError>,
    embed_result: Result<EmbedResponse, VeyraError>,
    generate_error: Option<VeyraError>,
    generate_calls: u64,
    injected_errors: BTreeMap<ContractErrorTarget, VeyraError>,
}

/// Deterministic scripted mock backend implementing [`RuntimeBackend`].
///
/// **Testing-only:** this backend reports [`RuntimeKind::Mock`], never loads or runs a
/// real model, and is not a production runtime. It exposes only the capabilities, health,
/// token counts and embeddings explicitly configured on it.
///
/// Scripts are queued with [`Self::enqueue_script`] or [`Self::enqueue_events`] and
/// consumed one per successful `generate` call. A pre-cancelled `generate` returns a
/// stream with only `Finished { reason: Cancelled }` and does not consume a script.
/// Calling `generate` with no queued script returns [`VeyraError::Internal`].
///
/// Handle validation choice: every handle-taking backend operation (`generate`,
/// `unload`, `count_tokens`, `embed`) rejects handles that are not currently loaded with
/// [`VeyraError::ModelNotFound`]. Capability queries reject unknown model identities with
/// [`VeyraError::ModelNotFound`].
pub struct MockBackend {
    descriptor: RuntimeDescriptor,
    state: Mutex<MockState>,
}

impl MockBackend {
    /// Creates an empty mock backend with the given descriptor.
    ///
    /// This type is testing-only: callers should pass a descriptor whose [`RuntimeKind`]
    /// is [`RuntimeKind::Mock`] (use [`mock_descriptor`] or [`Self::default`]). The
    /// descriptor parameter exists so tests can label the mock instance.
    #[must_use]
    pub fn new(descriptor: RuntimeDescriptor) -> Self {
        Self {
            descriptor,
            state: Mutex::new(MockState {
                capabilities: BTreeMap::new(),
                probe_result: Ok(RuntimeHealth::healthy()),
                load_behavior: MockLoadBehavior::Deterministic,
                load_counter: 0,
                loaded: BTreeMap::new(),
                scripts: VecDeque::new(),
                last_request: None,
                count_tokens_result: Ok(None),
                embed_result: Err(VeyraError::Unsupported("embeddings".to_owned())),
                generate_error: None,
                generate_calls: 0,
                injected_errors: BTreeMap::new(),
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, MockState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Configures the capabilities returned for `model_id`.
    pub fn set_capabilities(&self, model_id: ModelIdentityId, capabilities: RuntimeCapabilities) {
        self.lock().capabilities.insert(model_id, capabilities);
    }

    /// Configures the result returned by `probe`.
    pub fn set_probe_result(&self, result: Result<RuntimeHealth, VeyraError>) {
        self.lock().probe_result = result;
    }

    /// Configures a successful `probe` health report.
    pub fn set_health(&self, health: RuntimeHealth) {
        self.set_probe_result(Ok(health));
    }

    /// Configures the load handle behavior.
    pub fn set_load_behavior(&self, behavior: MockLoadBehavior) {
        self.lock().load_behavior = behavior;
    }

    /// Configures the result returned by `count_tokens`.
    pub fn set_count_tokens_result(&self, result: Result<Option<u32>, VeyraError>) {
        self.lock().count_tokens_result = result;
    }

    /// Configures the result returned by `embed`.
    pub fn set_embed_result(&self, result: Result<EmbedResponse, VeyraError>) {
        self.lock().embed_result = result;
    }

    /// Configures an error returned by `generate` before any script is consumed.
    pub fn set_generate_error(&self, error: Option<VeyraError>) {
        self.lock().generate_error = error;
    }

    /// Enqueues a scripted sequence, validating it with [`validate_script`].
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the script violates the single-terminal
    /// rule.
    pub fn enqueue_script(&self, script: MockScript) -> Result<(), VeyraError> {
        self.enqueue_events(script.into_events())
    }

    /// Enqueues a raw scripted event list, validating it with [`validate_script`].
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the list violates the single-terminal
    /// rule.
    pub fn enqueue_events(&self, events: Vec<InferenceEvent>) -> Result<(), VeyraError> {
        validate_script(&events)?;
        self.lock().scripts.push_back(events);
        Ok(())
    }

    /// Returns the number of scripts waiting to be consumed.
    #[must_use]
    pub fn queued_script_count(&self) -> usize {
        self.lock().scripts.len()
    }

    /// Returns the most recent request passed to `generate` (including rejected or
    /// pre-cancelled calls that passed handle validation).
    #[must_use]
    pub fn last_request(&self) -> Option<InferenceRequest> {
        self.lock().last_request.clone()
    }

    /// Returns all currently loaded handles in identifier order.
    #[must_use]
    pub fn loaded_handles(&self) -> Vec<ModelHandle> {
        self.lock().loaded.values().cloned().collect()
    }

    /// Returns how many times `generate` was invoked with a loaded handle.
    #[must_use]
    pub fn generate_call_count(&self) -> u64 {
        self.lock().generate_calls
    }
}

impl Default for MockBackend {
    /// Creates a mock backend with `kind: Mock` and the default [`mock_descriptor`].
    fn default() -> Self {
        Self::new(mock_descriptor())
    }
}

impl MockBackend {
    /// Enqueues the canonical script for `scenario` from [`scenario_script`].
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] if the canonical script violates the mock
    /// single-terminal invariant.
    pub fn enqueue_scenario(&self, scenario: ContractScenario) -> Result<(), VeyraError> {
        self.enqueue_events(scenario_script(scenario))
    }
}

impl ContractHooks for MockBackend {
    fn prepare_script(
        &self,
        _scenario: ContractScenario,
        script: Vec<InferenceEvent>,
    ) -> Result<(), VeyraError> {
        self.enqueue_events(script)
    }

    fn configure_error(
        &self,
        target: ContractErrorTarget,
        error: &VeyraError,
    ) -> Result<(), VeyraError> {
        self.lock().injected_errors.insert(target, error.clone());
        Ok(())
    }

    fn reset_errors(&self) -> Result<(), VeyraError> {
        self.lock().injected_errors.clear();
        Ok(())
    }
}

#[async_trait]
impl RuntimeBackend for MockBackend {
    fn descriptor(&self) -> RuntimeDescriptor {
        self.descriptor.clone()
    }

    async fn probe(&self) -> Result<RuntimeHealth, VeyraError> {
        let state = self.lock();
        if let Some(error) = state.injected_errors.get(&ContractErrorTarget::Probe) {
            return Err(error.clone());
        }
        state.probe_result.clone()
    }

    async fn capabilities(&self, model: &ModelIdentity) -> Result<RuntimeCapabilities, VeyraError> {
        let state = self.lock();
        if let Some(error) = state
            .injected_errors
            .get(&ContractErrorTarget::Capabilities)
        {
            return Err(error.clone());
        }
        state.capabilities.get(&model.id).cloned().ok_or_else(|| {
            VeyraError::ModelNotFound(format!(
                "no mock capabilities configured for model {}",
                model.id
            ))
        })
    }

    async fn load(&self, installation: &Installation) -> Result<ModelHandle, VeyraError> {
        installation.validate()?;
        let mut guard = self.lock();
        let state = &mut *guard;
        if let Some(error) = state.injected_errors.get(&ContractErrorTarget::Load) {
            return Err(error.clone());
        }
        let handle = {
            let MockState {
                load_behavior,
                load_counter,
                ..
            } = state;
            match load_behavior {
                MockLoadBehavior::Deterministic => {
                    next_deterministic_handle(load_counter, installation)?
                }
                MockLoadBehavior::Fixed(handle) => handle.clone(),
                MockLoadBehavior::Fail(error) => return Err(error.clone()),
                MockLoadBehavior::Sequence(queue) => match queue.pop_front() {
                    Some(result) => result?,
                    None => next_deterministic_handle(load_counter, installation)?,
                },
            }
        };
        state.loaded.insert(handle.id.clone(), handle.clone());
        Ok(handle)
    }

    async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError> {
        let mut state = self.lock();
        if let Some(error) = state.injected_errors.get(&ContractErrorTarget::Unload) {
            return Err(error.clone());
        }
        let is_loaded = state
            .loaded
            .get(&handle.id)
            .is_some_and(|loaded| loaded == handle);
        if is_loaded {
            state.loaded.remove(&handle.id);
            Ok(())
        } else {
            Err(not_loaded(handle))
        }
    }

    async fn generate(
        &self,
        handle: &ModelHandle,
        request: InferenceRequest,
        cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError> {
        let mut state = self.lock();
        ensure_loaded(&state.loaded, handle)?;
        state.last_request = Some(request);
        state.generate_calls = state.generate_calls.saturating_add(1);
        if cancel.is_cancelled() {
            return Ok(Box::pin(MockInferenceStream::new(Vec::new(), cancel)));
        }
        if let Some(error) = state
            .injected_errors
            .get(&ContractErrorTarget::Generate)
            .cloned()
        {
            return Err(error);
        }
        if let Some(error) = state.generate_error.clone() {
            return Err(error);
        }
        let Some(events) = state.scripts.pop_front() else {
            return Err(VeyraError::Internal(
                "mock backend has no queued scripted response".to_owned(),
            ));
        };
        Ok(Box::pin(MockInferenceStream::new(events, cancel)))
    }

    async fn count_tokens(
        &self,
        handle: &ModelHandle,
        _messages: &[ChatMessage],
        _tools: &[ToolSchema],
    ) -> Result<Option<u32>, VeyraError> {
        let state = self.lock();
        ensure_loaded(&state.loaded, handle)?;
        if let Some(error) = state.injected_errors.get(&ContractErrorTarget::CountTokens) {
            return Err(error.clone());
        }
        state.count_tokens_result.clone()
    }

    async fn embed(
        &self,
        handle: &ModelHandle,
        _request: EmbedRequest,
    ) -> Result<EmbedResponse, VeyraError> {
        let state = self.lock();
        ensure_loaded(&state.loaded, handle)?;
        if let Some(error) = state.injected_errors.get(&ContractErrorTarget::Embed) {
            return Err(error.clone());
        }
        state.embed_result.clone()
    }
}

fn next_deterministic_handle(
    counter: &mut u64,
    installation: &Installation,
) -> Result<ModelHandle, VeyraError> {
    let next = counter
        .checked_add(1)
        .filter(|value| *value <= MAX_HANDLE_SEQUENCE)
        .ok_or_else(|| {
            VeyraError::ResourceExhausted("mock handle sequence exhausted".to_owned())
        })?;
    let id = ModelHandleId::parse(format!("mh_00000000-0000-7000-8000-{next:012x}"))?;
    *counter = next;
    Ok(ModelHandle {
        id,
        installation_id: installation.id.clone(),
        model_identity_id: installation.identity_id.clone(),
    })
}

fn ensure_loaded(
    loaded: &BTreeMap<ModelHandleId, ModelHandle>,
    handle: &ModelHandle,
) -> Result<(), VeyraError> {
    if loaded
        .get(&handle.id)
        .is_some_and(|existing| existing == handle)
    {
        Ok(())
    } else {
        Err(not_loaded(handle))
    }
}

fn not_loaded(handle: &ModelHandle) -> VeyraError {
    VeyraError::ModelNotFound(format!("model handle {} is not loaded", handle.id))
}

struct MockInferenceStream {
    pending: VecDeque<InferenceEvent>,
    cancel: CancellationToken,
    terminal_emitted: bool,
}

impl MockInferenceStream {
    fn new(events: Vec<InferenceEvent>, cancel: CancellationToken) -> Self {
        Self {
            pending: events.into(),
            cancel,
            terminal_emitted: false,
        }
    }
}

impl Stream for MockInferenceStream {
    type Item = InferenceEvent;

    fn poll_next(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.terminal_emitted {
            return Poll::Ready(None);
        }
        if this.cancel.is_cancelled() {
            this.terminal_emitted = true;
            this.pending.clear();
            return Poll::Ready(Some(InferenceEvent::Finished {
                reason: FinishReason::Cancelled,
            }));
        }
        let Some(event) = this.pending.pop_front() else {
            this.terminal_emitted = true;
            return Poll::Ready(None);
        };
        if let InferenceEvent::ToolCallCompleted { arguments_json, .. } = &event
            && serde_json::from_str::<serde_json::Value>(arguments_json).is_err()
        {
            this.terminal_emitted = true;
            this.pending.clear();
            return Poll::Ready(Some(InferenceEvent::Error {
                error: VeyraError::Protocol(MALFORMED_TOOL_ARGUMENTS_MESSAGE.to_owned()),
            }));
        }
        if is_terminal(&event) {
            this.terminal_emitted = true;
        }
        Poll::Ready(Some(event))
    }
}
