# Veyra — Interface Contracts

- **Status:** Phase 0 baseline; **Proposed** (validated by Phase 1 contract tests and spikes)
- **Date:** 2026-12-24
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md), [DATA_FLOW.md](DATA_FLOW.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md)

This document is the canonical contract reference for Phase 1. Signatures are indicative
Rust/JSON shapes; exact names may be adjusted in Phase 1 with an ADR only if they change
meaning. Wire formats are versioned (`protocol_version = "1.0"`).

## 1. Identifiers and shared value types

| Type | Format | Notes |
|---|---|---|
| `HostId` | `host_` + 32 hex chars | Stable per host installation; derived from host public key fingerprint |
| `DeviceId` | `dev_` + 32 hex chars | Assigned at pairing; bound to device public key |
| `ConversationId` | UUIDv7 string | Host-generated; time-ordered |
| `TurnId` | UUIDv7 string | Host-generated |
| `MessageId` | UUIDv7 string | Host-generated |
| `ModelIdentityId` | `mid_` + 64 hex chars | SHA-256 of canonical identity tuple (see §2.1); immutable |
| `InstallationId` | `inst_` + UUIDv7 | Local installation record |
| `ModelHandleId` | `mh_` + UUIDv7 | Ephemeral runtime load handle |
| `EventId` | `evt_` + UUIDv7 | Per emitted event |
| Timestamps | RFC 3339 UTC, millisecond precision | e.g. `2026-12-24T21:00:00.000Z` |
| Hashes | lowercase hex | SHA-256 = 64 chars |
| Revisions | 40-char git commit SHA | Never a branch or tag for downloads |

## 2. Domain model (in `veyra-core`)

### 2.1 Model identity (immutable)

```rust
pub struct ModelIdentity {
    pub id: ModelIdentityId,
    pub source: ModelSourceKind,          // HuggingFace | LocalFile | (future)
    pub repo_id: Option<String>,          // e.g. "Qwen/Qwen3-8B-GGUF"
    pub revision: Option<String>,         // pinned 40-char commit SHA
    pub artifact_path: String,            // e.g. "Qwen3-8B-Q4_K_M.gguf"
    pub artifact_sha256: String,          // verified before registration
    pub artifact_size_bytes: u64,
    pub format: ModelFormat,              // Gguf | Safetensors | Onnx | (allowlisted)
    pub role: ModelRole,                  // Llm | Stt | Tts | Embedding | VisionProjector
    pub architecture: Option<String>,     // from metadata, e.g. "qwen3"
    pub quantization: Option<String>,     // e.g. "Q4_K_M"
    pub parameter_count: Option<u64>,
    pub context_length: Option<u32>,
    pub license: Option<LicenseInfo>,     // { id, name?, url?, gated }
    pub created_at: Timestamp,
}

pub enum ModelRole { Llm, Stt, Tts, Embedding, VisionProjector }
```

Canonical identity tuple hashed to produce `ModelIdentityId`:
`source | repo_id | revision | artifact_path | artifact_sha256 | format | role | architecture`.
Any change to weights or metadata that affects those fields yields a new identity.
STT, LLM and TTS are separate roles and separate installations; a model artifact has one
primary role (a multimodal projector is a separate `VisionProjector` artifact linked to an
LLM installation).

### 2.2 Installation and display name

