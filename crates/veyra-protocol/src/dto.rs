//! Versioned v1 wire DTOs and explicit conversions from core domain types.
//!
//! `docs/INTERFACE_CONTRACTS.md` §5 and `docs/SYSTEM_COMPONENTS.md` §3: conversation,
//! message and turn wire DTOs are separate structs from domain entities with explicit
//! conversions; event payloads and selection/estimate/model-card contracts reuse core
//! value types directly as shared vocabulary. Additive changes only within v1; unknown
//! fields are ignored by serde defaults.

use serde::{Deserialize, Serialize};

use veyra_core::capabilities::{
    PlatformCapability, PlatformCapabilityStatus, RuntimeCapabilities, ToolCallingSupport,
};
use veyra_core::conversation::{
    ContentPart, Conversation, FinishReason, InputModality, Message, MessageRole, Turn, TurnStatus,
    Usage,
};
use veyra_core::error::{VeyraError, WireError};
use veyra_core::ids::{
    ConversationId, HostId, InstallationId, MessageId, ModelIdentityId, ProfileId, RequestId,
    TurnId,
};
use veyra_core::inference::ToolChoice;
use veyra_core::installation::TaskProfile;
use veyra_core::model::ModelRole;
use veyra_core::permissions::PermissionDecision;
use veyra_core::selection::SelectionConstraints;
use veyra_core::time::Timestamp;

use crate::version::ProtocolVersion;

/// Default maximum request body size advertised in capability negotiation (2 MiB).
pub const DEFAULT_MAX_BODY_BYTES: u64 = 2 * 1024 * 1024;

/// Public liveness response (`GET /v1/health`, no sensitive data).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    /// Static liveness status (for example `ok`).
    pub status: String,
}

impl HealthResponse {
    /// Returns a healthy response.
    #[must_use]
    pub fn ok() -> Self {
        Self {
            status: "ok".to_owned(),
        }
    }
}

/// Capability negotiation payload returned by `GET /v1/info`.
///
/// The boolean fields are fixed by the capability negotiation contract.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityNegotiation {
    /// Whether streaming deltas are supported.
    pub streaming: bool,
    /// Tool-calling support.
    pub tool_calling: ToolCallingSupport,
    /// Whether JSON-schema constrained output is supported.
    pub json_schema: bool,
    /// Whether reasoning deltas are supported.
    pub reasoning: bool,
    /// Whether vision input is supported.
    pub vision: bool,
    /// Whether audio input is supported.
    pub audio_input: bool,
    /// Whether embeddings are supported.
    pub embeddings: bool,
    /// Whether SSE `Last-Event-ID` resume is supported.
    pub sse_resume: bool,
    /// Whether the host-level `/v1/events` stream is available.
    pub host_events: bool,
    /// Maximum accepted request body size in bytes.
    pub max_body_bytes: u64,
}

impl CapabilityNegotiation {
    /// Builds negotiation capabilities from runtime capabilities.
    #[must_use]
    pub fn from_runtime(capabilities: &RuntimeCapabilities, max_body_bytes: u64) -> Self {
        Self {
            streaming: capabilities.streaming,
            tool_calling: capabilities.tool_calling,
            json_schema: capabilities.json_schema,
            reasoning: capabilities.reasoning,
            vision: capabilities.vision,
            audio_input: capabilities.audio_input,
            embeddings: capabilities.embeddings,
            sse_resume: true,
            host_events: true,
            max_body_bytes,
        }
    }
}

/// One platform capability report in `GET /v1/info`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCapabilityReport {
    /// Capability name.
    pub capability: PlatformCapability,
    /// Feature-detected status.
    pub status: PlatformCapabilityStatus,
}

/// Platform capability payload advertised by a client/host.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCapabilitiesDto {
    /// Capability reports.
    #[serde(default)]
    pub capabilities: Vec<PlatformCapabilityReport>,
}

impl PlatformCapabilitiesDto {
    /// Creates a report list.
    #[must_use]
    pub fn new(capabilities: Vec<PlatformCapabilityReport>) -> Self {
        Self { capabilities }
    }

