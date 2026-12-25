//! Event envelope and typed server events (`INTERFACE_CONTRACTS` §5.3).
//!
//! Every event envelope carries `protocol_version`, `event_id`, `event_seq`, `host_id`,
//! `ts`, `type` and `data`. Turn streams carry `conversation_id`/`turn_id` and use a
//! per-turn `event_seq`; host-level `/v1/events` streams use a per-host `event_seq`.
//! SSE `id` equals `event_seq`; it is never mixed with conversation/message `seq`.

use serde::de::Error as _;
use serde::ser::SerializeMap as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use veyra_core::conversation::{FinishReason, TurnStatus};
use veyra_core::error::{VeyraError, WireError};
use veyra_core::ids::{
    ConversationId, DeviceId, DownloadJobId, EventId, HostId, InstallationId, ModelIdentityId,
    ProfileSnapshotId, RequestId, SelectionSessionId, TurnId,
};
use veyra_core::permissions::{PermissionDecision, PermissionRequest};
use veyra_core::selection::{DownloadJobState, SelectionState};
use veyra_core::time::Timestamp;

use crate::version::ProtocolVersion;

/// Turn-scoped event types emitted on `GET /v1/turns/{turn_id}/events`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ServerEvent {
    /// Turn started.
    TurnStarted {
        /// Optional profile snapshot used by the turn.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile_id: Option<veyra_core::ids::ProfileId>,
        /// Optional installation used by the turn.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        installation_id: Option<InstallationId>,
    },
    /// Incremental reasoning text.
    ReasoningDelta {
        /// Text chunk.
        text: String,
    },
    /// Incremental answer text.
    TextDelta {
        /// Text chunk.
        text: String,
    },
    /// A completed tool call emitted by the model.
    ToolCall {
        /// Tool call index.
        index: u32,
        /// Tool call identifier.
        id: String,
        /// Tool name.
        name: String,
        /// Complete JSON arguments (valid JSON).
        arguments_json: String,
    },
    /// Permission request for a tool call; only the originating device or local admin
    /// may decide it.
    PermissionRequested {
        /// Permission request payload.
        request: PermissionRequest,
    },
    /// Permission decision recorded.
    PermissionDecided {
        /// Request identifier.
        request_id: RequestId,
        /// Decision.
        decision: PermissionDecision,
    },
    /// Tool execution started.
    ToolStarted {
        /// Tool call index.
        index: u32,
        /// Tool call identifier.
        id: String,
        /// Tool name.
        name: String,
    },
    /// Tool execution finished.
    ToolFinished {
        /// Tool call index.
        index: u32,
        /// Tool call identifier.
        id: String,
        /// Tool name.
        name: String,
        /// Whether execution succeeded.
        ok: bool,
        /// Optional redacted summary.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        summary: Option<String>,
    },
    /// Token usage reported by the runtime.
    Usage {
        /// Prompt tokens.
        prompt_tokens: u32,
        /// Completion tokens.
        completion_tokens: u32,
        /// Total tokens.
        total_tokens: u32,
    },
    /// Turn completed normally.
    TurnCompleted {
        /// Finish reason.
        finish_reason: FinishReason,
    },
    /// Turn cancelled.
    TurnCancelled {
        /// Optional safe reason.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// Turn failed.
    TurnFailed {
        /// Redacted error.
        error: WireError,
    },
    /// Terminal state reconstructed from persisted storage (replay fallback).
    TurnState {
        /// Persisted turn status.
        status: TurnStatus,
        /// Finish reason when terminal.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        finish_reason: Option<FinishReason>,
        /// Error when failed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<WireError>,
        /// Last persisted message sequence for `after_seq` catch-up.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        last_message_seq: Option<u64>,
    },
    /// Device paired (host-level stream).
    DevicePaired {
        /// Paired device id.
        device_id: DeviceId,
        /// Device display name.
        name: String,
        /// Granted scopes.
        scopes: Vec<String>,
    },
    /// Device revoked (host-level stream).
    DeviceRevoked {
        /// Revoked device id.
        device_id: DeviceId,
    },
    /// Model installation registered (host-level stream).
    ModelInstalled {
        /// Installation id.
        installation_id: InstallationId,
        /// Model identity id.
        identity_id: ModelIdentityId,
        /// Display name (presentation only).
        display_name: String,
    },
    /// Model installation removed (host-level stream).
    ModelRemoved {
        /// Installation id.
        installation_id: InstallationId,
    },
    /// Hardware profile snapshot changed (host-level stream).
    HardwareProfileChanged {
        /// New profile snapshot id.
        profile_snapshot_id: ProfileSnapshotId,
        /// Stable hardware fingerprint.
        fingerprint: String,
    },
    /// Selection session state changed (host-level stream).
    SelectionState {
        /// Selection session id.
        session_id: SelectionSessionId,
        /// New selection state.
        state: SelectionState,
    },
    /// Download progress (host-level stream; never on turn streams).
    DownloadProgress {
        /// Download job id.
        job_id: DownloadJobId,
        /// Bytes completed.
        bytes_done: u64,
        /// Total bytes when known.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bytes_total: Option<u64>,
    },
    /// Download state changed (host-level stream).
    DownloadState {
        /// Download job id.
        job_id: DownloadJobId,
        /// New job state.
        state: DownloadJobState,
        /// Optional safe error code.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error_code: Option<String>,
    },
    /// Verification state changed (host-level stream).
    VerificationState {
        /// Selection session id.
        session_id: SelectionSessionId,
        /// Whether verification succeeded.
        ok: bool,
        /// Optional safe error code.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error_code: Option<String>,
    },
    /// Installation state changed (host-level stream).
    InstallState {
        /// Selection session id.
        session_id: SelectionSessionId,
        /// Installation id when registered.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        installation_id: Option<InstallationId>,
        /// Whether installation succeeded.
        ok: bool,
        /// Optional safe error code.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error_code: Option<String>,
    },
    /// Unknown future event type (clients ignore unknown event types within v1).
    #[serde(other)]
    Unknown,
}