```rust
pub struct Installation {
    pub id: InstallationId,
    pub identity_id: ModelIdentityId,
    pub display_name: String,             // user-editable, 1..=80 grapheme clusters
    pub enabled: bool,
    pub default_for: Vec<TaskProfile>,    // e.g. [Chat, ToolCalling]
    pub local_path: PathBuf,              // host-local, never sent on the wire
    pub verification: VerificationState,  // Verified { sha256, verified_at } | Missing | Corrupt
    pub installed_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Rules:

- `display_name` is presentation only. Lookups, deduplication, protocol addressing and
  logs use `InstallationId` / `ModelIdentityId`.
- Renaming updates only `display_name` and `updated_at`.
- Two installations may share a display name; clients disambiguate with short identity/quant.
- Removing an installation never removes a model file still referenced by another
  installation unless the user explicitly deletes the file.

### 2.3 Assistant profile

```rust
pub struct AssistantProfile {
    pub id: ProfileId,
    pub name: String,
    pub kind: ProfileKind,                 // General | Coding | Custom
    pub system_instructions: Option<String>,
    pub bindings: RoleBindings,            // llm, embedding
    pub voice_input: VoiceInputSettings,   // independent, default disabled
    pub voice_output: VoiceOutputSettings, // independent, default disabled
    pub tool_policy: ToolPolicy,           // allowed tools + default permission mode
    pub memory_enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct RoleBindings {
    pub llm: Option<InstallationId>,
    pub embedding: Option<InstallationId>,
}

pub struct VoiceInputSettings {
    pub enabled: bool,                     // default false
    pub stt_installation_id: Option<InstallationId>,
    pub language: Option<String>,          // BCP-47 or "auto"
    pub retain_audio: bool,                // default false
}

pub struct VoiceOutputSettings {
    pub enabled: bool,                     // default false
    pub tts_installation_id: Option<InstallationId>,
    pub voice_id: Option<String>,
    pub speed: Option<f32>,
}
```

Profiles are independent of model identities, display names and devices. The initial
profiles are **General Assistant** (`General`) and **Coding Assistant** (`Coding`). Voice
input and voice output are independent: either may be enabled without the other, both
default off, and enabling one requires a verified `Stt`/`Tts` installation respectively.
Missing voice models block only that voice capability; they never block text chat and never
trigger a cloud fallback. One LLM may serve both initial profiles.

### 2.4 Conversation, turn, message

```rust
pub struct Conversation {
    pub id: ConversationId,
    pub title: Option<String>,
    pub profile_id: Option<ProfileId>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub last_seq: u64,                     // monotonic per conversation
    pub deleted_at: Option<Timestamp>,
}

pub struct Turn {
    pub id: TurnId,
    pub conversation_id: ConversationId,
    pub seq: u64,
    pub model_identity_id: ModelIdentityId,
    pub installation_id: InstallationId,
    pub profile_id: Option<ProfileId>,
    pub status: TurnStatus,                // Queued | Running | Completed | Cancelled | Failed | Interrupted
    pub finish_reason: Option<FinishReason>,
    pub error: Option<WireError>,
    pub usage: Option<Usage>,
    pub created_at: Timestamp,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
}

pub enum MessageRole { User, Assistant, Tool, System }
pub enum ContentPart { Text(String), ImageRef(AttachmentId), AudioRef(AttachmentId) }
pub struct Message {
    pub id: MessageId,
    pub conversation_id: ConversationId,
    pub turn_id: TurnId,
    pub seq: u64,
    pub role: MessageRole,
    pub content: Vec<ContentPart>,
    pub reasoning: Option<String>,
    pub tool_call_id: Option<String>,
    pub tool_name: Option<String>,
    pub created_at: Timestamp,
}
```

### 2.5 Permissions

```rust
pub struct PermissionRequest {
    pub device_id: DeviceId,
    pub conversation_id: ConversationId,
    pub turn_id: TurnId,
    pub tool: String,
    pub action: String,                    // e.g. "read_file"
    pub scope: PermissionScope,            // e.g. Paths(["/home/me/notes"]), ClipboardRead, NetworkHost("...")
    pub risk: RiskLevel,                   // Low | Medium | High
    pub summary: String,                   // human-readable, redacted
    pub arguments_preview: Option<String>, // redacted preview for the prompt
}

pub enum PermissionDecision {
    AllowOnce,
    AllowForScope { expires_at: Option<Timestamp> }, // persisted grant, revocable
    Deny { reason: Option<String> },
}
```

### 2.6 Capabilities

```rust
pub struct RuntimeCapabilities {
    pub streaming: bool,
    pub tool_calling: ToolCallingSupport,  // None | Native { parallel: bool } | PromptFallback(flagged)
    pub json_schema: bool,
    pub reasoning: bool,
    pub vision: bool,
    pub audio_input: bool,
    pub embeddings: bool,
    pub context_window: u32,
    pub max_output_tokens: Option<u32>,
    pub backends: Vec<AccelerationBackend>, // Cpu, Cuda, Metal, Vulkan, Rocm, Sycl, OpenCl, Npu
    pub supports_hot_unload: bool,
}
```

Capabilities are discovered per runtime and per model; the engine degrades explicitly
(e.g. does not offer tool calls when `tool_calling == None`, unless a flagged prompt fallback
is enabled by the user in a later phase).

## 3. Inference port

```rust
#[async_trait]
pub trait InferenceRuntime: Send + Sync {
    fn descriptor(&self) -> RuntimeDescriptor; // id, name, version, kind (Managed | External | Mock)
    async fn probe(&self) -> Result<RuntimeHealth, VeyraError>;
    async fn capabilities(&self, model: &ModelIdentity) -> Result<RuntimeCapabilities, VeyraError>;
    async fn load(&self, spec: LoadModelRequest) -> Result<ModelHandle, VeyraError>;
    async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError>;
    async fn generate(
        &self,
        handle: &ModelHandle,
        request: InferenceRequest,
        cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError>;
    async fn embed(&self, handle: &ModelHandle, request: EmbedRequest)
        -> Result<EmbedResponse, VeyraError> {
        Err(VeyraError::Unsupported("embeddings"))
    }
}
```

Normalized request/events:

```rust
pub struct InferenceRequest {
    pub request_id: RequestId,
    pub messages: Vec<ChatMessage>,        // roles: system, user, assistant, tool
    pub tools: Vec<ToolSchema>,            // empty when tools unsupported/not permitted
    pub tool_choice: ToolChoice,           // Auto | None | Required | Named(String)
    pub response_format: Option<ResponseFormat>, // Text | JsonObject | JsonSchema(Value)
    pub sampling: SamplingParams,          // temperature, top_p, top_k, max_tokens, stop, seed, reasoning_effort
    pub context_window: Option<u32>,
}

pub enum InferenceEvent {
    TextDelta { text: String },
    ReasoningDelta { text: String },
    ToolCallDelta { index: u32, id: Option<String>, name: Option<String>, arguments_delta: String },
    ToolCallCompleted { index: u32, id: String, name: String, arguments_json: String },
    Usage { prompt_tokens: u32, completion_tokens: u32, total_tokens: u32 },
    Finished { reason: FinishReason },     // Stop | Length | ToolCalls | Cancelled | ContentFilter
    Error { error: VeyraError },
}

pub type InferenceStream = Pin<Box<dyn Stream<Item = InferenceEvent> + Send + 'static>>;
```

Adapter contract rules (tested by a shared suite):

1. `generate` returns once generation is accepted; events stream until exactly one
   `Finished` or `Error`; nothing follows it.
2. Cancellation via `cancel` produces `Finished { reason: Cancelled }` promptly and stops
   upstream work.
3. Tool-call arguments are emitted as valid JSON by `ToolCallCompleted`; malformed JSON is an
   `Error`, never executed.
4. `Usage` is emitted when the runtime provides it; absent usage is `None`, never fabricated.
5. Adapter errors map to `VeyraError`; no runtime-specific error strings leak as codes.
6. The mock runtime can replay scripted event sequences for every test case.

### 3.1 Runtime manager

The manager is not a separate port; it is a `veyra-inference` component used by the host:

```rust
impl RuntimeManager {
    pub async fn ensure_loaded(&self, installation: &Installation) -> Result<ModelHandle, VeyraError>;
    pub async fn generate(&self, handle: ModelHandle, req: InferenceRequest, cancel: CancellationToken)
        -> Result<InferenceStream, VeyraError>;
    pub async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError>;
    pub async fn health(&self) -> RuntimeHealth;
}
```

It enforces a bounded queue per loaded model, memory reservations, and a single writer to
the runtime's generation endpoint.

## 4. Other ports (summary)

```rust
#[async_trait] pub trait ConversationStore {
    async fn create_conversation(&self, c: NewConversation) -> Result<Conversation, VeyraError>;
    async fn get_conversation(&self, id: &ConversationId) -> Result<Option<Conversation>, VeyraError>;
    async fn append_message(&self, m: NewMessage) -> Result<Message, VeyraError>;
    async fn messages_after(&self, id: &ConversationId, after_seq: u64, limit: usize)
        -> Result<Vec<Message>, VeyraError>;
    async fn upsert_turn(&self, t: Turn) -> Result<(), VeyraError>;
    // list/rename/delete as specified in STORAGE_DESIGN.md
}

#[async_trait] pub trait MemoryStore {
    async fn remember(&self, item: NewMemoryItem) -> Result<MemoryItem, VeyraError>;
    async fn retrieve(&self, query: &str, limit: usize) -> Result<Vec<MemoryItem>, VeyraError>;
    async fn list(&self, filter: MemoryFilter) -> Result<Vec<MemoryItem>, VeyraError>;
    async fn update(&self, id: &MemoryId, patch: MemoryPatch) -> Result<MemoryItem, VeyraError>;
    async fn delete(&self, id: &MemoryId) -> Result<(), VeyraError>;
}

