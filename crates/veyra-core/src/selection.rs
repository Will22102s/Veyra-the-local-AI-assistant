//! Model selection, estimation, installation and model-card contracts.
//!
//! `docs/INTERFACE_CONTRACTS.md` §4.1 and §6.1; `docs/adr/ADR-0015` and `ADR-0018`.
//! Discovery, estimation, recommendation, selection, download, verification and
//! management are logically separate. Pre-verification estimates use [`CandidateRef`];
//! a verified [`ModelIdentity`] is created only after
//! verification. All estimation/recommendation/selection requests carry a
//! [`TargetDeviceRef`].

use serde::{Deserialize, Serialize};

use crate::capabilities::{
    AccelerationBackend, RuntimeCapabilities, RuntimeDescriptor, ToolCallingSupport,
};
use crate::ids::{
    ConfirmationId, DeviceId, DownloadJobId, HostId, ProfileId, ProfileSnapshotId,
    SelectionSessionId,
};
use crate::installation::{Installation, TaskProfile};
use crate::model::{
    GatedState, HashSource, LicenseInfo, ModelFormat, ModelIdentity, ModelRole, ModelSourceKind,
};
use crate::profile::AssistantProfile;
use crate::time::Timestamp;

/// Actor that confirms or accepts a license/action.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "device_id", rename_all = "snake_case")]
pub enum Actor {
    /// Local CLI/admin on the host (not a paired device).
    LocalAdmin,
    /// A paired device.
    Device(DeviceId),
}

/// Target device for estimation/recommendation/selection.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum TargetDeviceId {
    /// The centralized host (Phase 1–2 default).
    Host(HostId),
    /// A paired device (future distributed deployments).
    Device(DeviceId),
}

/// Explicit target-device reference threaded through estimation, recommendation and
/// selection requests (`ADR-0015`, `ADR-0018`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetDeviceRef {
    /// Target device identity.
    pub target: TargetDeviceId,
    /// Hardware profile snapshot used for the estimate.
    pub hardware_profile_id: ProfileSnapshotId,
    /// Stable hardware fingerprint.
    pub hardware_fingerprint: String,
}

/// Pre-verification candidate model reference (no full identity yet).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateRef {
    /// Source kind.
    pub source: ModelSourceKind,
    /// Repository identifier for remote candidates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo_id: Option<String>,
    /// Pinned 40-char commit SHA for remote candidates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// Primary artifact path.
    pub artifact_path: String,
    /// Functional role.
    pub role: ModelRole,
    /// Artifact format.
    pub format: ModelFormat,
    /// Expected primary artifact size, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_size_bytes: Option<u64>,
    /// Publisher LFS SHA-256 OID when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    /// Hash provenance when known/computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash_source: Option<HashSource>,
}

/// Source/provenance label of an estimate value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstimateSource {
    /// Measured on this exact device.
    MeasuredThisDevice,
    /// Measured on similar hardware.
    MeasuredSimilarHardware,
    /// Estimated from model class/metadata.
    EstimatedClass,
    /// Unknown; no fabricated value.
    Unknown,
}

/// Confidence label attached to estimates and ratings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// High confidence.
    High,
    /// Medium confidence.
    Medium,
    /// Low confidence.
    Low,
    /// Unknown confidence.
    Unknown,
}

/// Fit classification of a model relative to a target device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FitClass {
    /// Fits comfortably within budget.
    Comfortable,
    /// Fits tightly.
    Tight,
    /// Does not fit.
    WillNotFit,
    /// Fit could not be determined.
    Unknown,
}

/// Relative rating tier shown to users (ratings are relative to profile/role + target).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RatingTier {
    /// Best match for the profile/role and target.
    BestMatch,
    /// Good match.
    GoodMatch,
    /// Acceptable match.
    Acceptable,
    /// Not recommended.
    NotRecommended,
    /// Discovery-only candidate with no rating.
    Unrated,
}

/// A size estimate with provenance and confidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizeValue {
    /// Exact or estimated bytes; `None` when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Source of the value.
    pub source: EstimateSource,
    /// Confidence of the value.
    pub confidence: Confidence,
}

/// A size range with provenance and confidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizeRange {
    /// Minimum expected bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_bytes: Option<u64>,
    /// Maximum expected bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<u64>,
    /// Source of the range.
    pub source: EstimateSource,
    /// Confidence of the range.
    pub confidence: Confidence,
}

/// A memory range (minimum/recommended) with source, confidence and basis text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryRange {
    /// Minimum expected bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_bytes: Option<u64>,
    /// Recommended bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_bytes: Option<u64>,
    /// Source of the range.
    pub source: EstimateSource,
    /// Confidence of the range.
    pub confidence: Confidence,
    /// Human-readable basis of the estimate.
    pub basis: String,
}

impl MemoryRange {
    /// Returns an explicit unknown range (no fabricated values).
    #[must_use]
    pub fn unknown(basis: impl Into<String>) -> Self {
        Self {
            min_bytes: None,
            recommended_bytes: None,
            source: EstimateSource::Unknown,
            confidence: Confidence::Unknown,
            basis: basis.into(),
        }
    }
}

/// A numeric performance range (for example TTFT in milliseconds).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Range {
    /// Minimum value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// Maximum value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}

/// Performance estimate; `Unknown` carries no ranges (never fabricated).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerformanceEstimate {
    /// Time-to-first-token range in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttft_ms: Option<Range>,
    /// Decode throughput range in tokens per second.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decode_tokens_per_second: Option<Range>,
    /// Source of the performance estimate.
    pub source: EstimateSource,
    /// Confidence of the performance estimate.
    pub confidence: Confidence,
    /// Conditions under which the estimate applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conditions: Option<String>,
}

impl PerformanceEstimate {
    /// Returns an explicit unknown performance estimate (both ranges `None`).
    #[must_use]
    pub fn unknown() -> Self {
        Self {
            ttft_ms: None,
            decode_tokens_per_second: None,
            source: EstimateSource::Unknown,
            confidence: Confidence::Unknown,
            conditions: None,
        }
    }
}

/// A documented assumption behind an estimate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstimateAssumption {
    /// Stable assumption code.
    pub code: String,
    /// Human-readable explanation.
    pub message: String,
}

/// A warning attached to an estimate (for example unmeasured performance).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstimateWarning {
    /// Stable warning code.
    pub code: String,
    /// Human-readable explanation.
    pub message: String,
}

