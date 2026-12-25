//! Normalized inference request/event types shared by the engine and runtime adapters.
//!
//! `docs/INTERFACE_CONTRACTS.md` §3 and `docs/adr/ADR-0002-runtime-agnostic-inference-port.md`.
//! Runtime-specific HTTP shapes, flags and parsing live in `veyra-inference`; the engine
//! only sees these normalized types and the `InferenceRuntime` port.

use std::pin::Pin;

use futures_core::Stream;
use serde::{Deserialize, Serialize};

use crate::conversation::{ContentPart, FinishReason, MessageRole, Usage};
use crate::error::VeyraError;
use crate::ids::RequestId;

/// A chat message passed to an inference runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Author role.
    pub role: MessageRole,
    /// Content parts (v1: text only).
    pub content: Vec<ContentPart>,
    /// Optional reasoning text kept separate from final content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// Tool call identifier for tool result messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Tool name for tool result messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
}

impl ChatMessage {
    /// Creates a text chat message with the given role.
    #[must_use]
    pub fn text(role: MessageRole, text: impl Into<String>) -> Self {
        Self {
            role,
            content: vec![ContentPart::Text(text.into())],
            reasoning: None,
            tool_call_id: None,
            tool_name: None,
        }
    }

    /// Creates a system message.
    #[must_use]
    pub fn system(text: impl Into<String>) -> Self {
        Self::text(MessageRole::System, text)
    }

    /// Creates a user message.
    #[must_use]
    pub fn user(text: impl Into<String>) -> Self {
        Self::text(MessageRole::User, text)
    }

    /// Creates an assistant message.
    #[must_use]
    pub fn assistant(text: impl Into<String>) -> Self {
        Self::text(MessageRole::Assistant, text)
    }

    /// Creates a tool result message.
    #[must_use]
    pub fn tool(
        tool_call_id: impl Into<String>,
        tool_name: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            role: MessageRole::Tool,
            content: vec![ContentPart::Text(text.into())],
            reasoning: None,
            tool_call_id: Some(tool_call_id.into()),
            tool_name: Some(tool_name.into()),
        }
    }
}

/// JSON Schema description of a callable tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSchema {
    /// Tool name.
    pub name: String,
    /// Human-readable description.
    pub description: String,
    /// JSON Schema for tool arguments.
    pub parameters: serde_json::Value,
}

/// Tool selection strategy for a request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolChoice {
    /// The model decides whether to call tools.
    Auto,
    /// Tools are offered but must not be called.
    None,
    /// The model must call a tool.
    Required,
    /// The model must call the named tool.
    Named(String),
}

/// Requested response format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseFormat {
    /// Plain text.
    Text,
    /// JSON object mode.
    JsonObject,
    /// JSON constrained to a schema.
    JsonSchema(serde_json::Value),
}

/// Sampling and generation parameters.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SamplingParams {
    /// Sampling temperature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Nucleus sampling probability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    /// Top-k sampling parameter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    /// Maximum generated tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    /// Stop sequences.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stop: Vec<String>,
    /// Deterministic sampling seed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    /// Reasoning effort hint for reasoning-capable runtimes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
}

/// Normalized inference request passed to `InferenceRuntime::generate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InferenceRequest {
    /// Correlation identifier for the request.
    pub request_id: RequestId,
    /// Conversation history/messages.
    pub messages: Vec<ChatMessage>,
    /// Tools offered (empty when unsupported or not permitted).
    #[serde(default)]
    pub tools: Vec<ToolSchema>,
    /// Tool selection strategy.
    pub tool_choice: ToolChoice,
    /// Optional response format constraint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_format: Option<ResponseFormat>,
    /// Sampling parameters.
    #[serde(default)]
    pub sampling: SamplingParams,
    /// Optional context window override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u32>,
}

