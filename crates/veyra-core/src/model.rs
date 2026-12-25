//! Immutable model identity and model metadata vocabulary.
//!
//! Authoritative contract: `docs/INTERFACE_CONTRACTS.md` §2.1 and
//! `docs/adr/ADR-0005-amendment-1-model-role-in-identity.md`. The canonical identity
//! tuple is:
//!
//! `source | repo_id | revision | artifact_path | artifact_sha256 | artifact_manifest_sha256 | format | role | architecture`
//!
//! `role` and the artifact manifest hash are part of the tuple. Hash provenance
//! (`hash_source`) is stored metadata and does not change the identity.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::VeyraError;
use crate::ids::ModelIdentityId;
use crate::time::Timestamp;

/// Functional role of a model artifact (`ADR-0005 Amendment 1`, `ADR-0018`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelRole {
    /// Large language model for text generation/chat.
    Llm,
    /// Speech-to-text model (optional, independent voice input).
    Stt,
    /// Text-to-speech model (optional, independent voice output).
    Tts,
    /// Embedding model for vector retrieval (Phase 2).
    Embedding,
    /// Multimodal vision projector linked to an LLM installation (reserved).
    VisionProjector,
}

impl ModelRole {
    /// Returns the canonical lowercase identifier used in the identity tuple and storage.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Llm => "llm",
            Self::Stt => "stt",
            Self::Tts => "tts",
            Self::Embedding => "embedding",
            Self::VisionProjector => "vision_projector",
        }
    }

    /// Returns whether this role is an optional voice component.
    #[must_use]
    pub const fn is_voice(self) -> bool {
        matches!(self, Self::Stt | Self::Tts)
    }
}

/// Provenance of a model artifact hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HashSource {
    /// Hash supplied by the publisher (for example a Hugging Face LFS OID).
    PublisherLfs,
    /// Hash computed locally after staging/download (never described as publisher-verified).
    LocallyComputed,
}

impl HashSource {
    /// Returns the canonical `snake_case` identifier used in storage.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PublisherLfs => "publisher_lfs",
            Self::LocallyComputed => "locally_computed",
        }
    }
}

/// Gating state declared by a model repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GatedState {
    /// Repository is publicly accessible without a token.
    NotGated,
    /// Repository requires accepting terms with an account token (automatic gate).
    Auto,
    /// Repository requires manual approval by the publisher.
    Manual,
}

/// Allowlisted model artifact formats.
///
/// Pickle-based formats are intentionally absent: they are never accepted
/// (`docs/THREAT_MODEL.md` T-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelFormat {
    /// GGUF format used by `llama.cpp` and compatible runtimes.
    Gguf,
    /// Safetensors tensor format (future runtime support required).
    Safetensors,
    /// ONNX format (only when a runtime adapter supports it).
    Onnx,
}

impl ModelFormat {
    /// Returns the canonical lowercase identifier used in storage and the identity tuple.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gguf => "gguf",
            Self::Safetensors => "safetensors",
            Self::Onnx => "onnx",
        }
    }
}

/// Where a model artifact came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelSourceKind {
    /// Hugging Face Hub repository.
    #[serde(rename = "huggingface")]
    HuggingFace,
    /// Local file import on the host.
    #[serde(rename = "local_file")]
    LocalFile,
}

impl ModelSourceKind {
    /// Returns the canonical lowercase identifier used in storage and the identity tuple.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HuggingFace => "huggingface",
            Self::LocalFile => "local_file",
        }
    }
}

/// Declared license information for a model artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseInfo {
    /// SPDX-ish license identifier, `other` or `unknown`.
    pub id: String,
    /// Human-readable license name when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Link to the license text when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Repository gating state.
    pub gated: GatedState,
}

/// One artifact belonging to a model (primary weights, split shard, tokenizer/config,
/// or multimodal projector).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactRef {
    /// Repo-relative path or import-relative filename.
    pub path: String,
    /// Lowercase hex SHA-256 of the artifact bytes (64 characters).
    pub sha256: String,
    /// Artifact size in bytes.
    pub size_bytes: u64,
    /// Provenance of `sha256`.
    pub hash_source: HashSource,
}