/// Resource estimate returned by `ResourceEstimator`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceEstimate {
    /// Estimator version.
    pub estimator_version: String,
    /// Policy version.
    pub policy_version: String,
    /// Candidate being estimated (not a verified identity).
    pub candidate: CandidateRef,
    /// Target device.
    pub target: TargetDeviceRef,
    /// Download size.
    pub download: SizeValue,
    /// Installed footprint only (excludes transient staging and volume reserve).
    pub installed_disk: SizeRange,
    /// Transient staging peak during download/import.
    pub staging_peak: SizeValue,
    /// Download + staging peak + reserve (preflight check).
    pub free_space_required: SizeValue,
    /// RAM range.
    pub ram: MemoryRange,
    /// VRAM range (shared/unified memory reported via `unified_memory` + `basis`).
    pub vram: MemoryRange,
    /// Whether the target uses unified/shared memory.
    pub unified_memory: bool,
    /// Performance estimate (ranges or explicit `Unknown`).
    pub performance: PerformanceEstimate,
    /// Fit classification.
    pub fit: FitClass,
    /// Assumptions.
    pub assumptions: Vec<EstimateAssumption>,
    /// Warnings.
    pub warnings: Vec<EstimateWarning>,
    /// Computation timestamp (excluded from determinism assertions; injected clock).
    pub computed_at: Timestamp,
}

/// Normalized artifact metadata from bounded GGUF/config parsing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelArtifactMetadata {
    /// Architecture identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub architecture: Option<String>,
    /// Quantization label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantization: Option<String>,
    /// Parameter count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameter_count: Option<u64>,
    /// Maximum context length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_length: Option<u32>,
    /// Exact primary artifact size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size_bytes: Option<u64>,
    /// Artifact format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<ModelFormat>,
}

/// Operating-system description in a hardware profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsInfo {
    /// OS family (`linux`, `windows`, `macos`, …).
    pub family: String,
    /// OS version when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Kernel version when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kernel: Option<String>,
    /// CPU architecture.
    pub arch: String,
    /// Virtualization hint when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub virtualization: Option<String>,
}

/// CPU description in a hardware profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CpuInfo {
    /// CPU architecture.
    pub arch: String,
    /// CPU vendor when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    /// CPU model when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Physical core count when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physical_cores: Option<u32>,
    /// Logical core count when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logical_cores: Option<u32>,
    /// CPU feature flags when available.
    #[serde(default)]
    pub features: Vec<String>,
}

/// Memory description in a hardware profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryInfo {
    /// Total physical RAM when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    /// Available RAM when available (volatile; excluded from fingerprint).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_bytes: Option<u64>,
    /// Swap size when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swap_bytes: Option<u64>,
}

/// Kind of GPU adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GpuKind {
    /// Discrete GPU.
    Discrete,
    /// Integrated GPU.
    Integrated,
    /// Unified/shared memory GPU (for example Apple Silicon).
    Unified,
    /// Unknown kind.
    Unknown,
}

/// GPU adapter description in a hardware profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpuInfo {
    /// Stable adapter identifier.
    pub id: String,
    /// Adapter name.
    pub name: String,
    /// Vendor when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    /// Adapter kind.
    pub kind: GpuKind,
    /// Dedicated VRAM when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dedicated_memory_bytes: Option<u64>,
    /// Shared memory when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_memory_bytes: Option<u64>,
    /// Metal `recommendedMaxWorkingSetSize` when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_max_working_set_bytes: Option<u64>,
    /// Driver version when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driver_version: Option<String>,
    /// Supported acceleration backends.
    #[serde(default)]
    pub backends: Vec<AccelerationBackend>,
}

/// NPU runtime support status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NpuRuntimeSupport {
    /// Support could not be determined.
    Unknown,
    /// No runtime support.
    None,
    /// Supported.
    Supported,
}

/// NPU description in a hardware profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NpuInfo {
    /// Vendor when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    /// Device name.
    pub name: String,
    /// Runtime support status.
    pub runtime_support: NpuRuntimeSupport,
}

/// Disk/volume description in a hardware profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskInfo {
    /// Mount/volume identifier.
    pub id: String,
    /// Total bytes when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    /// Available bytes when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_bytes: Option<u64>,
    /// Disk kind (SSD/HDD/removable) when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Filesystem when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filesystem: Option<String>,
    /// Whether the volume is removable.
    pub removable: bool,
}

/// Availability status of one acceleration backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendStatus {
    /// Backend.
    pub backend: AccelerationBackend,
    /// Whether the backend is available.
    pub available: bool,
    /// Reason when unavailable/unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Runtime identifier that reported the status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime_id: Option<String>,
    /// Probe source label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Provenance for one hardware-profile field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldProvenance {
    /// Field path.
    pub field: String,
    /// Probe name.
    pub probe: String,
    /// Confidence.
    pub confidence: Confidence,
}

/// Hardware profile v1 contract (`INTERFACE_CONTRACTS` §6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareProfile {
    /// Profile contract version (`1`).
    pub profile_version: u32,
    /// Persisted snapshot identifier used by `TargetDeviceRef`.
    pub profile_snapshot_id: ProfileSnapshotId,
    /// Stable fingerprint of non-volatile fields only.
    pub fingerprint: String,
    /// Capture timestamp.
    pub captured_at: Timestamp,
    /// OS description.
    pub os: OsInfo,
    /// CPU description.
    pub cpu: CpuInfo,
    /// Memory description.
    pub memory: MemoryInfo,
    /// GPU adapters.
    #[serde(default)]
    pub gpus: Vec<GpuInfo>,
    /// NPUs.
    #[serde(default)]
    pub npus: Vec<NpuInfo>,
    /// Disks/volumes.
    #[serde(default)]
    pub disks: Vec<DiskInfo>,
    /// Acceleration backend status.
    #[serde(default)]
    pub acceleration: Vec<BackendStatus>,
    /// Per-field provenance.
    #[serde(default)]
    pub sources: Vec<FieldProvenance>,
}

/// Versioned calibration snapshot input to the estimator (Phase 2 data; empty allowed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalibrationSnapshot {
    /// Calibration snapshot version.
    pub snapshot_version: String,
    /// Hardware fingerprint the calibration data belongs to, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hardware_fingerprint: Option<String>,
}

impl Default for CalibrationSnapshot {
    fn default() -> Self {
        Self {
            snapshot_version: "none".to_owned(),
            hardware_fingerprint: None,
        }
    }
}

