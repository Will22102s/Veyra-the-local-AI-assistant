# Veyra — Interface Contracts

- **Status:** Phase 0 baseline; **Proposed** — M1/M2 core, protocol and platform contracts implemented and tested where gates allow (WP-R4: M1/M2 PARTIAL/NOT COMPLETE; **WP-R6 closed M1-07 contract/storage acceptance evidence 2026-12-27** — selection/estimate/model-card golden fixtures/tests, dedicated `ModelCardData` tests and voice-profile storage tests added; runtime voice-blocked-only behavior remains M5-09; pairing DTO validation/secret-hygiene/additive-field gaps confirmed by WP-R3C); storage schema remains provisional/unfrozen, and spikes S-1/S-2/S-3 have not accepted or changed any owner decision; WP-R3C research (2026-12-27) records NO-GO for M6/production pairing on current evidence and CONDITIONAL GO only for RFC 9382 P-256 research; no approved PAKE/TLS provider; WP-R5 reconciled stale Wave 1A statements 2026-12-27; WP-R6 clarified the `ModelRepoInfo`/`RepositoryInfo` Phase 1 contract subset and corrected stale source comments 2026-12-27
- **Date:** 2026-12-25 (Wave 1A reconciliation; WP-R3C/WP-R4/WP-R5/WP-R6 reconciled 2026-12-27)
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
| `ProfileId` | `prof_` + UUIDv7 | Assistant profile record |
| `ProfileSnapshotId` | `hws_` + UUIDv7 | Persisted hardware-profile snapshot used by an estimate/selection |
| `MemoryId` | `mem_` + UUIDv7 | Long-term memory item |
| `GrantId` | `grt_` + UUIDv7 | Permission grant |
| `SelectionSessionId` | `sel_` + UUIDv7 | Selection/onboarding session |
| `DownloadJobId` | `dl_` + UUIDv7 | Download job (Phase 2) |
| `RequestId` | `req_` + UUIDv7 | Idempotency/correlation ID for requests |
| `ConfirmationId` | `conf_` + UUIDv7 | Identifier of a persisted, confirmed `InstallPlan`; the only plan reference accepted by `DownloadManager::start` |
| `AttachmentId` | `att_` + UUIDv7 | Reserved for future attachments (not in schema v1) |
| `ModelHandleId` | `mh_` + UUIDv7 | Ephemeral runtime load handle |
| `EventId` | `evt_` + UUIDv7 | Per emitted event |
| `TargetDeviceId` | tagged: `Host(HostId)` or `Device(DeviceId)` | Host today; paired device in future distributed mode |
| `Actor` | `LocalAdmin` or `Device(DeviceId)` | Confirmation/acceptance/audit actor; local CLI/admin is not a paired device |
| `PairingId` | `pair_` + 32 lowercase hex | **Proposed (pending D-06)**; pairing window identifier; not yet implemented in `veyra-core` IDs |
| `ChallengeId` | `chl_` + 32 lowercase hex | **Proposed (pending D-06)**; device-auth challenge identifier |
| `SessionToken` | `vst_` + 43-char unpadded base64url (32 random bytes) | **Proposed (pending D-06)**; opaque bearer session token; server stores only `SHA-256(token)` |
| Timestamps | RFC 3339 UTC, millisecond precision | e.g. `2026-12-24T21:00:00.000Z`; `Timestamp` clamps construction to years 1–9999 so formatting always emits RFC 3339 |
| Hashes | lowercase hex | SHA-256 = 64 chars |
| Revisions | 40-char git commit SHA | Never a branch or tag for downloads |

**Pending identifier formats:** `pair_`, `chl_` and `vst_` are WP-R3B/WP-R3C proposals;
they are not implemented in `veyra-protocol`/`veyra-core` IDs and remain subject to D-06.
A `vla_` local-admin token prefix appears only in the unaccepted D-21 Option A proposal
and is not an accepted identifier format.

## 2. Domain model (in `veyra-core`)

### 2.1 Model identity (immutable)

```rust
pub struct ArtifactRef {
    pub path: String,                      // repo-relative or import-relative path
    pub sha256: String,
    pub size_bytes: u64,
    pub hash_source: HashSource,           // PublisherLfs | LocallyComputed
}

pub struct ModelIdentity {
    pub id: ModelIdentityId,
    pub source: ModelSourceKind,          // HuggingFace | LocalFile | (future)
    pub repo_id: Option<String>,          // e.g. "Qwen/Qwen3-8B-GGUF"
    pub revision: Option<String>,         // pinned 40-char commit SHA
    pub artifact_path: String,            // primary weights artifact, e.g. "Qwen3-8B-Q4_K_M.gguf"
    pub artifact_sha256: String,          // verified primary artifact hash
    pub artifact_size_bytes: u64,
    pub artifact_manifest: Vec<ArtifactRef>, // primary + auxiliary/split shards/projector/tokenizer files
    pub artifact_manifest_sha256: String, // SHA-256 of canonical manifest (sorted path,size,sha256)
    pub hash_source: HashSource,          // primary artifact hash provenance
    pub format: ModelFormat,              // Gguf | Safetensors | Onnx | (allowlisted)
    pub role: ModelRole,                  // Llm | Stt | Tts | Embedding | VisionProjector
    pub architecture: Option<String>,     // from metadata, e.g. "qwen3"
    pub quantization: Option<String>,     // e.g. "Q4_K_M"
    pub parameter_count: Option<u64>,
    pub context_length: Option<u32>,
    pub license: Option<LicenseInfo>,     // { id, name?, url?, gated: GatedState }
    pub created_at: Timestamp,
}

pub enum ModelRole { Llm, Stt, Tts, Embedding, VisionProjector }
pub enum HashSource { PublisherLfs, LocallyComputed }
pub enum GatedState { NotGated, Auto, Manual }
```

Canonical identity tuple hashed to produce `ModelIdentityId`:
`source | repo_id | revision | artifact_path | artifact_sha256 | artifact_manifest_sha256 | format | role | architecture`.
Any change to weights, auxiliary artifacts or metadata that affects those fields yields a new
identity. Split GGUF shards, tokenizer/config files and a multimodal projector are listed in
`artifact_manifest`; the projector is a separate `VisionProjector` artifact linked to an LLM
installation. Pre-download estimates/cards use `CandidateRef` (not a `ModelIdentity`); a
`ModelIdentity` is created only after verification.

### 2.2 Installation and display name

