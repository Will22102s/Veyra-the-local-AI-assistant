//! Deterministic test utilities and in-memory port fakes.
//!
//! Available in unit tests and behind the non-default `test-util` feature for other
//! test crates; never enable this feature in production builds. These fakes implement
//! the canonical ports so the engine, storage and inference layers can be tested
//! without network, GPU, a real model or an OS keychain.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;

use crate::capabilities::{
    AccelerationBackend, ModelHandle, RuntimeCapabilities, RuntimeDescriptor, RuntimeHealth,
};
use crate::conversation::{
    Conversation, ConversationFilter, Message, NewConversation, NewMessage, Turn, TurnStatus,
};
use crate::error::{PlatformError, VeyraError};
use crate::ids::{
    ConfirmationId, ConversationId, DownloadJobId, GrantId, InstallationId, MemoryId, MessageId,
    ModelHandleId, ModelIdentityId, ProfileId, ProfileSnapshotId, SelectionSessionId, TurnId,
};
use crate::inference::{
    ChatMessage, EmbedRequest, EmbedResponse, InferenceEvent, InferenceRequest, InferenceStream,
    ToolSchema,
};
use crate::installation::{Installation, TaskProfile, VerificationState};
use crate::memory::{
    MemoryFilter, MemoryItem, MemoryPatch, NewMemoryItem, RetrievalRequest, ScoredMemoryItem,
};
use crate::model::{
    ArtifactRef, GatedState, HashSource, LicenseInfo, ModelFormat, ModelIdentity, ModelRole,
    ModelSourceKind, canonical_manifest_sha256, compute_identity_id,
};
use crate::permissions::{
    PermissionDecision, PermissionGrant, PermissionRequest, RiskLevel, ToolContext, ToolDescriptor,
    ToolError, ToolOutput, ToolPolicy,
};
use crate::ports::{
    BoxFuture, Clock, ConversationStore, DownloadManager, HardwareProbe, IdGenerator,
    InferenceRuntime, MemoryStore, ModelRegistry, ModelSource, PermissionGate, ResourceEstimator,
    SecretBytes, SecretKey, SecretStore, SecretStoreCapability, SelectionService, Tool,
    ToolExecutor, ToolRegistry, VerificationService,
};
use crate::profile::AssistantProfile;
use crate::selection::{
    AcceptanceVia, Actor, ArtifactSpec, CalibrationSnapshot, CandidateRef, Confidence,
    CreateSelectionSession, DownloadJob, DownloadJobState, EstimateInput, EstimateSource,
    EstimateWarning, EstimationPolicy, FitClass, GpuInfo, HardwareProfile, InstallPlan,
    InstallPreflight, LicenseAcceptance, MemoryRange, ModelArtifactMetadata, ModelCandidate,
    ModelRepoInfo, ModelSearchPage, ModelSearchQuery, PerformanceEstimate, PlannedArtifact,
    PreflightIssue, ProfilePlanInput, Recommendation, RecommendationRequest, ResolvedArtifact,
    ResourceEstimate, ResourcePlan, SelectionMode, SelectionSession, SelectionState, SizeRange,
    SizeValue, StagedArtifact, TargetDeviceId, TargetDeviceRef, VerifiedArtifact,
    VerifiedRegistration,
};
use crate::time::Timestamp;

/// Maximum fake timestamp: 9999-12-31T23:59:59.999Z in milliseconds since the Unix epoch.
///
/// Chosen so the value is representable by `SystemTime` on every supported platform (the
/// Windows `FILETIME` range is much smaller than `u64::MAX` milliseconds).
const MAX_FAKE_MILLIS: u64 = 253_402_300_799_999;

/// Selection session time-to-live used by the in-memory fake (15 minutes).
const FAKE_SESSION_TTL_MS: i64 = 15 * 60 * 1000;

/// A deterministic, thread-safe clock for tests.
#[derive(Debug)]
pub struct FakeClock {
    millis_since_epoch: AtomicU64,
}

impl FakeClock {
    /// Creates a clock set to `start`.
    ///
    /// Times before [`UNIX_EPOCH`] are clamped to the epoch; times after
    /// `9999-12-31T23:59:59.999Z` are clamped to that maximum so [`Self::now`] never
    /// panics on any supported platform.
    #[must_use]
    pub fn new(start: SystemTime) -> Self {
        Self {
            millis_since_epoch: AtomicU64::new(system_time_to_millis(start)),
        }
    }

    /// Returns the current fake time.
    #[must_use]
    pub fn now(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(self.millis_since_epoch.load(Ordering::SeqCst))
    }

    /// Advances the fake clock by `duration`, saturating at the platform-safe maximum.
    pub fn advance(&self, duration: Duration) {
        let delta = u64::try_from(duration.as_millis())
            .unwrap_or(MAX_FAKE_MILLIS)
            .min(MAX_FAKE_MILLIS);
        let mut current = self.millis_since_epoch.load(Ordering::SeqCst);
        loop {
            let next = current.saturating_add(delta).min(MAX_FAKE_MILLIS);
            match self.millis_since_epoch.compare_exchange_weak(
                current,
                next,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => break,
                Err(observed) => current = observed,
            }
        }
    }

    /// Sets the fake clock to `time` using the same clamping rules as [`Self::new`].
    pub fn set(&self, time: SystemTime) {
        self.millis_since_epoch
            .store(system_time_to_millis(time), Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        let millis =
            i64::try_from(self.millis_since_epoch.load(Ordering::SeqCst)).unwrap_or(i64::MAX);
        Timestamp::from_unix_millis(millis)
    }
}

fn system_time_to_millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |duration| {
        u64::try_from(duration.as_millis())
            .unwrap_or(MAX_FAKE_MILLIS)
            .min(MAX_FAKE_MILLIS)
    })
}

/// A deterministic sequential identifier generator for tests.
#[derive(Debug)]
pub struct FakeIdGenerator {
    prefix: String,
    next: AtomicU64,
}

impl FakeIdGenerator {
    /// Creates a generator that emits identifiers like `<prefix>_0000000000000001`.
    #[must_use]
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            next: AtomicU64::new(1),
        }
    }

    /// Returns the next deterministic identifier.
    ///
    /// These identifiers are for tests only and are not UUIDs or production IDs.
    #[must_use]
    pub fn next_id(&self) -> String {
        let value = self.next.fetch_add(1, Ordering::SeqCst);
        format!("{}_{value:016x}", self.prefix)
    }
}

impl IdGenerator for FakeIdGenerator {
    fn next_uuid_v7(&self) -> String {
        let value = self.next.fetch_add(1, Ordering::SeqCst) & 0x0000_ffff_ffff_ffff;
        format!("00000000-0000-7000-8000-{value:012x}")
    }
}

/// Builds a valid fixture model identity (local-file, LLM, GGUF, Apache-2.0).
#[must_use]
pub fn fixture_model_identity(created_at: Timestamp) -> ModelIdentity {
    let sha256 = "a".repeat(64);
    let manifest = vec![ArtifactRef {
        path: "model-Q4_K_M.gguf".to_owned(),
        sha256: sha256.clone(),
        size_bytes: 1024,
        hash_source: HashSource::LocallyComputed,
    }];
    let manifest_sha = canonical_manifest_sha256(&manifest).unwrap_or_default();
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
    )
    .unwrap_or_else(|_| {
        ModelIdentityId::parse(format!("mid_{}", "0".repeat(64)))
            .unwrap_or_else(|_| unreachable_id())
    });
    ModelIdentity {
        id,
        source: ModelSourceKind::LocalFile,
        repo_id: None,
        revision: None,
        artifact_path: "model-Q4_K_M.gguf".to_owned(),
        artifact_sha256: sha256,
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
        license: Some(LicenseInfo {
            id: "apache-2.0".to_owned(),
            name: Some("Apache License 2.0".to_owned()),
            url: None,
            gated: GatedState::NotGated,
        }),
        created_at,
    }
}

#[allow(clippy::expect_used)]
fn unreachable_id() -> ModelIdentityId {
    ModelIdentityId::parse(format!("mid_{}", "0".repeat(64))).expect("static fixture id")
}

/// Builds a valid fixture installation referencing `identity_id`.
#[must_use]
pub fn fixture_installation(
    id: InstallationId,
    identity_id: ModelIdentityId,
    now: Timestamp,
) -> Installation {
    Installation {
        id,
        identity_id,
        display_name: "Fixture Model".to_owned(),
        enabled: true,
        default_for: vec![TaskProfile::Chat],
        local_path: std::path::PathBuf::from("sha256/aa/bb"),
        verification: VerificationState::Verified {
            sha256: "a".repeat(64),
            verified_at: now,
        },
        installed_at: now,
        updated_at: now,
    }
}

/// Builds a minimal valid fixture hardware profile.
#[must_use]
pub fn fixture_hardware_profile(clock: &dyn Clock, ids: &dyn IdGenerator) -> HardwareProfile {
    HardwareProfile {
        profile_version: 1,
        profile_snapshot_id: ProfileSnapshotId::new_v7(ids),
        fingerprint: "fixture-fingerprint".to_owned(),
        captured_at: clock.now(),
        os: crate::selection::OsInfo {
            family: "linux".to_owned(),
            version: None,
            kernel: None,
            arch: "x86_64".to_owned(),
            virtualization: None,
        },
        cpu: crate::selection::CpuInfo {
            arch: "x86_64".to_owned(),
            vendor: None,
            model: Some("Fixture CPU".to_owned()),
            physical_cores: Some(4),
            logical_cores: Some(8),
            features: Vec::new(),
        },
        memory: crate::selection::MemoryInfo {
            total_bytes: Some(16 * 1024 * 1024 * 1024),
            available_bytes: None,
            swap_bytes: None,
        },
        gpus: vec![GpuInfo {
            id: "gpu-0".to_owned(),
            name: "Fixture GPU".to_owned(),
            vendor: None,
            kind: crate::selection::GpuKind::Discrete,
            dedicated_memory_bytes: Some(2 * 1024 * 1024 * 1024),
            shared_memory_bytes: None,
            recommended_max_working_set_bytes: None,
            driver_version: None,
            backends: vec![AccelerationBackend::Cpu],
        }],
        npus: Vec::new(),
        disks: Vec::new(),
        acceleration: Vec::new(),
        sources: Vec::new(),
    }
}

/// Builds a fixture target-device reference pointing at the host with a matching profile.
#[must_use]
pub fn fixture_target(_ids: &dyn IdGenerator, hardware: &HardwareProfile) -> TargetDeviceRef {
    let host = HostFixture::host_id();
    TargetDeviceRef {
        target: TargetDeviceId::Host(host),
        hardware_profile_id: hardware.profile_snapshot_id.clone(),
        hardware_fingerprint: hardware.fingerprint.clone(),
    }
}

struct HostFixture;