/// Versioned estimation policy.
///
/// Provisional Phase 1 constants (D-18) are added by M3-08 after the owner/architect
/// decision; this contract only carries the policy version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstimationPolicy {
    /// Policy version identifier.
    pub policy_version: String,
}

/// Input passed to `ResourceEstimator::estimate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EstimateInput {
    /// Candidate being estimated.
    pub candidate: CandidateRef,
    /// Parsed artifact metadata.
    pub artifact_metadata: ModelArtifactMetadata,
    /// Target hardware profile.
    pub hardware: HardwareProfile,
    /// Target device reference.
    pub target: TargetDeviceRef,
    /// Runtime capabilities.
    pub runtime: RuntimeCapabilities,
    /// Calibration snapshot.
    pub calibration: CalibrationSnapshot,
    /// Estimation policy.
    pub policy: EstimationPolicy,
    /// Injected timestamp.
    pub now: Timestamp,
}

/// Input passed to `ResourceEstimator::plan_profile`.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfilePlanInput {
    /// Profile whose role bindings are planned.
    pub profile: AssistantProfile,
    /// Estimates for the roles the profile uses.
    pub role_estimates: Vec<ResourceEstimate>,
}

/// Resource plan for an assistant profile (LLM + optional STT/TTS).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourcePlan {
    /// LLM memory range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llm: Option<MemoryRange>,
    /// Optional STT memory range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stt: Option<MemoryRange>,
    /// Optional TTS memory range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts: Option<MemoryRange>,
    /// Peak RAM range.
    pub peak_ram: MemoryRange,
    /// Peak VRAM range.
    pub peak_vram: MemoryRange,
    /// Notes explaining the plan.
    #[serde(default)]
    pub notes: Vec<String>,
}

/// Versioned automatic-selection policy (thresholds remain D-17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionPolicy {
    /// Policy version identifier.
    pub policy_version: String,
    /// Minimum rating tier eligible for automatic selection.
    pub min_auto_rating: RatingTier,
    /// Minimum confidence eligible for automatic selection.
    pub min_auto_confidence: Confidence,
    /// Whether a tight fit may be auto-selected (recommended false).
    pub allow_tight_auto: bool,
    /// Whether a publisher hash is required for automatic selection.
    pub require_publisher_hash_for_auto: bool,
}

/// License policy applied during filtering/recommendation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicensePolicy {
    /// Allowed license identifiers (empty = no restriction beyond flags).
    #[serde(default)]
    pub allowed_license_ids: Vec<String>,
    /// Whether gated repositories are allowed.
    #[serde(default)]
    pub allow_gated: bool,
    /// Whether unknown license metadata is allowed.
    #[serde(default)]
    pub allow_unknown_license: bool,
}

/// Hard user constraints for recommendation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionConstraints {
    /// Maximum download bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_download_bytes: Option<u64>,
    /// Preferred quantization label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_quantization: Option<String>,
    /// Minimum context tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_context_tokens: Option<u32>,
    /// Whether tool calling is required.
    #[serde(default)]
    pub require_tool_calling: bool,
}

/// Request passed to `RecommendationEngine::recommend`.
#[derive(Debug, Clone, PartialEq)]
pub struct RecommendationRequest {
    /// Target device.
    pub target: TargetDeviceRef,
    /// Optional profile the recommendation is relative to.
    pub profile_id: Option<ProfileId>,
    /// Role being selected.
    pub role: ModelRole,
    /// Task profile.
    pub task: TaskProfile,
    /// License policy.
    pub license_policy: LicensePolicy,
    /// Hard constraints.
    pub constraints: SelectionConstraints,
    /// Selection policy.
    pub policy: SelectionPolicy,
}

/// One component of a recommendation score breakdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreComponent {
    /// Component key.
    pub key: String,
    /// Normalized component value.
    pub value: f32,
    /// Weight applied.
    pub weight: f32,
}

/// Explainable score breakdown for a recommendation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScoreBreakdown {
    /// Score components.
    #[serde(default)]
    pub components: Vec<ScoreComponent>,
    /// Explanatory notes.
    #[serde(default)]
    pub notes: Vec<String>,
}

/// A scored/rated recommendation candidate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recommendation {
    /// Candidate.
    pub candidate: CandidateRef,
    /// Relative rating tier.
    pub rating: RatingTier,
    /// Optional internal score (UI shows tier + reasons).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f32>,
    /// Confidence.
    pub confidence: Confidence,
    /// Fit class.
    pub fit: FitClass,
    /// Estimate.
    pub estimate: ResourceEstimate,
    /// Human-readable reasons.
    #[serde(default)]
    pub reasons: Vec<String>,
    /// Warnings.
    #[serde(default)]
    pub warnings: Vec<String>,
    /// Score breakdown.
    pub breakdown: ScoreBreakdown,
}

/// Set of recommendations returned by `RecommendationEngine::recommend`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecommendationSet {
    /// Target device.
    pub target: TargetDeviceRef,
    /// Task profile.
    pub task: TaskProfile,
    /// Policy version used.
    pub policy_version: String,
    /// Recommended candidates.
    pub items: Vec<Recommendation>,
}

/// Candidate plus metadata passed to the recommendation engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelCandidate {
    /// Pre-verification candidate reference.
    pub candidate: CandidateRef,
    /// Model name for display.
    pub model_name: String,
    /// Declared license.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<LicenseInfo>,
    /// Artifact metadata.
    pub metadata: ModelArtifactMetadata,
}

/// Snapshot of estimate inputs persisted with a selection session/plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstimateInputsSnapshot {
    /// Hardware profile snapshot identifier.
    pub hardware_profile_id: ProfileSnapshotId,
    /// Hardware fingerprint.
    pub hardware_fingerprint: String,
    /// Runtime descriptor.
    pub runtime_descriptor: RuntimeDescriptor,
    /// Candidate reference.
    pub candidate: CandidateRef,
    /// Estimator version.
    pub estimator_version: String,
    /// Policy version.
    pub policy_version: String,
}

impl EstimateInputsSnapshot {
    /// Returns whether `self` is stale compared with the current snapshot.
    ///
    /// Any change to hardware profile/fingerprint, runtime descriptor, candidate
    /// (including revision/hash/size), estimator version or policy version invalidates
    /// the previous estimate and requires reconfirmation.
    #[must_use]
    pub fn is_stale(&self, current: &Self) -> bool {
        self != current
    }
}