#[async_trait] pub trait PermissionGate {
    async fn authorize(&self, req: PermissionRequest) -> Result<PermissionDecision, VeyraError>;
    async fn list_grants(&self) -> Result<Vec<PermissionGrant>, VeyraError>;
    async fn revoke(&self, grant_id: &GrantId) -> Result<(), VeyraError>;
}

pub trait Tool: Send + Sync {
    fn descriptor(&self) -> ToolDescriptor; // name, description, JSON schema, permissions, risk, reversible
    fn execute(&self, ctx: ToolContext, args: serde_json::Value)
        -> BoxFuture<'_, Result<ToolOutput, ToolError>>;
}

#[async_trait] pub trait HardwareProbe {
    async fn profile(&self, refresh: bool) -> Result<HardwareProfile, VeyraError>;
}

#[async_trait] pub trait ModelSource {
    fn id(&self) -> &str;
    async fn search(&self, query: ModelSearchQuery) -> Result<ModelSearchPage, VeyraError>;
    async fn inspect(&self, repo_id: &str, revision: Option<&str>) -> Result<ModelRepoInfo, VeyraError>;
    async fn resolve_artifact(&self, spec: ArtifactSpec) -> Result<ResolvedArtifact, VeyraError>;
}

pub trait SecretStore: Send + Sync {
    fn get(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError>;
    fn set(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError>;
    fn delete(&self, key: &SecretKey) -> Result<(), PlatformError>;
    fn capability(&self) -> SecretStoreCapability; // OsKeychain | FileFallback | None
}
```

`HardwareProfile`, `ToolDescriptor`, `ToolOutput`, `ModelSearchQuery`, `ModelRepoInfo`,
`ResolvedArtifact` shapes are defined in §6 and in the respective research docs.

### 4.1 Model selection, estimation and installation ports (addendum, proposed)

These interfaces keep discovery, hardware profiling, estimation, recommendation, selection,
downloading, verification, model management and runtime logically separate (see
[MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md) §11). All take a
`TargetDeviceRef` so future distributed deployments can request device-specific results
without changing the engine.

```rust
pub struct TargetDeviceRef {
    pub device_id: DeviceId,               // host_id for the centralized host
    pub hardware_profile_id: ProfileSnapshotId,
    pub hardware_fingerprint: String,
}

pub struct ResourceEstimate {
    pub estimator_version: String,
    pub model_identity: ModelIdentity,
    pub target: TargetDeviceRef,
    pub download: SizeValue,               // { bytes, source, confidence }
    pub installed_disk: SizeRange,         // { min_bytes, max_bytes, includes_staging, confidence }
    pub ram: MemoryRange,                  // { min_bytes, recommended_bytes, confidence, basis }
    pub vram: MemoryRange,                 // { min_bytes, recommended_bytes, confidence, basis }
    pub unified_memory: bool,
    pub performance: PerformanceEstimate,  // ttft_ms, decode_tokens_per_second ranges + source
    pub fit: FitClass,                     // Comfortable | Tight | WillNotFit | Unknown
    pub assumptions: Vec<EstimateAssumption>,
    pub warnings: Vec<EstimateWarning>,
    pub computed_at: Timestamp,
}

pub enum EstimateSource { MeasuredThisDevice, MeasuredSimilarHardware, EstimatedClass, Unknown }
pub enum Confidence { High, Medium, Low, Unknown }

pub struct RecommendationRequest {
    pub target: TargetDeviceRef,
    pub profile_id: Option<ProfileId>,
    pub role: ModelRole,
    pub task: TaskProfile,
    pub license_policy: LicensePolicy,
    pub constraints: SelectionConstraints,
}

pub struct Recommendation {
    pub candidate: CandidateRef,           // { source, repo_id, revision, artifact_path, sha256? }
    pub rating: RatingTier,                // BestMatch | GoodMatch | Acceptable | NotRecommended
    pub score: Option<f32>,                // internal; UI shows tier + reasons
    pub confidence: Confidence,
    pub fit: FitClass,
    pub estimate: ResourceEstimate,
    pub reasons: Vec<String>,
    pub warnings: Vec<String>,
    pub breakdown: ScoreBreakdown,
}

#[async_trait] pub trait ModelDiscovery {
    async fn search(&self, q: ModelSearchQuery) -> Result<ModelSearchPage, VeyraError>;
    async fn inspect(&self, repo_id: &str, revision: Option<&str>) -> Result<ModelRepoInfo, VeyraError>;
}

pub trait ResourceEstimator: Send + Sync {
    fn estimator_version(&self) -> &str;
    fn estimate(&self, input: EstimateInput) -> Result<ResourceEstimate, VeyraError>;
    fn plan_profile(&self, input: ProfilePlanInput) -> Result<ResourcePlan, VeyraError>;
}

pub trait RecommendationEngine: Send + Sync {
    fn policy_version(&self) -> &str;
    fn recommend(&self, req: RecommendationRequest, candidates: Vec<ModelCandidate>,
                 estimates: &[ResourceEstimate]) -> Result<RecommendationSet, VeyraError>;
}

pub struct SelectionSession {
    pub id: SelectionSessionId,
    pub target: TargetDeviceRef,
    pub profile_id: Option<ProfileId>,
    pub role: ModelRole,
    pub mode: SelectionMode,               // HardwareRecommended | ManualSearch
    pub state: SelectionState,             // Draft | CandidatesReady | CandidateChosen | Confirmed | Downloading | Verifying | Installed | Cancelled | Failed
    pub chosen: Option<CandidateRef>,
    pub estimate: Option<ResourceEstimate>,
}

pub struct InstallPlan {
    pub selection_session_id: SelectionSessionId,
    pub target: TargetDeviceRef,
    pub model_identity: ModelIdentity,     // pre-registration draft with verified revision/hash
    pub artifacts: Vec<PlannedArtifact>,   // path, size, expected sha256
    pub destination_rel_path: String,
    pub default_display_name: String,
    pub license_acceptance: Option<LicenseAcceptance>,
    pub estimate_snapshot: ResourceEstimate,
    pub confirmed_by_device: DeviceId,
    pub confirmed_at: Timestamp,
}

pub struct InstallPreflight {
    pub ok: bool,
    pub blockers: Vec<PreflightIssue>,     // disk, runtime, format, license, hash missing...
    pub warnings: Vec<PreflightIssue>,     // tight memory, unmeasured performance...
}

#[async_trait] pub trait DownloadManager {
    async fn start(&self, plan: InstallPlan) -> Result<DownloadJob, VeyraError>;
    async fn pause(&self, job: &DownloadJobId) -> Result<(), VeyraError>;
    async fn cancel(&self, job: &DownloadJobId, delete_partial: bool) -> Result<(), VeyraError>;
    async fn resume(&self, job: &DownloadJobId) -> Result<DownloadJob, VeyraError>;
    async fn job(&self, id: &DownloadJobId) -> Result<DownloadJob, VeyraError>;
}

