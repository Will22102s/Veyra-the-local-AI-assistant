//! Minimal runtime manager implementing the engine-facing inference port.
//!
//! [`RuntimeManager`] adapts one [`RuntimeBackend`] to the
//! [`veyra_core::ports::InferenceRuntime`] port so the engine can hold
//! `Arc<dyn InferenceRuntime>` and never depend on a concrete adapter.
//!
//! **Milestone scope (M2-01):** this manager only delegates. Per-model single-writer
//! queuing, memory reservation, lazy restart with backoff, health/restart loops and
//! concurrency management are explicitly deferred to **M4-04** and are not implemented
//! here.

use std::sync::Arc;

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
use veyra_core::ports::InferenceRuntime;

use crate::backend::RuntimeBackend;

/// Minimal [`InferenceRuntime`] implementation that delegates to a [`RuntimeBackend`].
///
/// Every method forwards directly to the wrapped backend. No queueing, memory
/// reservation, lazy restart or health loop is added in M2-01; those runtime-management
/// features are deferred to M4-04. `Arc<RuntimeManager>` coerces to
/// `Arc<dyn InferenceRuntime>`.
pub struct RuntimeManager {
    backend: Arc<dyn RuntimeBackend>,
}

impl RuntimeManager {
    /// Creates a manager delegating to `backend`.
    #[must_use]
    pub fn new(backend: Arc<dyn RuntimeBackend>) -> Self {
        Self { backend }
    }

    /// Returns the wrapped backend.
    #[must_use]
    pub fn backend(&self) -> &Arc<dyn RuntimeBackend> {
        &self.backend
    }
}

#[async_trait]
impl InferenceRuntime for RuntimeManager {
    fn descriptor(&self) -> RuntimeDescriptor {
        self.backend.descriptor()
    }

    async fn probe(&self) -> Result<RuntimeHealth, VeyraError> {
        self.backend.probe().await
    }

    async fn capabilities(&self, model: &ModelIdentity) -> Result<RuntimeCapabilities, VeyraError> {
        self.backend.capabilities(model).await
    }

    async fn ensure_loaded(&self, installation: &Installation) -> Result<ModelHandle, VeyraError> {
        self.backend.load(installation).await
    }

    async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError> {
        self.backend.unload(handle).await
    }

    async fn generate(
        &self,
        handle: &ModelHandle,
        request: InferenceRequest,
        cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError> {
        self.backend.generate(handle, request, cancel).await
    }

    async fn count_tokens(
        &self,
        handle: &ModelHandle,
        messages: &[ChatMessage],
        tools: &[ToolSchema],
    ) -> Result<Option<u32>, VeyraError> {
        self.backend.count_tokens(handle, messages, tools).await
    }

    async fn embed(
        &self,
        handle: &ModelHandle,
        request: EmbedRequest,
    ) -> Result<EmbedResponse, VeyraError> {
        self.backend.embed(handle, request).await
    }
}