/// Selection mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionMode {
    /// Hardware-based recommended candidates (Phase 2 policy; Phase 1 contract).
    HardwareRecommended,
    /// Manual Hugging Face search/filter (discovery only; same validation).
    ManualSearch,
    /// Local file import.
    LocalImport,
}

/// State of a selection session state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionState {
    /// Session created; no candidates yet.
    Draft,
    /// Candidates are available.
    CandidatesReady,
    /// A candidate was chosen and estimated.
    CandidateChosen,
    /// Preflight passed for the chosen candidate.
    PreflightPassed,
    /// Plan confirmed and persisted.
    Confirmed,
    /// Download/import in progress (Phase 2 downloader; Phase 1 local import).
    Downloading,
    /// Verification in progress.
    Verifying,
    /// Installation registered after verification.
    Installed,
    /// Session cancelled.
    Cancelled,
    /// Session failed.
    Failed,
}

/// Selection/onboarding session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelectionSession {
    /// Session identifier.
    pub id: SelectionSessionId,
    /// Target device.
    pub target: TargetDeviceRef,
    /// Profile the selection is for, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<ProfileId>,
    /// Role being selected.
    pub role: ModelRole,
    /// Selection mode.
    pub mode: SelectionMode,
    /// Current state.
    pub state: SelectionState,
    /// Candidate recommendations.
    #[serde(default)]
    pub candidates: Vec<Recommendation>,
    /// Chosen candidate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<CandidateRef>,
    /// Current estimate for the chosen candidate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate: Option<ResourceEstimate>,
    /// Estimate input snapshot for stale checks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate_inputs: Option<EstimateInputsSnapshot>,
    /// Latest preflight result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preflight: Option<InstallPreflight>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last update timestamp.
    pub updated_at: Timestamp,
    /// Expiry timestamp.
    pub expires_at: Timestamp,
}

/// Request passed to `SelectionService::create_session`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateSelectionSession {
    /// Target device.
    pub target: TargetDeviceRef,
    /// Optional profile.
    pub profile_id: Option<ProfileId>,
    /// Role being selected.
    pub role: ModelRole,
    /// Selection mode.
    pub mode: SelectionMode,
}

/// One artifact planned for download/import (excludes repository scripts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedArtifact {
    /// Repo-relative or import-relative path.
    pub path: String,
    /// Expected size in bytes.
    pub size_bytes: u64,
    /// Expected SHA-256 when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    /// Hash provenance when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash_source: Option<HashSource>,
}

/// How a license acceptance was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcceptanceVia {
    /// Hardware-based onboarding flow.
    Onboarding,
    /// Manual Hugging Face search flow.
    ManualSearch,
    /// Local file import flow.
    LocalImport,
}

/// License acceptance record; pending acceptance is carried in `InstallPlan` and
/// finalized with the verified identity during registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseAcceptance {
    /// Revision accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// License identifier.
    pub license_id: String,
    /// License name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license_name: Option<String>,
    /// License URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license_url: Option<String>,
    /// When the license was accepted.
    pub accepted_at: Timestamp,
    /// Who accepted it.
    pub accepted_by: Actor,
    /// Through which flow.
    pub accepted_via: AcceptanceVia,
    /// Optional hash of the license text shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license_text_hash: Option<String>,
}

/// Persisted, confirmed installation plan (pre-verification).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstallPlan {
    /// Confirmation identifier referenced by the downloader.
    pub id: ConfirmationId,
    /// Selection session that produced the plan.
    pub selection_session_id: SelectionSessionId,
    /// Target device.
    pub target: TargetDeviceRef,
    /// Candidate snapshot (revision/size/expected hash).
    pub candidate: CandidateRef,
    /// Planned artifacts (primary + split shards/tokenizer/config/projector).
    pub artifacts: Vec<PlannedArtifact>,
    /// Destination path relative to the model store root.
    pub destination_rel_path: String,
    /// Default display name (user-editable, not identity).
    pub default_display_name: String,
    /// Pending license acceptance; finalized with identity after verification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license_acceptance: Option<LicenseAcceptance>,
    /// Estimate snapshot shown at confirmation time.
    pub estimate_snapshot: ResourceEstimate,
    /// Estimate input snapshot for stale checks.
    pub estimate_inputs: EstimateInputsSnapshot,
    /// Actor that confirmed the plan.
    pub confirmed_by: Actor,
    /// When the plan was confirmed.
    pub confirmed_at: Timestamp,
}

/// A blocker or warning produced by `InstallPreflight`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightIssue {
    /// Stable issue code (for example `insufficient_disk`).
    pub code: String,
    /// Human-readable, redacted message.
    pub message: String,
    /// Optional identifier-only details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

/// Result of `InstallPreflight` for a chosen candidate.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallPreflight {
    /// Whether confirmation is allowed.
    pub ok: bool,
    /// Blocking issues; any blocker makes `ok` false.
    #[serde(default)]
    pub blockers: Vec<PreflightIssue>,
    /// Non-blocking warnings (tight memory, unmeasured performance, local hash).
    #[serde(default)]
    pub warnings: Vec<PreflightIssue>,
}

/// State of a download job (Phase 2 downloader; contract only in Phase 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadJobState {
    /// Job queued.
    Queued,
    /// Job downloading.
    Downloading,
    /// Job paused.
    Paused,
    /// Job verifying staged artifacts.
    Verifying,
    /// Job completed and verified.
    Completed,
    /// Job cancelled.
    Cancelled,
    /// Job failed.
    Failed,
}

/// Download job record (`DownloadManager`; downloader is Phase 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadJob {
    /// Job identifier.
    pub id: DownloadJobId,
    /// Selection session that produced the plan.
    pub selection_session_id: SelectionSessionId,
    /// Confirmed plan referenced by the job.
    pub confirmation_id: ConfirmationId,
    /// Current state.
    pub state: DownloadJobState,
    /// Total bytes when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_total: Option<u64>,
    /// Bytes completed so far.
    pub bytes_done: u64,
    /// Stable error code when failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last update timestamp.
    pub updated_at: Timestamp,
    /// Completion timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<Timestamp>,
}

