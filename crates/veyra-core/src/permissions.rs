//! Permission requests, decisions, grants and tool metadata.
//!
//! `docs/INTERFACE_CONTRACTS.md` §2.5 and `docs/adr/ADR-0007-deny-by-default-permissions.md`:
//! tools are explicit, deny-by-default, and high-risk/irreversible actions always require
//! explicit per-call approval. Decisions and cancellations are bound to the originating
//! device or the local admin.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::VeyraError;
use crate::ids::{ConversationId, DeviceId, GrantId, RequestId, TurnId};
use crate::time::Timestamp;

/// Scope of a permission request or grant.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PermissionScope {
    /// Access limited to specific paths (containment is enforced by the tool).
    Paths {
        /// Paths granted to the tool.
        paths: Vec<String>,
    },
    /// Read the system clipboard.
    ClipboardRead,
    /// Write the system clipboard.
    ClipboardWrite,
    /// Network access limited to one host.
    NetworkHost {
        /// Allowed host name.
        host: String,
    },
    /// A tool-specific named scope.
    Custom {
        /// Scope name.
        name: String,
        /// Optional identifier-only parameters.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        params: Option<serde_json::Value>,
    },
}

/// Risk classification of a tool action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    /// Low risk and reversible; may be pre-authorized by a profile policy.
    Low,
    /// Medium risk.
    Medium,
    /// High risk or irreversible; always requires explicit per-call approval.
    High,
}

impl RiskLevel {
    /// Returns the canonical lowercase identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

/// Decision returned by the permission gate for a request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PermissionDecision {
    /// Allow this single call only.
    AllowOnce,
    /// Allow for a persisted, revocable scope (optionally until `expires_at`).
    AllowForScope {
        /// Optional expiry timestamp.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expires_at: Option<Timestamp>,
    },
    /// Deny the request with an optional reason.
    Deny {
        /// Optional human-readable reason.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
}

/// Default permission mode declared by a profile's tool policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionMode {
    /// Ask the user for every call (default).
    #[default]
    Ask,
    /// Pre-authorize low-risk reversible tools only; higher risk still asks.
    AllowLowRiskReversible,
    /// Deny every tool call.
    DenyAll,
}

/// A profile's explicit tool allowlist and default permission mode.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolPolicy {
    /// Explicit tool names the profile allows; empty means no tools are offered.
    #[serde(default)]
    pub allowed_tools: Vec<String>,
    /// Default permission mode.
    #[serde(default)]
    pub default_mode: PermissionMode,
}

impl ToolPolicy {
    /// Validates that tool names are non-empty and unique.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] for an empty or duplicate tool name.
    pub fn validate(&self) -> Result<(), VeyraError> {
        let mut seen = std::collections::BTreeSet::new();
        for tool in &self.allowed_tools {
            if tool.trim().is_empty() {
                return Err(VeyraError::Validation(
                    "tool name must not be empty".to_owned(),
                ));
            }
            if !seen.insert(tool.as_str()) {
                return Err(VeyraError::Validation(format!(
                    "duplicate tool in policy: {tool}"
                )));
            }
        }
        Ok(())
    }

    /// Returns whether a tool is listed in the allowlist.
    #[must_use]
    pub fn allows(&self, tool: &str) -> bool {
        self.allowed_tools.iter().any(|allowed| allowed == tool)
    }
}

/// A request for user authorization of a tool or sensitive action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionRequest {
    /// Correlates the SSE `permission_requested` event with the decision POST.
    pub request_id: RequestId,
    /// Device that originated the turn; only it (or local admin) may decide/cancel.
    pub origin_device_id: DeviceId,
    /// Conversation containing the turn.
    pub conversation_id: ConversationId,
    /// Turn that requires permission.
    pub turn_id: TurnId,
    /// Tool name.
    pub tool: String,
    /// Action identifier (for example `read_file`).
    pub action: String,
    /// Scope requested.
    pub scope: PermissionScope,
    /// Risk classification.
    pub risk: RiskLevel,
    /// Human-readable, redacted summary for the prompt.
    pub summary: String,
    /// Optional redacted preview of arguments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments_preview: Option<String>,
}