/// Normalized streaming event emitted by an inference runtime.
///
/// Contract: the stream emits exactly one [`InferenceEvent::Finished`] or
/// [`InferenceEvent::Error`] as its final event; nothing follows it.
#[derive(Debug, Clone, PartialEq)]
pub enum InferenceEvent {
    /// Incremental final-answer text.
    TextDelta {
        /// Text chunk.
        text: String,
    },
    /// Incremental reasoning text.
    ReasoningDelta {
        /// Text chunk.
        text: String,
    },
    /// Incremental tool-call fragment.
    ToolCallDelta {
        /// Tool call index.
        index: u32,
        /// Optional tool call identifier (first chunk).
        id: Option<String>,
        /// Optional tool name (first chunk).
        name: Option<String>,
        /// Partial JSON arguments fragment.
        arguments_delta: String,
    },
    /// A complete tool call with valid JSON arguments.
    ToolCallCompleted {
        /// Tool call index.
        index: u32,
        /// Tool call identifier.
        id: String,
        /// Tool name.
        name: String,
        /// Complete JSON arguments (valid JSON; malformed JSON must be an `Error`).
        arguments_json: String,
    },
    /// Token usage reported by the runtime (never fabricated when absent).
    Usage {
        /// Prompt tokens.
        prompt_tokens: u32,
        /// Completion tokens.
        completion_tokens: u32,
        /// Total tokens.
        total_tokens: u32,
    },
    /// Terminal event indicating normal/cancelled/filtered completion.
    Finished {
        /// Why generation finished.
        reason: FinishReason,
    },
    /// Terminal event carrying a mapped error.
    Error {
        /// Mapped Veyra error.
        error: VeyraError,
    },
}

/// Boxed stream of normalized inference events.
pub type InferenceStream = Pin<Box<dyn Stream<Item = InferenceEvent> + Send + 'static>>;

/// Request passed to `InferenceRuntime::embed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbedRequest {
    /// Texts to embed.
    pub input: Vec<String>,
}

/// Response returned by `InferenceRuntime::embed`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmbedResponse {
    /// Embedding vectors in input order.
    pub vectors: Vec<Vec<f32>>,
    /// Optional usage reported by the runtime.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
}

#[cfg(test)]
mod tests {
    use super::{
        ChatMessage, InferenceRequest, ResponseFormat, SamplingParams, ToolChoice, ToolSchema,
    };
    use crate::conversation::MessageRole;
    use crate::ids::RequestId;
    use serde_json::json;

    #[test]
    fn request_roundtrips_with_snake_case() {
        let request = InferenceRequest {
            request_id: RequestId::parse("req_00000000-0000-7000-8000-000000000001").expect("id"),
            messages: vec![ChatMessage::system("Be helpful"), ChatMessage::user("Hi")],
            tools: vec![ToolSchema {
                name: "time.now".to_owned(),
                description: "Return current time".to_owned(),
                parameters: json!({"type": "object"}),
            }],
            tool_choice: ToolChoice::Auto,
            response_format: Some(ResponseFormat::JsonObject),
            sampling: SamplingParams {
                temperature: Some(0.7),
                max_tokens: Some(128),
                ..SamplingParams::default()
            },
            context_window: Some(4096),
        };
        let value = serde_json::to_value(&request).expect("serialize");
        assert_eq!(value["tool_choice"], json!("auto"));
        assert_eq!(value["response_format"], json!("json_object"));
        assert_eq!(value["messages"][0]["role"], json!("system"));
        let roundtrip: InferenceRequest = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, request);
        assert_eq!(ChatMessage::user("Hi").role, MessageRole::User);
    }

    #[test]
    fn tool_message_constructor() {
        let message = ChatMessage::tool("call_1", "time.now", "2026-01-01T00:00:00.000Z");
        assert_eq!(message.role, MessageRole::Tool);
        assert_eq!(message.tool_call_id.as_deref(), Some("call_1"));
        assert_eq!(message.tool_name.as_deref(), Some("time.now"));
    }
}