/// A staged artifact presented to `VerificationService::verify`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedArtifact {
    /// Staged path (host-local).
    pub path: String,
    /// Observed size when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    /// Locally computed SHA-256 when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// Result of successful verification; required before registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedArtifact {
    /// Verified path.
    pub path: String,
    /// Verified size in bytes.
    pub size_bytes: u64,
    /// Verified SHA-256.
    pub sha256: String,
    /// Provenance of the verified hash.
    pub hash_source: HashSource,
}

/// Registration input requiring a verified artifact (no registration before verification).
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedRegistration {
    /// Verified immutable identity.
    pub identity: ModelIdentity,
    /// Installation record referencing the identity.
    pub installation: Installation,
    /// Finalized license acceptance.
    pub license_acceptance: Option<LicenseAcceptance>,
    /// Proof of verification returned by `VerificationService`.
    pub verified_artifact: VerifiedArtifact,
}

/// Repository provenance shown on a model card.
///
/// **Phase 1 contract subset (`INTERFACE_CONTRACTS` §6.1/§7):** this struct carries the
/// implemented provenance fields (`repo_id`, `revision_sha`, `publisher`, `commit_date`,
/// `base_model`, `signed_commit`). Repository-level metadata normalization fields listed in
/// the broader addendum (for example a separate repository `provenance` block) are
/// deferred to M3 metadata normalization (M3-06) and card assembly (M3-10); artifact
/// verification provenance is carried separately by [`ModelCardData::provenance`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepositoryInfo {
    /// Repository identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo_id: Option<String>,
    /// Pinned revision SHA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision_sha: Option<String>,
    /// Publisher name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// Commit date when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_date: Option<Timestamp>,
    /// Base model when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_model: Option<String>,
    /// Whether the commit was signed, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed_commit: Option<bool>,
}

/// Purpose information shown on a model card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurposeInfo {
    /// Model role.
    pub role: ModelRole,
    /// Task fit labels.
    #[serde(default)]
    pub task_fit: Vec<TaskProfile>,
    /// Whether the purpose was declared by the publisher (`true`) or inferred.
    pub declared: bool,
}

/// Rating information shown on a model card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RatingInfo {
    /// Rating tier (may be `Unrated`).
    pub tier: RatingTier,
    /// Human-readable reasons.
    #[serde(default)]
    pub reasons: Vec<String>,
    /// Confidence.
    pub confidence: Confidence,
    /// Score breakdown.
    pub breakdown: ScoreBreakdown,
}

/// Capability summary shown on a model card.
///
/// The boolean fields are fixed by `INTERFACE_CONTRACTS` §6.1.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilitySummary {
    /// Whether streaming is supported.
    pub streaming: bool,
    /// Tool-calling support and evidence tier.
    pub tool_calling: ToolCallingSupport,
    /// Whether reasoning output is supported.
    pub reasoning: bool,
    /// Whether vision input is supported.
    pub vision: bool,
    /// Declared languages.
    #[serde(default)]
    pub languages: Vec<String>,
    /// Maximum context window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u32>,
    /// Whether voice/speaker support is declared.
    pub voice_support: bool,
    /// Declared quantization labels.
    #[serde(default)]
    pub quantizations: Vec<String>,
}

/// Context information shown on a model card.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextInfo {
    /// Maximum context tokens when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_context_tokens: Option<u32>,
    /// Context tokens used for the estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate_context_tokens: Option<u32>,
}

/// Runtime compatibility summary shown on a model card.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeCompatibility {
    /// Compatible runtime adapters.
    #[serde(default)]
    pub adapters: Vec<String>,
    /// Available backends.
    #[serde(default)]
    pub backends: Vec<AccelerationBackend>,
    /// Minimum required runtime version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_version: Option<String>,
}

/// Quantization information shown on a model card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationInfo {
    /// Artifact format.
    pub format: ModelFormat,
    /// Quantization label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantization: Option<String>,
    /// Bytes per parameter when known (encoded as integer hundredths to keep `Eq`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_per_parameter_hundredths: Option<u32>,
}

/// Provenance information shown on a model card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceInfo {
    /// Whether a hash is present.
    pub hash_present: bool,
    /// Hash provenance when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash_source: Option<HashSource>,
    /// Whether the artifact was verified.
    pub verified: bool,
    /// Source kind.
    pub source: ModelSourceKind,
    /// Provenance warnings.
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// A model-card warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelCardWarning {
    /// Stable warning code.
    pub code: String,
    /// Human-readable message.
    pub message: String,
}

/// Presentation-agnostic model-card contract (`INTERFACE_CONTRACTS` §6.1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelCardData {
    /// Candidate reference.
    pub candidate: CandidateRef,
    /// Optional profile the rating is relative to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<ProfileId>,
    /// Target device the estimates are relative to.
    pub target: TargetDeviceRef,
    /// Model name.
    pub model_name: String,
    /// Default display name after install (user-editable, not identity).
    pub display_name_after_install: String,
    /// Repository provenance.
    pub repository: RepositoryInfo,
    /// Purpose information.
    pub intended_purpose: PurposeInfo,
    /// Rating information.
    pub rating: RatingInfo,
    /// Capability summary.
    pub capabilities: CapabilitySummary,
    /// Download size.
    pub download: SizeValue,
    /// Installed footprint only.
    pub installed_storage: SizeRange,
    /// Transient staging peak.
    pub staging_peak: SizeValue,
    /// Free space required for preflight.
    pub free_space_required: SizeValue,
    /// Estimated RAM.
    pub estimated_ram: MemoryRange,
    /// Estimated VRAM.
    pub estimated_vram: MemoryRange,
    /// Whether target memory is unified/shared.
    pub unified_memory: bool,
    /// Context information.
    pub context_window: ContextInfo,
    /// Runtime compatibility.
    pub runtime_compatibility: RuntimeCompatibility,
    /// Quantization information.
    pub quantization: QuantizationInfo,
    /// License information.
    pub license: LicenseInfo,
    /// Provenance information.
    pub provenance: ProvenanceInfo,
    /// Fit class.
    pub fit: FitClass,
    /// Performance estimate.
    pub performance: PerformanceEstimate,
    /// Assumptions.
    #[serde(default)]
    pub assumptions: Vec<EstimateAssumption>,
    /// Warnings.
    #[serde(default)]
    pub warnings: Vec<ModelCardWarning>,
    /// Estimator version.
    pub estimator_version: String,
    /// Computation timestamp.
    pub computed_at: Timestamp,
}