impl ServerEvent {
    /// Returns the wire `type` string for this event.
    #[must_use]
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::TurnStarted { .. } => "turn_started",
            Self::ReasoningDelta { .. } => "reasoning_delta",
            Self::TextDelta { .. } => "text_delta",
            Self::ToolCall { .. } => "tool_call",
            Self::PermissionRequested { .. } => "permission_requested",
            Self::PermissionDecided { .. } => "permission_decided",
            Self::ToolStarted { .. } => "tool_started",
            Self::ToolFinished { .. } => "tool_finished",
            Self::Usage { .. } => "usage",
            Self::TurnCompleted { .. } => "turn_completed",
            Self::TurnCancelled { .. } => "turn_cancelled",
            Self::TurnFailed { .. } => "turn_failed",
            Self::TurnState { .. } => "turn_state",
            Self::DevicePaired { .. } => "device_paired",
            Self::DeviceRevoked { .. } => "device_revoked",
            Self::ModelInstalled { .. } => "model_installed",
            Self::ModelRemoved { .. } => "model_removed",
            Self::HardwareProfileChanged { .. } => "hardware_profile_changed",
            Self::SelectionState { .. } => "selection_state",
            Self::DownloadProgress { .. } => "download_progress",
            Self::DownloadState { .. } => "download_state",
            Self::VerificationState { .. } => "verification_state",
            Self::InstallState { .. } => "install_state",
            Self::Unknown => "unknown",
        }
    }

    /// Returns whether `name` is a known v1 event type.
    #[must_use]
    pub fn is_known_type(name: &str) -> bool {
        matches!(
            name,
            "turn_started"
                | "reasoning_delta"
                | "text_delta"
                | "tool_call"
                | "permission_requested"
                | "permission_decided"
                | "tool_started"
                | "tool_finished"
                | "usage"
                | "turn_completed"
                | "turn_cancelled"
                | "turn_failed"
                | "turn_state"
                | "device_paired"
                | "device_revoked"
                | "model_installed"
                | "model_removed"
                | "hardware_profile_changed"
                | "selection_state"
                | "download_progress"
                | "download_state"
                | "verification_state"
                | "install_state"
        )
    }

    /// Returns whether this is a turn-scoped event (`Some(true)`), a host-level event
    /// (`Some(false)`), or unknown (`None`).
    #[must_use]
    pub const fn is_turn_event(&self) -> Option<bool> {
        match self {
            Self::TurnStarted { .. }
            | Self::ReasoningDelta { .. }
            | Self::TextDelta { .. }
            | Self::ToolCall { .. }
            | Self::PermissionRequested { .. }
            | Self::PermissionDecided { .. }
            | Self::ToolStarted { .. }
            | Self::ToolFinished { .. }
            | Self::Usage { .. }
            | Self::TurnCompleted { .. }
            | Self::TurnCancelled { .. }
            | Self::TurnFailed { .. }
            | Self::TurnState { .. } => Some(true),
            Self::DevicePaired { .. }
            | Self::DeviceRevoked { .. }
            | Self::ModelInstalled { .. }
            | Self::ModelRemoved { .. }
            | Self::HardwareProfileChanged { .. }
            | Self::SelectionState { .. }
            | Self::DownloadProgress { .. }
            | Self::DownloadState { .. }
            | Self::VerificationState { .. }
            | Self::InstallState { .. } => Some(false),
            Self::Unknown => None,
        }
    }
}