pub trait VerificationService: Send + Sync {
    fn verify(&self, staged: &StagedArtifact, expected: &PlannedArtifact)
        -> Result<VerifiedArtifact, VeyraError>;
}
```

`ModelCardData` (the UI-facing card contract) is defined in §6.1. The downloader accepts
only a confirmed `InstallPlan`; no API path may register an installation before
`VerificationService` succeeds.

## 5. Host–client protocol v1

Base path: `/v1`. Content type: `application/json; charset=utf-8` (SSE:
`text/event-stream`). All endpoints except `GET /v1/health` and pairing bootstrap require
device authentication and authorization.

### 5.1 Endpoint map

| Method | Path | Purpose | Scope |
|---|---|---|---|
| GET | `/v1/health` | Liveness (no sensitive data) | public |
| GET | `/v1/info` | Host ID, version, protocol versions, capabilities | authenticated |
| POST | `/v1/pairing/start` | Open pairing window; returns QR payload/code | local admin only |
| POST | `/v1/pairing/claim` | Client claim (QR secret or SPAKE2 message) | pairing window |
| POST | `/v1/pairing/confirm` | Complete key exchange, issue device credential | pairing window |
| GET | `/v1/devices` | List paired devices | `devices.read` |
| PATCH | `/v1/devices/{device_id}` | Rename / change scopes | `devices.manage` |
| DELETE | `/v1/devices/{device_id}` | Revoke device and sessions | `devices.manage` |
| GET | `/v1/hardware` | Current hardware profile | `hardware.read` |
| POST | `/v1/hardware/refresh` | Re-probe | `host.admin` |
| GET | `/v1/models` | Installed models (identity + display name + compatibility) | `models.read` |
| GET | `/v1/models/discover?query=&limit=&cursor=` | Search configured model source | `models.read` |
| GET | `/v1/models/inspect?repo_id=&revision=` | Normalized repo metadata + recommendation hints | `models.read` |
| POST | `/v1/models/import` | Register a local model file (path or upload reference) | `models.manage` |
| PATCH | `/v1/models/{installation_id}` | Rename display name / defaults / enabled | `models.manage` |
| DELETE | `/v1/models/{installation_id}?delete_files=false` | Remove installation | `models.manage` |
| POST | `/v1/models/{installation_id}/benchmark` | Start benchmark run | `models.manage` |
| GET | `/v1/models/recommendations?task=&limit=` | Ranked recommendations (Phase 2) | `models.read` |
| GET | `/v1/conversations` | List conversations | `chat` |
| POST | `/v1/conversations` | Create conversation | `chat` |
| GET | `/v1/conversations/{id}` | Conversation metadata | `chat` |
| PATCH | `/v1/conversations/{id}` | Rename / change profile | `chat` |
| DELETE | `/v1/conversations/{id}?delete_derived_memory=true` | Delete conversation | `chat` |
| GET | `/v1/conversations/{id}/messages?after_seq=&limit=` | Paginated messages | `chat` |
| POST | `/v1/conversations/{id}/turns` | Start a turn | `chat` |
| GET | `/v1/turns/{turn_id}/events` | SSE event stream (resumable) | `chat` |
| POST | `/v1/turns/{turn_id}/cancel` | Cancel a live turn | `chat` |
| POST | `/v1/turns/{turn_id}/permission` | Approve/deny a permission request | `chat` |
| GET | `/v1/memory` | List memory items | `memory.read` |
| POST | `/v1/memory` | Create memory item | `memory.write` |
| PATCH | `/v1/memory/{id}` | Edit memory item | `memory.write` |
| DELETE | `/v1/memory/{id}` | Delete memory item | `memory.write` |
| GET | `/v1/profiles` | List assistant profiles | `chat` |
| POST/PATCH/DELETE | `/v1/profiles[/{id}]` | Manage assistant profiles | `profiles.manage` |
| GET | `/v1/settings` | Non-secret settings | `settings.read` |
| PATCH | `/v1/settings` | Update non-secret settings | `settings.write` |
| POST | `/v1/export` | Create export archive | `data.export` |
| POST | `/v1/delete-all` | Delete all host data (confirmed) | `host.admin` |
| GET | `/v1/status` | Runtime/storage health summary | `host.admin` |
| GET | `/v1/selection/candidates?role=&profile_id=&mode=` | Hardware-based recommendations for the host (or `target_device_id`) | `models.read` |
| GET | `/v1/selection/search?query=&role=&format=&license=&limit=&cursor=` | Manual Hugging Face search/filter (discovery only) | `models.read` |
| POST | `/v1/selection/sessions` | Create a selection session for profile/role/mode | `models.read` |
| GET | `/v1/selection/sessions/{id}` | Session state, chosen candidate, estimate | `models.read` |
| POST | `/v1/selection/sessions/{id}/choose` | Choose a candidate; recomputes/validates estimate | `models.read` |
| POST | `/v1/selection/sessions/{id}/confirm` | Explicit confirmation → `InstallPlan` + preflight | `models.manage` |
| POST | `/v1/models/estimate` | Estimate a candidate (repo/revision/artifact) for a target | `models.read` |
| POST | `/v1/models/import/preflight` | Preflight for a local model file | `models.manage` |
| POST | `/v1/downloads` | Start download from a confirmed `InstallPlan` | `models.manage` |
| GET | `/v1/downloads/{job_id}` | Download job state/progress | `models.manage` |
| POST | `/v1/downloads/{job_id}/pause` | Pause download | `models.manage` |
| POST | `/v1/downloads/{job_id}/cancel` | Cancel (optionally delete partial) | `models.manage` |
| POST | `/v1/downloads/{job_id}/resume` | Resume download | `models.manage` |
| GET | `/v1/models/{installation_id}/card` | Model-card data for an installation | `models.read` |

Notes: existing `/v1/profiles` endpoints carry the addendum fields (kind, role bindings,
independent voice input/output settings). Selection/estimate endpoints take an optional
`target_device_id` (defaults to the
host; future distributed use). Download progress is also emitted on the session/turn event
stream as `download_progress` events. `POST /v1/selection/sessions/{id}/confirm` requires
`models.manage` because it authorizes a download; a read-only device cannot start downloads.

`local admin only` endpoints are reachable only from loopback by the OS user running the host
(and require a local admin token or CLI session), not from paired LAN devices.

### 5.2 Request/response examples

Start a turn:

```http
POST /v1/conversations/{conversation_id}/turns
Idempotency-Key: 8f0c2c1e-...
Content-Type: application/json

