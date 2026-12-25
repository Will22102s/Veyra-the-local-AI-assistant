//! Local model installations and user-facing display names.
//!
//! `docs/INTERFACE_CONTRACTS.md` §2.2 and `docs/STORAGE_DESIGN.md` §2 separate immutable
//! model identity from the local installation record and its editable display name.

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

use crate::error::VeyraError;
use crate::ids::{InstallationId, ModelIdentityId};
use crate::time::Timestamp;

/// Task profile used for model defaults and capability hints (`INTERFACE_CONTRACTS` §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskProfile {
    /// General conversation.
    Chat,
    /// Tool calling.
    ToolCalling,
    /// Explicit reasoning workloads.
    Reasoning,
    /// Code generation and editing.
    Coding,
    /// Multilingual tasks.
    Multilingual,
    /// Summarization.
    Summarization,
    /// Embeddings.
    Embeddings,
    /// Speech-to-text.
    Stt,
    /// Text-to-speech.
    Tts,
}

impl TaskProfile {
    /// Returns the canonical `snake_case` identifier used in storage.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::ToolCalling => "tool_calling",
            Self::Reasoning => "reasoning",
            Self::Coding => "coding",
            Self::Multilingual => "multilingual",
            Self::Summarization => "summarization",
            Self::Embeddings => "embeddings",
            Self::Stt => "stt",
            Self::Tts => "tts",
        }
    }
}

/// Verification state of an installation's files on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum VerificationState {
    /// Artifact files were verified against the recorded hash.
    Verified {
        /// Verified SHA-256 of the primary artifact.
        sha256: String,
        /// When verification last succeeded.
        verified_at: Timestamp,
    },
    /// Artifact files are missing from the model store.
    Missing,
    /// Artifact files are present but corrupt or hash-mismatched.
    Corrupt,
}

/// A local installation of a verified model identity.
///
/// `display_name` is presentation only; lookups, deduplication, addressing and logs use
/// `InstallationId`/`ModelIdentityId`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Installation {
    /// Local installation identifier.
    pub id: InstallationId,
    /// Immutable model identity this installation references.
    pub identity_id: ModelIdentityId,
    /// User-editable display name (1..=80 grapheme clusters).
    pub display_name: String,
    /// Whether the installation is enabled for selection.
    pub enabled: bool,
    /// Task profiles this installation is a default for.
    pub default_for: Vec<TaskProfile>,
    /// Host-local path relative to the model store root; never sent on the wire.
    pub local_path: PathBuf,
    /// Verification state of the files on disk.
    pub verification: VerificationState,
    /// When the installation was created.
    pub installed_at: Timestamp,
    /// When the installation was last updated.
    pub updated_at: Timestamp,
}

/// Validates a user-facing display or profile name (1..=80 grapheme clusters).
///
/// Control characters (including newlines) are rejected so names cannot spoof log or
/// terminal output.
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] when the name is empty, longer than 80 grapheme
/// clusters, or contains a control character.
pub fn validate_display_name(name: &str) -> Result<(), VeyraError> {
    if name.chars().any(char::is_control) {
        return Err(VeyraError::Validation(
            "name must not contain control characters".to_owned(),
        ));
    }
    let grapheme_count = name.graphemes(true).count();
    if grapheme_count == 0 || grapheme_count > 80 {
        return Err(VeyraError::Validation(
            "name must be between 1 and 80 grapheme clusters".to_owned(),
        ));
    }
    Ok(())
}

/// Validates a model-store-relative path with no absolute root or parent traversal.
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] when the path is empty, absolute, or contains a
/// parent-directory/prefix component.
pub fn validate_relative_path(path: &Path) -> Result<(), VeyraError> {
    if path.as_os_str().is_empty() {
        return Err(VeyraError::Validation("path must not be empty".to_owned()));
    }
    for component in path.components() {
        match component {
            Component::Normal(_) => {}
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => {
                return Err(VeyraError::Validation(
                    "path must be relative to the model store root without traversal".to_owned(),
                ));
            }
        }
    }
    Ok(())
}

impl Installation {
    /// Validates display name, relative path and default task profiles.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when an invariant is violated.
    pub fn validate(&self) -> Result<(), VeyraError> {
        validate_display_name(&self.display_name)?;
        validate_relative_path(&self.local_path)?;
        if let VerificationState::Verified { sha256, .. } = &self.verification {
            crate::model::validate_sha256(sha256)?;
        }
        let mut seen = std::collections::BTreeSet::new();
        for profile in &self.default_for {
            if !seen.insert(*profile) {
                return Err(VeyraError::Validation(
                    "default_for must not contain duplicate task profiles".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Installation, TaskProfile, VerificationState, validate_display_name, validate_relative_path,
    };
    use crate::ids::{InstallationId, ModelIdentityId};
    use crate::time::Timestamp;
    use std::path::PathBuf;
    use unicode_segmentation::UnicodeSegmentation;

    #[test]
    fn display_name_counts_grapheme_clusters() {
        assert!(validate_display_name("Qwen3 8B").is_ok());
        assert!(validate_display_name("e\u{301}").is_ok());
        assert!(validate_display_name("").is_err());
        assert!(validate_display_name(&"a".repeat(80)).is_ok());
        assert!(validate_display_name(&"a".repeat(81)).is_err());
        assert!(validate_display_name("bad\nname").is_err());
        assert_eq!("e\u{301}".graphemes(true).count(), 1);
    }

    #[test]
    fn relative_paths_reject_traversal_and_absolute_roots() {
        assert!(validate_relative_path(&PathBuf::from("sha256/ab/cd")).is_ok());
        assert!(validate_relative_path(&PathBuf::from("")).is_err());
        assert!(validate_relative_path(&PathBuf::from("/etc/passwd")).is_err());
        assert!(validate_relative_path(&PathBuf::from("../escape")).is_err());
        assert!(validate_relative_path(&PathBuf::from("a/../../escape")).is_err());
    }

    #[test]
    fn installation_validates() {
        let installation = Installation {
            id: InstallationId::parse("inst_00000000-0000-7000-8000-000000000001").expect("id"),
            identity_id: ModelIdentityId::parse(format!("mid_{}", "a".repeat(64))).expect("mid"),
            display_name: "General Assistant".to_owned(),
            enabled: true,
            default_for: vec![TaskProfile::Chat, TaskProfile::ToolCalling],
            local_path: PathBuf::from("sha256/aa/bb"),
            verification: VerificationState::Verified {
                sha256: "a".repeat(64),
                verified_at: Timestamp::from_unix_millis(1_767_225_600_000),
            },
            installed_at: Timestamp::from_unix_millis(1_767_225_600_000),
            updated_at: Timestamp::from_unix_millis(1_767_225_600_000),
        };
        installation.validate().expect("valid installation");

        let mut duplicate = installation.clone();
        duplicate.default_for.push(TaskProfile::Chat);
        assert!(duplicate.validate().is_err());

        let mut bad_path = installation;
        bad_path.local_path = PathBuf::from("../outside");
        assert!(bad_path.validate().is_err());
    }
}