/// Versioned event envelope (`INTERFACE_CONTRACTS` §5.3).
#[derive(Debug, Clone, PartialEq)]
pub struct EventEnvelope {
    /// Protocol version (for example `1.0`).
    pub protocol_version: ProtocolVersion,
    /// Per emitted event identifier.
    pub event_id: EventId,
    /// Per-turn or per-host sequence number; SSE `id` equals this value.
    pub event_seq: u64,
    /// Host identifier.
    pub host_id: HostId,
    /// Conversation identifier for turn events.
    pub conversation_id: Option<ConversationId>,
    /// Turn identifier for turn events.
    pub turn_id: Option<TurnId>,
    /// Event timestamp.
    pub ts: Timestamp,
    /// Typed event payload (`type` + `data` fields on the wire).
    pub event: ServerEvent,
}

#[derive(Deserialize)]
struct RawEnvelope {
    protocol_version: ProtocolVersion,
    event_id: EventId,
    event_seq: u64,
    host_id: HostId,
    #[serde(default)]
    conversation_id: Option<ConversationId>,
    #[serde(default)]
    turn_id: Option<TurnId>,
    ts: Timestamp,
    #[serde(rename = "type")]
    event_type: String,
    #[serde(default)]
    data: serde_json::Value,
}

impl Serialize for EventEnvelope {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("protocol_version", &self.protocol_version)?;
        map.serialize_entry("event_id", &self.event_id)?;
        map.serialize_entry("event_seq", &self.event_seq)?;
        map.serialize_entry("host_id", &self.host_id)?;
        if let Some(conversation_id) = &self.conversation_id {
            map.serialize_entry("conversation_id", conversation_id)?;
        }
        if let Some(turn_id) = &self.turn_id {
            map.serialize_entry("turn_id", turn_id)?;
        }
        map.serialize_entry("ts", &self.ts)?;
        if matches!(self.event, ServerEvent::Unknown) {
            map.serialize_entry("type", "unknown")?;
        } else {
            let event_value =
                serde_json::to_value(&self.event).map_err(serde::ser::Error::custom)?;
            if let serde_json::Value::Object(mut fields) = event_value {
                if let Some(event_type) = fields.remove("type") {
                    map.serialize_entry("type", &event_type)?;
                }
                if let Some(data) = fields.remove("data") {
                    map.serialize_entry("data", &data)?;
                }
                for (key, value) in fields {
                    map.serialize_entry(&key, &value)?;
                }
            }
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for EventEnvelope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawEnvelope::deserialize(deserializer)?;
        let event = if ServerEvent::is_known_type(&raw.event_type) {
            let value = serde_json::json!({
                "type": raw.event_type,
                "data": raw.data,
            });
            serde_json::from_value::<ServerEvent>(value).map_err(D::Error::custom)?
        } else {
            ServerEvent::Unknown
        };
        Ok(Self {
            protocol_version: raw.protocol_version,
            event_id: raw.event_id,
            event_seq: raw.event_seq,
            host_id: raw.host_id,
            conversation_id: raw.conversation_id,
            turn_id: raw.turn_id,
            ts: raw.ts,
            event,
        })
    }
}

