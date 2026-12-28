//! Canonical ports (`docs/INTERFACE_CONTRACTS.md` §3–§4).
//!
//! Ports are defined in `veyra-core` and implemented by infrastructure crates
//! (`veyra-inference`, `veyra-storage`, `veyra-platform`, `veyra-models`, `veyra-host`)
//! or by deterministic fakes in `veyra_core::testing` (non-test builds require the
//! non-default `test-util` feature). The engine depends only on these
//! traits and core types.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;

use crate::capabilities::{ModelHandle, RuntimeCapabilities, RuntimeDescriptor, RuntimeHealth};
use crate::conversation::{
    Conversation, ConversationFilter, Message, NewConversation, NewMessage, Turn, TurnStatus,
};
use crate::error::{PlatformError, VeyraError};
use crate::ids::{
    ConfirmationId, ConversationId, DownloadJobId, GrantId, InstallationId, MemoryId,
    SelectionSessionId, TurnId,
};
use crate::inference::{
    ChatMessage, EmbedRequest, EmbedResponse, InferenceRequest, InferenceStream, ToolSchema,
};
use crate::installation::Installation;
use crate::memory::{
    MemoryFilter, MemoryItem, MemoryPatch, NewMemoryItem, RetrievalRequest, ScoredMemoryItem,
};
use crate::model::ModelIdentity;
use crate::permissions::{
    PermissionDecision, PermissionGrant, PermissionRequest, ToolContext, ToolDescriptor, ToolError,
    ToolOutput, ToolPolicy,
};
use crate::profile::AssistantProfile;
use crate::selection::{
    ArtifactSpec, CreateSelectionSession, DownloadJob, EstimateInput, EstimateInputsSnapshot,
    InstallPlan, InstallPreflight, ModelCandidate, ModelRepoInfo, ModelSearchPage,
    ModelSearchQuery, ProfilePlanInput, Recommendation, RecommendationRequest, RecommendationSet,
    ResolvedArtifact, ResourceEstimate, ResourcePlan, SelectionSession, StagedArtifact,
    VerifiedArtifact, VerifiedRegistration,
};
use crate::time::Timestamp;

/// Deterministic clock port; injected into domain/storage code for testability.
pub trait Clock: Send + Sync {
    /// Returns the current UTC timestamp.
    fn now(&self) -> Timestamp;
}

/// Identifier generator port; production uses `UUIDv7`, tests use deterministic fakes.
pub trait IdGenerator: Send + Sync {
    /// Returns the next canonical hyphenated lowercase `UUIDv7` string.
    fn next_uuid_v7(&self) -> String;
}

/// Engine-facing inference runtime port (`ADR-0002`).
///
/// Implemented by `RuntimeManager` in `veyra-inference`; concrete adapters implement the
/// internal `RuntimeBackend` trait and are never seen by the engine.
#[async_trait]
pub trait InferenceRuntime: Send + Sync {
    /// Returns the runtime descriptor.
    fn descriptor(&self) -> RuntimeDescriptor;

    /// Probes runtime health.
    async fn probe(&self) -> Result<RuntimeHealth, VeyraError>;

    /// Returns capabilities for the given model identity.
    async fn capabilities(&self, model: &ModelIdentity) -> Result<RuntimeCapabilities, VeyraError>;

    /// Ensures the installation's model is loaded and returns an ephemeral handle.
    async fn ensure_loaded(&self, installation: &Installation) -> Result<ModelHandle, VeyraError>;

    /// Unloads a loaded model handle.
    async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError>;