/// Immutable model identity (`INTERFACE_CONTRACTS` §2.1).
///
/// Use [`ModelIdentity::validate`] before persisting or registering an identity. The
/// `id` must equal the hash of the canonical identity tuple.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelIdentity {
    /// Computed `mid_<sha256>` identifier.
    pub id: ModelIdentityId,
    /// Source kind.
    pub source: ModelSourceKind,
    /// Repository identifier (for example `Qwen/Qwen3-8B-GGUF`); required for Hugging Face.
    pub repo_id: Option<String>,
    /// Pinned 40-character commit SHA; required for Hugging Face, absent for local files.
    pub revision: Option<String>,
    /// Primary weights artifact path.
    pub artifact_path: String,
    /// Verified primary artifact SHA-256.
    pub artifact_sha256: String,
    /// Primary artifact size in bytes.
    pub artifact_size_bytes: u64,
    /// All artifacts that form this model identity (primary + auxiliary/split shards).
    pub artifact_manifest: Vec<ArtifactRef>,
    /// SHA-256 of the canonical sorted manifest.
    pub artifact_manifest_sha256: String,
    /// Provenance of the primary artifact hash.
    pub hash_source: HashSource,
    /// Artifact format.
    pub format: ModelFormat,
    /// Functional role included in the identity tuple.
    pub role: ModelRole,
    /// Architecture identifier from metadata (for example `qwen3`).
    pub architecture: Option<String>,
    /// Quantization label from metadata (for example `Q4_K_M`).
    pub quantization: Option<String>,
    /// Parameter count from metadata.
    pub parameter_count: Option<u64>,
    /// Context length from metadata.
    pub context_length: Option<u32>,
    /// Declared license metadata.
    pub license: Option<LicenseInfo>,
    /// Creation timestamp.
    pub created_at: Timestamp,
}

/// Validates a lowercase hex SHA-256 string (64 characters).
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] when the hash is not 64 lowercase hex characters.
pub fn validate_sha256(value: &str) -> Result<(), VeyraError> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(VeyraError::Validation(
            "sha256 must be 64 lowercase hex characters".to_owned(),
        ));
    }
    Ok(())
}

fn validate_tuple_component(name: &str, value: &str) -> Result<(), VeyraError> {
    if value.contains('|') || value.contains('\n') || value.contains('\r') {
        return Err(VeyraError::Validation(format!(
            "identity field `{name}` must not contain `|` or newlines"
        )));
    }
    Ok(())
}

fn validate_revision(value: &str) -> Result<(), VeyraError> {
    if value.len() != 40
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(VeyraError::Validation(
            "revision must be a 40-character lowercase commit SHA".to_owned(),
        ));
    }
    Ok(())
}

/// Computes the canonical artifact manifest hash.
///
/// Entries are validated, sorted by `(path, size_bytes, sha256)`, and encoded as one
/// line per artifact: `path|size_bytes|sha256\n` (UTF-8). The SHA-256 of that canonical
/// encoding is returned as lowercase hex. Duplicate artifact paths are rejected because
/// they would make the primary-artifact lookup ambiguous.
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] for an empty manifest, invalid paths/hashes, or
/// duplicate paths.
pub fn canonical_manifest_sha256(artifacts: &[ArtifactRef]) -> Result<String, VeyraError> {
    if artifacts.is_empty() {
        return Err(VeyraError::Validation(
            "artifact manifest must not be empty".to_owned(),
        ));
    }
    let mut sorted: Vec<&ArtifactRef> = artifacts.iter().collect();
    sorted.sort_by(|left, right| {
        (left.path.as_str(), left.size_bytes, left.sha256.as_str()).cmp(&(
            right.path.as_str(),
            right.size_bytes,
            right.sha256.as_str(),
        ))
    });
    let mut encoding = String::new();
    let mut previous_path: Option<&str> = None;
    for artifact in sorted {
        if artifact.path.is_empty() {
            return Err(VeyraError::Validation(
                "artifact path must not be empty".to_owned(),
            ));
        }
        validate_tuple_component("artifact_path", &artifact.path)?;
        validate_sha256(&artifact.sha256)?;
        if previous_path == Some(artifact.path.as_str()) {
            return Err(VeyraError::Validation(format!(
                "duplicate artifact path in manifest: {}",
                artifact.path
            )));
        }
        previous_path = Some(artifact.path.as_str());
        encoding.push_str(&artifact.path);
        encoding.push('|');
        encoding.push_str(&artifact.size_bytes.to_string());
        encoding.push('|');
        encoding.push_str(&artifact.sha256);
        encoding.push('\n');
    }
    Ok(hex::encode(Sha256::digest(encoding.as_bytes())))
}