/// Query passed to `ModelSource::search` (discovery only; never ranks).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSearchQuery {
    /// Search text.
    #[serde(default)]
    pub query: String,
    /// Optional role filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<ModelRole>,
    /// Optional format filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<ModelFormat>,
    /// Optional license filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    /// Optional page limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Optional pagination cursor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// Normalized repository metadata returned by `ModelSource`.
///
/// **Phase 1 contract subset (`INTERFACE_CONTRACTS` §7):** this struct implements the
/// discovery fields needed by the M1 [`crate::ports::ModelSource`] port (`repo_id`,
/// `revision_sha`, `last_modified`, `gated`, `private`, `license`, `tags`, `pipeline_tag`).
/// The richer metadata fields in `INTERFACE_CONTRACTS` §7 (`library_name`, `base_models`,
/// `languages`, `downloads`/`likes`, `artifacts`, `chat_template_present`,
/// `readme_excerpt`, `metadata_sources`) are intentionally deferred to M3 metadata
/// normalization (M3-06) and card assembly (M3-10); no network or metadata fetching exists
/// in M1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRepoInfo {
    /// Repository identifier.
    pub repo_id: String,
    /// Pinned revision SHA when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision_sha: Option<String>,
    /// Last modification timestamp when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<Timestamp>,
    /// Gating state.
    pub gated: GatedState,
    /// Whether the repository is private.
    pub private: bool,
    /// Declared license.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<LicenseInfo>,
    /// Repository tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Pipeline tag when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline_tag: Option<String>,
}

/// One page of search results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSearchPage {
    /// Repository items.
    pub items: Vec<ModelRepoInfo>,
    /// Cursor for the next page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

/// Request to resolve one artifact within a repository revision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactSpec {
    /// Repository identifier.
    pub repo_id: String,
    /// Pinned revision SHA.
    pub revision: String,
    /// Artifact path within the repository.
    pub path: String,
}

