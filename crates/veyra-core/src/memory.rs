//! Long-term memory item types and retrieval requests (`INTERFACE_CONTRACTS` §4).
//!
//! Memory is explicit-save and off by default; provenance is mandatory for derived
//! items; items marked sensitive are excluded from logs and default exports
//! (`STORAGE_DESIGN` §9). Minimal explicit memory is Phase 1 only if D-09 says yes.

use std::fmt;
use std::str::FromStr;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::VeyraError;
use crate::ids::{ConversationId, MemoryId, ModelIdentityId, ProfileId, TurnId};
use crate::time::Timestamp;

/// Scope of a memory item: global or bound to one assistant profile.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MemoryScope {
    /// Visible to all profiles.
    Global,
    /// Visible only to one profile.
    Profile(ProfileId),
}

impl fmt::Display for MemoryScope {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Global => formatter.write_str("global"),
            Self::Profile(profile) => write!(formatter, "profile:{profile}"),
        }
    }
}

impl FromStr for MemoryScope {
    type Err = VeyraError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "global" {
            return Ok(Self::Global);
        }
        if let Some(profile) = value.strip_prefix("profile:") {
            return Ok(Self::Profile(ProfileId::parse(profile)?));
        }
        Err(VeyraError::Validation(
            "memory scope must be `global` or `profile:<id>`".to_owned(),
        ))
    }
}

impl Serialize for MemoryScope {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for MemoryScope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::from_str(&value).map_err(D::Error::custom)
    }
}

/// Kind of memory item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    /// Explicit user fact.
    Fact,
    /// User preference.
    Preference,
    /// Approved summary derived from conversations.
    Summary,
}

/// Sensitivity classification of a memory item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensitivity {
    /// Normal item included in exports.
    #[default]
    Normal,
    /// Excluded from logs, diagnostics and default exports unless explicitly included.
    Sensitive,
}

/// A persisted long-term memory item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemoryItem {
    /// Memory item identifier.
    pub id: MemoryId,
    /// Scope.
    pub scope: MemoryScope,
    /// Kind.
    pub kind: MemoryKind,
    /// User-visible content.
    pub content: String,
    /// Source conversation for derived items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_conversation_id: Option<ConversationId>,
    /// Source turn for derived items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_turn_id: Option<TurnId>,
    /// Confidence for derived items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
    /// Sensitivity classification.
    #[serde(default)]
    pub sensitivity: Sensitivity,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last update timestamp.
    pub updated_at: Timestamp,
    /// When the item was last retrieved, if ever.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_accessed_at: Option<Timestamp>,
}

/// Input passed to `MemoryStore::remember`.
#[derive(Debug, Clone, PartialEq)]
pub struct NewMemoryItem {
    /// Scope.
    pub scope: MemoryScope,
    /// Kind.
    pub kind: MemoryKind,
    /// User-visible content.
    pub content: String,
    /// Source conversation for derived items.
    pub source_conversation_id: Option<ConversationId>,
    /// Source turn for derived items.
    pub source_turn_id: Option<TurnId>,
    /// Confidence for derived items.
    pub confidence: Option<f32>,
    /// Sensitivity classification.
    pub sensitivity: Sensitivity,
}

/// Request passed to `MemoryStore::retrieve`.
#[derive(Debug, Clone, PartialEq)]
pub struct RetrievalRequest {
    /// Query text (keyword matching in Phase 1).
    pub query: String,
    /// Optional scope filter.
    pub scope: Option<MemoryScope>,
    /// Maximum number of results.
    pub limit: usize,
    /// Optional minimum score threshold.
    pub threshold: Option<f32>,
    /// Embedding model identity when embeddings are used (Phase 2).
    pub embedding_model: Option<ModelIdentityId>,
}

/// A memory item with a retrieval score and provenance.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoredMemoryItem {
    /// The memory item.
    pub item: MemoryItem,
    /// Relevance score (keyword or similarity).
    pub score: f32,
    /// Retrieval provenance label (for example `keyword` or `embedding:<model>`).
    pub provenance: String,
}

/// Filter passed to `MemoryStore::list`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryFilter {
    /// Optional scope filter.
    pub scope: Option<MemoryScope>,
    /// Optional kind filter.
    pub kind: Option<MemoryKind>,
}

/// Patch passed to `MemoryStore::update`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryPatch {
    /// Replacement content.
    pub content: Option<String>,
    /// Replacement sensitivity.
    pub sensitivity: Option<Sensitivity>,
}

#[cfg(test)]
mod tests {
    use super::{MemoryScope, Sensitivity};
    use crate::ids::ProfileId;
    use serde_json::json;

    #[test]
    fn memory_scope_roundtrips_string_form() {
        assert_eq!(MemoryScope::Global.to_string(), "global");
        let value = serde_json::to_value(MemoryScope::Global).expect("serialize");
        assert_eq!(value, json!("global"));

        let profile = ProfileId::parse("prof_00000000-0000-7000-8000-000000000001").expect("id");
        let scope = MemoryScope::Profile(profile);
        assert_eq!(
            scope.to_string(),
            "profile:prof_00000000-0000-7000-8000-000000000001"
        );
        let roundtrip: MemoryScope =
            serde_json::from_value(serde_json::to_value(&scope).expect("serialize"))
                .expect("deserialize");
        assert_eq!(roundtrip, scope);
        assert!(serde_json::from_value::<MemoryScope>(json!("profile:bad")).is_err());
        assert!(serde_json::from_value::<MemoryScope>(json!("other")).is_err());
        assert_eq!(
            serde_json::to_value(Sensitivity::Sensitive).expect("serialize"),
            json!("sensitive")
        );
    }
}