/// A persisted permission grant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionGrant {
    /// Grant identifier.
    pub id: GrantId,
    /// Device that the grant applies to.
    pub device_id: DeviceId,
    /// Tool name.
    pub tool: String,
    /// Action identifier.
    pub action: String,
    /// Scope granted.
    pub scope: PermissionScope,
    /// Risk classification.
    pub risk: RiskLevel,
    /// When the grant was created.
    pub granted_at: Timestamp,
    /// Optional expiry timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<Timestamp>,
    /// When the grant was revoked, if revoked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<Timestamp>,
    /// Device that granted the permission (or local admin if absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by_device_id: Option<DeviceId>,
}

/// Explicit tool metadata registered in code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolDescriptor {
    /// Tool name (unique in the registry).
    pub name: String,
    /// Human-readable description.
    pub description: String,
    /// JSON Schema describing the tool arguments.
    pub input_schema: serde_json::Value,
    /// Permissions the tool may request.
    #[serde(default)]
    pub required_permissions: Vec<PermissionScope>,
    /// Risk classification.
    pub risk: RiskLevel,
    /// Whether the action is reversible.
    pub reversible: bool,
}

/// Execution context passed to a tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolContext {
    /// Correlating request identifier.
    pub request_id: RequestId,
    /// Conversation containing the turn.
    pub conversation_id: ConversationId,
    /// Turn executing the tool.
    pub turn_id: TurnId,
    /// Device that originated the turn.
    pub origin_device_id: DeviceId,
}

/// Result returned by a tool implementation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolOutput {
    /// Text content returned to the engine (bounded, redacted for logs).
    pub content: String,
    /// Optional structured metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl ToolOutput {
    /// Creates a text-only tool output.
    #[must_use]
    pub fn text(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            metadata: None,
        }
    }
}

/// Structured tool execution error returned to the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolError {
    /// Stable `snake_case` error code.
    pub code: String,
    /// Human-readable, redacted message.
    pub message: String,
}

impl ToolError {
    /// Creates a tool error.
    #[must_use]
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for ToolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ToolError {}

#[cfg(test)]
mod tests {
    use super::{PermissionDecision, PermissionMode, PermissionScope, RiskLevel, ToolPolicy};
    use serde_json::json;

    #[test]
    fn permission_decision_serializes_wire_shape() {
        let value = serde_json::to_value(PermissionDecision::AllowOnce).expect("serialize");
        assert_eq!(value, json!({ "type": "allow_once" }));
        let denied = serde_json::to_value(PermissionDecision::Deny {
            reason: Some("not allowed".to_owned()),
        })
        .expect("serialize");
        assert_eq!(denied["type"], json!("deny"));
        let parsed: PermissionDecision = serde_json::from_value(denied).expect("deserialize");
        assert_eq!(
            parsed,
            PermissionDecision::Deny {
                reason: Some("not allowed".to_owned())
            }
        );
    }

    #[test]
    fn scope_serializes_tagged_shape() {
        let scope = PermissionScope::Paths {
            paths: vec!["/home/me/notes".to_owned()],
        };
        let value = serde_json::to_value(&scope).expect("serialize");
        assert_eq!(value["kind"], json!("paths"));
        assert_eq!(value["paths"][0], json!("/home/me/notes"));
        let parsed: PermissionScope = serde_json::from_value(value).expect("deserialize");
        assert_eq!(parsed, scope);
        let clipboard = serde_json::to_value(PermissionScope::ClipboardRead).expect("serialize");
        assert_eq!(clipboard, json!({ "kind": "clipboard_read" }));
    }

    #[test]
    fn tool_policy_is_deny_by_default_and_validates_names() {
        let policy = ToolPolicy::default();
        assert_eq!(policy.allowed_tools, Vec::<String>::new());
        assert_eq!(policy.default_mode, PermissionMode::Ask);
        assert!(!policy.allows("time.now"));
        assert!(policy.validate().is_ok());

        let policy = ToolPolicy {
            allowed_tools: vec!["time.now".to_owned(), "calculator".to_owned()],
            default_mode: PermissionMode::AllowLowRiskReversible,
        };
        assert!(policy.allows("calculator"));
        assert!(policy.validate().is_ok());

        let duplicate = ToolPolicy {
            allowed_tools: vec!["time.now".to_owned(), "time.now".to_owned()],
            default_mode: PermissionMode::Ask,
        };
        assert!(duplicate.validate().is_err());
        assert_eq!(RiskLevel::High.as_str(), "high");
    }
}