    /// Returns the status of a capability, if reported.
    #[must_use]
    pub fn status_of(&self, capability: PlatformCapability) -> Option<&PlatformCapabilityStatus> {
        self.capabilities
            .iter()
            .find(|report| report.capability == capability)
            .map(|report| &report.status)
    }
}

/// Response for `GET /v1/info`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfoResponse {
    /// Host protocol version.
    pub protocol_version: ProtocolVersion,
    /// Host identifier.
    pub host_id: HostId,
    /// Host application version.
    pub host_version: String,
    /// Supported protocol versions.
    pub protocol_versions: Vec<ProtocolVersion>,
    /// Negotiated capabilities.
    pub capabilities: CapabilityNegotiation,
    /// Platform capabilities reported by the host.
    #[serde(default)]
    pub platform_capabilities: PlatformCapabilitiesDto,
}

impl InfoResponse {
    /// Validates that the response advertises its own protocol version.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Protocol`] when the version list does not include
    /// `protocol_version` or the version list is empty.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.protocol_versions.is_empty()
            || !self
                .protocol_versions
                .iter()
                .any(|version| version == &self.protocol_version)
        {
            return Err(VeyraError::Protocol(
                "protocol_versions must include protocol_version".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Wire representation of a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationDto {
    /// Conversation id.
    pub id: ConversationId,
    /// Optional title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional profile id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<ProfileId>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last update timestamp.
    pub updated_at: Timestamp,
    /// Last assigned sequence.
    pub last_seq: u64,
    /// Soft-delete timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<Timestamp>,
}

impl From<&Conversation> for ConversationDto {
    fn from(conversation: &Conversation) -> Self {
        Self {
            id: conversation.id.clone(),
            title: conversation.title.clone(),
            profile_id: conversation.profile_id.clone(),
            created_at: conversation.created_at,
            updated_at: conversation.updated_at,
            last_seq: conversation.last_seq,
            deleted_at: conversation.deleted_at,
        }
    }
}

impl From<ConversationDto> for Conversation {
    fn from(dto: ConversationDto) -> Self {
        Self {
            id: dto.id,
            title: dto.title,
            profile_id: dto.profile_id,
            created_at: dto.created_at,
            updated_at: dto.updated_at,
            last_seq: dto.last_seq,
            deleted_at: dto.deleted_at,
        }
    }
}

/// Wire representation of a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageDto {
    /// Message id.
    pub id: MessageId,
    /// Conversation id.
    pub conversation_id: ConversationId,
    /// Turn id.
    pub turn_id: TurnId,
    /// Per-conversation sequence.
    pub seq: u64,
    /// Author role.
    pub role: MessageRole,
    /// Content parts (v1: text only).
    pub content: Vec<ContentPart>,
    /// Optional reasoning text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// Optional tool call id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Optional tool name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    /// Creation timestamp.
    pub created_at: Timestamp,
}

impl From<&Message> for MessageDto {
    fn from(message: &Message) -> Self {
        Self {
            id: message.id.clone(),
            conversation_id: message.conversation_id.clone(),
            turn_id: message.turn_id.clone(),
            seq: message.seq,
            role: message.role,
            content: message.content.clone(),
            reasoning: message.reasoning.clone(),
            tool_call_id: message.tool_call_id.clone(),
            tool_name: message.tool_name.clone(),
            created_at: message.created_at,
        }
    }
}

impl TryFrom<MessageDto> for Message {
    type Error = VeyraError;

    fn try_from(dto: MessageDto) -> Result<Self, Self::Error> {
        let message = Self {
            id: dto.id,
            conversation_id: dto.conversation_id,
            turn_id: dto.turn_id,
            seq: dto.seq,
            role: dto.role,
            content: dto.content,
            reasoning: dto.reasoning,
            tool_call_id: dto.tool_call_id,
            tool_name: dto.tool_name,
            created_at: dto.created_at,
        };
        message.validate()?;
        Ok(message)
    }
}

/// Wire representation of a turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnDto {
    /// Turn id.
    pub id: TurnId,
    /// Conversation id.
    pub conversation_id: ConversationId,
    /// Per-conversation sequence.
    pub seq: u64,
    /// Model identity snapshot.
    pub model_identity_id: ModelIdentityId,
    /// Optional installation id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation_id: Option<InstallationId>,
    /// Optional profile id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<ProfileId>,
    /// Input modality.
    pub input_modality: InputModality,
    /// Turn status.
    pub status: TurnStatus,
    /// Optional finish reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<FinishReason>,
    /// Optional error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<WireError>,
    /// Optional usage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Start timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<Timestamp>,
    /// Completion timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<Timestamp>,
}

impl From<&Turn> for TurnDto {
    fn from(turn: &Turn) -> Self {
        Self {
            id: turn.id.clone(),
            conversation_id: turn.conversation_id.clone(),
            seq: turn.seq,
            model_identity_id: turn.model_identity_id.clone(),
            installation_id: turn.installation_id.clone(),
            profile_id: turn.profile_id.clone(),
            input_modality: turn.input_modality,
            status: turn.status,
            finish_reason: turn.finish_reason,
            error: turn.error.clone(),
            usage: turn.usage,
            created_at: turn.created_at,
            started_at: turn.started_at,
            completed_at: turn.completed_at,
        }
    }
}

impl From<TurnDto> for Turn {
    fn from(dto: TurnDto) -> Self {
        Self {
            id: dto.id,
            conversation_id: dto.conversation_id,
            seq: dto.seq,
            model_identity_id: dto.model_identity_id,
            installation_id: dto.installation_id,
            profile_id: dto.profile_id,
            input_modality: dto.input_modality,
            status: dto.status,
            finish_reason: dto.finish_reason,
            error: dto.error,
            usage: dto.usage,
            created_at: dto.created_at,
            started_at: dto.started_at,
            completed_at: dto.completed_at,
        }
    }
}

/// Message input payload for starting a turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageInputDto {
    /// Content parts (v1: text only).
    pub content: Vec<ContentPart>,
}

/// Turn options in `POST /v1/conversations/{id}/turns`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TurnOptionsDto {
    /// Sampling temperature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Maximum output tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    /// Tool selection strategy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,
}