impl HostFixture {
    fn host_id() -> crate::ids::HostId {
        crate::ids::HostId::parse("host_0123456789abcdef0123456789abcdef")
            .unwrap_or_else(|_| unreachable_host())
    }
}

#[allow(clippy::expect_used)]
fn unreachable_host() -> crate::ids::HostId {
    crate::ids::HostId::parse("host_0123456789abcdef0123456789abcdef").expect("static host id")
}

#[derive(Default)]
struct ConversationState {
    conversations: BTreeMap<ConversationId, Conversation>,
    turns: BTreeMap<TurnId, Turn>,
    messages: Vec<Message>,
}

/// In-memory [`ConversationStore`] fake with atomic sequence assignment and guarded
/// turn transitions.
pub struct InMemoryConversationStore {
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGenerator>,
    state: Mutex<ConversationState>,
}

impl InMemoryConversationStore {
    /// Creates an empty in-memory conversation store.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>, ids: Arc<dyn IdGenerator>) -> Self {
        Self {
            clock,
            ids,
            state: Mutex::new(ConversationState::default()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ConversationState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait]
impl ConversationStore for InMemoryConversationStore {
    async fn create_conversation(
        &self,
        conversation: NewConversation,
    ) -> Result<Conversation, VeyraError> {
        let now = self.clock.now();
        let record = Conversation {
            id: ConversationId::new_v7(self.ids.as_ref()),
            title: conversation.title,
            profile_id: conversation.profile_id,
            created_at: now,
            updated_at: now,
            last_seq: 0,
            deleted_at: None,
        };
        self.lock()
            .conversations
            .insert(record.id.clone(), record.clone());
        Ok(record)
    }

    async fn get_conversation(
        &self,
        id: &ConversationId,
    ) -> Result<Option<Conversation>, VeyraError> {
        Ok(self.lock().conversations.get(id).cloned())
    }

    async fn list_conversations(
        &self,
        filter: ConversationFilter,
    ) -> Result<Vec<Conversation>, VeyraError> {
        let state = self.lock();
        let mut items: Vec<Conversation> = state
            .conversations
            .values()
            .filter(|conversation| filter.include_deleted || conversation.deleted_at.is_none())
            .cloned()
            .collect();
        items.sort_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| left.id.cmp(&right.id))
        });
        if let Some(limit) = filter.limit {
            items.truncate(limit);
        }
        Ok(items)
    }

    async fn rename_conversation(
        &self,
        id: &ConversationId,
        title: Option<String>,
    ) -> Result<(), VeyraError> {
        let mut state = self.lock();
        let Some(conversation) = state.conversations.get_mut(id) else {
            return Err(VeyraError::NotFound("conversation".to_owned()));
        };
        conversation.title = title;
        conversation.updated_at = self.clock.now();
        Ok(())
    }

    async fn delete_conversation(&self, id: &ConversationId) -> Result<(), VeyraError> {
        let mut state = self.lock();
        if state.conversations.remove(id).is_none() {
            return Err(VeyraError::NotFound("conversation".to_owned()));
        }
        state.turns.retain(|_, turn| &turn.conversation_id != id);
        state
            .messages
            .retain(|message| &message.conversation_id != id);
        Ok(())
    }

    async fn append_message(&self, message: NewMessage) -> Result<Message, VeyraError> {
        let mut state = self.lock();
        if !state.turns.contains_key(&message.turn_id) {
            return Err(VeyraError::NotFound("turn".to_owned()));
        }
        let now = self.clock.now();
        let Some(conversation) = state.conversations.get_mut(&message.conversation_id) else {
            return Err(VeyraError::NotFound("conversation".to_owned()));
        };
        conversation.last_seq = conversation.last_seq.saturating_add(1);
        conversation.updated_at = now;
        let record = Message {
            id: MessageId::new_v7(self.ids.as_ref()),
            conversation_id: message.conversation_id,
            turn_id: message.turn_id,
            seq: conversation.last_seq,
            role: message.role,
            content: message.content,
            reasoning: message.reasoning,
            tool_call_id: message.tool_call_id,
            tool_name: message.tool_name,
            created_at: now,
        };
        state.messages.push(record.clone());
        Ok(record)
    }

    async fn messages_after(
        &self,
        id: &ConversationId,
        after_seq: u64,
        limit: usize,
    ) -> Result<Vec<Message>, VeyraError> {
        let state = self.lock();
        let mut messages: Vec<Message> = state
            .messages
            .iter()
            .filter(|message| &message.conversation_id == id && message.seq > after_seq)
            .cloned()
            .collect();
        messages.sort_by_key(|message| message.seq);
        messages.truncate(limit);
        Ok(messages)
    }

    async fn upsert_turn(&self, turn: Turn) -> Result<(), VeyraError> {
        let mut state = self.lock();
        let now = self.clock.now();
        if !state.conversations.contains_key(&turn.conversation_id) {
            return Err(VeyraError::NotFound("conversation".to_owned()));
        }
        if let Some(existing) = state.turns.get(&turn.id) {
            if existing.status != turn.status && !existing.status.can_transition_to(turn.status) {
                return Err(VeyraError::Conflict("invalid turn transition".to_owned()));
            }
            state.turns.insert(turn.id.clone(), turn);
            return Ok(());
        }
        let mut record = turn;
        let last_seq = state
            .conversations
            .get(&record.conversation_id)
            .map_or(0, |conversation| conversation.last_seq);
        if record.seq == 0 {
            record.seq = last_seq.saturating_add(1);
        }
        let new_last_seq = last_seq.max(record.seq);
        if let Some(conversation) = state.conversations.get_mut(&record.conversation_id) {
            conversation.last_seq = new_last_seq;
            conversation.updated_at = now;
        }
        state.turns.insert(record.id.clone(), record);
        Ok(())
    }

    async fn get_turn(&self, id: &TurnId) -> Result<Option<Turn>, VeyraError> {
        Ok(self.lock().turns.get(id).cloned())
    }

    async fn list_turns_by_status(&self, status: TurnStatus) -> Result<Vec<Turn>, VeyraError> {
        Ok(self
            .lock()
            .turns
            .values()
            .filter(|turn| turn.status == status)
            .cloned()
            .collect())
    }

    async fn transition_turn(
        &self,
        id: &TurnId,
        from: &[TurnStatus],
        to: TurnStatus,
    ) -> Result<bool, VeyraError> {
        let mut state = self.lock();
        let Some(turn) = state.turns.get_mut(id) else {
            return Ok(false);
        };
        if !from.contains(&turn.status) || !turn.status.can_transition_to(to) {
            return Ok(false);
        }
        turn.status = to;
        let now = self.clock.now();
        if to == TurnStatus::Running {
            turn.started_at = Some(now);
        }
        if to.is_terminal() {
            turn.completed_at = Some(now);
        }
        Ok(true)
    }
}

/// In-memory [`MemoryStore`] fake with keyword retrieval.
pub struct InMemoryMemoryStore {
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGenerator>,
    items: Mutex<Vec<MemoryItem>>,
}