{
  "message": { "content": [{ "type": "text", "text": "Summarize this file." }] },
  "profile_id": "prof_...",
  "installation_id": "inst_...",
  "options": {
    "temperature": 0.7,
    "max_tokens": 1024,
    "tool_choice": "auto"
  }
}
```

```json
HTTP/1.1 202 Accepted
{
  "turn_id": "0193...",
  "conversation_id": "0193...",
  "status": "queued",
  "stream_url": "/v1/turns/0193.../events"
}
```

### 5.3 SSE event format

```
id: 42
event: text_delta
data: {"protocol_version":"1.0","event_id":"evt_...","seq":42,"host_id":"host_...","conversation_id":"0193...","turn_id":"0193...","ts":"2026-12-24T21:00:00.000Z","type":"text_delta","data":{"text":"Hello"}}

```

- `id` equals `seq`. On reconnect, send `Last-Event-ID: 42`; the host replays events with
  `seq > 42` if the turn is still live, or emits a terminal `turn_state` event reconstructed
  from storage.
- Event `type` values: `turn_started`, `reasoning_delta`, `text_delta`, `tool_call`,
  `permission_requested`, `permission_decided`, `tool_started`, `tool_finished`, `usage`,
  `turn_completed`, `turn_cancelled`, `turn_failed`, `turn_state`; plus model-selection
  events: `download_progress`, `download_state`, `verification_state`, `install_state`
  (additive within v1).
- Heartbeat comments (`: keepalive`) every 15 s when idle.
- Streams terminate after a terminal event; the client must not assume the HTTP connection
  staying open means the turn is alive.

Permission decision:

```http
POST /v1/turns/{turn_id}/permission
{
  "request_id": "perm_...",
  "decision": { "type": "allow_once" }
}
```

### 5.4 Error format

```json
{
  "error": {
    "code": "permission_denied",
    "message": "The user denied read access to the requested folder.",
    "retryable": false,
    "details": { "request_id": "perm_..." }
  }
}
```

Stable codes (non-exhaustive, additive): `validation_failed`, `unauthenticated`,
`permission_denied`, `not_found`, `conflict`, `model_not_found`, `model_incompatible`,
`runtime_unavailable`, `resource_exhausted`, `turn_cancelled`, `timeout`, `storage_error`,
`unsupported`, `rate_limited`, `internal_error`. HTTP status: 400/422 validation, 401
unauthenticated, 403 permission, 404 not found, 409 conflict/idempotency, 429 rate limit,
503 runtime unavailable, 500 internal.

Model-selection/installation additions (additive within v1): `no_compatible_candidates`,
`recommendation_unavailable`, `unsupported_format`, `unsupported_architecture`,
`runtime_incompatible`, `license_not_accepted`, `license_policy_blocked`,
`gated_repo_requires_token`, `revision_not_found`, `metadata_invalid`, `insufficient_disk`,
`insufficient_memory`, `network_unavailable`, `download_cancelled`,
`download_failed_retryable`, `resume_not_supported`, `integrity_mismatch`,
`runtime_load_failed`, `voice_model_missing`, `selection_stale`, `storage_path_invalid`.
Exact meanings and recovery actions are in
[MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md) §10.

### 5.5 Pairing messages (shape)

```json
// POST /v1/pairing/start (local admin) →
{
  "pairing_id": "pair_...",
  "expires_at": "2026-12-24T21:05:00.000Z",
  "qr_payload": {
    "v": 1,
    "host_id": "host_...",
    "host_name": "Living Room PC",
    "addresses": ["192.168.1.20:7443", "[fe80::1]:7443"],
    "spki_sha256": "…",
    "pairing_secret": "base64url-256-bit",
    "pairing_id": "pair_..."
  },
  "short_code": "482913"
}
```

- QR flow: client proves knowledge of `pairing_secret` inside a TLS channel pinned to
  `spki_sha256`; the secret is single-use and expires with the window.
- Code flow: client and host run SPAKE2 over the same pinned TLS channel using
  `short_code`; a wrong code fails without revealing an oracle for offline guessing beyond
  the PAKE's online-attempt rate limit (host enforces ≤ 5 attempts per window, then closes it).
- `confirm` exchanges long-term Ed25519 device public keys and returns the device credential
  (device ID + signed certificate/token); private keys never leave the device secure storage.
- Exact wire crypto (TLS suite, SPAKE2 group, transcript) is finalized in spike S-2 and
  recorded in ADR-0010 before Phase 1 pairing code is written.

### 5.6 Versioning rules

1. `protocol_version` is `MAJOR.MINOR`; the HTTP path uses the major version (`/v1`).
2. Within a major version: additive fields/events only; clients ignore unknown fields and
   unknown event types; servers ignore unknown optional request fields.
3. Removing fields, changing semantics, or requiring new behavior is a major version (`/v2`).
4. Capability negotiation on connect (`GET /v1/info`) lets both sides disable features.
5. Golden JSON fixtures and compatibility tests live in `veyra-protocol`; a v1 client must
   still parse v1 responses after additive changes.

## 6. Hardware profile contract (v1)

```rust
pub struct HardwareProfile {
    pub profile_version: u32,              // 1
    pub captured_at: Timestamp,
    pub os: OsInfo,                        // family, version, kernel, arch, virtualization hint
    pub cpu: CpuInfo,                      // arch, vendor, model, physical_cores, logical_cores, features
    pub memory: MemoryInfo,                // total_bytes, available_bytes, swap_bytes
    pub gpus: Vec<GpuInfo>,                // id, name, vendor, kind (Discrete|Integrated|Unified|Unknown),
                                           // dedicated_memory_bytes, shared_memory_bytes, driver_version, backends
    pub npus: Vec<NpuInfo>,                // vendor, name, runtime_support (Unknown|None|Supported)
    pub disks: Vec<DiskInfo>,              // mount/volume id, total_bytes, available_bytes, kind
    pub acceleration: Vec<BackendStatus>,  // backend, available, reason, runtime_id, source
    pub sources: Vec<FieldProvenance>,     // field path, probe, confidence
}
```

All fields carry provenance/confidence; unavailable values are `None`, never guessed.

### 6.1 Model card contract (addendum, proposed)

`ModelCardData` is the presentation-agnostic contract for cards, detail views, comparison
and the accessible list view. Fields (all optional values carry `source` + `confidence`):

```rust
pub struct ModelCardData {
    pub candidate: CandidateRef,             // source, repo_id, revision, artifact_path
    pub model_name: String,
    pub display_name_after_install: String,  // default; user-editable, not identity
    pub repository: RepositoryInfo,          // repo_id, revision_sha, publisher, commit_date,
                                             // base_model, signed_commit?, provenance
    pub intended_purpose: PurposeInfo,       // role, task fit, declared vs inferred
    pub rating: RatingInfo,                  // tier + reasons + confidence + breakdown
    pub capabilities: CapabilitySummary,     // streaming, tools, reasoning, vision, languages,
                                             // context_window, voice/speaker support, quantizations
    pub download: SizeValue,                 // exact when artifact sizes known
    pub installed_storage: SizeRange,        // includes staging + fs reserve
    pub estimated_ram: MemoryRange,          // min..recommended + confidence + basis
    pub estimated_vram: MemoryRange,         // min..recommended; unified_memory flag
    pub unified_memory: bool,
    pub context_window: ContextInfo,         // max + context used for estimate
    pub runtime_compatibility: RuntimeCompatibility, // adapters, backends, required version
    pub quantization: QuantizationInfo,      // format + type + bytes/param if known
    pub license: LicenseInfo,                // id, name, url, gated, acceptance required
    pub provenance: ProvenanceInfo,          // hash present, verified, source, warnings
    pub fit: FitClass,
    pub performance: PerformanceEstimate,    // ranges + EstimateSource
    pub assumptions: Vec<EstimateAssumption>,
    pub warnings: Vec<ModelCardWarning>,
    pub estimator_version: String,
    pub computed_at: Timestamp,
}
```

Rules: ratings are relative to profile/role + target hardware; estimates are ranges with
`EstimateSource` and confidence, never fabricated exact values; measured results include
date/runtime/quantization/context; no card field may be presented as exact when its source
is `EstimatedClass` or `Unknown`. Visual layout, swipe/arrow navigation, comparison and the
accessible list alternative are specified in
[MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md) §6.

## 7. Model source contract (summary)

`ModelRepoInfo` includes: `repo_id`, `revision_sha`, `last_modified`, `gated`, `private`,
`license` (`id`, `name`, `link`), `tags`, `pipeline_tag`, `library_name`, `base_models`,
`languages`, `downloads`/`likes` (discovery signals only), `artifacts` (path, size,
`sha256` from LFS OID when present, format guess, quantization, architecture, context length
from GGUF/safetensors metadata), `chat_template_present: bool`, `readme_excerpt` (bounded).
Full normalization and security rules: [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md).

## 8. Contract test obligations

| Contract | Test type | Phase 1 gate |
|---|---|---|
| `InferenceRuntime` | Shared contract suite run against mock + llama.cpp (env-gated) + OpenAI-compat stub | Required |
| Protocol DTO/SSE | Golden JSON fixtures, additive-change compatibility, SSE resume | Required |
| Storage repositories | CRUD, sequence monotonicity, transaction rollback, migration from v0 | Required |
| Pairing/authz | Wrong code, expired window, replay, revoked device, scope denial | Required |
| Permission gate | Allow once, allow scope, deny, timeout, revoke | Required |
| Model identity | Hash canonicalization, rename does not change identity, duplicate detection | Required |
| Hardware profile | Recorded fixture per OS; missing fields stay `None` | Required |
| Resource estimator | Deterministic output per version; ranges/confidence/source; unified-memory handling; profile plan with LLM+STT+TTS; stale estimate invalidation | Required (Phase 1 v0; Phase 2 calibrated) |
| Recommendation/selection | Hard filters never bypassed; manual mode same validation; no download without confirmed `InstallPlan`; target device passed explicitly | Required (Phase 2; interfaces in Phase 1) |
| Download/verification | Resume after interruption, hash/size mismatch rejection, no registration before verification, format allowlist (pickle rejected) | Required (Phase 2; verification in Phase 1 import) |
| Profiles/voice | General/Coding profiles; voice input/output independent and default off; missing voice model blocks only that capability | Required (schema Phase 1; behavior Phase 2) |