```rust
pub struct Installation {
    pub id: InstallationId,
    pub identity_id: ModelIdentityId,
    pub display_name: String,             // user-editable, 1..=80 grapheme clusters
    pub enabled: bool,
    pub default_for: Vec<TaskProfile>,    // e.g. [Chat, ToolCalling]
    pub local_path: PathBuf,              // relative to model store root; never sent on the wire
    pub verification: VerificationState,  // Verified { sha256, verified_at } | Missing | Corrupt
    pub installed_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Rules:

- `display_name` is presentation only. Lookups, deduplication, protocol addressing and
  logs use `InstallationId` / `ModelIdentityId`. Names are validated as 1..=80 grapheme
  clusters and must not contain control characters.
- Renaming updates only `display_name` and `updated_at`.
- Two installations may share a display name; clients disambiguate with short identity/quant.
- `local_path` is a non-empty path relative to the model store root with no `..`, root or
  prefix component; it is host-local and never serialized on the wire.
- `VerificationState::Verified.sha256` is a lowercase 64-character SHA-256 and must be
  recorded with the verification timestamp (`verified_at`); schema storage must not drop it.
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
    pub seq: u64,                          // per-conversation sequence
    pub model_identity_id: ModelIdentityId, // snapshot; history survives installation removal
    pub installation_id: Option<InstallationId>, // nullable if installation removed; snapshot above remains
    pub profile_id: Option<ProfileId>,
    pub input_modality: InputModality,     // Text | Voice (voice transcript is text; marker only)
    pub status: TurnStatus,                // Queued | Running | Completed | Cancelled | Failed | Interrupted
    pub finish_reason: Option<FinishReason>,
    pub error: Option<WireError>,
    pub usage: Option<Usage>,
    pub created_at: Timestamp,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
}

pub enum InputModality { Text, Voice }
pub enum MessageRole { User, Assistant, Tool, System }
// v1 carries text only. Image/audio attachments (ImageRef/AudioRef/AttachmentId) are
// reserved for a future schema/protocol migration and are not in schema v1.
pub enum ContentPart { Text(String) }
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
    pub request_id: RequestId,             // correlates SSE permission_requested with decision POST
    pub origin_device_id: DeviceId,        // device that originated the turn; only it (or local admin) may decide/cancel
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

Permission decision and turn cancellation are accepted only from the originating
`origin_device_id` (or local admin); another paired device with `chat` scope receives 403
`origin_device_mismatch`. `tool_policy` may pre-authorize only low-risk, reversible tools;
high-risk/irreversible tools always require explicit per-call approval. Timeouts default to
deny. The engine emits `PermissionRequested`/`PermissionDecided` around the
`PermissionGate::authorize(req, cancel)` call.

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

Platform capabilities (client/host platform features) are separate from runtime capabilities:

```rust
pub enum PlatformCapability {
    GlobalShortcut, AssistantRole, AppIntents, ActionButton, WakeWord,
    LocalNetworkDiscovery, SecureStorage, BackgroundHost, Notifications,
}
pub enum PlatformCapabilityStatus {
    Supported,
    Unsupported { reason: String },
    Unknown,
}
```

Platform capabilities are reported by the client/platform layer and (where relevant)
advertised in `GET /v1/info`; they are feature-detected, never assumed. Clients keep a
graceful fallback for every `Unsupported`/`Unknown` capability (see CROSS_PLATFORM_RESEARCH §3).

## 3. Inference port

`InferenceRuntime` is the **engine-facing port** from `veyra-core`. It is implemented by
`RuntimeManager` in `veyra-inference`; concrete adapters implement the internal
`RuntimeBackend` trait in `veyra-inference` (never seen by the engine). The engine calls
`ensure_loaded`/`generate`/`unload` only through this port.

**M2-01 implementation status:** `RuntimeManager` is a minimal pass-through over one
configured `RuntimeBackend` plus the deterministic mock backend and shared adapter contract
suite. The target manager behavior — memory reservations, per-model single-writer queue,
health checks and lazy restart with backoff — is M4-04 and remains gated on S-1 + D-05; it is
not part of M2-01 and must not be assumed present. No production `llama.cpp` or
OpenAI-compatible adapter exists in M1/M2.

```rust
#[async_trait]
pub trait InferenceRuntime: Send + Sync {
    fn descriptor(&self) -> RuntimeDescriptor; // id, name, version, kind (Managed | External | Mock)
    async fn probe(&self) -> Result<RuntimeHealth, VeyraError>;
    async fn capabilities(&self, model: &ModelIdentity) -> Result<RuntimeCapabilities, VeyraError>;
    async fn ensure_loaded(&self, installation: &Installation) -> Result<ModelHandle, VeyraError>;
    async fn unload(&self, handle: &ModelHandle) -> Result<(), VeyraError>;
    async fn generate(
        &self,
        handle: &ModelHandle,
        request: InferenceRequest,
        cancel: CancellationToken,
    ) -> Result<InferenceStream, VeyraError>;
    async fn count_tokens(
        &self,
        handle: &ModelHandle,
        messages: &[ChatMessage],
        tools: &[ToolSchema],
    ) -> Result<Option<u32>, VeyraError> {
        Ok(None) // caller uses conservative estimator when None
    }
    async fn embed(&self, handle: &ModelHandle, request: EmbedRequest)
        -> Result<EmbedResponse, VeyraError> {
        Err(VeyraError::Unsupported("embeddings"))
    }
}
```

The host constructs `RuntimeManager` with concrete `RuntimeBackend`s and passes it to the
engine as `Arc<dyn InferenceRuntime>`. The engine never calls backend `load` directly.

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
   upstream work. A pre-cancelled token yields only `Finished { reason: Cancelled }` and no
   other event. For mid-stream cancellation, buffered events that have not been yielded are
   discarded: after `cancel` is signalled, the next event yielded by the stream must be
   `Finished { reason: Cancelled }`, and the stream must then end with no leftover events.
3. Tool-call arguments are emitted as valid JSON by `ToolCallCompleted`; malformed JSON is an
   `Error`, never executed. For a valid tool-call stream, `ToolCallDelta` fragments must
   arrive before the corresponding `ToolCallCompleted`, provide non-empty stable id/name
   values (at least once per index; later fragments may omit them) and concatenate to the
   completed arguments JSON; completed indexes must have delta fragments, ids/names must not
   change for an index, duplicate completed indexes are rejected, and the terminal event must
   be `Finished { reason: ToolCalls }`.
4. `Usage` is emitted when the runtime provides it; absent usage is `None`, never fabricated.
5. Adapter errors map to `VeyraError`; no runtime-specific error strings leak as codes. The
   shared suite checks exact mapping for `probe`, `capabilities`, `load`, `unload`,
   `generate`, `count_tokens`, `embed` and a generic stream `Error` terminal: the returned
   error must have a stable snake_case `code()` exactly equal to the expected error's
   `code()` and the same `retryable()` value. A same-category error with a different code
   (for example `Timeout` where `RuntimeUnavailable` is expected) fails the contract check;
   "same category" is not accepted as sufficient.
6. The mock runtime can replay scripted event sequences for every test case.

**WP-R7 contract-suite hardening (2026-12-28):** the shared suite now records 22 cases:
setup, descriptor well-formedness/expected-descriptor equality, R1/R6 scripted replay
(text+usage, reasoning, tool call; R1 no-usage plus R4 missing-usage), R2 pre-cancelled and mid-stream cancellation,
R3 malformed tool call, R4 missing usage, R5 mapped errors for all seven operations plus the
generic stream `Error`, R6 tool-call replay, and final unload. Negative tests use faulty
adapters to prove descriptor, tool-call assembly, exact-error, stream-error and
buffered-after-cancel detectors actually fail. Stream polling has no wall-clock deadline in
library code (callers supply a harness timeout); instead the suite enforces an optional
cooperative event cap (default 1024, configurable via
`ContractFixture::with_max_stream_events`) and documents that a stream stuck in
`Poll::Pending` still relies on the caller's timeout. The testing-only `MockBackend` and
mock-dependent suite hooks live behind the default-on `mock` feature in `veyra-inference`
(`--no-default-features` builds the library without the mock; future production dependencies
should use `default-features = false`, or the workspace should make `mock` non-default,
before M4/M6 composition). `veyra-core::testing` now
includes `ScriptedInferenceRuntime` behind the non-default `test-util` feature so
`veyra-engine` tests can exercise streaming/cancellation/tool-call/error behavior while
still depending only on `veyra-core`.

### 3.1 Runtime manager

`RuntimeManager` implements `InferenceRuntime` (the engine-facing port). **Target (M4-04):
wraps one or more `RuntimeBackend` adapters and owns** memory reservation, load/capability/
health checks, a bounded single-writer queue per model, cancellation and lazy restart with
backoff. **M2-01 implemented scope:** a pass-through over exactly one configured
`RuntimeBackend` plus testing-only mock/contract suite; the target manager features above
are **not implemented** and must not be assumed present.

`RuntimeBackend` (internal to `veyra-inference`) has `descriptor`, `probe`, `capabilities`,
`load`, `unload`, `generate`, `count_tokens` (default `Ok(None)`), and optional `embed`
(default `Unsupported`); backend-specific flags and parsing stay in the adapter. The engine
never depends on `veyra-inference` or on a concrete backend. No production `llama.cpp` or
OpenAI-compatible adapter exists in M1/M2.

**WP-R7 integration coverage (2026-12-28):** `crates/veyra-host/tests/storage_inference.rs`
verifies the persisted-storage → inference path (`SqliteStorage::register`/`get_installation`
→ `RuntimeManager` → testing-only `MockBackend`: capabilities, load, generate/collect,
request capture, unload and unloaded-handle rejection). `veyra-host` exposes the explicit
typed helper `platform_capabilities_dto(&PlatformCapabilities) -> PlatformCapabilitiesDto`,
and `crates/veyra-host/tests/platform_protocol_capabilities.rs` reconciles the 9-capability
ordered platform report with the protocol DTO shape while accepting the sparse 2-capability
protocol fixture without fabrication. `crates/veyra-engine/tests/scripted_runtime.rs` proves
engine-level tests can use the core `ScriptedInferenceRuntime` fake without violating the
engine→core-only architecture guard.

## 4. Other ports (summary)

```rust
#[async_trait] pub trait ConversationStore {
    async fn create_conversation(&self, c: NewConversation) -> Result<Conversation, VeyraError>;
    async fn get_conversation(&self, id: &ConversationId) -> Result<Option<Conversation>, VeyraError>;
    async fn list_conversations(&self, filter: ConversationFilter) -> Result<Vec<Conversation>, VeyraError>;
    async fn rename_conversation(&self, id: &ConversationId, title: Option<String>) -> Result<(), VeyraError>;
    async fn delete_conversation(&self, id: &ConversationId) -> Result<(), VeyraError>;
    async fn append_message(&self, m: NewMessage) -> Result<Message, VeyraError>;
    async fn messages_after(&self, id: &ConversationId, after_seq: u64, limit: usize)
        -> Result<Vec<Message>, VeyraError>;
    async fn upsert_turn(&self, t: Turn) -> Result<(), VeyraError>;
    async fn get_turn(&self, id: &TurnId) -> Result<Option<Turn>, VeyraError>;
    async fn list_turns_by_status(&self, status: TurnStatus) -> Result<Vec<Turn>, VeyraError>;
    async fn transition_turn(&self, id: &TurnId, from: &[TurnStatus], to: TurnStatus)
        -> Result<bool, VeyraError>; // guarded WHERE status IN (...)
}

#[async_trait] pub trait MemoryStore {
    async fn remember(&self, item: NewMemoryItem) -> Result<MemoryItem, VeyraError>;
    async fn retrieve(&self, request: RetrievalRequest) -> Result<Vec<ScoredMemoryItem>, VeyraError>;
    async fn list(&self, filter: MemoryFilter) -> Result<Vec<MemoryItem>, VeyraError>;
    async fn update(&self, id: &MemoryId, patch: MemoryPatch) -> Result<MemoryItem, VeyraError>;
    async fn delete(&self, id: &MemoryId) -> Result<(), VeyraError>;
}
// RetrievalRequest { query, scope, limit, threshold, embedding_model? }
// ScoredMemoryItem { item, score, provenance }

