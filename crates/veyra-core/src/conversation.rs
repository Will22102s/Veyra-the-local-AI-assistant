//! Conversations, turns and messages (`INTERFACE_CONTRACTS` §2.4).
//!
//! Durable state is written to the conversation/message/turn tables; events are not
//! persisted. `seq` is assigned per conversation inside the host write transaction, and
//! turn status transitions are guarded so duplicate completion cannot overwrite a
//! cancelled turn (`STORAGE_DESIGN` §5).

use std::fmt;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::VeyraError;
use crate::error::WireError;
use crate::ids::{ConversationId, InstallationId, MessageId, ModelIdentityId, ProfileId, TurnId};
use crate::time::Timestamp;

/// A conversation record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversation {
    /// Conversation identifier (`UUIDv7`).
    pub id: ConversationId,
    /// Optional user-editable title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional assistant profile bound to the conversation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<ProfileId>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last update timestamp.
    pub updated_at: Timestamp,
    /// Monotonic per-conversation sequence assigned to turns and messages.
    pub last_seq: u64,
    /// Soft-delete timestamp when retention requires it; hard delete is the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<Timestamp>,
}

/// Input passed to `ConversationStore::create_conversation`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewConversation {
    /// Optional initial title.
    pub title: Option<String>,
    /// Optional assistant profile.
    pub profile_id: Option<ProfileId>,
}

/// Filter passed to `ConversationStore::list_conversations`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConversationFilter {
    /// Whether soft-deleted conversations are included (default false).
    pub include_deleted: bool,
    /// Optional maximum number of results.
    pub limit: Option<usize>,
}

/// How the user provided a turn's input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputModality {
    /// Text input.
    Text,
    /// Voice input; the transcript is text and this is a marker only.
    Voice,
}

/// Role of a persisted message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    /// User message.
    User,
    /// Assistant message.
    Assistant,
    /// Tool result message.
    Tool,
    /// System message.
    System,
}

/// A content part of a message.
///
/// v1 carries text only (`ContentPart::Text(String)`); image/audio attachments are
/// reserved for a future schema/protocol migration and are not in schema v1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentPart {
    /// Text content.
    Text(String),
}

impl ContentPart {
    /// Returns the text content.
    #[must_use]
    pub fn as_text(&self) -> &str {
        match self {
            Self::Text(text) => text,
        }
    }
}

#[derive(Serialize)]
struct TextPartOut<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    text: &'a str,
}

impl Serialize for ContentPart {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Text(text) => TextPartOut { kind: "text", text }.serialize(serializer),
        }
    }
}

#[derive(Deserialize)]
struct ContentPartIn {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    text: Option<String>,
}

impl<'de> Deserialize<'de> for ContentPart {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let input = ContentPartIn::deserialize(deserializer)?;
        if input.kind != "text" {
            return Err(D::Error::custom(format!(
                "unsupported content part type: {}",
                input.kind
            )));
        }
        let text = input
            .text
            .ok_or_else(|| D::Error::custom("text content part requires `text`"))?;
        Ok(Self::Text(text))
    }
}

/// Lifecycle status of a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnStatus {
    /// Turn accepted and waiting for the runtime.
    Queued,
    /// Turn is actively generating.
    Running,
    /// Turn completed normally.
    Completed,
    /// Turn was cancelled by the user or caller.
    Cancelled,
    /// Turn failed with an error.
    Failed,
    /// Turn was interrupted by host shutdown/crash and recovered on startup.
    Interrupted,
}

impl TurnStatus {
    /// Returns whether the turn is in a terminal state.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Cancelled | Self::Failed | Self::Interrupted
        )
    }

    /// Returns whether a guarded transition from `self` to `next` is allowed.
    #[must_use]
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (
                Self::Queued,
                Self::Running | Self::Cancelled | Self::Failed | Self::Interrupted
            ) | (
                Self::Running,
                Self::Completed | Self::Cancelled | Self::Failed | Self::Interrupted
            )
        )
    }

    /// Returns the canonical `snake_case` identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Interrupted => "interrupted",
        }
    }
}

impl fmt::Display for TurnStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Why generation finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    /// Natural stop / end of turn.
    Stop,
    /// Maximum token limit reached.
    Length,
    /// Model requested tool calls.
    ToolCalls,
    /// Generation was cancelled.
    Cancelled,
    /// Output was stopped by a content filter.
    ContentFilter,
}

/// Token usage reported by a runtime (never fabricated when absent).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Usage {
    /// Prompt/input tokens.
    pub prompt_tokens: u32,
    /// Completion/output tokens.
    pub completion_tokens: u32,
    /// Total tokens.
    pub total_tokens: u32,
}