/// Builds the canonical identity tuple string.
///
/// Optional fields are encoded as the empty string when absent; fields containing `|`
/// or newlines are rejected so the encoding is unambiguous.
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] when a tuple component contains a forbidden
/// separator.
#[allow(clippy::too_many_arguments)]
pub fn canonical_identity_string(
    source: ModelSourceKind,
    repo_id: Option<&str>,
    revision: Option<&str>,
    artifact_path: &str,
    artifact_sha256: &str,
    artifact_manifest_sha256: &str,
    format: ModelFormat,
    role: ModelRole,
    architecture: Option<&str>,
) -> Result<String, VeyraError> {
    for (name, value) in [
        ("repo_id", repo_id),
        ("revision", revision),
        ("artifact_path", Some(artifact_path)),
        ("architecture", architecture),
    ] {
        if let Some(value) = value {
            validate_tuple_component(name, value)?;
        }
    }
    validate_sha256(artifact_sha256)?;
    validate_sha256(artifact_manifest_sha256)?;
    Ok(format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}",
        source.as_str(),
        repo_id.unwrap_or(""),
        revision.unwrap_or(""),
        artifact_path,
        artifact_sha256,
        artifact_manifest_sha256,
        format.as_str(),
        role.as_str(),
        architecture.unwrap_or("")
    ))
}

/// Computes `ModelIdentityId` from explicit canonical identity fields.
///
/// # Errors
///
/// Returns [`VeyraError::Validation`] when any field is invalid.
#[allow(clippy::too_many_arguments)]
pub fn compute_identity_id(
    source: ModelSourceKind,
    repo_id: Option<&str>,
    revision: Option<&str>,
    artifact_path: &str,
    artifact_sha256: &str,
    artifact_manifest_sha256: &str,
    format: ModelFormat,
    role: ModelRole,
    architecture: Option<&str>,
) -> Result<ModelIdentityId, VeyraError> {
    let canonical = canonical_identity_string(
        source,
        repo_id,
        revision,
        artifact_path,
        artifact_sha256,
        artifact_manifest_sha256,
        format,
        role,
        architecture,
    )?;
    let digest = hex::encode(Sha256::digest(canonical.as_bytes()));
    ModelIdentityId::parse(format!("mid_{digest}"))
}

impl ModelIdentity {
    /// Returns the canonical identity tuple string for this identity.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when a component contains a forbidden separator
    /// or a hash field is malformed.
    pub fn canonical_tuple(&self) -> Result<String, VeyraError> {
        canonical_identity_string(
            self.source,
            self.repo_id.as_deref(),
            self.revision.as_deref(),
            &self.artifact_path,
            &self.artifact_sha256,
            &self.artifact_manifest_sha256,
            self.format,
            self.role,
            self.architecture.as_deref(),
        )
    }

    /// Computes the expected `ModelIdentityId` for this identity's fields.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when any identity field is invalid.
    pub fn compute_id(&self) -> Result<ModelIdentityId, VeyraError> {
        compute_identity_id(
            self.source,
            self.repo_id.as_deref(),
            self.revision.as_deref(),
            &self.artifact_path,
            &self.artifact_sha256,
            &self.artifact_manifest_sha256,
            self.format,
            self.role,
            self.architecture.as_deref(),
        )
    }