#[async_trait] pub trait PermissionGate {
    async fn authorize(&self, req: PermissionRequest, cancel: CancellationToken)
        -> Result<PermissionDecision, VeyraError>;
    async fn list_grants(&self) -> Result<Vec<PermissionGrant>, VeyraError>;
    async fn revoke(&self, grant_id: &GrantId) -> Result<(), VeyraError>;
}

pub trait Tool: Send + Sync {
    fn descriptor(&self) -> ToolDescriptor; // name, description, JSON schema, permissions, risk, reversible
    fn execute(&self, ctx: ToolContext, args: serde_json::Value)
        -> BoxFuture<'_, Result<ToolOutput, ToolError>>;
}

#[async_trait] pub trait ToolRegistry {
    fn descriptors(&self, policy: &ToolPolicy) -> Vec<ToolDescriptor>;
    fn get(&self, name: &str) -> Option<Arc<dyn Tool>>;
}

#[async_trait] pub trait ToolExecutor {
    async fn execute(&self, tool: &str, ctx: ToolContext, args: serde_json::Value)
        -> Result<ToolOutput, ToolError>;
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
// Single discovery port: `ModelSource` (no separate `ModelDiscovery` trait).

// Trait and supporting types live in veyra-core::ports; PlatformError lives in
// veyra-core::error. Implementations live in veyra-platform.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError>;
    fn set(&self, key: &SecretKey, value: &SecretBytes) -> Result<(), PlatformError>;
    fn delete(&self, key: &SecretKey) -> Result<(), PlatformError>;
    fn capability(&self) -> SecretStoreCapability; // OsKeychain | FileFallback | None
}

pub trait ResourceEstimator { /* see §4.1 */ }
pub trait RecommendationEngine { /* see §4.1 */ }
#[async_trait] pub trait SelectionService { /* see §4.1 */ }
#[async_trait] pub trait DownloadManager { /* see §4.1 */ }
pub trait VerificationService { /* see §4.1 */ }
#[async_trait] pub trait ModelRegistry { /* identity/installation/profile bindings/license/storage accounting */ }
#[async_trait] pub trait BenchmarkService { /* Phase 2; run suite -> BenchmarkRecord -> CalibrationStore */ }
```

**Ownership resolution:** core defines the `SecretStore` port, `SecretKey` (1..=128 ASCII
chars from `[a-z0-9_.-]`), `SecretBytes` (redacted `Debug`/`Display`, zeroized on drop),
`SecretStoreCapability`, and `PlatformError` so platform implementations can depend on core
without a cycle. `veyra-platform` implements the trait (M1-06 complete with conditions
2026-12-25; WP-R8 hardening 2026-12-28): `OsKeychainSecretStore` (Windows Credential Manager
with local persistence, macOS login Keychain, Linux Secret Service via `keyring-core` +
native store crates behind the default-on `keychain` feature; Linux secrets use bounded
UTF-8 hex encoding for KDE Wallet compatibility), `FileFallbackSecretStore` (explicit
`create`/`open` D-15 fallback: `VYRSMET1` wrapped random master key + `VYRKEY01`
XChaCha20-Poly1305 envelope files outside the database; Linux/macOS plus feature-gated
Windows `windows-file-fallback`; macOS rejects extended ACLs; Windows requires local fixed
NTFS and owner-only protected DACL/reparse checks; default Windows build remains fail-closed
pending native Windows 11 verification), and
`UnavailableSecretStore` (fail-closed when no approved key source exists). Values are
bounded to `MAX_SECRET_BYTES` (2048); missing entries are `Ok(None)`/idempotent delete;
locked/denied native failures map to `PlatformError::Unavailable`, invalid format/inputs to
`Invalid`, unavailable backends to `Unsupported`; raw native errors/secrets are never
included. `SecretPassphrase` is opaque/redacted/zeroized; selection uses
`select_platform_secret_store`/`select_secret_store_with_probe` with an explicit fallback
closure and no automatic plaintext mode; capability reporting exposes OS-store probe status
and `detect_with_secret_capability`/`detect_for_secret_store` project an active fallback.
See [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md) and [reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md](reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT.md).
Other platform services **implemented in `veyra-platform` (M1-06)** are `Paths` (including
`secret_fallback_dir`), `PlatformOsInfo`/`detect_os_info` (a concrete platform type distinct
from the core `OsInfo` data struct — there is no `OsInfo` trait), `SecureRandom`/
`secure_random`, and `PlatformCapabilities` reporting; unsupported OSes/operations report
`PlatformError::Unsupported`/`Unavailable`. **Not implemented (planned later work):**
`SingleInstance`, `PowerHints`, `LocalNetworkInfo` and other OS integrations (M6+); they
were previously listed here as if present and are corrected by WP-R5.

`HardwareProfile`, `OsInfo`, `PlatformCapability`, `ToolDescriptor`, `ToolOutput`,
`ModelSearchQuery`, `ModelRepoInfo` and `ResolvedArtifact` are defined in `veyra-core`
(`selection.rs`, `capabilities.rs`, `permissions.rs`); `veyra-hardware` probes and model
sources are not part of M1/Wave 1A. `Clock` and `IdGenerator` are small core traits injected
for deterministic tests; fakes live in `veyra-core::testing` behind the non-default
`test-util` feature. Selection/verification/download/registration ports are traits plus pure
state types/fakes in M1-08 only; real selection pipelines remain Wave 1B M3-09.

### 4.1 Model selection, estimation and installation ports (ADR-0018 Phase 1 contract subset)

These interfaces keep discovery, hardware profiling, estimation, recommendation, selection,
downloading, verification, model management and runtime logically separate (see
[MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md) §11). All take a
`TargetDeviceRef` so future distributed deployments can request device-specific results
without changing the engine. Policy thresholds, catalog, calibration and voice engines
remain Proposed (ADR-0016/0017, D-16…D-20).

```rust
pub enum TargetDeviceId { Host(HostId), Device(DeviceId) }
pub struct TargetDeviceRef {
    pub target: TargetDeviceId,            // Host for the centralized host (Phase 1–2)
    pub hardware_profile_id: ProfileSnapshotId,
    pub hardware_fingerprint: String,
}

pub struct CandidateRef {                  // pre-verification candidate (no full identity yet)
    pub source: ModelSourceKind,
    pub repo_id: Option<String>,
    pub revision: Option<String>,          // pinned 40-char SHA for remote candidates
    pub artifact_path: String,             // primary artifact
    pub role: ModelRole,
    pub format: ModelFormat,
    pub expected_size_bytes: Option<u64>,
    pub expected_sha256: Option<String>,   // publisher LFS OID when available
    pub hash_source: Option<HashSource>,   // None until known/computed
}

pub enum EstimateSource { MeasuredThisDevice, MeasuredSimilarHardware, EstimatedClass, Unknown }
pub enum Confidence { High, Medium, Low, Unknown }
pub enum FitClass { Comfortable, Tight, WillNotFit, Unknown }
pub enum RatingTier { BestMatch, GoodMatch, Acceptable, NotRecommended, Unrated }
pub enum TaskProfile { Chat, ToolCalling, Reasoning, Coding, Multilingual, Summarization, Embeddings, Stt, Tts }

pub struct SizeValue { pub bytes: Option<u64>, pub source: EstimateSource, pub confidence: Confidence }
pub struct SizeRange { pub min_bytes: Option<u64>, pub max_bytes: Option<u64>,
                       pub source: EstimateSource, pub confidence: Confidence }
pub struct MemoryRange {
    pub min_bytes: Option<u64>, pub recommended_bytes: Option<u64>,
    pub source: EstimateSource, pub confidence: Confidence,
    pub basis: String,                     // e.g. "weights + KV + overhead + OS reserve; F16 KV, batch=1"
}
pub struct PerformanceEstimate {
    pub ttft_ms: Option<Range>,
    pub decode_tokens_per_second: Option<Range>,
    pub source: EstimateSource,            // Unknown -> both ranges None (no fabricated numbers)
    pub confidence: Confidence,
    pub conditions: Option<String>,        // prompt/output/context/quantization/runtime build
}

pub struct ResourceEstimate {
    pub estimator_version: String,
    pub policy_version: String,
    pub candidate: CandidateRef,           // NOT ModelIdentity: hash/verification not done yet
    pub target: TargetDeviceRef,
    pub download: SizeValue,
    pub installed_disk: SizeRange,         // installed footprint only (excludes transient staging + volume reserve)
    pub staging_peak: SizeValue,           // transient staging peak during download/import
    pub free_space_required: SizeValue,    // download + staging_peak + reserve (preflight check)
    pub ram: MemoryRange,
    pub vram: MemoryRange,                 // shared/unified memory reported via unified_memory + basis
    pub unified_memory: bool,
    pub performance: PerformanceEstimate,  // ranges or explicit Unknown
    pub fit: FitClass,
    pub assumptions: Vec<EstimateAssumption>,
    pub warnings: Vec<EstimateWarning>,
    pub computed_at: Timestamp,            // excluded from determinism assertions (injected Clock)
}