impl EventEnvelope {
    /// Creates an envelope for a turn-scoped event.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new_turn(
        protocol_version: ProtocolVersion,
        event_id: EventId,
        event_seq: u64,
        host_id: HostId,
        conversation_id: ConversationId,
        turn_id: TurnId,
        ts: Timestamp,
        event: ServerEvent,
    ) -> Self {
        Self {
            protocol_version,
            event_id,
            event_seq,
            host_id,
            conversation_id: Some(conversation_id),
            turn_id: Some(turn_id),
            ts,
            event,
        }
    }

    /// Creates an envelope for a host-level event.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new_host(
        protocol_version: ProtocolVersion,
        event_id: EventId,
        event_seq: u64,
        host_id: HostId,
        ts: Timestamp,
        event: ServerEvent,
    ) -> Self {
        Self {
            protocol_version,
            event_id,
            event_seq,
            host_id,
            conversation_id: None,
            turn_id: None,
            ts,
            event,
        }
    }

    /// Validates envelope invariants.
    ///
    /// Turn events require `conversation_id` and `turn_id`; host-level events must not
    /// carry them. `event_seq` starts at 1 for the stream.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Protocol`] when an invariant is violated.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.protocol_version.major() != 1 {
            return Err(VeyraError::Protocol(
                "unsupported protocol major version".to_owned(),
            ));
        }
        if self.event_seq == 0 {
            return Err(VeyraError::Protocol("event_seq must start at 1".to_owned()));
        }
        match self.event.is_turn_event() {
            Some(true) if self.conversation_id.is_none() || self.turn_id.is_none() => {
                return Err(VeyraError::Protocol(
                    "turn events require conversation_id and turn_id".to_owned(),
                ));
            }
            Some(false) if self.conversation_id.is_some() || self.turn_id.is_some() => {
                return Err(VeyraError::Protocol(
                    "host events must not carry conversation_id or turn_id".to_owned(),
                ));
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{EventEnvelope, ServerEvent};
    use crate::version::ProtocolVersion;
    use serde_json::json;
    use veyra_core::ids::{ConversationId, EventId, HostId, ModelIdentityId, TurnId};
    use veyra_core::time::Timestamp;

    fn host_id() -> HostId {
        HostId::parse("host_0123456789abcdef0123456789abcdef").expect("host")
    }

    #[test]
    fn turn_envelope_matches_contract_wire_shape() {
        let envelope = EventEnvelope::new_turn(
            ProtocolVersion::v1(),
            EventId::parse("evt_00000000-0000-7000-8000-000000000001").expect("event"),
            42,
            host_id(),
            ConversationId::parse("00000000-0000-7000-8000-000000000010").expect("conversation"),
            TurnId::parse("00000000-0000-7000-8000-000000000020").expect("turn"),
            Timestamp::from_unix_millis(1_767_225_600_000),
            ServerEvent::TextDelta {
                text: "Hello".to_owned(),
            },
        );
        envelope.validate().expect("valid");
        let value = serde_json::to_value(&envelope).expect("serialize");
        assert_eq!(value["protocol_version"], json!("1.0"));
        assert_eq!(value["event_seq"], json!(42));
        assert_eq!(value["type"], json!("text_delta"));
        assert_eq!(value["data"], json!({ "text": "Hello" }));
        assert_eq!(value["ts"], json!("2026-01-01T00:00:00.000Z"));
        let roundtrip: EventEnvelope = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, envelope);
    }

    #[test]
    fn host_envelope_and_validation_rules() {
        let envelope = EventEnvelope::new_host(
            ProtocolVersion::v1(),
            EventId::parse("evt_00000000-0000-7000-8000-000000000002").expect("event"),
            1,
            host_id(),
            Timestamp::from_unix_millis(1_767_225_600_000),
            ServerEvent::ModelInstalled {
                installation_id: veyra_core::ids::InstallationId::parse(
                    "inst_00000000-0000-7000-8000-000000000001",
                )
                .expect("installation"),
                identity_id: ModelIdentityId::parse(format!("mid_{}", "a".repeat(64)))
                    .expect("identity"),
                display_name: "Qwen".to_owned(),
            },
        );
        envelope.validate().expect("valid host event");
        let value = serde_json::to_value(&envelope).expect("serialize");
        assert!(value.get("conversation_id").is_none());
        assert_eq!(value["type"], json!("model_installed"));

        let mut invalid = envelope;
        invalid.event_seq = 0;
        assert!(invalid.validate().is_err());
        invalid.event_seq = 1;
        invalid.turn_id =
            Some(TurnId::parse("00000000-0000-7000-8000-000000000020").expect("turn"));
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn unknown_event_type_and_unknown_fields_are_tolerated() {
        let value = json!({
            "protocol_version": "1.0",
            "event_id": "evt_00000000-0000-7000-8000-000000000003",
            "event_seq": 7,
            "host_id": "host_0123456789abcdef0123456789abcdef",
            "ts": "2026-01-01T00:00:00.000Z",
            "type": "future_event_type",
            "data": { "anything": true },
            "extra_field": "ignored"
        });
        let envelope: EventEnvelope = serde_json::from_value(value).expect("parse");
        assert_eq!(envelope.event, ServerEvent::Unknown);
        assert_eq!(envelope.event.type_name(), "unknown");
        assert_eq!(envelope.event_seq, 7);
        envelope.validate().expect("unknown events are tolerated");
    }
}