impl InMemoryMemoryStore {
    /// Creates an empty in-memory memory store.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>, ids: Arc<dyn IdGenerator>) -> Self {
        Self {
            clock,
            ids,
            items: Mutex::new(Vec::new()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<MemoryItem>> {
        self.items
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait]
impl MemoryStore for InMemoryMemoryStore {
    async fn remember(&self, item: NewMemoryItem) -> Result<MemoryItem, VeyraError> {
        if item.content.trim().is_empty() {
            return Err(VeyraError::Validation(
                "memory content must not be empty".to_owned(),
            ));
        }
        let now = self.clock.now();
        let record = MemoryItem {
            id: MemoryId::new_v7(self.ids.as_ref()),
            scope: item.scope,
            kind: item.kind,
            content: item.content,
            source_conversation_id: item.source_conversation_id,
            source_turn_id: item.source_turn_id,
            confidence: item.confidence,
            sensitivity: item.sensitivity,
            created_at: now,
            updated_at: now,
            last_accessed_at: None,
        };
        self.lock().push(record.clone());
        Ok(record)
    }

    async fn retrieve(
        &self,
        request: RetrievalRequest,
    ) -> Result<Vec<ScoredMemoryItem>, VeyraError> {
        let query = request.query.to_lowercase();
        let mut scored: Vec<ScoredMemoryItem> = self
            .lock()
            .iter()
            .filter(|item| {
                request
                    .scope
                    .as_ref()
                    .is_none_or(|scope| &item.scope == scope)
            })
            .filter_map(|item| {
                let score = if query.is_empty() || item.content.to_lowercase().contains(&query) {
                    1.0_f32
                } else {
                    0.0_f32
                };
                if score == 0.0 || request.threshold.is_some_and(|threshold| score < threshold) {
                    return None;
                }
                Some(ScoredMemoryItem {
                    item: item.clone(),
                    score,
                    provenance: "keyword".to_owned(),
                })
            })
            .collect();
        scored.sort_by(|left, right| {
            right
                .score
                .partial_cmp(&left.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.item.created_at.cmp(&right.item.created_at))
        });
        scored.truncate(request.limit);
        Ok(scored)
    }

    async fn list(&self, filter: MemoryFilter) -> Result<Vec<MemoryItem>, VeyraError> {
        Ok(self
            .lock()
            .iter()
            .filter(|item| {
                filter
                    .scope
                    .as_ref()
                    .is_none_or(|scope| &item.scope == scope)
                    && filter.kind.is_none_or(|kind| item.kind == kind)
            })
            .cloned()
            .collect())
    }

    async fn update(&self, id: &MemoryId, patch: MemoryPatch) -> Result<MemoryItem, VeyraError> {
        let mut items = self.lock();
        let Some(item) = items.iter_mut().find(|item| &item.id == id) else {
            return Err(VeyraError::NotFound("memory".to_owned()));
        };
        if let Some(content) = patch.content {
            if content.trim().is_empty() {
                return Err(VeyraError::Validation(
                    "memory content must not be empty".to_owned(),
                ));
            }
            item.content = content;
        }
        if let Some(sensitivity) = patch.sensitivity {
            item.sensitivity = sensitivity;
        }
        item.updated_at = self.clock.now();
        Ok(item.clone())
    }

    async fn delete(&self, id: &MemoryId) -> Result<(), VeyraError> {
        let mut items = self.lock();
        let before = items.len();
        items.retain(|item| &item.id != id);
        if items.len() == before {
            return Err(VeyraError::NotFound("memory".to_owned()));
        }
        Ok(())
    }
}

struct PermissionState {
    grants: Vec<PermissionGrant>,
    default_decision: PermissionDecision,
}

/// In-memory [`PermissionGate`] fake that records grants and simulates a user decision.
pub struct InMemoryPermissionGate {
    clock: Arc<dyn Clock>,
    state: Mutex<PermissionState>,
}

impl InMemoryPermissionGate {
    /// Creates a gate returning `default_decision` when no active grant matches.
    ///
    /// A `AllowForScope` default is refused for `RiskLevel::High` requests
    /// (high-risk/irreversible actions require explicit per-call approval).
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>, default_decision: PermissionDecision) -> Self {
        Self {
            clock,
            state: Mutex::new(PermissionState {
                grants: Vec::new(),
                default_decision,
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, PermissionState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait]
impl PermissionGate for InMemoryPermissionGate {
    async fn authorize(
        &self,
        request: PermissionRequest,
        cancel: CancellationToken,
    ) -> Result<PermissionDecision, VeyraError> {
        if cancel.is_cancelled() {
            return Err(VeyraError::Cancelled("permission cancelled".to_owned()));
        }
        let now = self.clock.now();
        let state = self.lock();
        if let Some(grant) = state.grants.iter().find(|grant| {
            grant.device_id == request.origin_device_id
                && grant.tool == request.tool
                && grant.action == request.action
                && grant.scope == request.scope
                && grant.revoked_at.is_none()
                && grant.expires_at.is_none_or(|expiry| expiry > now)
        }) {
            return Ok(PermissionDecision::AllowForScope {
                expires_at: grant.expires_at,
            });
        }
        match &state.default_decision {
            PermissionDecision::AllowForScope { .. } if request.risk == RiskLevel::High => {
                Ok(PermissionDecision::Deny {
                    reason: Some("high_risk_requires_explicit_approval".to_owned()),
                })
            }
            decision => Ok(decision.clone()),
        }
    }

    async fn list_grants(&self) -> Result<Vec<PermissionGrant>, VeyraError> {
        Ok(self.lock().grants.clone())
    }

    async fn revoke(&self, grant_id: &GrantId) -> Result<(), VeyraError> {
        let mut state = self.lock();
        let now = self.clock.now();
        let Some(grant) = state.grants.iter_mut().find(|grant| &grant.id == grant_id) else {
            return Err(VeyraError::NotFound("grant".to_owned()));
        };
        grant.revoked_at = Some(now);
        Ok(())
    }
}

/// Simple deterministic tool for tests.
pub struct FakeTool {
    descriptor: ToolDescriptor,
    output: ToolOutput,
}

impl FakeTool {
    /// Creates a tool with the given descriptor and text output.
    #[must_use]
    pub fn new(descriptor: ToolDescriptor, output: ToolOutput) -> Self {
        Self { descriptor, output }
    }
}

impl Tool for FakeTool {
    fn descriptor(&self) -> ToolDescriptor {
        self.descriptor.clone()
    }

    fn execute(
        &self,
        _ctx: ToolContext,
        _args: serde_json::Value,
    ) -> BoxFuture<'_, Result<ToolOutput, ToolError>> {
        let output = self.output.clone();
        Box::pin(async move { Ok(output) })
    }
}

/// In-memory [`ToolRegistry`].
#[derive(Default)]
pub struct InMemoryToolRegistry {
    tools: Mutex<BTreeMap<String, Arc<dyn Tool>>>,
}

impl InMemoryToolRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a tool; rejects empty or duplicate names.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for an empty name and
    /// [`VeyraError::Conflict`] for a duplicate name.
    pub fn register(&self, tool: Arc<dyn Tool>) -> Result<(), VeyraError> {
        let name = tool.descriptor().name;
        if name.trim().is_empty() {
            return Err(VeyraError::Validation(
                "tool name must not be empty".to_owned(),
            ));
        }
        let mut tools = self
            .tools
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if tools.contains_key(&name) {
            return Err(VeyraError::Conflict(format!("duplicate tool: {name}")));
        }
        tools.insert(name, tool);
        Ok(())
    }
}

#[async_trait]
impl ToolRegistry for InMemoryToolRegistry {
    fn descriptors(&self, policy: &ToolPolicy) -> Vec<ToolDescriptor> {
        let tools = self
            .tools
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        policy
            .allowed_tools
            .iter()
            .filter_map(|name| tools.get(name).map(|tool| tool.descriptor()))
            .collect()
    }

    fn get(&self, name: &str) -> Option<Arc<dyn Tool>> {
        self.tools
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(name)
            .cloned()
    }
}

/// In-memory [`ToolExecutor`] delegating to an [`InMemoryToolRegistry`].
pub struct InMemoryToolExecutor {
    registry: Arc<InMemoryToolRegistry>,
}

impl InMemoryToolExecutor {
    /// Creates an executor backed by `registry`.
    #[must_use]
    pub fn new(registry: Arc<InMemoryToolRegistry>) -> Self {
        Self { registry }
    }
}

#[async_trait]
impl ToolExecutor for InMemoryToolExecutor {
    async fn execute(
        &self,
        tool: &str,
        ctx: ToolContext,
        args: serde_json::Value,
    ) -> Result<ToolOutput, ToolError> {
        let Some(handle) = self.registry.get(tool) else {
            return Err(ToolError::new(
                "tool_not_found",
                format!("unknown tool: {tool}"),
            ));
        };
        handle.execute(ctx, args).await
    }
}

/// In-memory [`SecretStore`] fake with configurable capability reporting.
pub struct InMemorySecretStore {
    capability: SecretStoreCapability,
    entries: Mutex<BTreeMap<String, Vec<u8>>>,
}

impl InMemorySecretStore {
    /// Creates an empty secret store reporting `capability`.
    #[must_use]
    pub fn new(capability: SecretStoreCapability) -> Self {
        Self {
            capability,
            entries: Mutex::new(BTreeMap::new()),
        }
    }
}

impl SecretStore for InMemorySecretStore {
    fn get(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError> {
        Ok(self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(key.as_str())
            .cloned()
            .map(SecretBytes::new))
    }

    fn set(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(key.as_str().to_owned(), value.expose_secret().to_vec());
        Ok(())
    }

    fn delete(&self, key: &SecretKey) -> Result<(), PlatformError> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(key.as_str());
        Ok(())
    }

    fn capability(&self) -> SecretStoreCapability {
        self.capability.clone()
    }
}

/// Deterministic test estimator. It performs no resource policy; it echoes known
/// artifact sizes, reports unknown memory/performance and the configured fit class.
/// Used only to test selection/contract invariants before estimator v0 (M3-08/D-18).
pub struct FakeResourceEstimator {
    version: String,
    fit: FitClass,
}

impl FakeResourceEstimator {
    /// Creates a fake estimator with the given version and fit classification.
    #[must_use]
    pub fn new(version: impl Into<String>, fit: FitClass) -> Self {
        Self {
            version: version.into(),
            fit,
        }
    }
}

impl ResourceEstimator for FakeResourceEstimator {
    fn estimator_version(&self) -> &str {
        &self.version
    }

    fn estimate(&self, input: EstimateInput) -> Result<ResourceEstimate, VeyraError> {
        let known_size = input
            .artifact_metadata
            .file_size_bytes
            .or(input.candidate.expected_size_bytes);
        let (source, confidence) = if known_size.is_some() {
            (EstimateSource::EstimatedClass, Confidence::Medium)
        } else {
            (EstimateSource::Unknown, Confidence::Unknown)
        };
        let warnings = match self.fit {
            FitClass::Tight => vec![EstimateWarning {
                code: "tight_memory".to_owned(),
                message: "model may fit tightly".to_owned(),
            }],
            FitClass::WillNotFit => vec![EstimateWarning {
                code: "will_not_fit".to_owned(),
                message: "model does not fit the target budget".to_owned(),
            }],
            _ => Vec::new(),
        };
        Ok(ResourceEstimate {
            estimator_version: self.version.clone(),
            policy_version: input.policy.policy_version,
            candidate: input.candidate,
            target: input.target,
            download: SizeValue {
                bytes: known_size,
                source,
                confidence,
            },
            installed_disk: SizeRange {
                min_bytes: known_size,
                max_bytes: known_size,
                source,
                confidence,
            },
            staging_peak: SizeValue {
                bytes: None,
                source: EstimateSource::Unknown,
                confidence: Confidence::Unknown,
            },
            free_space_required: SizeValue {
                bytes: None,
                source: EstimateSource::Unknown,
                confidence: Confidence::Unknown,
            },
            ram: MemoryRange::unknown("fake estimator does not compute memory"),
            vram: MemoryRange::unknown("fake estimator does not compute memory"),
            unified_memory: false,
            performance: PerformanceEstimate::unknown(),
            fit: self.fit,
            assumptions: vec![crate::selection::EstimateAssumption {
                code: "fake_estimator".to_owned(),
                message: "deterministic test estimator; no resource policy".to_owned(),
            }],
            warnings,
            computed_at: input.now,
        })
    }

    fn plan_profile(&self, _input: ProfilePlanInput) -> Result<ResourcePlan, VeyraError> {
        Ok(ResourcePlan {
            llm: None,
            stt: None,
            tts: None,
            peak_ram: MemoryRange::unknown("fake estimator does not compute memory"),
            peak_vram: MemoryRange::unknown("fake estimator does not compute memory"),
            notes: vec!["fake estimator: no profile resource policy".to_owned()],
        })
    }
}

struct SessionRecord {
    session: SelectionSession,
    plan_id: Option<ConfirmationId>,
}

struct SelectionStateData {
    sessions: BTreeMap<SelectionSessionId, SessionRecord>,
    plans: BTreeMap<ConfirmationId, InstallPlan>,
    current_hardware_fingerprint: String,
}

/// In-memory [`SelectionService`] state machine implementing the canonical selection
/// order: choose → estimate → preflight → confirm (only when preflight passed and the
/// estimate is not stale) → persisted `InstallPlan` by `ConfirmationId`.
pub struct InMemorySelectionService {
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGenerator>,
    estimator: Arc<dyn ResourceEstimator>,
    hardware: HardwareProfile,
    runtime: RuntimeCapabilities,
    runtime_descriptor: RuntimeDescriptor,
    policy_version: String,
    state: Mutex<SelectionStateData>,
}

impl InMemorySelectionService {
    /// Creates the in-memory selection service with explicit dependencies.
    #[must_use]
    pub fn new(
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        estimator: Arc<dyn ResourceEstimator>,
        hardware: HardwareProfile,
        runtime: RuntimeCapabilities,
        runtime_descriptor: RuntimeDescriptor,
        policy_version: impl Into<String>,
    ) -> Self {
        let fingerprint = hardware.fingerprint.clone();
        Self {
            clock,
            ids,
            estimator,
            hardware,
            runtime,
            runtime_descriptor,
            policy_version: policy_version.into(),
            state: Mutex::new(SelectionStateData {
                sessions: BTreeMap::new(),
                plans: BTreeMap::new(),
                current_hardware_fingerprint: fingerprint,
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, SelectionStateData> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Returns a persisted `InstallPlan` by confirmation id, if confirmed.
    #[must_use]
    pub fn get_plan(&self, confirmation: &ConfirmationId) -> Option<InstallPlan> {
        self.lock().plans.get(confirmation).cloned()
    }

    /// Test hook simulating a hardware-profile change after an estimate was computed.
    pub fn set_current_hardware_fingerprint(&self, fingerprint: impl Into<String>) {
        self.lock().current_hardware_fingerprint = fingerprint.into();
    }

    /// Returns whether a persisted plan is stale relative to current inputs.
    #[must_use]
    pub fn plan_is_stale(&self, confirmation: &ConfirmationId) -> bool {
        let state = self.lock();
        let Some(plan) = state.plans.get(confirmation) else {
            return true;
        };
        let Some(record) = state.sessions.get(&plan.selection_session_id) else {
            return true;
        };
        let current = self.build_current_snapshot(
            &record.session,
            &plan.candidate,
            &state.current_hardware_fingerprint,
        );
        plan.estimate_inputs.is_stale(&current)
    }

    fn current_fingerprint(&self) -> String {
        self.lock().current_hardware_fingerprint.clone()
    }

    fn build_current_snapshot(
        &self,
        session: &SelectionSession,
        candidate: &CandidateRef,
        fingerprint: &str,
    ) -> crate::selection::EstimateInputsSnapshot {
        crate::selection::EstimateInputsSnapshot {
            hardware_profile_id: session.target.hardware_profile_id.clone(),
            hardware_fingerprint: fingerprint.to_owned(),
            runtime_descriptor: self.runtime_descriptor.clone(),
            candidate: candidate.clone(),
            estimator_version: self.estimator.estimator_version().to_owned(),
            policy_version: self.policy_version.clone(),
        }
    }

    fn compute_estimate(
        &self,
        session: &SelectionSession,
        candidate: &CandidateRef,
    ) -> Result<ResourceEstimate, VeyraError> {
        let input = EstimateInput {
            candidate: candidate.clone(),
            artifact_metadata: ModelArtifactMetadata {
                architecture: None,
                quantization: None,
                parameter_count: None,
                context_length: None,
                file_size_bytes: candidate.expected_size_bytes,
                format: Some(candidate.format),
            },
            hardware: self.hardware.clone(),
            target: session.target.clone(),
            runtime: self.runtime.clone(),
            calibration: CalibrationSnapshot::default(),
            policy: EstimationPolicy {
                policy_version: self.policy_version.clone(),
            },
            now: self.clock.now(),
        };
        self.estimator.estimate(input)
    }

    fn build_preflight(estimate: &ResourceEstimate, candidate: &CandidateRef) -> InstallPreflight {
        let mut blockers = Vec::new();
        let mut warnings = Vec::new();
        if candidate.expected_size_bytes.is_none() {
            blockers.push(PreflightIssue {
                code: "artifact_size_unknown".to_owned(),
                message: "primary artifact size is unknown; cannot confirm plan".to_owned(),
                details: None,
            });
        }
        if estimate.fit == FitClass::WillNotFit {
            blockers.push(PreflightIssue {
                code: "insufficient_memory".to_owned(),
                message: "model does not fit the target memory budget".to_owned(),
                details: None,
            });
        }
        if candidate.expected_sha256.is_none() {
            warnings.push(PreflightIssue {
                code: "publisher_hash_unavailable".to_owned(),
                message: "publisher hash unavailable; local hash requires acknowledgment"
                    .to_owned(),
                details: None,
            });
        }
        if estimate.fit == FitClass::Tight {
            warnings.push(PreflightIssue {
                code: "tight_memory".to_owned(),
                message: "model may fit tightly".to_owned(),
                details: None,
            });
        }
        if estimate.performance.source == EstimateSource::Unknown {
            warnings.push(PreflightIssue {
                code: "performance_unmeasured".to_owned(),
                message: "performance is unknown (unmeasured)".to_owned(),
                details: None,
            });
        }
        InstallPreflight {
            ok: blockers.is_empty(),
            blockers,
            warnings,
        }
    }
}

#[async_trait]
impl SelectionService for InMemorySelectionService {
    async fn create_session(
        &self,
        request: CreateSelectionSession,
    ) -> Result<SelectionSession, VeyraError> {
        let now = self.clock.now();
        let session = SelectionSession {
            id: SelectionSessionId::new_v7(self.ids.as_ref()),
            target: request.target,
            profile_id: request.profile_id,
            role: request.role,
            mode: request.mode,
            state: SelectionState::Draft,
            candidates: Vec::new(),
            chosen: None,
            estimate: None,
            estimate_inputs: None,
            preflight: None,
            created_at: now,
            updated_at: now,
            expires_at: Timestamp::from_unix_millis(
                now.unix_millis().saturating_add(FAKE_SESSION_TTL_MS),
            ),
        };
        self.lock().sessions.insert(
            session.id.clone(),
            SessionRecord {
                session: session.clone(),
                plan_id: None,
            },
        );
        Ok(session)
    }

    async fn candidates(&self, id: &SelectionSessionId) -> Result<Vec<Recommendation>, VeyraError> {
        let state = self.lock();
        let Some(record) = state.sessions.get(id) else {
            return Err(VeyraError::NotFound("selection session".to_owned()));
        };
        Ok(record.session.candidates.clone())
    }

    async fn choose(
        &self,
        id: &SelectionSessionId,
        candidate: CandidateRef,
    ) -> Result<SelectionSession, VeyraError> {
        let now = self.clock.now();
        let snapshot = {
            let state = self.lock();
            let Some(record) = state.sessions.get(id) else {
                return Err(VeyraError::NotFound("selection session".to_owned()));
            };
            if now > record.session.expires_at {
                return Err(VeyraError::Conflict("selection_expired".to_owned()));
            }
            if matches!(
                record.session.state,
                SelectionState::Confirmed
                    | SelectionState::Downloading
                    | SelectionState::Verifying
                    | SelectionState::Installed
                    | SelectionState::Cancelled
                    | SelectionState::Failed
            ) {
                return Err(VeyraError::Conflict(
                    "selection session cannot change candidate".to_owned(),
                ));
            }
            if candidate.role != record.session.role {
                return Err(VeyraError::Validation("candidate_role_mismatch".to_owned()));
            }
            record.session.clone()
        };
        let estimate = self.compute_estimate(&snapshot, &candidate)?;
        let estimate_inputs = crate::selection::EstimateInputsSnapshot {
            hardware_profile_id: snapshot.target.hardware_profile_id.clone(),
            hardware_fingerprint: snapshot.target.hardware_fingerprint.clone(),
            runtime_descriptor: self.runtime_descriptor.clone(),
            candidate: candidate.clone(),
            estimator_version: estimate.estimator_version.clone(),
            policy_version: estimate.policy_version.clone(),
        };
        let mut state = self.lock();
        let Some(record) = state.sessions.get_mut(id) else {
            return Err(VeyraError::NotFound("selection session".to_owned()));
        };
        record.session.chosen = Some(candidate);
        record.session.estimate = Some(estimate);
        record.session.estimate_inputs = Some(estimate_inputs);
        record.session.preflight = None;
        record.session.state = SelectionState::CandidateChosen;
        record.session.updated_at = now;
        Ok(record.session.clone())
    }

    async fn preflight(&self, id: &SelectionSessionId) -> Result<InstallPreflight, VeyraError> {
        let now = self.clock.now();
        let (session, candidate) = {
            let state = self.lock();
            let Some(record) = state.sessions.get(id) else {
                return Err(VeyraError::NotFound("selection session".to_owned()));
            };
            let Some(candidate) = record.session.chosen.clone() else {
                return Err(VeyraError::Conflict("candidate_not_chosen".to_owned()));
            };
            (record.session.clone(), candidate)
        };
        let fingerprint = self.current_fingerprint();
        let current = self.build_current_snapshot(&session, &candidate, &fingerprint);
        if let Some(saved) = &session.estimate_inputs
            && saved.is_stale(&current)
        {
            let preflight = InstallPreflight {
                ok: false,
                blockers: vec![PreflightIssue {
                    code: "selection_stale".to_owned(),
                    message: "estimate is stale; choose the candidate again".to_owned(),
                    details: None,
                }],
                warnings: Vec::new(),
            };
            let mut state = self.lock();
            if let Some(record) = state.sessions.get_mut(id) {
                record.session.preflight = Some(preflight.clone());
                record.session.updated_at = now;
            }
            return Ok(preflight);
        }
        let estimate = self.compute_estimate(&session, &candidate)?;
        let preflight = Self::build_preflight(&estimate, &candidate);
        let mut state = self.lock();
        let Some(record) = state.sessions.get_mut(id) else {
            return Err(VeyraError::NotFound("selection session".to_owned()));
        };
        record.session.estimate = Some(estimate);
        record.session.preflight = Some(preflight.clone());
        record.session.state = if preflight.ok {
            SelectionState::PreflightPassed
        } else {
            SelectionState::CandidateChosen
        };
        record.session.updated_at = now;
        Ok(preflight)
    }

    async fn confirm(
        &self,
        id: &SelectionSessionId,
        actor: Actor,
        license_acceptance: Option<LicenseAcceptance>,
    ) -> Result<InstallPlan, VeyraError> {
        let now = self.clock.now();
        let (session, candidate, estimate, estimate_inputs) = {
            let state = self.lock();
            let Some(record) = state.sessions.get(id) else {
                return Err(VeyraError::NotFound("selection session".to_owned()));
            };
            let session = record.session.clone();
            if session.state != SelectionState::PreflightPassed {
                return Err(VeyraError::Conflict("preflight_not_passed".to_owned()));
            }
            let Some(preflight) = &session.preflight else {
                return Err(VeyraError::Conflict("preflight_not_passed".to_owned()));
            };
            if !preflight.ok {
                return Err(VeyraError::Conflict("preflight_not_passed".to_owned()));
            }
            let (Some(candidate), Some(estimate), Some(estimate_inputs)) = (
                session.chosen.clone(),
                session.estimate.clone(),
                session.estimate_inputs.clone(),
            ) else {
                return Err(VeyraError::Conflict("candidate_not_chosen".to_owned()));
            };
            (session, candidate, estimate, estimate_inputs)
        };
        let fingerprint = self.current_fingerprint();
        let current = self.build_current_snapshot(&session, &candidate, &fingerprint);
        if estimate_inputs.is_stale(&current) {
            return Err(VeyraError::Conflict("selection_stale".to_owned()));
        }
        let Some(size_bytes) = candidate.expected_size_bytes else {
            return Err(VeyraError::Validation("artifact_size_unknown".to_owned()));
        };
        let display_name = candidate
            .artifact_path
            .rsplit('/')
            .next()
            .unwrap_or("model")
            .to_owned();
        let plan = InstallPlan {
            id: ConfirmationId::new_v7(self.ids.as_ref()),
            selection_session_id: session.id.clone(),
            target: session.target.clone(),
            candidate: candidate.clone(),
            artifacts: vec![PlannedArtifact {
                path: candidate.artifact_path.clone(),
                size_bytes,
                expected_sha256: candidate.expected_sha256.clone(),
                hash_source: candidate.hash_source,
            }],
            destination_rel_path: format!("sha256/{}", session.id),
            default_display_name: display_name,
            license_acceptance,
            estimate_snapshot: estimate,
            estimate_inputs,
            confirmed_by: actor,
            confirmed_at: now,
        };
        let mut state = self.lock();
        state.plans.insert(plan.id.clone(), plan.clone());
        if let Some(record) = state.sessions.get_mut(id) {
            record.plan_id = Some(plan.id.clone());
            record.session.state = SelectionState::Confirmed;
            record.session.updated_at = now;
        }
        Ok(plan)
    }

    async fn session(&self, id: &SelectionSessionId) -> Result<SelectionSession, VeyraError> {
        let state = self.lock();
        state
            .sessions
            .get(id)
            .map(|record| record.session.clone())
            .ok_or_else(|| VeyraError::NotFound("selection session".to_owned()))
    }
}

/// In-memory [`DownloadManager`] fake that only accepts persisted confirmed plans.
pub struct InMemoryDownloadManager {
    selection: Arc<InMemorySelectionService>,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGenerator>,
    jobs: Mutex<BTreeMap<DownloadJobId, DownloadJob>>,
}

impl InMemoryDownloadManager {
    /// Creates a fake download manager referencing the selection service that stores
    /// confirmed plans.
    #[must_use]
    pub fn new(
        selection: Arc<InMemorySelectionService>,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
    ) -> Self {
        Self {
            selection,
            clock,
            ids,
            jobs: Mutex::new(BTreeMap::new()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<DownloadJobId, DownloadJob>> {
        self.jobs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait]
impl DownloadManager for InMemoryDownloadManager {
    async fn start(&self, confirmation: &ConfirmationId) -> Result<DownloadJob, VeyraError> {
        let Some(plan) = self.selection.get_plan(confirmation) else {
            return Err(VeyraError::Conflict(
                "install_plan_not_confirmed".to_owned(),
            ));
        };
        if self.selection.plan_is_stale(confirmation) {
            return Err(VeyraError::Conflict("selection_stale".to_owned()));
        }
        let now = self.clock.now();
        let total = plan.artifacts.iter().fold(0_u64, |sum, artifact| {
            sum.saturating_add(artifact.size_bytes)
        });
        let job = DownloadJob {
            id: DownloadJobId::new_v7(self.ids.as_ref()),
            selection_session_id: plan.selection_session_id.clone(),
            confirmation_id: confirmation.clone(),
            state: DownloadJobState::Queued,
            bytes_total: Some(total),
            bytes_done: 0,
            error_code: None,
            created_at: now,
            updated_at: now,
            completed_at: None,
        };
        self.lock().insert(job.id.clone(), job.clone());
        Ok(job)
    }

    async fn pause(&self, job: &DownloadJobId) -> Result<(), VeyraError> {
        let mut jobs = self.lock();
        let Some(record) = jobs.get_mut(job) else {
            return Err(VeyraError::NotFound("download job".to_owned()));
        };
        if !matches!(
            record.state,
            DownloadJobState::Queued | DownloadJobState::Downloading
        ) {
            return Err(VeyraError::Conflict(
                "download job cannot be paused".to_owned(),
            ));
        }
        record.state = DownloadJobState::Paused;
        record.updated_at = self.clock.now();
        Ok(())
    }

    async fn cancel(&self, job: &DownloadJobId, _delete_partial: bool) -> Result<(), VeyraError> {
        let mut jobs = self.lock();
        let Some(record) = jobs.get_mut(job) else {
            return Err(VeyraError::NotFound("download job".to_owned()));
        };
        if matches!(
            record.state,
            DownloadJobState::Completed | DownloadJobState::Cancelled
        ) {
            return Err(VeyraError::Conflict(
                "download job already terminal".to_owned(),
            ));
        }
        let now = self.clock.now();
        record.state = DownloadJobState::Cancelled;
        record.updated_at = now;
        record.completed_at = Some(now);
        Ok(())
    }

    async fn resume(&self, job: &DownloadJobId) -> Result<DownloadJob, VeyraError> {
        let mut jobs = self.lock();
        let Some(record) = jobs.get_mut(job) else {
            return Err(VeyraError::NotFound("download job".to_owned()));
        };
        if record.state != DownloadJobState::Paused {
            return Err(VeyraError::Conflict(
                "download job is not paused".to_owned(),
            ));
        }
        record.state = DownloadJobState::Queued;
        record.updated_at = self.clock.now();
        Ok(record.clone())
    }

    async fn job(&self, id: &DownloadJobId) -> Result<DownloadJob, VeyraError> {
        self.lock()
            .get(id)
            .cloned()
            .ok_or_else(|| VeyraError::NotFound("download job".to_owned()))
    }
}

/// Deterministic [`VerificationService`] fake: checks size and SHA-256 and never
/// registers anything.
#[derive(Debug, Default, Clone, Copy)]
pub struct FakeVerificationService;

impl VerificationService for FakeVerificationService {
    fn verify(
        &self,
        staged: &StagedArtifact,
        expected: &PlannedArtifact,
    ) -> Result<VerifiedArtifact, VeyraError> {
        let Some(size_bytes) = staged.size_bytes else {
            return Err(VeyraError::Validation("integrity_mismatch".to_owned()));
        };
        if size_bytes != expected.size_bytes {
            return Err(VeyraError::Validation("integrity_mismatch".to_owned()));
        }
        let Some(sha256) = staged.sha256.clone() else {
            return Err(VeyraError::Validation("integrity_mismatch".to_owned()));
        };
        crate::model::validate_sha256(&sha256)?;
        if let Some(expected_sha) = &expected.expected_sha256
            && expected_sha != &sha256
        {
            return Err(VeyraError::Validation("integrity_mismatch".to_owned()));
        }
        let hash_source = match expected.hash_source {
            Some(HashSource::PublisherLfs) if expected.expected_sha256.is_some() => {
                HashSource::PublisherLfs
            }
            _ => HashSource::LocallyComputed,
        };
        Ok(VerifiedArtifact {
            path: staged.path.clone(),
            size_bytes,
            sha256,
            hash_source,
        })
    }
}

struct RegistryState {
    identities: BTreeMap<ModelIdentityId, ModelIdentity>,
    installations: BTreeMap<InstallationId, Installation>,
    licenses: Vec<LicenseAcceptance>,
    profiles: BTreeMap<ProfileId, AssistantProfile>,
}

/// In-memory [`ModelRegistry`] fake that requires a verified artifact.
pub struct InMemoryModelRegistry {
    state: Mutex<RegistryState>,
}

impl InMemoryModelRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Mutex::new(RegistryState {
                identities: BTreeMap::new(),
                installations: BTreeMap::new(),
                licenses: Vec::new(),
                profiles: BTreeMap::new(),
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, RegistryState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Stores a profile for lookup tests.
    pub fn insert_profile(&self, profile: AssistantProfile) {
        self.lock().profiles.insert(profile.id.clone(), profile);
    }

    /// Returns the number of registered installations.
    #[must_use]
    pub fn installation_count(&self) -> usize {
        self.lock().installations.len()
    }

    /// Returns recorded license acceptances.
    #[must_use]
    pub fn license_acceptances(&self) -> Vec<LicenseAcceptance> {
        self.lock().licenses.clone()
    }
}

impl Default for InMemoryModelRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ModelRegistry for InMemoryModelRegistry {
    async fn register(
        &self,
        registration: VerifiedRegistration,
    ) -> Result<Installation, VeyraError> {
        registration.identity.validate()?;
        registration.installation.validate()?;
        if registration.installation.identity_id != registration.identity.id {
            return Err(VeyraError::Validation(
                "installation identity_id does not match identity".to_owned(),
            ));
        }
        if registration.verified_artifact.sha256 != registration.identity.artifact_sha256
            || registration.verified_artifact.size_bytes
                != registration.identity.artifact_size_bytes
        {
            return Err(VeyraError::Validation(
                "verified artifact does not match identity".to_owned(),
            ));
        }
        let mut state = self.lock();
        state
            .identities
            .insert(registration.identity.id.clone(), registration.identity);
        state.installations.insert(
            registration.installation.id.clone(),
            registration.installation.clone(),
        );
        if let Some(license) = registration.license_acceptance {
            state.licenses.push(license);
        }
        Ok(registration.installation)
    }

    async fn get_installation(
        &self,
        id: &InstallationId,
    ) -> Result<Option<Installation>, VeyraError> {
        Ok(self.lock().installations.get(id).cloned())
    }

    async fn get_profile(&self, id: &ProfileId) -> Result<Option<AssistantProfile>, VeyraError> {
        Ok(self.lock().profiles.get(id).cloned())
    }
}

/// In-memory [`HardwareProbe`] fake returning a fixed fixture profile.
pub struct FakeHardwareProbe {
    profile: HardwareProfile,
    calls: AtomicU64,
}

impl FakeHardwareProbe {
    /// Creates a probe returning `profile`.
    #[must_use]
    pub fn new(profile: HardwareProfile) -> Self {
        Self {
            profile,
            calls: AtomicU64::new(0),
        }
    }

    /// Returns how many times `profile` was called.
    #[must_use]
    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl HardwareProbe for FakeHardwareProbe {
    async fn profile(&self, _refresh: bool) -> Result<HardwareProfile, VeyraError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.profile.clone())
    }
}

/// In-memory [`ModelSource`] fake (single discovery port; never ranks).
pub struct InMemoryModelSource {
    repos: Mutex<Vec<ModelRepoInfo>>,
}

impl InMemoryModelSource {
    /// Creates a source containing `repos`.
    #[must_use]
    pub fn new(repos: Vec<ModelRepoInfo>) -> Self {
        Self {
            repos: Mutex::new(repos),
        }
    }
}

#[async_trait]
impl ModelSource for InMemoryModelSource {
    fn id(&self) -> &'static str {
        "in-memory"
    }

    async fn search(&self, query: ModelSearchQuery) -> Result<ModelSearchPage, VeyraError> {
        let needle = query.query.to_lowercase();
        let repos = self
            .repos
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut items: Vec<ModelRepoInfo> = repos
            .iter()
            .filter(|repo| needle.is_empty() || repo.repo_id.to_lowercase().contains(&needle))
            .filter(|repo| {
                query.license.as_ref().is_none_or(|license| {
                    repo.license
                        .as_ref()
                        .is_some_and(|info| &info.id == license)
                })
            })
            .cloned()
            .collect();
        if let Some(limit) = query.limit {
            items.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        }
        Ok(ModelSearchPage {
            items,
            next_cursor: None,
        })
    }

    async fn inspect(
        &self,
        repo_id: &str,
        revision: Option<&str>,
    ) -> Result<ModelRepoInfo, VeyraError> {
        let repos = self
            .repos
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        repos
            .iter()
            .find(|repo| {
                repo.repo_id == repo_id
                    && revision
                        .is_none_or(|revision| repo.revision_sha.as_deref() == Some(revision))
            })
            .cloned()
            .ok_or_else(|| VeyraError::NotFound("repository".to_owned()))
    }

    async fn resolve_artifact(&self, spec: ArtifactSpec) -> Result<ResolvedArtifact, VeyraError> {
        let repos = self
            .repos
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let exists = repos.iter().any(|repo| {
            repo.repo_id == spec.repo_id
                && repo.revision_sha.as_deref() == Some(spec.revision.as_str())
        });
        if !exists {
            return Err(VeyraError::NotFound("repository".to_owned()));
        }
        Ok(ResolvedArtifact {
            path: spec.path,
            size_bytes: None,
            sha256: None,
            hash_source: None,
            download_url: None,
        })
    }
}

struct SingleEventStream {
    event: Option<InferenceEvent>,
}

impl futures_core::Stream for SingleEventStream {
    type Item = InferenceEvent;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        std::task::Poll::Ready(self.event.take())
    }
}

/// Minimal [`InferenceRuntime`] stub used to prove runtime manager forwarding in tests.
pub struct StubInferenceRuntime {
    descriptor: RuntimeDescriptor,
    handle: ModelHandle,
    next_event: InferenceEvent,
}

impl StubInferenceRuntime {
    /// Creates a stub runtime returning `next_event` as a single-event stream.
    #[must_use]
    pub fn new(
        descriptor: RuntimeDescriptor,
        handle: ModelHandle,
        next_event: InferenceEvent,
    ) -> Self {
        Self {
            descriptor,
            handle,
            next_event,
        }
    }
}

#[async_trait]
impl InferenceRuntime for StubInferenceRuntime {
    fn descriptor(&self) -> RuntimeDescriptor {
        self.descriptor.clone()
    }

    async fn probe(&self) -> Result<RuntimeHealth, VeyraError> {
        Ok(RuntimeHealth::healthy())
    }

    async fn capabilities(
        &self,
        _model: &ModelIdentity,
    ) -> Result<RuntimeCapabilities, VeyraError> {
        Ok(RuntimeCapabilities::minimal(4096))
    }

    async fn ensure_loaded(&self, _installation: &Installation) -> Result<ModelHandle, VeyraError> {
        Ok(self.handle.clone())
    }

    async fn unload(&self, _handle: &ModelHandle) -> Result<(), VeyraError> {
        Ok(())
    }

    async fn generate(
        &self,
        _handle: &ModelHandle,
        _request: InferenceRequest,
        _cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError> {
        Ok(Box::pin(SingleEventStream {
            event: Some(self.next_event.clone()),
        }))
    }
}

/// Scripted in-memory [`InferenceRuntime`] for engine and port tests.
///
/// Unlike [`StubInferenceRuntime`], which emits one fixed event, this fake supports
/// queued scripted streams (including cancellation, tool-call and stream-error
/// scenarios), configurable health/capability/token/embedding results, injected
/// operation errors and inspection of requests and loaded handles. It is available in
/// unit tests and behind the non-default `test-util` feature so `veyra-engine` — which
/// may depend only on `veyra-core` — can exercise streaming, cancellation and tool-call
/// behavior without depending on `veyra-inference` or its `MockBackend`.
///
/// It performs no I/O, loads no model and is never a production runtime. A pre-cancelled
/// `generate` returns a stream containing only `Finished { reason: Cancelled }` without
/// consuming a queued script; mid-stream cancellation discards buffered events and emits
/// `Finished { reason: Cancelled }` next. Malformed `ToolCallCompleted` JSON normalizes
/// to a terminal [`VeyraError::Protocol`] error.
#[derive(Debug, Clone)]
pub struct ScriptedInferenceRuntime {
    descriptor: RuntimeDescriptor,
    state: Arc<Mutex<ScriptedRuntimeState>>,
}

#[derive(Debug)]
struct ScriptedRuntimeState {
    probe_result: Result<RuntimeHealth, VeyraError>,
    capabilities_result: Result<RuntimeCapabilities, VeyraError>,
    load_error: Option<VeyraError>,
    unload_error: Option<VeyraError>,
    generate_error: Option<VeyraError>,
    count_tokens_result: Result<Option<u32>, VeyraError>,
    embed_result: Result<EmbedResponse, VeyraError>,
    next_handle_sequence: u64,
    loaded: BTreeMap<ModelHandleId, ModelHandle>,
    scripts: VecDeque<Vec<InferenceEvent>>,
    requests: Vec<InferenceRequest>,
    generate_calls: u64,
}

impl ScriptedInferenceRuntime {
    /// Creates a scripted runtime with `descriptor`.
    ///
    /// Defaults: healthy probe, conservative `RuntimeCapabilities::minimal(4096)`,
    /// deterministic unique load handles, `Ok(None)` token counting and unsupported
    /// embeddings.
    #[must_use]
    pub fn new(descriptor: RuntimeDescriptor) -> Self {
        Self {
            descriptor,
            state: Arc::new(Mutex::new(ScriptedRuntimeState {
                probe_result: Ok(RuntimeHealth::healthy()),
                capabilities_result: Ok(RuntimeCapabilities::minimal(4096)),
                load_error: None,
                unload_error: None,
                generate_error: None,
                count_tokens_result: Ok(None),
                embed_result: Err(VeyraError::Unsupported("embeddings".to_owned())),
                next_handle_sequence: 0,
                loaded: BTreeMap::new(),
                scripts: VecDeque::new(),
                requests: Vec::new(),
                generate_calls: 0,
            })),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ScriptedRuntimeState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Sets the result returned by [`InferenceRuntime::probe`].
    pub fn set_probe_result(&self, result: Result<RuntimeHealth, VeyraError>) {
        self.lock().probe_result = result;
    }

    /// Sets a successful probe health report.
    pub fn set_health(&self, health: RuntimeHealth) {
        self.set_probe_result(Ok(health));
    }

    /// Sets the result returned by [`InferenceRuntime::capabilities`].
    pub fn set_capabilities_result(&self, result: Result<RuntimeCapabilities, VeyraError>) {
        self.lock().capabilities_result = result;
    }

    /// Sets successful capabilities returned for any model.
    pub fn set_capabilities(&self, capabilities: RuntimeCapabilities) {
        self.set_capabilities_result(Ok(capabilities));
    }

    /// Configures an error returned by [`InferenceRuntime::ensure_loaded`].
    pub fn set_load_error(&self, error: Option<VeyraError>) {
        self.lock().load_error = error;
    }

    /// Configures an error returned by [`InferenceRuntime::unload`].
    pub fn set_unload_error(&self, error: Option<VeyraError>) {
        self.lock().unload_error = error;
    }

    /// Configures an error returned by [`InferenceRuntime::generate`] before a script is
    /// consumed.
    pub fn set_generate_error(&self, error: Option<VeyraError>) {
        self.lock().generate_error = error;
    }

    /// Sets the result returned by [`InferenceRuntime::count_tokens`].
    pub fn set_count_tokens_result(&self, result: Result<Option<u32>, VeyraError>) {
        self.lock().count_tokens_result = result;
    }

    /// Sets the result returned by [`InferenceRuntime::embed`].
    pub fn set_embed_result(&self, result: Result<EmbedResponse, VeyraError>) {
        self.lock().embed_result = result;
    }

    /// Enqueues a scripted event sequence, validated by the single-terminal rule.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the script is empty, has no terminal
    /// `Finished`/`Error` event, has multiple terminal events or has events after one.
    pub fn enqueue_events(&self, events: Vec<InferenceEvent>) -> Result<(), VeyraError> {
        validate_scripted_events(&events)?;
        self.lock().scripts.push_back(events);
        Ok(())
    }

    /// Enqueues a single terminal stream error.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] if the generated script fails validation.
    pub fn enqueue_error(&self, error: VeyraError) -> Result<(), VeyraError> {
        self.enqueue_events(vec![InferenceEvent::Error { error }])
    }

    /// Returns the number of queued scripts not yet consumed.
    #[must_use]
    pub fn queued_script_count(&self) -> usize {
        self.lock().scripts.len()
    }

    /// Returns all requests passed to [`InferenceRuntime::generate`] in call order.
    #[must_use]
    pub fn requests(&self) -> Vec<InferenceRequest> {
        self.lock().requests.clone()
    }

    /// Returns the most recent request passed to [`InferenceRuntime::generate`].
    #[must_use]
    pub fn last_request(&self) -> Option<InferenceRequest> {
        self.lock().requests.last().cloned()
    }

    /// Returns all currently loaded handles in identifier order.
    #[must_use]
    pub fn loaded_handles(&self) -> Vec<ModelHandle> {
        self.lock().loaded.values().cloned().collect()
    }

    /// Returns how many times `generate` was invoked with a loaded handle (including
    /// pre-cancelled calls and calls rejected by a configured generate error).
    #[must_use]
    pub fn generate_call_count(&self) -> u64 {
        self.lock().generate_calls
    }
}

impl Default for ScriptedInferenceRuntime {
    /// Creates a scripted runtime using [`fixture_runtime_descriptor`].
    fn default() -> Self {
        Self::new(fixture_runtime_descriptor())
    }
}

#[async_trait]
impl InferenceRuntime for ScriptedInferenceRuntime {
    fn descriptor(&self) -> RuntimeDescriptor {
        self.descriptor.clone()
    }

    async fn probe(&self) -> Result<RuntimeHealth, VeyraError> {
        self.lock().probe_result.clone()
    }

    async fn capabilities(
        &self,
        _model: &ModelIdentity,
    ) -> Result<RuntimeCapabilities, VeyraError> {
        self.lock().capabilities_result.clone()
    }

    async fn ensure_loaded(&self, installation: &Installation) -> Result<ModelHandle, VeyraError> {
        installation.validate()?;
        let mut state = self.lock();
        if let Some(error) = state.load_error.clone() {
            return Err(error);
        }
        let handle = next_scripted_handle(&mut state.next_handle_sequence, installation)?;
        state.loaded.insert(handle.id.clone(), handle.clone());
        Ok(handle)
    }

    async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError> {
        let mut state = self.lock();
        if let Some(error) = state.unload_error.clone() {
            return Err(error);
        }
        if state
            .loaded
            .get(&handle.id)
            .is_some_and(|loaded| loaded == handle)
        {
            state.loaded.remove(&handle.id);
            Ok(())
        } else {
            Err(VeyraError::ModelNotFound(format!(
                "model handle {} is not loaded",
                handle.id
            )))
        }
    }

    async fn generate(
        &self,
        handle: &ModelHandle,
        request: InferenceRequest,
        cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError> {
        let mut state = self.lock();
        if !state
            .loaded
            .get(&handle.id)
            .is_some_and(|loaded| loaded == handle)
        {
            return Err(VeyraError::ModelNotFound(format!(
                "model handle {} is not loaded",
                handle.id
            )));
        }
        state.requests.push(request);
        state.generate_calls = state.generate_calls.saturating_add(1);
        if cancel.is_cancelled() {
            return Ok(Box::pin(ScriptedInferenceStream::new(Vec::new(), cancel)));
        }
        if let Some(error) = state.generate_error.clone() {
            return Err(error);
        }
        let Some(events) = state.scripts.pop_front() else {
            return Err(VeyraError::Internal(
                "scripted runtime has no queued scripted response".to_owned(),
            ));
        };
        Ok(Box::pin(ScriptedInferenceStream::new(events, cancel)))
    }

    async fn count_tokens(
        &self,
        handle: &ModelHandle,
        _messages: &[ChatMessage],
        _tools: &[ToolSchema],
    ) -> Result<Option<u32>, VeyraError> {
        let state = self.lock();
        ensure_scripted_loaded(&state.loaded, handle)?;
        state.count_tokens_result.clone()
    }

    async fn embed(
        &self,
        handle: &ModelHandle,
        _request: EmbedRequest,
    ) -> Result<EmbedResponse, VeyraError> {
        let state = self.lock();
        ensure_scripted_loaded(&state.loaded, handle)?;
        state.embed_result.clone()
    }
}

fn validate_scripted_events(events: &[InferenceEvent]) -> Result<(), VeyraError> {
    if events.is_empty() {
        return Err(VeyraError::Validation(
            "scripted runtime script must contain at least one event".to_owned(),
        ));
    }
    let terminal_count = events
        .iter()
        .filter(|event| scripted_is_terminal(event))
        .count();
    if terminal_count != 1 {
        return Err(VeyraError::Validation(
            "scripted runtime script must contain exactly one terminal event".to_owned(),
        ));
    }
    let Some(last) = events.last() else {
        return Err(VeyraError::Validation(
            "scripted runtime script must contain at least one event".to_owned(),
        ));
    };
    if !scripted_is_terminal(last) {
        return Err(VeyraError::Validation(
            "scripted runtime script must end with its terminal event".to_owned(),
        ));
    }
    Ok(())
}

fn scripted_is_terminal(event: &InferenceEvent) -> bool {
    matches!(
        event,
        InferenceEvent::Finished { .. } | InferenceEvent::Error { .. }
    )
}

fn next_scripted_handle(
    counter: &mut u64,
    installation: &Installation,
) -> Result<ModelHandle, VeyraError> {
    let next = counter.checked_add(1).ok_or_else(|| {
        VeyraError::ResourceExhausted("scripted handle sequence exhausted".to_owned())
    })?;
    let id = ModelHandleId::parse(format!("mh_00000000-0000-7000-8000-{next:012x}"))?;
    *counter = next;
    Ok(ModelHandle {
        id,
        installation_id: installation.id.clone(),
        model_identity_id: installation.identity_id.clone(),
    })
}

fn ensure_scripted_loaded(
    loaded: &BTreeMap<ModelHandleId, ModelHandle>,
    handle: &ModelHandle,
) -> Result<(), VeyraError> {
    if loaded
        .get(&handle.id)
        .is_some_and(|existing| existing == handle)
    {
        Ok(())
    } else {
        Err(VeyraError::ModelNotFound(format!(
            "model handle {} is not loaded",
            handle.id
        )))
    }
}

struct ScriptedInferenceStream {
    pending: VecDeque<InferenceEvent>,
    cancel: CancellationToken,
    terminal_emitted: bool,
}

impl ScriptedInferenceStream {
    fn new(events: Vec<InferenceEvent>, cancel: CancellationToken) -> Self {
        Self {
            pending: events.into(),
            cancel,
            terminal_emitted: false,
        }
    }
}

impl futures_core::Stream for ScriptedInferenceStream {
    type Item = InferenceEvent;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        _context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.terminal_emitted {
            return std::task::Poll::Ready(None);
        }
        if this.cancel.is_cancelled() {
            this.terminal_emitted = true;
            this.pending.clear();
            return std::task::Poll::Ready(Some(InferenceEvent::Finished {
                reason: crate::conversation::FinishReason::Cancelled,
            }));
        }
        let Some(event) = this.pending.pop_front() else {
            this.terminal_emitted = true;
            return std::task::Poll::Ready(None);
        };
        if let InferenceEvent::ToolCallCompleted { arguments_json, .. } = &event
            && serde_json::from_str::<serde_json::Value>(arguments_json).is_err()
        {
            this.terminal_emitted = true;
            this.pending.clear();
            return std::task::Poll::Ready(Some(InferenceEvent::Error {
                error: VeyraError::Protocol("malformed tool arguments".to_owned()),
            }));
        }
        if scripted_is_terminal(&event) {
            this.terminal_emitted = true;
        }
        std::task::Poll::Ready(Some(event))
    }
}

/// A fixture candidate referencing a Hugging Face artifact with a known size and hash.
#[must_use]
pub fn fixture_candidate() -> CandidateRef {
    CandidateRef {
        source: ModelSourceKind::HuggingFace,
        repo_id: Some("Qwen/Qwen3-8B-GGUF".to_owned()),
        revision: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        artifact_path: "model-Q4_K_M.gguf".to_owned(),
        role: ModelRole::Llm,
        format: ModelFormat::Gguf,
        expected_size_bytes: Some(1024),
        expected_sha256: Some("a".repeat(64)),
        hash_source: Some(HashSource::PublisherLfs),
    }
}

/// Fixture runtime capabilities (conservative, no fabricated advanced features).
#[must_use]
pub fn fixture_runtime_capabilities() -> RuntimeCapabilities {
    RuntimeCapabilities::minimal(4096)
}

/// Fixture runtime descriptor for the mock runtime.
#[must_use]
pub fn fixture_runtime_descriptor() -> RuntimeDescriptor {
    RuntimeDescriptor {
        id: "mock".to_owned(),
        name: "Mock Runtime".to_owned(),
        version: "0.1.0".to_owned(),
        kind: crate::capabilities::RuntimeKind::Mock,
    }
}

/// Fixture license acceptance accepted by local admin.
#[must_use]
pub fn fixture_license_acceptance(now: Timestamp) -> LicenseAcceptance {
    LicenseAcceptance {
        revision: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        license_id: "apache-2.0".to_owned(),
        license_name: Some("Apache License 2.0".to_owned()),
        license_url: None,
        accepted_at: now,
        accepted_by: Actor::LocalAdmin,
        accepted_via: AcceptanceVia::Onboarding,
        license_text_hash: None,
    }
}

/// Fixture model candidate used by recommendation contract tests.
#[must_use]
pub fn fixture_model_candidate() -> ModelCandidate {
    ModelCandidate {
        candidate: fixture_candidate(),
        model_name: "Qwen3 8B".to_owned(),
        license: Some(LicenseInfo {
            id: "apache-2.0".to_owned(),
            name: Some("Apache License 2.0".to_owned()),
            url: None,
            gated: GatedState::NotGated,
        }),
        metadata: ModelArtifactMetadata {
            architecture: Some("qwen3".to_owned()),
            quantization: Some("Q4_K_M".to_owned()),
            parameter_count: Some(8_000_000_000),
            context_length: Some(32_768),
            file_size_bytes: Some(1024),
            format: Some(ModelFormat::Gguf),
        },
    }
}

/// Fixture recommendation request targeting the host.
#[must_use]
pub fn fixture_recommendation_request(
    target: TargetDeviceRef,
    profile_id: Option<ProfileId>,
) -> RecommendationRequest {
    RecommendationRequest {
        target,
        profile_id,
        role: ModelRole::Llm,
        task: TaskProfile::Chat,
        license_policy: crate::selection::LicensePolicy::default(),
        constraints: crate::selection::SelectionConstraints::default(),
        policy: crate::selection::SelectionPolicy {
            policy_version: "selection-v0".to_owned(),
            min_auto_rating: crate::selection::RatingTier::GoodMatch,
            min_auto_confidence: Confidence::Medium,
            allow_tight_auto: false,
            require_publisher_hash_for_auto: true,
        },
    }
}

/// Fixture selection mode helper.
#[must_use]
pub fn fixture_selection_session_request(target: TargetDeviceRef) -> CreateSelectionSession {
    CreateSelectionSession {
        target,
        profile_id: None,
        role: ModelRole::Llm,
        mode: SelectionMode::LocalImport,
    }
}

/// Fixture staged artifact matching a planned artifact.
#[must_use]
pub fn fixture_staged_artifact(planned: &PlannedArtifact) -> StagedArtifact {
    StagedArtifact {
        path: "models/.staging/model-Q4_K_M.gguf".to_owned(),
        size_bytes: Some(planned.size_bytes),
        sha256: planned.expected_sha256.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::{FakeClock, FakeIdGenerator};
    use crate::ports::{Clock, IdGenerator};
    use crate::time::Timestamp;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn fake_clock_is_deterministic_and_advances() {
        let start = UNIX_EPOCH + Duration::from_secs(1);
        let clock = FakeClock::new(start);
        assert_eq!(clock.now(), start);
        clock.advance(Duration::from_millis(250));
        assert_eq!(clock.now(), start + Duration::from_millis(250));
        let later = UNIX_EPOCH + Duration::from_secs(5);
        clock.set(later);
        assert_eq!(clock.now(), later);
        assert_eq!(Clock::now(&clock), Timestamp::from_unix_millis(5_000));
    }

    #[test]
    fn fake_clock_clamps_pre_epoch_times() {
        let before_epoch = UNIX_EPOCH
            .checked_sub(Duration::from_secs(1))
            .unwrap_or(UNIX_EPOCH);
        let clock = FakeClock::new(before_epoch);
        assert_eq!(clock.now(), UNIX_EPOCH);
    }

    #[test]
    fn fake_clock_saturates_without_panicking() {
        let clock = FakeClock::new(UNIX_EPOCH);
        clock.advance(Duration::MAX);
        let maximum = UNIX_EPOCH + Duration::from_millis(super::MAX_FAKE_MILLIS);
        assert_eq!(clock.now(), maximum);
        clock.advance(Duration::from_secs(1));
        assert_eq!(clock.now(), maximum);
    }

    #[test]
    fn fake_id_generator_is_sequential_and_prefixed() {
        let generator = FakeIdGenerator::new("dev");
        assert_eq!(generator.next_id(), "dev_0000000000000001");
        assert_eq!(generator.next_id(), "dev_0000000000000002");
        assert_eq!(generator.next_id(), "dev_0000000000000003");
    }

    #[test]
    fn fake_uuid_generator_emits_valid_v7() {
        let generator = FakeIdGenerator::new("x");
        let uuid = IdGenerator::next_uuid_v7(&generator);
        assert_eq!(uuid, "00000000-0000-7000-8000-000000000001");
        let parsed = crate::ids::ConversationId::parse(&uuid).expect("valid uuid v7");
        assert_eq!(parsed.as_str(), uuid);
    }

    mod scripted_runtime {
        use futures::StreamExt;
        use futures::executor::block_on;
        use tokio_util::sync::CancellationToken;

        use crate::capabilities::RuntimeCapabilities;
        use crate::conversation::FinishReason;
        use crate::error::VeyraError;
        use crate::ids::{InstallationId, RequestId};
        use crate::inference::{
            ChatMessage, InferenceEvent, InferenceRequest, SamplingParams, ToolChoice,
        };
        use crate::installation::Installation;
        use crate::ports::InferenceRuntime;
        use crate::testing::{
            FakeIdGenerator, ScriptedInferenceRuntime, fixture_installation,
            fixture_model_identity, fixture_runtime_descriptor,
        };
        use crate::time::Timestamp;

        fn installation() -> Installation {
            let now = Timestamp::from_unix_millis(1_000);
            let identity = fixture_model_identity(now);
            let id = InstallationId::new_v7(&FakeIdGenerator::new("inst"));
            fixture_installation(id, identity.id, now)
        }

        fn request() -> InferenceRequest {
            InferenceRequest {
                request_id: RequestId::parse("req_00000000-0000-7000-8000-000000000001")
                    .expect("request id"),
                messages: vec![ChatMessage::user("hello")],
                tools: Vec::new(),
                tool_choice: ToolChoice::Auto,
                response_format: None,
                sampling: SamplingParams::default(),
                context_window: None,
            }
        }

        #[test]
        fn scripted_runtime_streams_queued_scripts_and_tracks_state() {
            block_on(async {
                let runtime = ScriptedInferenceRuntime::default();
                assert_eq!(runtime.descriptor(), fixture_runtime_descriptor());
                assert_eq!(
                    runtime.descriptor().kind,
                    crate::capabilities::RuntimeKind::Mock
                );
                assert!(runtime.probe().await.expect("probe").healthy);

                let installation = installation();
                let model = fixture_model_identity(Timestamp::from_unix_millis(1_000));
                assert_eq!(
                    runtime.capabilities(&model).await.expect("capabilities"),
                    RuntimeCapabilities::minimal(4096)
                );

                let handle = runtime.ensure_loaded(&installation).await.expect("load");
                assert!(handle.id.as_str().starts_with("mh_"));
                assert_eq!(runtime.loaded_handles(), vec![handle.clone()]);

                runtime
                    .enqueue_events(vec![
                        InferenceEvent::TextDelta {
                            text: "hi".to_owned(),
                        },
                        InferenceEvent::Finished {
                            reason: FinishReason::Stop,
                        },
                    ])
                    .expect("enqueue");
                assert_eq!(runtime.queued_script_count(), 1);
                let stream = runtime
                    .generate(&handle, request(), CancellationToken::new())
                    .await
                    .expect("generate");
                let events: Vec<InferenceEvent> = stream.collect().await;
                assert_eq!(
                    events,
                    vec![
                        InferenceEvent::TextDelta {
                            text: "hi".to_owned(),
                        },
                        InferenceEvent::Finished {
                            reason: FinishReason::Stop,
                        },
                    ]
                );
                assert_eq!(runtime.queued_script_count(), 0);
                assert_eq!(runtime.generate_call_count(), 1);
                assert_eq!(runtime.requests(), vec![request()]);
                assert_eq!(runtime.last_request(), Some(request()));

                assert!(matches!(
                    runtime
                        .generate(&handle, request(), CancellationToken::new())
                        .await,
                    Err(VeyraError::Internal(_))
                ));

                runtime.unload(&handle).await.expect("unload");
                assert_eq!(runtime.loaded_handles(), Vec::new());
                assert!(matches!(
                    runtime
                        .generate(&handle, request(), CancellationToken::new())
                        .await,
                    Err(VeyraError::ModelNotFound(_))
                ));
                assert!(matches!(
                    runtime.unload(&handle).await,
                    Err(VeyraError::ModelNotFound(_))
                ));
            });
        }

        #[test]
        fn scripted_runtime_handles_cancellation_and_injected_errors() {
            block_on(async {
                let runtime = ScriptedInferenceRuntime::new(fixture_runtime_descriptor());
                let handle = runtime.ensure_loaded(&installation()).await.expect("load");

                runtime
                    .enqueue_events(vec![
                        InferenceEvent::TextDelta {
                            text: "buffered".to_owned(),
                        },
                        InferenceEvent::Finished {
                            reason: FinishReason::Stop,
                        },
                    ])
                    .expect("enqueue");
                let cancelled = CancellationToken::new();
                cancelled.cancel();
                let stream = runtime
                    .generate(&handle, request(), cancelled)
                    .await
                    .expect("pre-cancelled generate");
                let events: Vec<InferenceEvent> = stream.collect().await;
                assert_eq!(
                    events,
                    vec![InferenceEvent::Finished {
                        reason: FinishReason::Cancelled,
                    }]
                );
                assert_eq!(
                    runtime.queued_script_count(),
                    1,
                    "pre-cancelled call must not consume a queued script"
                );

                let token = CancellationToken::new();
                let mut stream = runtime
                    .generate(&handle, request(), token.clone())
                    .await
                    .expect("generate");
                assert_eq!(
                    stream.next().await,
                    Some(InferenceEvent::TextDelta {
                        text: "buffered".to_owned(),
                    })
                );
                token.cancel();
                assert_eq!(
                    stream.next().await,
                    Some(InferenceEvent::Finished {
                        reason: FinishReason::Cancelled,
                    })
                );
                assert_eq!(stream.next().await, None);

                runtime
                    .enqueue_error(VeyraError::RuntimeUnavailable("offline".to_owned()))
                    .expect("enqueue error");
                let stream = runtime
                    .generate(&handle, request(), CancellationToken::new())
                    .await
                    .expect("error stream");
                let events: Vec<InferenceEvent> = stream.collect().await;
                assert_eq!(
                    events,
                    vec![InferenceEvent::Error {
                        error: VeyraError::RuntimeUnavailable("offline".to_owned()),
                    }]
                );

                runtime.set_generate_error(Some(VeyraError::Timeout("slow".to_owned())));
                assert!(matches!(
                    runtime
                        .generate(&handle, request(), CancellationToken::new())
                        .await,
                    Err(VeyraError::Timeout(_))
                ));
                assert_eq!(runtime.generate_call_count(), 4);
            });
        }

        #[test]
        fn scripted_runtime_validates_scripts_and_normalizes_malformed_tool_json() {
            block_on(async {
                let runtime = ScriptedInferenceRuntime::default();
                assert!(matches!(
                    runtime.enqueue_events(Vec::new()),
                    Err(VeyraError::Validation(_))
                ));
                assert!(matches!(
                    runtime.enqueue_events(vec![InferenceEvent::TextDelta {
                        text: "no terminal".to_owned(),
                    }]),
                    Err(VeyraError::Validation(_))
                ));
                assert!(matches!(
                    runtime.enqueue_events(vec![
                        InferenceEvent::Finished {
                            reason: FinishReason::Stop,
                        },
                        InferenceEvent::Finished {
                            reason: FinishReason::Stop,
                        },
                    ]),
                    Err(VeyraError::Validation(_))
                ));
                assert!(matches!(
                    runtime.enqueue_events(vec![
                        InferenceEvent::Finished {
                            reason: FinishReason::Stop,
                        },
                        InferenceEvent::TextDelta {
                            text: "late".to_owned(),
                        },
                    ]),
                    Err(VeyraError::Validation(_))
                ));
                assert_eq!(runtime.queued_script_count(), 0);

                let handle = runtime.ensure_loaded(&installation()).await.expect("load");
                runtime
                    .enqueue_events(vec![
                        InferenceEvent::TextDelta {
                            text: "calling".to_owned(),
                        },
                        InferenceEvent::ToolCallCompleted {
                            index: 0,
                            id: "call_bad".to_owned(),
                            name: "time.now".to_owned(),
                            arguments_json: "{\"tz\":".to_owned(),
                        },
                        InferenceEvent::Finished {
                            reason: FinishReason::ToolCalls,
                        },
                    ])
                    .expect("enqueue malformed tool script");
                let stream = runtime
                    .generate(&handle, request(), CancellationToken::new())
                    .await
                    .expect("generate");
                let events: Vec<InferenceEvent> = stream.collect().await;
                assert_eq!(events.len(), 2);
                assert_eq!(
                    events[0],
                    InferenceEvent::TextDelta {
                        text: "calling".to_owned(),
                    }
                );
                assert!(matches!(
                    &events[1],
                    InferenceEvent::Error {
                        error: VeyraError::Protocol(message),
                    } if message == "malformed tool arguments"
                ));
            });
        }

        #[test]
        fn scripted_runtime_configures_results_and_rejects_unloaded_handles() {
            block_on(async {
                let runtime = ScriptedInferenceRuntime::default();
                let handle = runtime.ensure_loaded(&installation()).await.expect("load");
                assert_eq!(
                    runtime
                        .count_tokens(&handle, &[], &[])
                        .await
                        .expect("count tokens"),
                    None
                );
                assert!(matches!(
                    runtime
                        .embed(
                            &handle,
                            crate::inference::EmbedRequest {
                                input: vec!["x".to_owned()],
                            }
                        )
                        .await,
                    Err(VeyraError::Unsupported(_))
                ));
                runtime.set_count_tokens_result(Ok(Some(7)));
                assert_eq!(
                    runtime
                        .count_tokens(&handle, &[], &[])
                        .await
                        .expect("configured count tokens"),
                    Some(7)
                );
                let embed_response = crate::inference::EmbedResponse {
                    vectors: vec![vec![0.5]],
                    usage: None,
                };
                runtime.set_embed_result(Ok(embed_response.clone()));
                assert_eq!(
                    runtime
                        .embed(
                            &handle,
                            crate::inference::EmbedRequest {
                                input: vec!["x".to_owned()],
                            }
                        )
                        .await
                        .expect("configured embed"),
                    embed_response
                );

                runtime.set_load_error(Some(VeyraError::RuntimeUnavailable("load".to_owned())));
                assert!(matches!(
                    runtime.ensure_loaded(&installation()).await,
                    Err(VeyraError::RuntimeUnavailable(_))
                ));
                runtime.set_unload_error(Some(VeyraError::Internal("unload".to_owned())));
                assert!(matches!(
                    runtime.unload(&handle).await,
                    Err(VeyraError::Internal(_))
                ));
                runtime.set_unload_error(None);
                runtime.unload(&handle).await.expect("unload");
                assert!(matches!(
                    runtime.count_tokens(&handle, &[], &[]).await,
                    Err(VeyraError::ModelNotFound(_))
                ));
                assert!(matches!(
                    runtime
                        .embed(
                            &handle,
                            crate::inference::EmbedRequest {
                                input: vec!["x".to_owned()],
                            }
                        )
                        .await,
                    Err(VeyraError::ModelNotFound(_))
                ));
            });
        }
    }
}