pub struct EstimateInput {
    pub candidate: CandidateRef,
    pub artifact_metadata: ModelArtifactMetadata, // GGUF/config fields, exact sizes, context, quant
    pub hardware: HardwareProfile,
    pub target: TargetDeviceRef,
    pub runtime: RuntimeCapabilities,
    pub calibration: CalibrationSnapshot,
    pub policy: EstimationPolicy,          // provisional Phase 1 constants (D-18)
    pub now: Timestamp,
}
pub struct ProfilePlanInput { pub profile: AssistantProfile, pub role_estimates: Vec<ResourceEstimate> }
pub struct ResourcePlan { pub llm: Option<MemoryRange>, pub stt: Option<MemoryRange>,
                          pub tts: Option<MemoryRange>, pub peak_ram: MemoryRange,
                          pub peak_vram: MemoryRange, pub notes: Vec<String> }

pub struct SelectionPolicy {               // versioned; auto-selection thresholds (D-17)
    pub policy_version: String,
    pub min_auto_rating: RatingTier,
    pub min_auto_confidence: Confidence,
    pub allow_tight_auto: bool,            // recommended false
    pub require_publisher_hash_for_auto: bool,
}
pub struct LicensePolicy { pub allowed_license_ids: Vec<String>, pub allow_gated: bool,
                           pub allow_unknown_license: bool }
pub struct SelectionConstraints { pub max_download_bytes: Option<u64>, pub preferred_quantization: Option<String>,
                                  pub min_context_tokens: Option<u32>, pub require_tool_calling: bool }

pub struct RecommendationRequest {
    pub target: TargetDeviceRef,
    pub profile_id: Option<ProfileId>,
    pub role: ModelRole,
    pub task: TaskProfile,
    pub license_policy: LicensePolicy,
    pub constraints: SelectionConstraints,
    pub policy: SelectionPolicy,
}
pub struct Recommendation {
    pub candidate: CandidateRef,
    pub rating: RatingTier,                // relative to profile/role + target hardware
    pub score: Option<f32>,                // internal; UI shows tier + reasons
    pub confidence: Confidence,
    pub fit: FitClass,
    pub estimate: ResourceEstimate,
    pub reasons: Vec<String>,
    pub warnings: Vec<String>,
    pub breakdown: ScoreBreakdown,
}
pub struct RecommendationSet { pub target: TargetDeviceRef, pub task: TaskProfile,
                               pub policy_version: String, pub items: Vec<Recommendation> }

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

pub struct EstimateInputsSnapshot {        // persisted with session/plan; used by is_stale
    pub hardware_profile_id: ProfileSnapshotId,
    pub hardware_fingerprint: String,
    pub runtime_descriptor: RuntimeDescriptor,
    pub candidate: CandidateRef,
    pub estimator_version: String,
    pub policy_version: String,
}

pub struct SelectionSession {
    pub id: SelectionSessionId,
    pub target: TargetDeviceRef,
    pub profile_id: Option<ProfileId>,
    pub role: ModelRole,
    pub mode: SelectionMode,               // HardwareRecommended | ManualSearch | LocalImport
    pub state: SelectionState,             // Draft | CandidatesReady | CandidateChosen | PreflightPassed | Confirmed | Downloading | Verifying | Installed | Cancelled | Failed
    pub candidates: Vec<Recommendation>,
    pub chosen: Option<CandidateRef>,
    pub estimate: Option<ResourceEstimate>,
    pub estimate_inputs: Option<EstimateInputsSnapshot>,
    pub preflight: Option<InstallPreflight>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub expires_at: Timestamp,
}

#[async_trait] pub trait SelectionService: Send + Sync {
    async fn create_session(&self, req: CreateSelectionSession) -> Result<SelectionSession, VeyraError>;
    async fn candidates(&self, id: &SelectionSessionId) -> Result<Vec<Recommendation>, VeyraError>;
    async fn choose(&self, id: &SelectionSessionId, candidate: CandidateRef) -> Result<SelectionSession, VeyraError>;
    async fn preflight(&self, id: &SelectionSessionId) -> Result<InstallPreflight, VeyraError>;
    async fn confirm(&self, id: &SelectionSessionId, actor: Actor, license_acceptance: Option<LicenseAcceptance>)
        -> Result<InstallPlan, VeyraError>; // only if preflight.ok and estimate not stale
    async fn session(&self, id: &SelectionSessionId) -> Result<SelectionSession, VeyraError>;
    fn is_stale(&self, snapshot: &EstimateInputsSnapshot, current: &EstimateInputsSnapshot) -> bool;
}

pub struct PlannedArtifact { pub path: String, pub size_bytes: u64,
                             pub expected_sha256: Option<String>, pub hash_source: Option<HashSource> }

pub struct InstallPlan {                   // persisted on confirmation; pre-verification
    pub id: ConfirmationId,
    pub selection_session_id: SelectionSessionId,
    pub target: TargetDeviceRef,
    pub candidate: CandidateRef,           // revision/size/expected hash snapshot
    pub artifacts: Vec<PlannedArtifact>,   // includes split shards/tokenizer/config/projector; excludes repo scripts
    pub destination_rel_path: String,
    pub default_display_name: String,
    pub license_acceptance: Option<LicenseAcceptance>, // pending acceptance; finalized with identity after verification
    pub estimate_snapshot: ResourceEstimate,
    pub estimate_inputs: EstimateInputsSnapshot,
    pub confirmed_by: Actor,               // LocalAdmin or Device(device_id)
    pub confirmed_at: Timestamp,
}

pub struct InstallPreflight {
    pub ok: bool,
    pub blockers: Vec<PreflightIssue>,     // disk, runtime, format, license, local-admin path, hash policy...
    pub warnings: Vec<PreflightIssue>,     // tight memory, unmeasured performance, locally computed hash...
}

#[async_trait] pub trait DownloadManager {
    // Server loads the persisted, confirmed InstallPlan by confirmation/session id; callers
    // cannot supply or mutate a plan directly. `start` rejects unconfirmed/stale plans.
    async fn start(&self, confirmation: &ConfirmationId) -> Result<DownloadJob, VeyraError>;
    async fn pause(&self, job: &DownloadJobId) -> Result<(), VeyraError>;
    async fn cancel(&self, job: &DownloadJobId, delete_partial: bool) -> Result<(), VeyraError>;
    async fn resume(&self, job: &DownloadJobId) -> Result<DownloadJob, VeyraError>;
    async fn job(&self, id: &DownloadJobId) -> Result<DownloadJob, VeyraError>;
}