/// Request for `POST /v1/conversations/{id}/turns`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StartTurnRequest {
    /// User message.
    pub message: MessageInputDto,
    /// Optional profile id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<ProfileId>,
    /// Optional installation id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation_id: Option<InstallationId>,
    /// Generation options.
    #[serde(default)]
    pub options: TurnOptionsDto,
}

impl StartTurnRequest {
    /// Validates the request payload.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for empty content, non-finite/negative
    /// temperature or zero `max_tokens`.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.message.content.is_empty() {
            return Err(VeyraError::Validation(
                "message content must not be empty".to_owned(),
            ));
        }
        if let Some(temperature) = self.options.temperature
            && (!temperature.is_finite() || temperature < 0.0)
        {
            return Err(VeyraError::Validation(
                "temperature must be a non-negative finite number".to_owned(),
            ));
        }
        if self.options.max_tokens == Some(0) {
            return Err(VeyraError::Validation(
                "max_tokens must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Response for an accepted turn (`202 Accepted`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartTurnAccepted {
    /// Created turn id.
    pub turn_id: TurnId,
    /// Conversation id.
    pub conversation_id: ConversationId,
    /// Initial status (`queued`).
    pub status: TurnStatus,
    /// SSE stream URL for the turn.
    pub stream_url: String,
}

impl StartTurnAccepted {
    /// Creates an accepted response with the standard turn stream URL.
    #[must_use]
    pub fn queued(turn_id: TurnId, conversation_id: ConversationId) -> Self {
        let stream_url = format!("/v1/turns/{turn_id}/events");
        Self {
            turn_id,
            conversation_id,
            status: TurnStatus::Queued,
            stream_url,
        }
    }

    /// Validates the stream URL shape.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Protocol`] when `stream_url` is not the expected turn path.
    pub fn validate(&self) -> Result<(), VeyraError> {
        let expected = format!("/v1/turns/{}/events", self.turn_id);
        if self.stream_url != expected {
            return Err(VeyraError::Protocol(
                "stream_url does not match turn_id".to_owned(),
            ));
        }
        if self.status != TurnStatus::Queued {
            return Err(VeyraError::Protocol(
                "accepted turn must start in queued status".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Request for `POST /v1/turns/{turn_id}/permission`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionDecisionRequest {
    /// Permission request id from `permission_requested`.
    pub request_id: RequestId,
    /// Decision.
    pub decision: PermissionDecision,
}

/// Wire model summary (`GET /v1/models`; identity + display name + compatibility).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSummaryDto {
    /// Installation id.
    pub installation_id: InstallationId,
    /// Immutable identity id.
    pub identity_id: ModelIdentityId,
    /// Editable display name (presentation only).
    pub display_name: String,
    /// Functional role.
    pub role: ModelRole,
    /// Whether enabled.
    pub enabled: bool,
    /// Default task profiles.
    #[serde(default)]
    pub default_for: Vec<TaskProfile>,
    /// Verification state label (`verified`, `missing`, `corrupt`).
    pub verification_state: String,
}

/// Wire constraints for selection/estimate requests.
pub type SelectionConstraintsDto = SelectionConstraints;

#[cfg(test)]
mod tests {
    use super::{
        CapabilityNegotiation, HealthResponse, InfoResponse, PlatformCapabilitiesDto,
        PlatformCapabilityReport, StartTurnAccepted, StartTurnRequest,
    };
    use crate::version::ProtocolVersion;
    use serde_json::json;
    use veyra_core::capabilities::{
        PlatformCapability, PlatformCapabilityStatus, RuntimeCapabilities,
    };
    use veyra_core::conversation::ContentPart;
    use veyra_core::ids::{ConversationId, HostId, TurnId};

    #[test]
    fn info_response_validates_protocol_versions() {
        let info = InfoResponse {
            protocol_version: ProtocolVersion::v1(),
            host_id: HostId::parse("host_0123456789abcdef0123456789abcdef").expect("host"),
            host_version: "0.1.0".to_owned(),
            protocol_versions: vec![ProtocolVersion::v1()],
            capabilities: CapabilityNegotiation::from_runtime(
                &RuntimeCapabilities::minimal(4096),
                1024,
            ),
            platform_capabilities: PlatformCapabilitiesDto::new(vec![PlatformCapabilityReport {
                capability: PlatformCapability::SecureStorage,
                status: PlatformCapabilityStatus::Unsupported {
                    reason: "no keychain".to_owned(),
                },
            }]),
        };
        info.validate().expect("valid info");
        let value = serde_json::to_value(&info).expect("serialize");
        assert_eq!(value["protocol_version"], json!("1.0"));
        assert_eq!(value["capabilities"]["tool_calling"]["kind"], json!("none"));
        assert_eq!(
            info.platform_capabilities
                .status_of(PlatformCapability::SecureStorage),
            Some(&PlatformCapabilityStatus::Unsupported {
                reason: "no keychain".to_owned()
            })
        );
        assert_eq!(HealthResponse::ok().status, "ok");
    }

    #[test]
    fn start_turn_request_and_accepted_validate() {
        let request = StartTurnRequest {
            message: super::MessageInputDto {
                content: vec![ContentPart::Text("Hi".to_owned())],
            },
            profile_id: None,
            installation_id: None,
            options: super::TurnOptionsDto {
                temperature: Some(0.7),
                max_tokens: Some(128),
                tool_choice: None,
            },
        };
        request.validate().expect("valid");
        let value = serde_json::to_value(&request).expect("serialize");
        assert_eq!(value["message"]["content"][0]["type"], json!("text"));

        let turn_id = TurnId::parse("00000000-0000-7000-8000-000000000020").expect("turn");
        let conversation_id =
            ConversationId::parse("00000000-0000-7000-8000-000000000010").expect("conversation");
        let accepted = StartTurnAccepted::queued(turn_id, conversation_id);
        accepted.validate().expect("valid accepted");
        assert!(accepted.stream_url.ends_with("/events"));
    }
}