/// A persisted turn row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    /// Turn identifier (`UUIDv7`).
    pub id: TurnId,
    /// Conversation containing the turn.
    pub conversation_id: ConversationId,
    /// Per-conversation sequence number.
    pub seq: u64,
    /// Model identity snapshot; history survives installation removal.
    pub model_identity_id: ModelIdentityId,
    /// Installation used, nullable if the installation was removed later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation_id: Option<InstallationId>,
    /// Profile snapshot, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<ProfileId>,
    /// Input modality marker.
    pub input_modality: InputModality,
    /// Current turn status.
    pub status: TurnStatus,
    /// Finish reason when completed/cancelled/failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<FinishReason>,
    /// Redacted error when failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<WireError>,
    /// Token usage when reported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// When generation started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<Timestamp>,
    /// When the turn reached a terminal state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<Timestamp>,
}

/// A persisted message row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// Message identifier (`UUIDv7`).
    pub id: MessageId,
    /// Conversation containing the message.
    pub conversation_id: ConversationId,
    /// Turn containing the message.
    pub turn_id: TurnId,
    /// Per-conversation sequence number.
    pub seq: u64,
    /// Author role.
    pub role: MessageRole,
    /// Content parts (v1: text only).
    pub content: Vec<ContentPart>,
    /// Reasoning text kept separate from final content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// Tool call identifier for tool messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Tool name for tool messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    /// Creation timestamp.
    pub created_at: Timestamp,
}

/// Input passed to `ConversationStore::append_message`; the store assigns `id`/`seq`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMessage {
    /// Conversation containing the message.
    pub conversation_id: ConversationId,
    /// Turn containing the message.
    pub turn_id: TurnId,
    /// Author role.
    pub role: MessageRole,
    /// Content parts.
    pub content: Vec<ContentPart>,
    /// Optional reasoning text.
    pub reasoning: Option<String>,
    /// Optional tool call identifier.
    pub tool_call_id: Option<String>,
    /// Optional tool name.
    pub tool_name: Option<String>,
}

impl NewMessage {
    /// Creates a text message from a single string.
    #[must_use]
    pub fn text(
        conversation_id: ConversationId,
        turn_id: TurnId,
        role: MessageRole,
        text: impl Into<String>,
    ) -> Self {
        Self {
            conversation_id,
            turn_id,
            role,
            content: vec![ContentPart::Text(text.into())],
            reasoning: None,
            tool_call_id: None,
            tool_name: None,
        }
    }
}

impl Message {
    /// Validates message content invariants.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the message has no content.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.content.is_empty() {
            return Err(VeyraError::Validation(
                "message content must not be empty".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{ContentPart, FinishReason, InputModality, MessageRole, TurnStatus};
    use serde_json::json;

    #[test]
    fn content_part_uses_wire_text_shape() {
        let part = ContentPart::Text("Hello".to_owned());
        let value = serde_json::to_value(&part).expect("serialize");
        assert_eq!(value, json!({ "type": "text", "text": "Hello" }));
        let parsed: ContentPart = serde_json::from_value(value).expect("deserialize");
        assert_eq!(parsed, part);
        assert_eq!(part.as_text(), "Hello");
        assert!(serde_json::from_value::<ContentPart>(json!({"type": "image"})).is_err());
        assert!(serde_json::from_value::<ContentPart>(json!({"type": "text"})).is_err());
    }

    #[test]
    fn turn_transitions_are_guarded() {
        assert!(TurnStatus::Queued.can_transition_to(TurnStatus::Running));
        assert!(TurnStatus::Queued.can_transition_to(TurnStatus::Cancelled));
        assert!(TurnStatus::Running.can_transition_to(TurnStatus::Completed));
        assert!(TurnStatus::Running.can_transition_to(TurnStatus::Cancelled));
        assert!(!TurnStatus::Cancelled.can_transition_to(TurnStatus::Completed));
        assert!(!TurnStatus::Completed.can_transition_to(TurnStatus::Failed));
        assert!(!TurnStatus::Queued.can_transition_to(TurnStatus::Completed));
        assert!(TurnStatus::Failed.is_terminal());
        assert!(!TurnStatus::Running.is_terminal());
        assert_eq!(TurnStatus::Interrupted.to_string(), "interrupted");
    }

    #[test]
    fn enums_serialize_snake_case() {
        assert_eq!(
            serde_json::to_value(InputModality::Voice).expect("serialize"),
            json!("voice")
        );
        assert_eq!(
            serde_json::to_value(MessageRole::Assistant).expect("serialize"),
            json!("assistant")
        );
        assert_eq!(
            serde_json::to_value(FinishReason::ToolCalls).expect("serialize"),
            json!("tool_calls")
        );
        assert_eq!(
            serde_json::to_value(TurnStatus::Queued).expect("serialize"),
            json!("queued")
        );
    }
}