    /// Validates all identity invariants and that `id` matches the canonical tuple.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] describing the first violated invariant.
    pub fn validate(&self) -> Result<(), VeyraError> {
        validate_sha256(&self.artifact_sha256)?;
        validate_sha256(&self.artifact_manifest_sha256)?;
        if self.artifact_path.is_empty() {
            return Err(VeyraError::Validation(
                "artifact_path must not be empty".to_owned(),
            ));
        }
        match self.source {
            ModelSourceKind::HuggingFace => {
                let Some(repo_id) = self.repo_id.as_deref() else {
                    return Err(VeyraError::Validation(
                        "huggingface identity requires repo_id".to_owned(),
                    ));
                };
                if repo_id.is_empty() {
                    return Err(VeyraError::Validation(
                        "huggingface repo_id must not be empty".to_owned(),
                    ));
                }
                let Some(revision) = self.revision.as_deref() else {
                    return Err(VeyraError::Validation(
                        "huggingface identity requires a pinned revision".to_owned(),
                    ));
                };
                validate_revision(revision)?;
            }
            ModelSourceKind::LocalFile => {
                if self.repo_id.is_some() || self.revision.is_some() {
                    return Err(VeyraError::Validation(
                        "local_file identity must not set repo_id or revision".to_owned(),
                    ));
                }
            }
        }
        let manifest_hash = canonical_manifest_sha256(&self.artifact_manifest)?;
        if manifest_hash != self.artifact_manifest_sha256 {
            return Err(VeyraError::Validation(
                "artifact_manifest_sha256 does not match the canonical manifest".to_owned(),
            ));
        }
        let primary = self
            .artifact_manifest
            .iter()
            .find(|artifact| artifact.path == self.artifact_path);
        let Some(primary) = primary else {
            return Err(VeyraError::Validation(
                "primary artifact must be present in artifact_manifest".to_owned(),
            ));
        };
        if primary.sha256 != self.artifact_sha256
            || primary.size_bytes != self.artifact_size_bytes
            || primary.hash_source != self.hash_source
        {
            return Err(VeyraError::Validation(
                "primary artifact fields do not match the manifest entry".to_owned(),
            ));
        }
        let expected = self.compute_id()?;
        if expected != self.id {
            return Err(VeyraError::Validation(format!(
                "model identity id does not match canonical tuple (expected {expected})"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ArtifactRef, GatedState, HashSource, LicenseInfo, ModelFormat, ModelIdentity, ModelRole,
        ModelSourceKind, canonical_manifest_sha256, compute_identity_id,
    };
    use crate::ids::ModelIdentityId;
    use crate::time::Timestamp;
    use serde_json::json;

    fn sha(fill: char) -> String {
        std::iter::repeat_n(fill, 64).collect()
    }

    fn sample_identity() -> ModelIdentity {
        let primary = ArtifactRef {
            path: "model-Q4_K_M.gguf".to_owned(),
            sha256: sha('a'),
            size_bytes: 1_000,
            hash_source: HashSource::PublisherLfs,
        };
        let manifest = vec![
            primary.clone(),
            ArtifactRef {
                path: "tokenizer.json".to_owned(),
                sha256: sha('b'),
                size_bytes: 200,
                hash_source: HashSource::PublisherLfs,
            },
        ];
        let manifest_sha = canonical_manifest_sha256(&manifest).expect("manifest hash");
        let id = compute_identity_id(
            ModelSourceKind::HuggingFace,
            Some("Qwen/Qwen3-8B-GGUF"),
            Some("0123456789abcdef0123456789abcdef01234567"),
            &primary.path,
            &primary.sha256,
            &manifest_sha,
            ModelFormat::Gguf,
            ModelRole::Llm,
            Some("qwen3"),
        )
        .expect("identity id");
        ModelIdentity {
            id,
            source: ModelSourceKind::HuggingFace,
            repo_id: Some("Qwen/Qwen3-8B-GGUF".to_owned()),
            revision: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
            artifact_path: primary.path,
            artifact_sha256: primary.sha256,
            artifact_size_bytes: primary.size_bytes,
            artifact_manifest: manifest,
            artifact_manifest_sha256: manifest_sha,
            hash_source: HashSource::PublisherLfs,
            format: ModelFormat::Gguf,
            role: ModelRole::Llm,
            architecture: Some("qwen3".to_owned()),
            quantization: Some("Q4_K_M".to_owned()),
            parameter_count: Some(8_000_000_000),
            context_length: Some(32_768),
            license: Some(LicenseInfo {
                id: "apache-2.0".to_owned(),
                name: Some("Apache License 2.0".to_owned()),
                url: None,
                gated: GatedState::NotGated,
            }),
            created_at: Timestamp::from_unix_millis(1_767_225_600_000),
        }
    }

    #[test]
    fn canonical_identity_hash_is_stable_and_sensitive_to_role_and_manifest() {
        let identity = sample_identity();
        identity.validate().expect("valid identity");
        let tuple = identity.canonical_tuple().expect("tuple");
        assert_eq!(
            tuple,
            format!(
                "huggingface|Qwen/Qwen3-8B-GGUF|0123456789abcdef0123456789abcdef01234567|model-Q4_K_M.gguf|{}|{}|gguf|llm|qwen3",
                sha('a'),
                identity.artifact_manifest_sha256
            )
        );
        assert_eq!(identity.id, identity.compute_id().expect("compute id"));

        let mut stt = identity.clone();
        stt.role = ModelRole::Stt;
        stt.id = stt.compute_id().expect("stt id");
        assert_ne!(stt.id, identity.id);
        stt.validate().expect("valid stt identity");

        let mut changed_manifest = identity.clone();
        changed_manifest.artifact_manifest[1].size_bytes = 201;
        changed_manifest.artifact_manifest_sha256 =
            canonical_manifest_sha256(&changed_manifest.artifact_manifest).expect("hash");
        changed_manifest.id = changed_manifest.compute_id().expect("id");
        assert_ne!(changed_manifest.id, identity.id);
        changed_manifest.validate().expect("valid changed manifest");
    }

    #[test]
    fn manifest_hash_is_order_independent_and_rejects_duplicates() {
        let first = ArtifactRef {
            path: "b.gguf".to_owned(),
            sha256: sha('c'),
            size_bytes: 2,
            hash_source: HashSource::LocallyComputed,
        };
        let second = ArtifactRef {
            path: "a.json".to_owned(),
            sha256: sha('d'),
            size_bytes: 1,
            hash_source: HashSource::LocallyComputed,
        };
        let one = canonical_manifest_sha256(&[first.clone(), second.clone()]).expect("hash");
        let two = canonical_manifest_sha256(&[second, first.clone()]).expect("hash");
        assert_eq!(one, two);

        assert!(canonical_manifest_sha256(&[first.clone(), first]).is_err());
        assert!(canonical_manifest_sha256(&[]).is_err());
    }

    #[test]
    fn validation_rejects_tampered_identity_and_bad_sources() {
        let mut identity = sample_identity();
        identity.id = ModelIdentityId::parse(format!("mid_{}", sha('f'))).expect("id");
        assert!(identity.validate().is_err());

        let mut local = sample_identity();
        local.source = ModelSourceKind::LocalFile;
        local.repo_id = None;
        local.revision = None;
        local.id = local.compute_id().expect("local id");
        local.validate().expect("valid local identity");

        let mut missing_revision = sample_identity();
        missing_revision.revision = None;
        assert!(missing_revision.validate().is_err());

        let mut unpinned = sample_identity();
        unpinned.revision = Some("main".to_owned());
        unpinned.id = unpinned.compute_id().expect("id");
        assert!(unpinned.validate().is_err());
    }

    #[test]
    fn serialization_roundtrips_and_uses_snake_case() {
        let identity = sample_identity();
        let value = serde_json::to_value(&identity).expect("serialize");
        assert_eq!(value["role"], json!("llm"));
        assert_eq!(value["source"], json!("huggingface"));
        assert_eq!(value["format"], json!("gguf"));
        assert_eq!(value["hash_source"], json!("publisher_lfs"));
        let roundtrip: ModelIdentity = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, identity);
        roundtrip.validate().expect("roundtrip valid");
    }
}
