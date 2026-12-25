//! Internal inference runtime backend contract.
//!
//! Concrete adapters (`llama.cpp` sidecar, OpenAI-compatible HTTP, mock) implement
//! [`RuntimeBackend`] inside `veyra-inference`; the assistant engine never depends on this
//! trait. [`crate::RuntimeManager`] adapts a backend to the engine-facing
//! [`veyra_core::ports::InferenceRuntime`] port.

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;
use veyra_core::capabilities::{
    ModelHandle, RuntimeCapabilities, RuntimeDescriptor, RuntimeHealth,
};
use veyra_core::error::VeyraError;
use veyra_core::inference::{
    ChatMessage, EmbedRequest, EmbedResponse, InferenceRequest, InferenceStream, ToolSchema,
};
use veyra_core::installation::Installation;
use veyra_core::model::ModelIdentity;

/// Concrete inference adapter interface internal to `veyra-inference`.
///
/// The engine never sees this trait; it only uses the `InferenceRuntime` port from
/// `veyra-core`. Future adapters (`llama.cpp` sidecar in M4, OpenAI-compatible HTTP in
/// M4) implement this trait and must pass the shared adapter contract suite
/// ([`crate::contract_suite`]).
///
/// Adapter contract rules (`docs/INTERFACE_CONTRACTS.md` §3): `generate` returns once
/// generation is accepted and the stream emits exactly one terminal
/// [`InferenceEvent::Finished`](veyra_core::inference::InferenceEvent::Finished) or
/// [`InferenceEvent::Error`](veyra_core::inference::InferenceEvent::Error) with nothing
/// after it; cancellation produces
/// [`FinishReason::Cancelled`](veyra_core::conversation::FinishReason::Cancelled); complete
/// tool calls carry valid JSON; absent usage is never fabricated; and adapter failures map
/// to [`VeyraError`].
#[async_trait]
pub trait RuntimeBackend: Send + Sync {
    /// Returns the backend runtime descriptor.
    fn descriptor(&self) -> RuntimeDescriptor;

    /// Probes runtime health.
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when the runtime cannot be probed.
    async fn probe(&self) -> Result<RuntimeHealth, VeyraError>;

    /// Returns capabilities for the given immutable model identity.
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when capabilities cannot be discovered.
    async fn capabilities(&self, model: &ModelIdentity) -> Result<RuntimeCapabilities, VeyraError>;

    /// Loads an installation and returns an ephemeral handle.
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when the model cannot be loaded.
    async fn load(&self, installation: &Installation) -> Result<ModelHandle, VeyraError>;

    /// Unloads a previously loaded handle.
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when the handle is unknown or unloading fails.
    async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError>;

    /// Starts generation and returns a normalized event stream.
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when generation cannot be accepted.
    async fn generate(
        &self,
        handle: &ModelHandle,
        request: InferenceRequest,
        cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError>;

    /// Counts tokens when supported; `Ok(None)` means the caller must use a conservative
    /// estimator.
    ///
    /// # Errors
    ///
    /// Returns a mapped [`VeyraError`] when token counting fails.
    async fn count_tokens(
        &self,
        handle: &ModelHandle,
        messages: &[ChatMessage],
        tools: &[ToolSchema],
    ) -> Result<Option<u32>, VeyraError> {
        let _ = (handle, messages, tools);
        Ok(None)
    }

    /// Computes embeddings when supported. The default reports unsupported.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Unsupported`] by default, or a mapped error when the adapter
    /// supports embeddings and computation fails.
    async fn embed(
        &self,
        handle: &ModelHandle,
        request: EmbedRequest,
    ) -> Result<EmbedResponse, VeyraError> {
        let _ = (handle, request);
        Err(VeyraError::Unsupported("embeddings".to_owned()))
    }
}