/// Resolved artifact metadata from `ModelSource::resolve_artifact`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedArtifact {
    /// Artifact path.
    pub path: String,
    /// Size in bytes when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    /// SHA-256 when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Hash provenance when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash_source: Option<HashSource>,
    /// Download URL when applicable (never logged with tokens).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{
        Actor, CandidateRef, CapabilitySummary, Confidence, ContextInfo, EstimateAssumption,
        EstimateInputsSnapshot, EstimateSource, FitClass, MemoryRange, ModelCardData,
        ModelCardWarning, ModelRepoInfo, PerformanceEstimate, ProvenanceInfo, PurposeInfo,
        QuantizationInfo, Range, RatingInfo, RatingTier, RepositoryInfo, RuntimeCompatibility,
        SizeRange, SizeValue, TargetDeviceId, TargetDeviceRef,
    };
    use crate::capabilities::{
        AccelerationBackend, RuntimeDescriptor, RuntimeKind, ToolCallingSupport,
    };
    use crate::ids::{DeviceId, HostId, ProfileId, ProfileSnapshotId};
    use crate::model::{
        GatedState, HashSource, LicenseInfo, ModelFormat, ModelRole, ModelSourceKind,
    };
    use crate::time::Timestamp;
    use serde_json::json;

    #[test]
    fn target_device_and_actor_are_tagged() {
        let host = HostId::parse("host_0123456789abcdef0123456789abcdef").expect("host");
        let value = serde_json::to_value(TargetDeviceId::Host(host.clone())).expect("serialize");
        assert_eq!(
            value,
            json!({ "kind": "host", "id": "host_0123456789abcdef0123456789abcdef" })
        );
        let device = DeviceId::parse("dev_0123456789abcdef0123456789abcdef").expect("device");
        assert_eq!(
            serde_json::to_value(TargetDeviceId::Device(device.clone())).expect("serialize"),
            json!({ "kind": "device", "id": "dev_0123456789abcdef0123456789abcdef" })
        );
        assert_eq!(
            serde_json::to_value(Actor::Device(device)).expect("serialize"),
            json!({ "kind": "device", "device_id": "dev_0123456789abcdef0123456789abcdef" })
        );
        assert_eq!(
            serde_json::to_value(Actor::LocalAdmin).expect("serialize"),
            json!({ "kind": "local_admin" })
        );
    }

    #[test]
    fn unknown_estimates_do_not_fabricate_values() {
        let range = MemoryRange::unknown("weights + KV + overhead");
        assert!(range.min_bytes.is_none());
        assert!(range.recommended_bytes.is_none());
        assert_eq!(range.source, EstimateSource::Unknown);
        let performance = PerformanceEstimate::unknown();
        assert!(performance.ttft_ms.is_none());
        assert!(performance.decode_tokens_per_second.is_none());
        assert_eq!(performance.confidence, Confidence::Unknown);
        let size = SizeValue {
            bytes: None,
            source: EstimateSource::Unknown,
            confidence: Confidence::Unknown,
        };
        assert!(size.bytes.is_none());
        let disk = SizeRange {
            min_bytes: None,
            max_bytes: None,
            source: EstimateSource::Unknown,
            confidence: Confidence::Unknown,
        };
        assert!(disk.max_bytes.is_none());
        assert_eq!(FitClass::Unknown as u8, FitClass::Unknown as u8);
    }

    #[test]
    fn estimate_snapshot_staleness_detects_any_input_change() {
        let target = TargetDeviceRef {
            target: TargetDeviceId::Host(
                HostId::parse("host_0123456789abcdef0123456789abcdef").expect("host"),
            ),
            hardware_profile_id: ProfileSnapshotId::parse(
                "hws_00000000-0000-7000-8000-000000000001",
            )
            .expect("snapshot"),
            hardware_fingerprint: "fp-1".to_owned(),
        };
        let candidate = CandidateRef {
            source: ModelSourceKind::HuggingFace,
            repo_id: Some("Qwen/Qwen3-8B-GGUF".to_owned()),
            revision: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
            artifact_path: "model.gguf".to_owned(),
            role: ModelRole::Llm,
            format: ModelFormat::Gguf,
            expected_size_bytes: Some(100),
            expected_sha256: None,
            hash_source: None,
        };
        let snapshot = EstimateInputsSnapshot {
            hardware_profile_id: target.hardware_profile_id.clone(),
            hardware_fingerprint: target.hardware_fingerprint.clone(),
            runtime_descriptor: RuntimeDescriptor {
                id: "mock".to_owned(),
                name: "Mock".to_owned(),
                version: "0.1.0".to_owned(),
                kind: RuntimeKind::Mock,
            },
            candidate,
            estimator_version: "est-v0".to_owned(),
            policy_version: "policy-v0".to_owned(),
        };
        assert!(!snapshot.is_stale(&snapshot.clone()));

        let mut changed_hardware = snapshot.clone();
        changed_hardware.hardware_fingerprint = "fp-2".to_owned();
        assert!(snapshot.is_stale(&changed_hardware));

        let mut changed_estimator = snapshot.clone();
        changed_estimator.estimator_version = "est-v1".to_owned();
        assert!(snapshot.is_stale(&changed_estimator));

        let mut changed_revision = snapshot.clone();
        changed_revision.candidate.revision =
            Some("89abcdef0123456789abcdef0123456789abcdef".to_owned());
        assert!(snapshot.is_stale(&changed_revision));
    }

    fn sample_candidate() -> CandidateRef {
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

    fn sample_target() -> TargetDeviceRef {
        TargetDeviceRef {
            target: TargetDeviceId::Host(
                HostId::parse("host_0123456789abcdef0123456789abcdef").expect("host"),
            ),
            hardware_profile_id: ProfileSnapshotId::parse(
                "hws_00000000-0000-7000-8000-000000000001",
            )
            .expect("snapshot"),
            hardware_fingerprint: "fixture-fingerprint".to_owned(),
        }
    }

    fn sample_repository() -> RepositoryInfo {
        RepositoryInfo {
            repo_id: Some("Qwen/Qwen3-8B-GGUF".to_owned()),
            revision_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
            publisher: Some("Qwen".to_owned()),
            commit_date: Some(Timestamp::from_unix_millis(1_766_169_600_000)),
            base_model: Some("Qwen3-8B".to_owned()),
            signed_commit: Some(false),
        }
    }

    fn sample_capabilities() -> CapabilitySummary {
        CapabilitySummary {
            streaming: true,
            tool_calling: ToolCallingSupport::Native { parallel: false },
            reasoning: true,
            vision: false,
            languages: vec!["en".to_owned()],
            context_window: Some(32_768),
            voice_support: false,
            quantizations: vec!["Q4_K_M".to_owned()],
        }
    }

    fn sample_performance() -> PerformanceEstimate {
        PerformanceEstimate {
            ttft_ms: Some(Range {
                min: Some(200.0),
                max: Some(500.0),
            }),
            decode_tokens_per_second: Some(Range {
                min: Some(10.0),
                max: Some(20.0),
            }),
            source: EstimateSource::EstimatedClass,
            confidence: Confidence::Low,
            conditions: Some("CPU-only, Q4_K_M, batch=1".to_owned()),
        }
    }

    fn sample_model_card() -> ModelCardData {
        ModelCardData {
            candidate: sample_candidate(),
            profile_id: Some(
                ProfileId::parse("prof_00000000-0000-7000-8000-000000000001").expect("profile"),
            ),
            target: sample_target(),
            model_name: "Qwen3 8B".to_owned(),
            display_name_after_install: "Qwen3 8B".to_owned(),
            repository: sample_repository(),
            intended_purpose: PurposeInfo {
                role: ModelRole::Llm,
                task_fit: vec![crate::installation::TaskProfile::Chat],
                declared: true,
            },
            rating: RatingInfo {
                tier: RatingTier::Unrated,
                reasons: vec!["Discovery-only candidate".to_owned()],
                confidence: Confidence::Unknown,
                breakdown: super::ScoreBreakdown::default(),
            },
            capabilities: sample_capabilities(),
            download: SizeValue {
                bytes: Some(1_073_741_824),
                source: EstimateSource::EstimatedClass,
                confidence: Confidence::Medium,
            },
            installed_storage: SizeRange {
                min_bytes: Some(1_073_741_824),
                max_bytes: Some(1_127_428_915),
                source: EstimateSource::EstimatedClass,
                confidence: Confidence::Medium,
            },
            staging_peak: SizeValue {
                bytes: Some(1_127_428_915),
                source: EstimateSource::EstimatedClass,
                confidence: Confidence::Medium,
            },
            free_space_required: SizeValue {
                bytes: Some(1_181_116_006),
                source: EstimateSource::EstimatedClass,
                confidence: Confidence::Medium,
            },
            estimated_ram: MemoryRange {
                min_bytes: Some(4_294_967_296),
                recommended_bytes: Some(5_368_709_120),
                source: EstimateSource::EstimatedClass,
                confidence: Confidence::Medium,
                basis: "weights + KV + overhead + OS reserve".to_owned(),
            },
            estimated_vram: MemoryRange::unknown("unified memory on target"),
            unified_memory: true,
            context_window: ContextInfo {
                max_context_tokens: Some(32_768),
                estimate_context_tokens: Some(8_192),
            },
            runtime_compatibility: sample_runtime_compatibility(),
            quantization: sample_quantization(),
            license: sample_license(),
            provenance: sample_provenance(),
            fit: FitClass::Tight,
            performance: sample_performance(),
            assumptions: vec![EstimateAssumption {
                code: "kv_f16".to_owned(),
                message: "KV cache assumed F16".to_owned(),
            }],
            warnings: vec![ModelCardWarning {
                code: "unrated_discovery_only".to_owned(),
                message: "Discovery-only candidate has no recommendation rating".to_owned(),
            }],
            estimator_version: "est-test-v1".to_owned(),
            computed_at: Timestamp::from_unix_millis(1_767_225_600_000),
        }
    }

    fn sample_runtime_compatibility() -> RuntimeCompatibility {
        RuntimeCompatibility {
            adapters: vec!["llama.cpp".to_owned()],
            backends: vec![AccelerationBackend::Cpu, AccelerationBackend::Cuda],
            required_version: Some("b13693".to_owned()),
        }
    }

    fn sample_quantization() -> QuantizationInfo {
        QuantizationInfo {
            format: ModelFormat::Gguf,
            quantization: Some("Q4_K_M".to_owned()),
            bytes_per_parameter_hundredths: Some(450),
        }
    }

    fn sample_license() -> LicenseInfo {
        LicenseInfo {
            id: "apache-2.0".to_owned(),
            name: Some("Apache License 2.0".to_owned()),
            url: Some("https://www.apache.org/licenses/LICENSE-2.0".to_owned()),
            gated: GatedState::NotGated,
        }
    }

    fn sample_provenance() -> ProvenanceInfo {
        ProvenanceInfo {
            hash_present: true,
            hash_source: Some(HashSource::PublisherLfs),
            verified: false,
            source: ModelSourceKind::HuggingFace,
            warnings: vec!["Not downloaded or verified yet".to_owned()],
        }
    }

    #[test]
    fn model_card_data_roundtrips_and_preserves_unrated() {
        let card = sample_model_card();
        assert_eq!(card.rating.tier, RatingTier::Unrated);
        assert_eq!(card.candidate.role, ModelRole::Llm);
        assert!(card.provenance.hash_present);
        assert!(!card.provenance.verified);

        let value = serde_json::to_value(&card).expect("serialize card");
        assert_eq!(value["rating"]["tier"], json!("unrated"));
        assert_eq!(value["candidate"]["role"], json!("llm"));
        assert_eq!(value["repository"]["repo_id"], json!("Qwen/Qwen3-8B-GGUF"));
        assert_eq!(value["provenance"]["hash_source"], json!("publisher_lfs"));
        assert_eq!(value["fit"], json!("tight"));
        assert_eq!(
            value["warnings"][0]["code"],
            json!("unrated_discovery_only")
        );

        let roundtrip: ModelCardData = serde_json::from_value(value).expect("deserialize card");
        assert_eq!(roundtrip, card);

        // Additive unknown fields are tolerated without changing the typed card.
        let mut additive = serde_json::to_value(&card).expect("serialize card");
        additive["future_card_field"] = json!(true);
        additive["capabilities"]["future_capability"] = json!(true);
        let parsed: ModelCardData =
            serde_json::from_value(additive).expect("unknown fields ignored");
        assert_eq!(parsed, card);
    }

    #[test]
    fn model_card_data_optional_fields_omit_and_defaults_do_not_fabricate() {
        let mut card = sample_model_card();
        card.profile_id = None;
        card.repository = RepositoryInfo::default();
        card.capabilities.languages.clear();
        card.capabilities.quantizations.clear();
        card.capabilities.context_window = None;
        card.download = SizeValue {
            bytes: None,
            source: EstimateSource::Unknown,
            confidence: Confidence::Unknown,
        };
        card.installed_storage = SizeRange {
            min_bytes: None,
            max_bytes: None,
            source: EstimateSource::Unknown,
            confidence: Confidence::Unknown,
        };
        card.staging_peak = SizeValue {
            bytes: None,
            source: EstimateSource::Unknown,
            confidence: Confidence::Unknown,
        };
        card.free_space_required = SizeValue {
            bytes: None,
            source: EstimateSource::Unknown,
            confidence: Confidence::Unknown,
        };
        card.estimated_ram = MemoryRange::unknown("weights + KV + overhead");
        card.estimated_vram = MemoryRange::unknown("unified memory on target");
        card.context_window = ContextInfo::default();
        card.runtime_compatibility = RuntimeCompatibility::default();
        card.quantization.quantization = None;
        card.quantization.bytes_per_parameter_hundredths = None;
        card.license.name = None;
        card.license.url = None;
        card.provenance.hash_source = None;
        card.performance = PerformanceEstimate::unknown();
        card.assumptions.clear();
        card.warnings.clear();

        let value = serde_json::to_value(&card).expect("serialize minimal card");
        assert!(value.get("profile_id").is_none());
        assert_eq!(value["repository"], json!({}));
        assert!(value["download"].get("bytes").is_none());
        assert!(value["installed_storage"].get("min_bytes").is_none());
        assert!(value["estimated_ram"].get("min_bytes").is_none());
        assert!(value["context_window"].get("max_context_tokens").is_none());
        assert!(value["performance"].get("ttft_ms").is_none());
        assert!(
            value["performance"]
                .get("decode_tokens_per_second")
                .is_none()
        );
        assert_eq!(value["performance"]["source"], json!("unknown"));
        assert_eq!(value["estimated_ram"]["source"], json!("unknown"));
        assert_eq!(value["rating"]["tier"], json!("unrated"));
        assert_eq!(value["assumptions"], json!([]));
        assert_eq!(value["warnings"], json!([]));

        let roundtrip: ModelCardData =
            serde_json::from_value(value.clone()).expect("deserialize minimal card");
        assert_eq!(roundtrip, card);

        // Defaulted collections may be omitted from wire input.
        let mut omitted = value;
        omitted
            .as_object_mut()
            .expect("object")
            .remove("assumptions");
        omitted.as_object_mut().expect("object").remove("warnings");
        let parsed: ModelCardData =
            serde_json::from_value(omitted).expect("defaulted fields omitted");
        assert_eq!(parsed.assumptions, Vec::<EstimateAssumption>::new());
        assert_eq!(parsed.warnings, Vec::<ModelCardWarning>::new());
    }

    #[test]
    fn repository_and_model_repo_info_phase1_subset_roundtrip() {
        let repository = RepositoryInfo {
            repo_id: Some("Qwen/Qwen3-8B-GGUF".to_owned()),
            revision_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
            publisher: Some("Qwen".to_owned()),
            commit_date: Some(Timestamp::from_unix_millis(1_766_169_600_000)),
            base_model: Some("Qwen3-8B".to_owned()),
            signed_commit: None,
        };
        let value = serde_json::to_value(&repository).expect("serialize repository");
        assert_eq!(value["repo_id"], json!("Qwen/Qwen3-8B-GGUF"));
        assert!(value.get("signed_commit").is_none());
        let roundtrip: RepositoryInfo =
            serde_json::from_value(value).expect("deserialize repository");
        assert_eq!(roundtrip, repository);

        let repo_info = ModelRepoInfo {
            repo_id: "Qwen/Qwen3-8B-GGUF".to_owned(),
            revision_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
            last_modified: Some(Timestamp::from_unix_millis(1_766_169_600_000)),
            gated: GatedState::NotGated,
            private: false,
            license: Some(LicenseInfo {
                id: "apache-2.0".to_owned(),
                name: None,
                url: None,
                gated: GatedState::NotGated,
            }),
            tags: vec!["gguf".to_owned()],
            pipeline_tag: Some("text-generation".to_owned()),
        };
        let value = serde_json::to_value(&repo_info).expect("serialize repo info");
        assert_eq!(value["gated"], json!("not_gated"));
        assert_eq!(value["tags"], json!(["gguf"]));
        assert!(value.get("library_name").is_none());
        let roundtrip: ModelRepoInfo =
            serde_json::from_value(value).expect("deserialize repo info");
        assert_eq!(roundtrip, repo_info);
    }
}
