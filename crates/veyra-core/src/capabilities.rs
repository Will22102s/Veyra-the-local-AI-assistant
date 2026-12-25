//! Runtime and platform capability descriptors.
//!
//! `docs/INTERFACE_CONTRACTS.md` §2.6: runtime capabilities are discovered per runtime
//! and per model; platform capabilities are feature-detected by the platform layer and
//! are never assumed.

use serde::{Deserialize, Serialize};

use crate::ids::{InstallationId, ModelHandleId, ModelIdentityId};
use crate::time::Timestamp;

/// Tool-calling support level of a runtime/model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToolCallingSupport {
    /// The runtime/model does not support tool calling.
    None,
    /// Native structured tool calling.
    Native {
        /// Whether parallel tool calls are supported.
        parallel: bool,
    },
    /// Prompt-based fallback, which must be explicitly flagged to the user.
    PromptFallback {
        /// Whether the fallback is enabled/flagged.
        flagged: bool,
    },
}

/// Hardware acceleration backend reported by a runtime or probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccelerationBackend {
    /// CPU inference.
    Cpu,
    /// NVIDIA CUDA.
    Cuda,
    /// Apple Metal.
    Metal,
    /// Vulkan.
    Vulkan,
    /// AMD ROCm/HIP.
    Rocm,
    /// Intel SYCL.
    Sycl,
    /// `OpenCL`.
    OpenCl,
    /// Neural processing unit.
    Npu,
}

/// Capabilities discovered for a runtime and model.
///
/// The boolean fields are fixed by `INTERFACE_CONTRACTS` §2.6; they represent
/// independent capability flags, not a state machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeCapabilities {
    /// Whether streaming deltas are supported.
    pub streaming: bool,
    /// Tool-calling support.
    pub tool_calling: ToolCallingSupport,
    /// Whether JSON-schema constrained output is supported.
    pub json_schema: bool,
    /// Whether reasoning/thinking deltas are supported.
    pub reasoning: bool,
    /// Whether image/vision input is supported.
    pub vision: bool,
    /// Whether audio input is supported.
    pub audio_input: bool,
    /// Whether embeddings are supported.
    pub embeddings: bool,
    /// Context window size in tokens.
    pub context_window: u32,
    /// Optional maximum output tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
    /// Available acceleration backends.
    pub backends: Vec<AccelerationBackend>,
    /// Whether hot unload is supported.
    pub supports_hot_unload: bool,
}

impl RuntimeCapabilities {
    /// Returns conservative text-only capabilities for a runtime that reports nothing
    /// beyond basic generation (used by tests and fallback paths; no capabilities are
    /// fabricated for a real runtime).
    #[must_use]
    pub fn minimal(context_window: u32) -> Self {
        Self {
            streaming: false,
            tool_calling: ToolCallingSupport::None,
            json_schema: false,
            reasoning: false,
            vision: false,
            audio_input: false,
            embeddings: false,
            context_window,
            max_output_tokens: None,
            backends: vec![AccelerationBackend::Cpu],
            supports_hot_unload: false,
        }
    }
}

/// Platform capability names reported by client/platform layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlatformCapability {
    /// Global keyboard shortcut / invocation.
    GlobalShortcut,
    /// OS assistant role integration.
    AssistantRole,
    /// Apple App Intents.
    AppIntents,
    /// Hardware Action Button integration.
    ActionButton,
    /// Wake-word detection (future opt-in).
    WakeWord,
    /// Local network discovery (mDNS/NSD).
    LocalNetworkDiscovery,
    /// OS secure storage.
    SecureStorage,
    /// Background host service support.
    BackgroundHost,
    /// Local notifications.
    Notifications,
}

/// Feature-detected status of a platform capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PlatformCapabilityStatus {
    /// Capability is supported.
    Supported,
    /// Capability is not supported, with a reason.
    Unsupported {
        /// Static reason safe for display.
        reason: String,
    },
    /// Capability status could not be determined.
    Unknown,
}

/// Kind of inference runtime implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeKind {
    /// Managed child-process runtime (for example llama.cpp sidecar).
    Managed,
    /// Externally managed runtime endpoint.
    External,
    /// Deterministic mock runtime for tests.
    Mock,
}

/// Runtime descriptor returned by `InferenceRuntime::descriptor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeDescriptor {
    /// Stable runtime identifier.
    pub id: String,
    /// Human-readable runtime name.
    pub name: String,
    /// Runtime version string.
    pub version: String,
    /// Runtime kind.
    pub kind: RuntimeKind,
}

/// Runtime health report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeHealth {
    /// Whether the runtime is healthy.
    pub healthy: bool,
    /// Optional redacted detail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// When health was checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<Timestamp>,
}

impl RuntimeHealth {
    /// Creates a healthy report.
    #[must_use]
    pub fn healthy() -> Self {
        Self {
            healthy: true,
            detail: None,
            checked_at: None,
        }
    }

    /// Creates an unhealthy report with a redacted detail.
    #[must_use]
    pub fn unhealthy(detail: impl Into<String>) -> Self {
        Self {
            healthy: false,
            detail: Some(detail.into()),
            checked_at: None,
        }
    }
}

/// Ephemeral handle for a loaded model returned by `ensure_loaded`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ModelHandle {
    /// Ephemeral handle identifier.
    pub id: ModelHandleId,
    /// Installation that was loaded.
    pub installation_id: InstallationId,
    /// Model identity snapshot of the loaded installation.
    pub model_identity_id: ModelIdentityId,
}

#[cfg(test)]
mod tests {
    use super::{PlatformCapabilityStatus, RuntimeCapabilities, RuntimeHealth, ToolCallingSupport};
    use serde_json::json;

    #[test]
    fn capability_serialization_is_explicit() {
        let capabilities = RuntimeCapabilities::minimal(4096);
        let value = serde_json::to_value(&capabilities).expect("serialize");
        assert_eq!(value["tool_calling"], json!({ "kind": "none" }));
        assert_eq!(value["context_window"], json!(4096));
        let roundtrip: RuntimeCapabilities = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, capabilities);

        let native = ToolCallingSupport::Native { parallel: true };
        assert_eq!(
            serde_json::to_value(native).expect("serialize"),
            json!({ "kind": "native", "parallel": true })
        );
        assert_eq!(
            serde_json::to_value(PlatformCapabilityStatus::Unsupported {
                reason: "no keychain".to_owned()
            })
            .expect("serialize"),
            json!({ "status": "unsupported", "reason": "no keychain" })
        );
    }

    #[test]
    fn health_helpers() {
        assert!(RuntimeHealth::healthy().healthy);
        let unhealthy = RuntimeHealth::unhealthy("not loaded");
        assert!(!unhealthy.healthy);
        assert_eq!(unhealthy.detail.as_deref(), Some("not loaded"));
    }
}