pub trait VerificationService: Send + Sync {
    fn verify(&self, staged: &StagedArtifact, expected: &PlannedArtifact)
        -> Result<VerifiedArtifact, VeyraError>; // returns actual sha256 + hash_source; no registration on error
}
```

`ModelCardData` (the UI-facing card contract) is defined in §6.1. The downloader accepts
only a persisted, confirmed `InstallPlan` referenced by `ConfirmationId`; no API path may
register an installation before `VerificationService` succeeds. `ModelIdentity` is created
by `ModelRegistry` in the same transaction as `Installation` and the finalized
`license_acceptance` row after verification.

**Canonical selection order:** choose candidate → recompute estimate → run `InstallPreflight`
→ show confirmation (including blockers/warnings and license) → confirm only if preflight ok
and estimate not stale → persist confirmed `InstallPlan` → download/import → verify →
register identity + installation + license acceptance in one transaction.

**Hash policy:** remote artifacts verify size + SHA-256 against publisher LFS OIDs when
available. If no publisher hash exists, the preflight warning "publisher hash unavailable"
requires explicit user acknowledgment; the artifact is downloaded from the pinned commit
over TLS, hashed locally, and recorded with `hash_source = LocallyComputed` (never described
as publisher-verified).

## 5. Host–client protocol v1

Base path: `/v1`. Content type: `application/json; charset=utf-8` (SSE:
`text/event-stream`). All endpoints except `GET /v1/health`, pairing bootstrap
(`POST /v1/pairing/start` requires local-admin authentication; `claim`/`confirm` require
a live pairing window) and the TLS-only device-session bootstrap endpoints
`POST /v1/auth/challenge` and `POST /v1/auth/token` (proposed, pending D-06) require
device authentication and authorization.

### 5.1 Endpoint map

| Method | Path | Purpose | Scope |
|---|---|---|---|
| GET | `/v1/health` | Liveness (no sensitive data) | public |
| GET | `/v1/info` | Host ID, version, protocol versions, capabilities | authenticated |
| POST | `/v1/pairing/start` | Open pairing window; returns QR payload/code | local admin only |
| POST | `/v1/pairing/claim` | Client claim (QR secret or SPAKE2 message) | pairing window |
| POST | `/v1/pairing/confirm` | Complete key exchange, issue device credential | pairing window |
| POST | `/v1/auth/challenge` | Begin device-key re-authentication challenge (session bootstrap; S-2 gap, final shape pending D-06) | device key proof (unauthenticated bootstrap) |
| POST | `/v1/auth/token` | Exchange signed challenge for short-lived bearer session token (S-2 gap, final shape pending D-06) | device key proof |
| GET | `/v1/devices` | List paired devices | `devices.read` |
| PATCH | `/v1/devices/{device_id}` | Rename / change scopes | `devices.manage` |
| DELETE | `/v1/devices/{device_id}` | Revoke device and sessions | `devices.manage` |
| GET | `/v1/hardware` | Current hardware profile | `hardware.read` |
| POST | `/v1/hardware/refresh` | Re-probe | `host.admin` |
| GET | `/v1/models` | Installed models (identity + display name + compatibility) | `models.read` |
| GET | `/v1/models/discover?query=&role=&format=&license=&limit=&cursor=` | Search configured model source (discovery only; Phase 1 metadata subset; no ranking) | `models.read` |
| GET | `/v1/models/inspect?repo_id=&revision=` | Normalized repo metadata (no recommendation hints; discovery only) | `models.read` |
| POST | `/v1/models/import` | Start a local-import selection session (`mode=local_import`); does NOT register. Local path allowed only for local admin or configured import directory; remote clients upload to staging only. | `models.manage` (local path: local admin) |
| PATCH | `/v1/models/{installation_id}` | Rename display name / defaults / enabled | `models.manage` |
| DELETE | `/v1/models/{installation_id}?delete_files=false` | Remove installation | `models.manage` |
| POST | `/v1/models/{installation_id}/benchmark` | Start benchmark run (Phase 2) | `models.manage` |
| GET | `/v1/events` | Host-level SSE stream (device/model/selection/download/verification/install events; resumable) | authenticated, event-filtered by scopes |
| GET | `/v1/conversations` | List conversations | `chat` |
| POST | `/v1/conversations` | Create conversation | `chat` |
| GET | `/v1/conversations/{id}` | Conversation metadata | `chat` |
| PATCH | `/v1/conversations/{id}` | Rename / change profile | `chat` |
| DELETE | `/v1/conversations/{id}?delete_derived_memory=true` | Delete conversation | `chat` |
| GET | `/v1/conversations/{id}/messages?after_seq=&limit=` | Paginated messages | `chat` |
| POST | `/v1/conversations/{id}/turns` | Start a turn | `chat` |
| GET | `/v1/turns/{turn_id}/events` | SSE event stream (resumable) | `chat` |
| POST | `/v1/turns/{turn_id}/cancel` | Cancel a live turn (originating device or local admin only) | `chat` + origin match |
| POST | `/v1/turns/{turn_id}/permission` | Approve/deny a permission request (originating device or local admin only) | `chat` + origin match |
| GET | `/v1/memory` | List memory items | `memory.read` |
| POST | `/v1/memory` | Create memory item | `memory.write` |
| PATCH | `/v1/memory/{id}` | Edit memory item | `memory.write` |
| DELETE | `/v1/memory/{id}` | Delete memory item | `memory.write` |
| GET | `/v1/profiles` | List assistant profiles | `chat` |
| POST/PATCH/DELETE | `/v1/profiles[/{id}]` | Manage assistant profiles | `profiles.manage` |
| GET | `/v1/settings` | Non-secret settings | `settings.read` |
| PATCH | `/v1/settings` | Update non-secret/benign settings; security-sensitive settings (LAN/bind, retention, logging, network exposure) require `host.admin` or local admin | `settings.write` (benign) / `host.admin` (sensitive) |
| POST | `/v1/secrets/hf-token` | Write-only Hugging Face token setup (stored in SecretStore; never returned/logged) | local admin only |
| POST | `/v1/export` | Create export archive | `data.export` |
| POST | `/v1/delete-all` | Delete all host data (confirmed) | `host.admin` + local admin auth |
| GET | `/v1/status` | Runtime/storage health summary | `host.admin` |
| GET | `/v1/selection/candidates?role=&profile_id=&mode=&target_device_id=` | Hardware-based recommendations (Phase 2; host or target device) | `models.read` |
| GET | `/v1/selection/search?query=&role=&format=&architecture=&quantization=&license=&size_max=&gated=&language=&author=&limit=&cursor=` | Manual Hugging Face search/filter (discovery only; server-side filters where supported, client-side post-filters with visible coverage) | `models.read` |
| POST | `/v1/selection/sessions` | Create a selection session for profile/role/mode | `models.manage` |
| GET | `/v1/selection/sessions/{id}` | Session state, chosen candidate, estimate | `models.read` |
| POST | `/v1/selection/sessions/{id}/choose` | Choose a candidate; recomputes/validates estimate | `models.manage` |
| POST | `/v1/selection/sessions/{id}/preflight` | Run/recompute preflight for the chosen candidate | `models.manage` |
| POST | `/v1/selection/sessions/{id}/confirm` | Explicit confirmation after successful preflight → persist `InstallPlan` (fails if preflight not ok or stale) | `models.manage` |
| POST | `/v1/models/estimate` | Estimate a candidate (repo/revision/artifact) for a target | `models.read` |
| POST | `/v1/models/import/preflight` | Preflight for a local model file (same pipeline) | `models.manage` (local admin for local paths) |
| POST | `/v1/downloads` | Start download from a persisted confirmed `InstallPlan` (Phase 2; body references confirmation/session id, not a caller-built plan) | `models.manage` |
| GET | `/v1/downloads/{job_id}` | Download job state/progress (Phase 2) | `models.manage` |
| POST | `/v1/downloads/{job_id}/pause` | Pause download (Phase 2) | `models.manage` |
| POST | `/v1/downloads/{job_id}/cancel` | Cancel (optionally delete partial) (Phase 2) | `models.manage` |
| POST | `/v1/downloads/{job_id}/resume` | Resume download (Phase 2) | `models.manage` |
| GET | `/v1/models/{installation_id}/card` | Model-card data for an installation (rating may be `Unrated` for discovery-only candidates) | `models.read` |

Notes: `/v1/profiles` endpoints carry the addendum fields (kind, role bindings, independent
voice input/output settings). Selection/estimate endpoints take an optional
`target_device_id` (defaults to the host; future distributed use). Download/selection/install
events are delivered on the host-level `GET /v1/events` SSE stream (and download job polling
via `GET /v1/downloads/{job_id}`); they are not turn events. `POST /v1/selection/sessions/
{id}/confirm` requires `models.manage` because it authorizes a download; a read-only device
cannot create/advance selection sessions or start downloads.

**Local-admin authentication (D-21):** "local admin only" endpoints are NOT authenticated
by loopback alone (TCP loopback does not identify the OS user). They require an explicit
local-admin credential bound to the host OS user (e.g. secret in `SecretStore`/OS-user-only
protected file, or OS peer-credential check via Unix socket/named pipe), verified on every
request; the mechanism is finalized in D-21/M6. Paired LAN devices never receive local-admin
authority. Spike S-2 ([S-2_DEVICE_PAIRING_TLS_SPIKE.md](reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md))
proposes a loopback-only local-admin token kept in `SecretStore` with constant-time compare
and a future Unix-socket/named-pipe peer-credential option; this is a recommendation only,
not an accepted decision. **WP-R3B (2026-12-26):** D-21 remains OPEN; any local-admin client
using a token MUST verify/pin the host SPKI and `host_id` before sending it (loopback port
squatting/MITM mitigation); OS peer-credential IPC options must also protect against
socket/pipe squatting and verify server identity; reset/recovery and token lifecycle remain
owner decisions. The `POST /v1/auth/*` session bootstrap endpoints above are tracked from
S-2 and must be finalized under D-06/M6 before pairing/session code is written; WP-R3B
proposes concrete shapes in §5.5.2 (pending D-06/D-21).

**Security-sensitive settings:** changing LAN exposure, bind address/interface, retention or
logging policy requires `host.admin` or local-admin authentication, not a default paired
`settings.write` grant.

**HF token handling:** token setup is write-only (`POST /v1/secrets/hf-token` or local CLI),
stored in `SecretStore`; sent only to `huggingface.co`; `Authorization` is stripped on
cross-origin redirects (CDN/Xet); tokens are never placed in URLs or logs.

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
data: {"protocol_version":"1.0","event_id":"evt_...","event_seq":42,"host_id":"host_...","conversation_id":"0193...","turn_id":"0193...","ts":"2026-12-24T21:00:00.000Z","type":"text_delta","data":{"text":"Hello"}}

```

- **Two sequence namespaces:** `event_seq` is per-turn (turn stream) or per-host stream
  (host `/v1/events`); `conversation.seq` / `message.seq` is per-conversation persistence
  sequence. SSE `id` equals `event_seq`; they are never compared or mixed.
- **Replay model:** events are not persisted. The host keeps a bounded per-turn in-memory
  replay buffer. On reconnect with `Last-Event-ID: 42`, it replays `event_seq > 42` if the
  turn is still live and buffered; otherwise it emits a terminal `turn_state` event
  reconstructed from persisted messages/turn row (and the client fetches
  `/v1/conversations/{id}/messages?after_seq=` for missed persisted messages).
- Turn event `type` values: `turn_started`, `reasoning_delta`, `text_delta`, `tool_call`,
  `permission_requested`, `permission_decided`, `tool_started`, `tool_finished`, `usage`,
  `turn_completed`, `turn_cancelled`, `turn_failed`, `turn_state`.
- Host-level event stream `GET /v1/events` (authenticated, scope-filtered, resumable with
  `Last-Event-ID`) carries `device_paired`, `device_revoked`, `model_installed`,
  `model_removed`, `hardware_profile_changed`, `selection_state`, `download_progress`,
  `download_state`, `verification_state`, `install_state`. Download progress is not emitted
  on turn streams.
- Heartbeat comments (`: keepalive`) every 15 s when idle.
- Streams terminate after a terminal event; the client must not assume the HTTP connection
  staying open means the turn is alive.
- Unknown fields are ignored. An unknown future event `type` deserializes to
  `ServerEvent::Unknown` so clients can ignore it; it is not re-emitted as its original typed
  payload and must not be treated as a known turn/host event. Envelope serialization places
  `type` and `data` after `ts` (JSON object member order is not semantically significant).
- `EventEnvelope::validate()` enforces that turn events carry `conversation_id` and
  `turn_id`, while host-level events carry neither.

Permission decision (must come from the originating device or local admin):

```http
POST /v1/turns/{turn_id}/permission
{
  "request_id": "req_...",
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

**Source of truth:** `veyra_protocol::ErrorCode` defines all **43** stable `snake_case` wire
codes and their HTTP status/retryability (`veyra-protocol/src/error.rs`). Core
`VeyraError` keeps the 16-category taxonomy from `ARCHITECTURE.md` §8; its generic mapping
uses only matching codes, and additive codes are constructed explicitly at the protocol
boundary as `ErrorCode`/`ApiError` (never by copying raw `VeyraError` payload text). Core
`WireError` is the persisted/SSE shape `{code, message, retryable, details?}`; protocol
`ApiError` is the HTTP wire shape.

Stable codes (all 43):

- Base: `validation_failed`, `unauthenticated`, `permission_denied`, `not_found`,
  `conflict`, `model_not_found`, `model_incompatible`, `runtime_unavailable`,
  `resource_exhausted`, `turn_cancelled`, `timeout`, `storage_error`, `transport_error`,
  `protocol_error`, `unsupported`, `rate_limited`, `internal_error`.
- Model selection, download and installation (additive within v1):
  `no_compatible_candidates`, `recommendation_unavailable`, `unsupported_format`,
  `unsupported_architecture`, `runtime_incompatible`, `license_not_accepted`,
  `license_policy_blocked`, `gated_repo_requires_token`, `revision_not_found`,
  `metadata_invalid`, `insufficient_disk`, `insufficient_memory`, `network_unavailable`,
  `download_cancelled`, `download_failed_retryable`, `resume_not_supported`,
  `integrity_mismatch`, `runtime_load_failed`, `voice_model_missing`, `selection_stale`,
  `storage_path_invalid`, `local_admin_required`, `origin_device_mismatch`,
  `hash_source_unavailable`.
- Pairing (additive, S-2/WP-R3B/WP-R3C; pending D-06; WP-R3C records NO-GO for M6/production
  on current evidence — no approved PAKE/TLS provider): `pairing_failed`, `pairing_unavailable`.
  `pairing_failed` (403) is the generic failure for window/claim/confirm rejection (unknown/
  expired/locked/consumed/wrong proof/wrong code/duplicate/replay) with no details; malformed
  syntax is 422 `validation_failed` before window lookup; `pairing_unavailable` (403) is
  reserved for host-level pairing disabled/unavailable, not a window-state oracle. Exact
  error-body/header equality and rate-limit semantics remain M6 tests.

HTTP status mapping (`ErrorCode::http_status`): 422 for validation and most
selection/format/license/preflight/integrity/path/stale/hash-source/no-candidate errors plus
`protocol_error`/`model_incompatible`; 401 `unauthenticated`; 403 `permission_denied`,
`local_admin_required`, `origin_device_mismatch`, `pairing_failed`, `pairing_unavailable`;
404 `not_found`, `model_not_found`; 409 `conflict`, `turn_cancelled`, `download_cancelled`,
`insufficient_disk`, `voice_model_missing`, `resume_not_supported`,
`download_failed_retryable`; 429 `rate_limited`, `resource_exhausted`; 501 `unsupported`;
503 `runtime_unavailable`, `insufficient_memory`, `runtime_load_failed`, `timeout`,
`network_unavailable`, `transport_error`; 500 `storage_error`, `internal_error`.
`retryable` is true only for `runtime_unavailable`, `resource_exhausted`, `timeout`,
`transport_error`, `rate_limited`, `network_unavailable`, `download_failed_retryable` and
`runtime_load_failed`. Exact additive meanings and recovery actions are in
[MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md) §10.

### 5.5 Pairing messages (shape)

These are the v1 shapes implemented in `veyra-protocol/src/pairing.rs` (format/length
validation only; no pairing cryptography or endpoints exist yet). Pairing window lifecycle,
TLS suite, SPAKE2 group and canonical transcript are proposed by spike S-2
([S-2_DEVICE_PAIRING_TLS_SPIKE.md](reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md)) with WP-R3B
completion evidence ([WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md))
and WP-R3C cryptographic/contract reconciliation
([WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md));
they remain subject to D-06 / ADR-0010 before M6 pairing code is written. **WP-R3B retains
host-first confirmation (`host_confirm` stays in the claim response)** and adds proposed
additive fields/validation in §5.5.3; no non-additive relocation is proposed. **WP-R3C
reconciliation:** the shipped `pairing.rs` DTOs implement only the JSON shapes below and do
**not** yet contain the proposed additive fields (`protocol_version` in the claim response,
`host_nonce` in the confirm request, `device_name`/`protocol_version` in the credential);
those fields, and the credential-signature input choice (additive credential fields or the
outer confirm-response fields), require D-06 approval before DTO/contract/fixture updates.
Existing `pairing.rs` validation is charset/length-only and must be tightened with strict
canonical decoding before M6.

```json
// POST /v1/pairing/start request (local admin only)
{ "v": 1, "ttl_seconds": 300, "allowed_scopes": ["chat", "models.read"] }

// POST /v1/pairing/start response
{
  "pairing_id": "pair_<32 lowercase hex>",
  "expires_at": "2026-12-24T21:05:00.000Z",
  "qr_payload": {
    "v": 1,
    "host_id": "host_<32 hex>",
    "host_name": "Living Room PC",
    "addresses": ["192.168.1.20:7443"],
    "spki_sha256": "<64 lowercase hex>",
    "pairing_secret": "<43-char unpadded base64url: 32 bytes>",
    "pairing_id": "pair_<32 lowercase hex>"
  },
  "short_code": "482913"
}
```

- `PairingStartRequest.v` defaults to 1; `ttl_seconds` and `allowed_scopes` are optional.
  `PairingStartResponse.short_code` is exactly six decimal digits; `pairing_secret` is 32
  random bytes encoded as unpadded base64url (43 chars). The QR payload's `pairing_id` must
  match the response `pairing_id`.

```json
// POST /v1/pairing/claim request (mode "qr" requires pairing_id + client_proof;
// mode "code" requires spake2_msg and forbids client_proof)
{
  "v": 1,
  "mode": "qr",
  "pairing_id": "pair_<32 hex>",
  "client_nonce": "<43-char base64url: 32 bytes>",
  "device_public_key": "<43-char base64url: 32-byte Ed25519 public key>",
  "device_name": "My Laptop",
  "requested_scopes": ["chat"],
  "client_proof": "<43-char base64url: 32 bytes>"
}

// POST /v1/pairing/claim response
{
  "v": 1,
  "pairing_id": "pair_<32 hex>",
  "host_id": "host_<32 hex>",
  "host_name": "Living Room PC",
  "host_public_key": "<43-char base64url: 32-byte Ed25519 public key>",
  "spki_sha256": "<64 lowercase hex>",
  "host_nonce": "<43-char base64url: 32 bytes>",
  "granted_scopes": ["chat"],
  "host_signature": "<86-char base64url: 64 bytes>",
  "host_confirm": "<43-char base64url: 32 bytes>",
  "spake2_msg": "<optional 44-char base64url: 'B' + 32-byte element>"
}
```

- Code mode sends `spake2_msg` (`44` unpadded base64url chars; S-2 proposes `'A'` + 32-byte
  element from the client, `'B'` + 32-byte element from the host) and omits `client_proof`;
  QR mode sends `client_proof` and omits `spake2_msg`. `pairing_id` is required for QR mode
  and optional for code mode. `device_name` is 1..=64 non-control characters; scopes are
  validated lowercase identifiers without duplicates.

```json
// POST /v1/pairing/confirm request
{
  "v": 1,
  "pairing_id": "pair_<32 hex>",
  "client_confirm": "<43-char base64url: 32 bytes>",
  "device_signature": "<86-char base64url: 64 bytes>"
}

// POST /v1/pairing/confirm response
{
  "v": 1,
  "host_id": "host_<32 hex>",
  "device_id": "dev_<32 hex>",
  "device_name": "My Laptop",
  "granted_scopes": ["chat"],
  "paired_at": "2026-12-24T21:01:00.000Z",
  "protocol_version": "1.0",
  "credential": {
    "v": 1,
    "host_id": "host_<32 hex>",
    "device_id": "dev_<32 hex>",
    "device_public_key": "<43-char base64url: 32 bytes>",
    "granted_scopes": ["chat"],
    "paired_at": "2026-12-24T21:01:00.000Z",
    "signature": "<86-char base64url: 64 bytes>"
  }
}
```

- The device credential is a **non-secret** signed record (device public key, device ID,
  scopes, pairing timestamp and host signature); no bearer token or private key is embedded.
  Short-lived session bearer tokens are obtained through the `/v1/auth/*` bootstrap endpoints
  once finalized (S-2 gap, D-06).
- S-2 proposes Ed25519 identity keys (`verify_strict`, reject weak keys), `dev_`/`host_`
  IDs derived from a domain-separated truncated SHA-256 of the public key, SPKI SHA-256
  pinning, bound `spki_sha256` in the SPAKE2 transcript, a 300 s window clamp (60–600 s) with
  at most five attempts, single-use pairing state, and immediate revocation. All of these
  remain proposals until D-06/ADR-0010; `pairing_failed` and `pairing_unavailable` are the
  additive wire codes reserved for these flows.

### 5.5.2 Session bootstrap authentication contract (WP-R3B proposal; pending D-06)

**Status:** proposal only; endpoints are not implemented; **WP-R3C (2026-12-27) records
NO-GO for M6/production pairing on current evidence and D-06/D-21 remain open; no `/v1/auth/*`
DTOs exist yet.** Pairing claim/confirm and routine device auth are distinct: pairing uses
the short-lived window secret/SPAKE2 and issues only a non-secret signed device credential;
routine auth requires an already-paired device key and issues a short-lived bearer session
token. Schema v1 `session` has no token-hash column; WP-R3C recommends in-memory sessions
(restart invalidation) or a future persisted token-hash schema.

`POST /v1/auth/challenge` (TLS-only; no bearer/device session required):

```json
// request
{ "v": 1, "device_id": "dev_<32 lowercase hex>" }

// response 200
{
  "v": 1,
  "challenge_id": "chl_<32 lowercase hex>",
  "nonce": "<43-char unpadded base64url: 32 bytes>",
  "expires_at": "2026-12-26T12:00:00.000Z",
  "host_id": "host_<32 lowercase hex>",
  "protocol_version": "1.0"
}
```

- Challenge nonce is 32 CSPRNG bytes; single-use; TTL 60 s; stored in memory with
  `device_id`; bounded per device/global; rate-limited. Unknown and revoked devices receive
  an indistinguishable nonce-shaped response; token exchange returns generic `unauthenticated`.
- Device-origin binding: signed input below binds host, device, challenge, nonce and version.

`POST /v1/auth/token` (TLS-only):

```json
// request
{
  "v": 1,
  "device_id": "dev_<32 lowercase hex>",
  "challenge_id": "chl_<32 lowercase hex>",
  "signature": "<86-char unpadded base64url: 64-byte Ed25519 signature>"
}

// response 200
{
  "v": 1,
  "token": "vst_<43-char unpadded base64url: 32 random bytes>",
  "token_type": "Bearer",
  "expires_at": "2026-12-26T12:30:00.000Z",
  "idle_timeout_seconds": 600,
  "scopes": ["chat", "models.read"],
  "host_id": "host_<32 lowercase hex>",
  "protocol_version": "1.0"
}
```

- Signed bytes (WP-R3B correction; direct Ed25519 over the canonical input, no extra label):
  `LP("veyra-auth-v1") || LP(host_id) || LP(device_id) || LP(challenge_id) || LP(nonce32) ||
  LP(protocol_version)`. `LP(x) = u16_be(len(x)) || x`; `LP([1])` for `v=1` if included.
- Challenge is consumed atomically; expired/replayed/revoked/unknown/wrong-signature all
  yield generic 401 `unauthenticated` (no enumeration/details); malformed input 422
  `validation_failed`; rate limits 429 `rate_limited`.
- Token is opaque 32-byte `vst_`; server stores only `SHA-256(token)`; absolute TTL 30 min,
  idle 10 min (server-authoritative; monotonic timers recommended; wall clock display/audit
  only); live device/scope check per request; scope changes/revocation invalidate immediately;
  device revocation also invalidates pending challenges/sessions, revokes permission grants
  and closes SSE streams (SSE must revalidate periodically); host restart invalidates
  in-memory sessions/challenges; tokens only in `Authorization` header, never URLs/logs;
  `Cache-Control: no-store` recommended. Pairing never issues a bearer token.
- Idempotency/retry: challenge/token are single-use non-idempotent state transitions; a retry
  after consumption returns generic 401 and requires a new challenge (and a new pairing window
  for claim/confirm). POST bodies are bounded; rate limits/body caps are M6-tunable.

### 5.5.3 WP-R3B pairing/TLS/auth errata and proposed refinements (pending D-06)

These remain **proposals for D-06**; no production DTO/endpoint code was changed in WP-R3B.
See [the WP-R3B report](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md) §3–§9 for the
byte-exact grammar, test evidence and conditions.

1. **Host-first confirmation retained:** `host_confirm` stays in `PairingClaimResponse`;
   the client verifies `host_signature` and `host_confirm` before sending `confirm`. The
   WP-R3B draft's offline-enumeration hypothesis was disproven by SPAKE2 algebra, A8,
   A1/A2 10^6-candidate sweeps and crate source; do not relocate `host_confirm` (no
   non-additive v1 change).
2. **Additive fields (proposed):** claim response adds `protocol_version` (`"1.0"`, and
   `host_nonce` is fresh per evaluated claim); confirm request adds `host_nonce` (32 bytes)
   binding the pending claim so a stale/cross-claim confirm is rejected without aborting the
   current claim. `PairingClaimResponse` currently requires `host_confirm`; `PairingConfirmResponse`
   currently has no `host_confirm`; keep that shape, add the fields above, and validate all
   fields strictly.
3. **SPAKE2 shared context:** excludes `pairing_id` (a code-mode client does not know it
   before claim); includes `v`, protocol version, mode, SPKI hash, client nonce, device pub,
   device name and requested scopes. `T` binds pairing id, host id/public key/SPKI/host name,
   host/client nonces, device key/name, requested/granted scopes and both 33-byte SPAKE2
   messages; absent mode messages are `LP(empty)`. Use domain-separated LP labels and
   strict canonical base64url/hex/UTF-8/list encoding.
4. **Credential signature:** bind `v` (`LP([1])`), `protocol_version`, `host_id`, `device_id`,
   `device_pub`, `device_name`, canonical scopes and canonical RFC 3339 `paired_at`; verify
   all fields/derived `device_id` before client persistence. Credential remains non-secret;
   host DB is authority. Whether the bound credential fields are additive credential DTO
   fields or sourced from the outer confirm response is a D-06 decision; the shipped
   credential DTO currently lacks `device_name`/`protocol_version` (§5.5).
5. **State/attempt policy:** one active window; TTL 60–600 s default 300; one pending claim
   with 60 s claim deadline; each evaluated claim consumes one attempt; QR wrong proof/code
   claim each consume one; failed/timed-out confirm consumes no second attempt and reopens
   if attempts remain; lock at 5 failed attempts; 6th rejected; malformed syntax is 422
   before window lookup and consumes no attempt; new start/admin cancel/restart closes/zeroizes;
   generic `pairing_failed` for window failures; `pairing_unavailable` only host-level
   disabled/unavailable.
6. **Identity/recovery:** verify startup key-derived public key, `HostId` and SPKI against
   `host_identity` row; fail closed on missing key+row or mismatch/rollback (no upsert
   overwrite); regenerate cert from same key for repair; explicit local-admin reset creates
   new key/HostId/SPKI, revokes devices/sessions/grants/challenges/windows, audits, requires
   re-pair; client pin mismatch hard-fails (no TOFU/auto-repin); re-pair requires a **fresh
   device key** (reject a key matching any active or revoked device; owner confirm); QR
   response-loss may re-auth only after host pin verification; code-mode response loss
   requires a fresh window; pairing secrets/code/`K` remain memory-only (do not populate
   `pairing_session.secret_hash`/`short_code_hash`).
7. **Local-admin host pinning:** any local-admin client must verify/pin host SPKI and
   `host_id` before sending `vla_`; loopback alone is never authentication; D-21 mechanism
   remains open.
8. **TLS/verification:** TLS 1.3-only (production compile out TLS1.2), ALPN `http/1.1`, no
   tickets/0-RTT/keylog, no plaintext listener; strict one-cert Ed25519 SPKI pin verifier with
   `verify_tls12_signature` fail-closed; provisional code-mode cert acceptance only for
   pairing bootstrap and strict certificate/key checks apply; `aws-lc-rs` provider/build and
   SPAKE2 dependency (`spake2 0.4.0` RUSTSEC-2026-0620; unaudited/non-constant-time)
   remain D-06 conditions. No production implementation is claimed.

**WP-R3C research update (2026-12-27; no decision/status change):** research is complete with
verdict **NO-GO for M6/production pairing on current evidence; CONDITIONAL GO only for the
RFC 9382 P-256 research direction**. `spake2 0.4.0`, `spake2 0.5.0-pre.0`, `spake2-conflux
0.6.0`, `cpace 0.1.0` and `opaque-ke 5.0.0-pre.0` are rejected for the SPAKE2 pairing path;
`pakery-spake2 0.6.2` P-256 is an **unaudited candidate only** (4/4 RFC 9382 P-256 Appendix B
vectors, 9/9 harness checks; requires a strict Veyra wrapper, independent audit or explicit
owner risk acceptance, exact pins/notices/CI). No production PAKE or TLS provider
(`aws-lc-rs`/CMake/PQ unvalidated) is approved. Confirmed gaps remain: strict canonical
validation, additive fields (`protocol_version`/`host_nonce`/credential fields), secret-DTO
redaction/zeroization, `/v1/auth/*` DTOs, memory-only pairing schema reconciliation (future
additive migration `0002`, not implemented), local-admin host pinning/reset bootstrap and
native evidence. See [WP_R3C report](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md).

### 5.6 Versioning rules

1. `protocol_version` is `MAJOR.MINOR`; the HTTP path uses the major version (`/v1`).
2. Within a major version: additive fields/events only; clients ignore unknown fields and
   unknown event types; servers ignore unknown optional request fields.
3. Removing fields, changing semantics, or requiring new behavior is a major version (`/v2`).
4. Capability negotiation on connect (`GET /v1/info`) lets both sides disable features.
5. Golden JSON fixtures and compatibility tests live in `veyra-protocol`; a v1 client must
   still parse v1 responses after additive changes.

## 6. Hardware profile contract (v1)

The contract types below are implemented in `veyra-core::selection` (`HardwareProfile`,
`OsInfo`, `CpuInfo`, `MemoryInfo`, `GpuInfo`, `NpuInfo`, `DiskInfo`, `BackendStatus`,
`FieldProvenance`, etc.) in M1. OS probes in `veyra-hardware` are Wave 1B/M3 and are not
implemented in Wave 1A; fixtures and remaining `None` paths are tested with fabricated
profiles only.

```rust
pub struct HardwareProfile {
    pub profile_version: u32,              // 1
    pub profile_snapshot_id: ProfileSnapshotId, // persisted snapshot id used by TargetDeviceRef
    pub fingerprint: String,               // stable fields only (CPU/GPU models, VRAM/RAM class, arch);
                                           // excludes volatile available RAM/timestamps; used for calibration
    pub captured_at: Timestamp,
    pub os: OsInfo,                        // family, version, kernel, arch, virtualization hint
    pub cpu: CpuInfo,                      // arch, vendor, model, physical_cores, logical_cores, features
    pub memory: MemoryInfo,                // total_bytes, available_bytes, swap_bytes
    pub gpus: Vec<GpuInfo>,                // id, name, vendor, kind (Discrete|Integrated|Unified|Unknown),
                                           // dedicated_memory_bytes, shared_memory_bytes,
                                           // recommended_max_working_set_bytes (Metal), driver_version, backends
    pub npus: Vec<NpuInfo>,                // vendor, name, runtime_support (Unknown|None|Supported)
    pub disks: Vec<DiskInfo>,              // mount/volume id, total_bytes, available_bytes, kind,
                                           // filesystem, removable
    pub acceleration: Vec<BackendStatus>,  // backend, available, reason, runtime_id, source
    pub sources: Vec<FieldProvenance>,     // field path, probe, confidence
}
```

All fields carry provenance/confidence; unavailable values are `None`, never guessed. The
fingerprint algorithm is versioned with the profile contract; calibration records key on it.

### 6.1 Model card contract (addendum, proposed)

`ModelCardData` is the presentation-agnostic contract for cards, detail views, comparison
and the accessible list view. The Rust type is implemented in `veyra-core::selection`
(M1-07). **WP-R6 (2026-12-27) closed the M1-07 contract/storage evidence gaps:** protocol
golden fixtures/tests cover selection/estimate/model-card contracts (including `Unrated`
ratings and optional-field/additive-field behavior), dedicated `ModelCardData` tests exist
in `veyra-core::selection`, and the current `ModelRepoInfo`/`RepositoryInfo` are explicitly
documented as the Phase 1 subset of the fields described here (§7/§6.1); real card assembly
remains M3-10. Fields (all optional values carry `source` + `confidence`):

```rust
pub struct ModelCardData {
    pub candidate: CandidateRef,             // source, repo_id, revision, artifact_path
    pub profile_id: Option<ProfileId>,       // rating is relative to profile/role
    pub target: TargetDeviceRef,             // rating/estimates relative to target hardware
    pub model_name: String,
    pub display_name_after_install: String,  // default; user-editable, not identity
    pub repository: RepositoryInfo,          // Phase 1 subset: repo_id, revision_sha, publisher,
                                             // commit_date, base_model, signed_commit? (repository-level
                                             // provenance deferred M3-06/M3-10; artifact provenance is
                                             // the top-level `provenance` field below)
    pub intended_purpose: PurposeInfo,       // role, task fit, declared vs inferred
    pub rating: RatingInfo,                  // tier (may be Unrated for discovery-only) + reasons + confidence + breakdown
    pub capabilities: CapabilitySummary,     // streaming, tools (evidence tier), reasoning, vision,
                                             // languages, context_window, voice/speaker support, quantizations
    pub download: SizeValue,                 // exact when artifact sizes known; None/Unknown otherwise
    pub installed_storage: SizeRange,        // installed footprint only (excludes transient staging + reserve)
    pub staging_peak: SizeValue,
    pub free_space_required: SizeValue,
    pub estimated_ram: MemoryRange,          // min..recommended + source + confidence + basis
    pub estimated_vram: MemoryRange,         // min..recommended; unified_memory flag
    pub unified_memory: bool,
    pub context_window: ContextInfo,         // max + context used for estimate
    pub runtime_compatibility: RuntimeCompatibility, // adapters, backends, required version
    pub quantization: QuantizationInfo,      // format + type + bytes/param if known
    pub license: LicenseInfo,                // id, name, url, gated (NotGated|Auto|Manual), acceptance required
    pub provenance: ProvenanceInfo,          // hash present, hash_source, verified, source, warnings
    pub fit: FitClass,
    pub performance: PerformanceEstimate,    // ranges or explicit Unknown + EstimateSource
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

`ModelRepoInfo` includes: `repo_id`, `revision_sha`, `last_modified`, `gated` (`NotGated |
Auto | Manual`), `private`, `license` (`id`, `name`, `link`), `tags`, `pipeline_tag`,
`library_name`, `base_models`, `languages`, `downloads`/`likes` (discovery signals only),
`artifacts` (path, size, `sha256` from LFS OID when present, format guess, quantization,
architecture, context length from bounded `raw/config.json` and/or GGUF header Range read
when available; otherwise heuristic/lower confidence), `chat_template_present: bool`,
`readme_excerpt` (bounded), `metadata_sources` (which fields came from which endpoint).
Search/tree pagination limits and rate-limit/backoff behavior are documented; results are
discovery-only and never ranked. Full normalization and security rules:
[MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md).

**Implementation note (WP-R4 I-13; clarified by WP-R6 2026-12-27):** current
`veyra-core::selection::ModelRepoInfo` intentionally implements the Phase 1 discovery subset
(`repo_id`, `revision_sha`, `last_modified`, `gated`, `private`, `license`, `tags`,
`pipeline_tag`); the richer fields listed above (`library_name`, `base_models`, `languages`,
`downloads`/`likes`, `artifacts`, `chat_template_present`, `readme_excerpt`,
`metadata_sources`) are deferred to M3 metadata normalization (M3-06) and card assembly
(M3-10). `RepositoryInfo` implements the Phase 1 subset (`repo_id`, `revision_sha`,
`publisher`, `commit_date`, `base_model`, `signed_commit`) and does not yet include a
repository-level `provenance` block; artifact verification provenance is carried by the
top-level `ModelCardData::provenance` field. These are documented Phase 1 subsets, not
wire/type changes; no network or metadata fetching exists in M1. Align types or contract
text when M3 metadata normalization is implemented.

## 8. Contract test obligations

| Contract | Test type | Phase 1 gate |
|---|---|---|
| `InferenceRuntime` | Shared contract suite run against mock + llama.cpp (env-gated) + OpenAI-compat stub; WP-R7 hardened 22-case suite with negative detector tests, exact error mapping, buffered cancellation rule, cooperative event cap, core scripted engine fake and storage→inference/platform→protocol integration tests | Required (real adapters remain gated; M2 not complete) |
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
| Host events | `/v1/events` fixtures; event_seq vs conversation seq separation; Last-Event-ID resume and scope filtering | Required (Phase 1 for host/model/install events; download events Phase 2) |
| Local admin auth | Loopback alone denied; local-admin credential required; non-admin loopback refusal; security-sensitive settings require host.admin/local admin | Required (Phase 1 M6) |
| Permission origin binding | Only originating device or local admin may decide/cancel; cross-device denial `origin_device_mismatch`; timeout→deny | Required (Phase 1) |
| Hash policy | Publisher LFS OID verified vs locally computed hash recorded with provenance warning/ack; mismatch rejection | Required (Phase 1 import; download Phase 2) |
| Idempotency | Duplicate turn POST with same key returns same turn; 409 on conflicting payload; survives restart | Required (Phase 1) |