    /// Starts generation and returns a normalized event stream.
    async fn generate(
        &self,
        handle: &ModelHandle,
        request: InferenceRequest,
        cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError>;

    /// Counts tokens when the runtime supports it; `None` means the caller must use a
    /// conservative estimator.
    async fn count_tokens(
        &self,
        handle: &ModelHandle,
        messages: &[ChatMessage],
        tools: &[ToolSchema],
    ) -> Result<Option<u32>, VeyraError> {
        let _ = (handle, messages, tools);
        Ok(None)
    }

    /// Computes embeddings when supported.
    async fn embed(
        &self,
        handle: &ModelHandle,
        request: EmbedRequest,
    ) -> Result<EmbedResponse, VeyraError> {
        let _ = (handle, request);
        Err(VeyraError::Unsupported("embeddings".to_owned()))
    }
}

/// Persistence port for conversations, turns and messages.
#[async_trait]
pub trait ConversationStore: Send + Sync {
    /// Creates a conversation.
    async fn create_conversation(
        &self,
        conversation: NewConversation,
    ) -> Result<Conversation, VeyraError>;
    /// Fetches a conversation by id.
    async fn get_conversation(
        &self,
        id: &ConversationId,
    ) -> Result<Option<Conversation>, VeyraError>;
    /// Lists conversations matching a filter.
    async fn list_conversations(
        &self,
        filter: ConversationFilter,
    ) -> Result<Vec<Conversation>, VeyraError>;
    /// Renames a conversation.
    async fn rename_conversation(
        &self,
        id: &ConversationId,
        title: Option<String>,
    ) -> Result<(), VeyraError>;
    /// Deletes a conversation and cascades turns/messages.
    async fn delete_conversation(&self, id: &ConversationId) -> Result<(), VeyraError>;
    /// Appends a message and assigns the next per-conversation `seq` atomically.
    async fn append_message(&self, message: NewMessage) -> Result<Message, VeyraError>;
    /// Returns messages with `seq > after_seq` ordered by `seq`.
    async fn messages_after(
        &self,
        id: &ConversationId,
        after_seq: u64,
        limit: usize,
    ) -> Result<Vec<Message>, VeyraError>;
    /// Inserts or updates a turn.
    async fn upsert_turn(&self, turn: Turn) -> Result<(), VeyraError>;
    /// Fetches a turn by id.
    async fn get_turn(&self, id: &TurnId) -> Result<Option<Turn>, VeyraError>;
    /// Lists turns with the given status (for startup recovery).
    async fn list_turns_by_status(&self, status: TurnStatus) -> Result<Vec<Turn>, VeyraError>;
    /// Performs a guarded transition `WHERE status IN (from)` to `to`; returns whether a
    /// row was updated.
    async fn transition_turn(
        &self,
        id: &TurnId,
        from: &[TurnStatus],
        to: TurnStatus,
    ) -> Result<bool, VeyraError>;
}

/// Persistence port for long-term memory items.
#[async_trait]
pub trait MemoryStore: Send + Sync {
    /// Stores a new memory item.
    async fn remember(&self, item: NewMemoryItem) -> Result<MemoryItem, VeyraError>;
    /// Retrieves scored memory items matching a request.
    async fn retrieve(
        &self,
        request: RetrievalRequest,
    ) -> Result<Vec<ScoredMemoryItem>, VeyraError>;
    /// Lists memory items matching a filter.
    async fn list(&self, filter: MemoryFilter) -> Result<Vec<MemoryItem>, VeyraError>;
    /// Updates a memory item.
    async fn update(&self, id: &MemoryId, patch: MemoryPatch) -> Result<MemoryItem, VeyraError>;
    /// Deletes a memory item.
    async fn delete(&self, id: &MemoryId) -> Result<(), VeyraError>;
}

/// Authorization port for tools and sensitive actions (deny-by-default).
#[async_trait]
pub trait PermissionGate: Send + Sync {
    /// Requests authorization, respecting cancellation and timeout-to-deny.
    async fn authorize(
        &self,
        request: PermissionRequest,
        cancel: CancellationToken,
    ) -> Result<PermissionDecision, VeyraError>;
    /// Lists active/persisted grants.
    async fn list_grants(&self) -> Result<Vec<PermissionGrant>, VeyraError>;
    /// Revokes a grant.
    async fn revoke(&self, grant_id: &GrantId) -> Result<(), VeyraError>;
}

/// Boxed future type used by the synchronous `Tool` trait.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// An explicit, code-registered tool.
pub trait Tool: Send + Sync {
    /// Returns tool metadata (name, schema, permissions, risk, reversibility).
    fn descriptor(&self) -> ToolDescriptor;
    /// Executes the tool with already-validated arguments.
    fn execute(
        &self,
        ctx: ToolContext,
        args: serde_json::Value,
    ) -> BoxFuture<'_, Result<ToolOutput, ToolError>>;
}

/// Explicit tool catalog.
#[async_trait]
pub trait ToolRegistry: Send + Sync {
    /// Returns descriptors allowed by the policy.
    fn descriptors(&self, policy: &ToolPolicy) -> Vec<ToolDescriptor>;
    /// Looks up a tool by name.
    fn get(&self, name: &str) -> Option<Arc<dyn Tool>>;
}

/// Executes tools by name through the registry.
#[async_trait]
pub trait ToolExecutor: Send + Sync {
    /// Executes a named tool.
    async fn execute(
        &self,
        tool: &str,
        ctx: ToolContext,
        args: serde_json::Value,
    ) -> Result<ToolOutput, ToolError>;
}

/// Hardware profiler port.
#[async_trait]
pub trait HardwareProbe: Send + Sync {
    /// Returns a hardware profile; `refresh` forces a new probe when supported.
    async fn profile(&self, refresh: bool)
    -> Result<crate::selection::HardwareProfile, VeyraError>;
}

/// Single model discovery port (no separate `ModelDiscovery` trait).
#[async_trait]
pub trait ModelSource: Send + Sync {
    /// Stable source identifier (for example `huggingface` or `local_file`).
    fn id(&self) -> &str;
    /// Searches repository metadata (discovery only; never ranks).
    async fn search(&self, query: ModelSearchQuery) -> Result<ModelSearchPage, VeyraError>;
    /// Inspects one repository at an optional revision.
    async fn inspect(
        &self,
        repo_id: &str,
        revision: Option<&str>,
    ) -> Result<ModelRepoInfo, VeyraError>;
    /// Resolves one artifact within a pinned revision.
    async fn resolve_artifact(&self, spec: ArtifactSpec) -> Result<ResolvedArtifact, VeyraError>;
}

/// Validated secret-store key name (never a secret value).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SecretKey(String);

impl SecretKey {
    /// Validates a secret key name: 1..=128 ASCII characters from `[a-z0-9_.-]`.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for invalid keys.
    pub fn parse(value: impl AsRef<str>) -> Result<Self, VeyraError> {
        let value = value.as_ref();
        if value.is_empty()
            || value.len() > 128
            || !value.bytes().all(|byte| {
                byte.is_ascii_lowercase()
                    || byte.is_ascii_digit()
                    || matches!(byte, b'_' | b'-' | b'.')
            })
        {
            return Err(VeyraError::Validation(
                "secret key must be 1..=128 chars of [a-z0-9_.-]".to_owned(),
            ));
        }
        Ok(Self(value.to_owned()))
    }

    /// Returns the key name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SecretKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Secret bytes with redacted `Debug`/`Display`.
///
/// On drop the bytes are overwritten with zeros on a best-effort basis by a manual
/// non-volatile loop (`veyra-core` stays dependency-light and does not use the `zeroize`
/// crate); this is not a hard guarantee against compiler dead-store elimination. Never
/// serialize or log this type.
pub struct SecretBytes(Vec<u8>);

impl SecretBytes {
    /// Wraps secret bytes.
    #[must_use]
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// Exposes the raw secret bytes to a caller that needs them (for example a crypto
    /// operation). Callers must not log or serialize the returned slice.
    #[must_use]
    pub fn expose_secret(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for SecretBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretBytes([redacted])")
    }
}

impl fmt::Display for SecretBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("[redacted]")
    }
}

impl Drop for SecretBytes {
    fn drop(&mut self) {
        self.0.iter_mut().for_each(|byte| *byte = 0);
    }
}

/// Capability reported by a `SecretStore` implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretStoreCapability {
    /// OS keychain/secure storage is available.
    OsKeychain,
    /// A documented D-15 passphrase-wrapped fallback store is in use (D-15 approved
    /// 2026-12-25; M6-02 unlock/passphrase UX and platform conditions remain).
    FileFallback,
    /// No secure storage is available.
    None,
}

/// Secure storage port for device keys, data keys and tokens.
///
/// Secrets never enter `SQLite` (`STORAGE_DESIGN` §2.5). Implementations live in
/// `veyra-platform`; D-15 was approved (2026-12-25) and the wrapped fallback is
/// implemented with conditions (M6-02 unlock/passphrase UX and platform conditions
/// remain). Pairing secrets remain memory-only.
pub trait SecretStore: Send + Sync {
    /// Reads a secret.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError`] when secure storage is unavailable or the read fails.
    fn get(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError>;
    /// Writes a secret.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError`] when secure storage is unavailable or the write fails.
    fn set(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError>;
    /// Deletes a secret.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError`] when secure storage is unavailable or the delete fails.
    fn delete(&self, key: &SecretKey) -> Result<(), PlatformError>;
    /// Reports which storage capability is active.
    fn capability(&self) -> SecretStoreCapability;
}

/// Pure, deterministic, versioned resource estimator (`ADR-0015`).
pub trait ResourceEstimator: Send + Sync {
    /// Returns the estimator version string.
    fn estimator_version(&self) -> &str;
    /// Estimates resources for a candidate and target.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError`] when the inputs are invalid or unsupported.
    fn estimate(&self, input: EstimateInput) -> Result<ResourceEstimate, VeyraError>;
    /// Plans resources for an assistant profile.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError`] when the inputs are invalid or unsupported.
    fn plan_profile(&self, input: ProfilePlanInput) -> Result<ResourcePlan, VeyraError>;
}

/// Pure recommendation policy engine (`ADR-0015`; policy thresholds remain D-17).
pub trait RecommendationEngine: Send + Sync {
    /// Returns the policy version string.
    fn policy_version(&self) -> &str;
    /// Ranks candidates relative to the profile/role and target hardware.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError`] when the request or candidate inputs are invalid.
    fn recommend(
        &self,
        request: RecommendationRequest,
        candidates: Vec<ModelCandidate>,
        estimates: &[ResourceEstimate],
    ) -> Result<RecommendationSet, VeyraError>;
}

/// Selection/onboarding state machine; the only producer of a confirmed `InstallPlan`.
#[async_trait]
pub trait SelectionService: Send + Sync {
    /// Creates a selection session.
    async fn create_session(
        &self,
        request: CreateSelectionSession,
    ) -> Result<SelectionSession, VeyraError>;
    /// Returns candidate recommendations for a session.
    async fn candidates(&self, id: &SelectionSessionId) -> Result<Vec<Recommendation>, VeyraError>;
    /// Chooses a candidate and recomputes its estimate.
    async fn choose(
        &self,
        id: &SelectionSessionId,
        candidate: crate::selection::CandidateRef,
    ) -> Result<SelectionSession, VeyraError>;
    /// Runs preflight for the chosen candidate.
    async fn preflight(&self, id: &SelectionSessionId) -> Result<InstallPreflight, VeyraError>;
    /// Confirms the chosen candidate and persists an `InstallPlan`; fails if preflight
    /// did not pass or the estimate is stale.
    async fn confirm(
        &self,
        id: &SelectionSessionId,
        actor: crate::selection::Actor,
        license_acceptance: Option<crate::selection::LicenseAcceptance>,
    ) -> Result<InstallPlan, VeyraError>;
    /// Returns the current session state.
    async fn session(&self, id: &SelectionSessionId) -> Result<SelectionSession, VeyraError>;
    /// Returns whether a persisted snapshot is stale relative to the current inputs.
    fn is_stale(
        &self,
        snapshot: &EstimateInputsSnapshot,
        current: &EstimateInputsSnapshot,
    ) -> bool {
        snapshot.is_stale(current)
    }
}

/// Download manager port (Phase 2 downloader; Phase 1 keeps the trait + fake).
///
/// `start` accepts only a persisted, confirmed `InstallPlan` referenced by
/// `ConfirmationId`; callers cannot supply or mutate a plan directly.
#[async_trait]
pub trait DownloadManager: Send + Sync {
    /// Starts a download/import for a confirmed plan.
    async fn start(&self, confirmation: &ConfirmationId) -> Result<DownloadJob, VeyraError>;
    /// Pauses a job.
    async fn pause(&self, job: &DownloadJobId) -> Result<(), VeyraError>;
    /// Cancels a job, optionally deleting partial data.
    async fn cancel(&self, job: &DownloadJobId, delete_partial: bool) -> Result<(), VeyraError>;
    /// Resumes a paused job.
    async fn resume(&self, job: &DownloadJobId) -> Result<DownloadJob, VeyraError>;
    /// Fetches job state.
    async fn job(&self, id: &DownloadJobId) -> Result<DownloadJob, VeyraError>;
}

/// Verification service port; mandatory before registration.
pub trait VerificationService: Send + Sync {
    /// Verifies a staged artifact against the planned artifact, returning the verified
    /// hash and provenance; never registers an installation.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] (for example `integrity_mismatch`) when the
    /// staged artifact does not match the planned size/hash or is malformed.
    fn verify(
        &self,
        staged: &StagedArtifact,
        expected: &crate::selection::PlannedArtifact,
    ) -> Result<VerifiedArtifact, VeyraError>;
}

/// Model registry port; registers verified identities/installations/license acceptances
/// in one transaction.
#[async_trait]
pub trait ModelRegistry: Send + Sync {
    /// Registers a verified identity, installation and finalized license acceptance.
    async fn register(
        &self,
        registration: VerifiedRegistration,
    ) -> Result<Installation, VeyraError>;
    /// Fetches an installation by id.
    async fn get_installation(
        &self,
        id: &InstallationId,
    ) -> Result<Option<Installation>, VeyraError>;
    /// Fetches an assistant profile by id.
    async fn get_profile(
        &self,
        id: &crate::ids::ProfileId,
    ) -> Result<Option<AssistantProfile>, VeyraError>;
}

#[cfg(test)]
mod tests {
    use super::{SecretBytes, SecretKey};
    use crate::error::PlatformError;

    #[test]
    fn secret_key_validates_and_secret_bytes_are_redacted() {
        let key = SecretKey::parse("host_identity").expect("valid key");
        assert_eq!(key.to_string(), "host_identity");
        assert!(SecretKey::parse("").is_err());
        assert!(SecretKey::parse("BAD KEY").is_err());
        assert!(SecretKey::parse("a".repeat(129)).is_err());

        let secret = SecretBytes::new(b"super-secret".to_vec());
        assert_eq!(format!("{secret:?}"), "SecretBytes([redacted])");
        assert_eq!(format!("{secret}"), "[redacted]");
        assert_eq!(secret.expose_secret(), b"super-secret");
        assert_eq!(PlatformError::Io("x".to_owned()).code(), "storage_error");
    }
}
