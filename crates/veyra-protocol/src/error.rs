//! Stable wire error codes, API error envelopes and HTTP status mapping.
//!
//! `docs/INTERFACE_CONTRACTS.md` §5.4 lists the base codes plus additive
//! model-selection/installation codes. Core [`VeyraError`] keeps the 16-category
//! taxonomy from `docs/ARCHITECTURE.md` §8; this module is the single source of truth
//! for wire codes and HTTP status mapping. Additive codes are constructed explicitly at
//! the boundary (for example `ErrorCode::IntegrityMismatch`), and [`ApiError`] never
//! copies raw [`VeyraError`] payload strings onto the wire.

use serde::{Deserialize, Serialize};

use veyra_core::error::VeyraError;

/// Stable `snake_case` error codes for protocol v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Request/input validation failed (HTTP 422; `INTERFACE_CONTRACTS` §5.4).
    ValidationFailed,
    /// Authentication is missing or invalid (HTTP 401).
    Unauthenticated,
    /// Authenticated actor is not permitted (HTTP 403).
    PermissionDenied,
    /// Resource was not found (HTTP 404).
    NotFound,
    /// State conflict or idempotency conflict (HTTP 409).
    Conflict,
    /// Model identity/installation was not found (HTTP 404).
    ModelNotFound,
    /// Model is incompatible with the runtime/role/host (HTTP 422).
    ModelIncompatible,
    /// Inference runtime is unavailable (HTTP 503).
    RuntimeUnavailable,
    /// Bounded resource exhausted (HTTP 429; `INTERFACE_CONTRACTS` §5.4).
    ResourceExhausted,
    /// Turn was cancelled (HTTP 409).
    TurnCancelled,
    /// Operation timed out (HTTP 503; `INTERFACE_CONTRACTS` §5.4).
    Timeout,
    /// Storage/persistence failure (HTTP 500).
    StorageError,
    /// Transport/network failure (HTTP 503; `INTERFACE_CONTRACTS` §5.4).
    TransportError,
    /// Protocol/frame error (HTTP 422; `INTERFACE_CONTRACTS` §5.4).
    ProtocolError,
    /// Capability/operation not supported (HTTP 501).
    Unsupported,
    /// Rate limit exceeded (HTTP 429).
    RateLimited,
    /// Unexpected internal error (HTTP 500).
    InternalError,
    /// No compatible candidates found.
    NoCompatibleCandidates,
    /// Recommendation is unavailable.
    RecommendationUnavailable,
    /// Model format is not allowlisted.
    UnsupportedFormat,
    /// Model architecture is unsupported.
    UnsupportedArchitecture,
    /// Model is incompatible with the runtime.
    RuntimeIncompatible,
    /// License must be accepted before installation.
    LicenseNotAccepted,
    /// License policy blocks the model.
    LicensePolicyBlocked,
    /// Gated repository requires a Hugging Face token.
    GatedRepoRequiresToken,
    /// Pinned revision was not found.
    RevisionNotFound,
    /// Model metadata was invalid.
    MetadataInvalid,
    /// Insufficient disk space.
    InsufficientDisk,
    /// Insufficient memory.
    InsufficientMemory,
    /// Network is unavailable.
    NetworkUnavailable,
    /// Download was cancelled.
    DownloadCancelled,
    /// Download failed and may be retried.
    DownloadFailedRetryable,
    /// Resume is not supported.
    ResumeNotSupported,
    /// Artifact integrity/size/hash mismatch.
    IntegrityMismatch,
    /// Runtime failed to load the model.
    RuntimeLoadFailed,
    /// Voice model is missing or corrupt.
    VoiceModelMissing,
    /// Selection estimate/plan is stale.
    SelectionStale,
    /// Storage path is invalid.
    StoragePathInvalid,
    /// Local-admin authentication is required.
    LocalAdminRequired,
    /// Permission decision/cancel came from a non-origin device.
    OriginDeviceMismatch,
    /// Hash source is unavailable.
    HashSourceUnavailable,
    /// Pairing failed (generic failure; additive wire code; D-06 pairing behavior is not
    /// implemented and ADR-0010 remains Proposed).
    PairingFailed,
    /// Pairing is unavailable (additive wire code; D-06 pairing behavior is not implemented
    /// and ADR-0010 remains Proposed).
    PairingUnavailable,
}

impl ErrorCode {
    /// Returns the stable `snake_case` wire code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ValidationFailed => "validation_failed",
            Self::Unauthenticated => "unauthenticated",
            Self::PermissionDenied => "permission_denied",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::ModelNotFound => "model_not_found",
            Self::ModelIncompatible => "model_incompatible",
            Self::RuntimeUnavailable => "runtime_unavailable",
            Self::ResourceExhausted => "resource_exhausted",
            Self::TurnCancelled => "turn_cancelled",
            Self::Timeout => "timeout",
            Self::StorageError => "storage_error",
            Self::TransportError => "transport_error",
            Self::ProtocolError => "protocol_error",
            Self::Unsupported => "unsupported",
            Self::RateLimited => "rate_limited",
            Self::InternalError => "internal_error",
            Self::NoCompatibleCandidates => "no_compatible_candidates",
            Self::RecommendationUnavailable => "recommendation_unavailable",
            Self::UnsupportedFormat => "unsupported_format",
            Self::UnsupportedArchitecture => "unsupported_architecture",
            Self::RuntimeIncompatible => "runtime_incompatible",
            Self::LicenseNotAccepted => "license_not_accepted",
            Self::LicensePolicyBlocked => "license_policy_blocked",
            Self::GatedRepoRequiresToken => "gated_repo_requires_token",
            Self::RevisionNotFound => "revision_not_found",
            Self::MetadataInvalid => "metadata_invalid",
            Self::InsufficientDisk => "insufficient_disk",
            Self::InsufficientMemory => "insufficient_memory",
            Self::NetworkUnavailable => "network_unavailable",
            Self::DownloadCancelled => "download_cancelled",
            Self::DownloadFailedRetryable => "download_failed_retryable",
            Self::ResumeNotSupported => "resume_not_supported",
            Self::IntegrityMismatch => "integrity_mismatch",
            Self::RuntimeLoadFailed => "runtime_load_failed",
            Self::VoiceModelMissing => "voice_model_missing",
            Self::SelectionStale => "selection_stale",
            Self::StoragePathInvalid => "storage_path_invalid",
            Self::LocalAdminRequired => "local_admin_required",
            Self::OriginDeviceMismatch => "origin_device_mismatch",
            Self::HashSourceUnavailable => "hash_source_unavailable",
            Self::PairingFailed => "pairing_failed",
            Self::PairingUnavailable => "pairing_unavailable",
        }
    }

    /// Parses a stable wire code.
    #[must_use]
    pub fn from_wire_code(code: &str) -> Option<Self> {
        let all = [
            Self::ValidationFailed,
            Self::Unauthenticated,
            Self::PermissionDenied,
            Self::NotFound,
            Self::Conflict,
            Self::ModelNotFound,
            Self::ModelIncompatible,
            Self::RuntimeUnavailable,
            Self::ResourceExhausted,
            Self::TurnCancelled,
            Self::Timeout,
            Self::StorageError,
            Self::TransportError,
            Self::ProtocolError,
            Self::Unsupported,
            Self::RateLimited,
            Self::InternalError,
            Self::NoCompatibleCandidates,
            Self::RecommendationUnavailable,
            Self::UnsupportedFormat,
            Self::UnsupportedArchitecture,
            Self::RuntimeIncompatible,
            Self::LicenseNotAccepted,
            Self::LicensePolicyBlocked,
            Self::GatedRepoRequiresToken,
            Self::RevisionNotFound,
            Self::MetadataInvalid,
            Self::InsufficientDisk,
            Self::InsufficientMemory,
            Self::NetworkUnavailable,
            Self::DownloadCancelled,
            Self::DownloadFailedRetryable,
            Self::ResumeNotSupported,
            Self::IntegrityMismatch,
            Self::RuntimeLoadFailed,
            Self::VoiceModelMissing,
            Self::SelectionStale,
            Self::StoragePathInvalid,
            Self::LocalAdminRequired,
            Self::OriginDeviceMismatch,
            Self::HashSourceUnavailable,
            Self::PairingFailed,
            Self::PairingUnavailable,
        ];
        all.into_iter().find(|candidate| candidate.as_str() == code)
    }

    /// Returns the HTTP status code for this error (`INTERFACE_CONTRACTS` §5.4).
    #[must_use]
    pub const fn http_status(self) -> u16 {
        match self {
            Self::ValidationFailed
            | Self::ModelIncompatible
            | Self::ProtocolError
            | Self::UnsupportedFormat
            | Self::UnsupportedArchitecture
            | Self::RuntimeIncompatible
            | Self::LicenseNotAccepted
            | Self::LicensePolicyBlocked
            | Self::GatedRepoRequiresToken
            | Self::RevisionNotFound
            | Self::MetadataInvalid
            | Self::IntegrityMismatch
            | Self::StoragePathInvalid
            | Self::SelectionStale
            | Self::HashSourceUnavailable
            | Self::NoCompatibleCandidates
            | Self::RecommendationUnavailable => 422,
            Self::Unauthenticated => 401,
            Self::PermissionDenied
            | Self::LocalAdminRequired
            | Self::OriginDeviceMismatch
            | Self::PairingFailed
            | Self::PairingUnavailable => 403,
            Self::NotFound | Self::ModelNotFound => 404,
            Self::Conflict
            | Self::TurnCancelled
            | Self::DownloadCancelled
            | Self::InsufficientDisk
            | Self::VoiceModelMissing
            | Self::ResumeNotSupported
            | Self::DownloadFailedRetryable => 409,
            Self::RateLimited | Self::ResourceExhausted => 429,
            Self::RuntimeUnavailable
            | Self::InsufficientMemory
            | Self::RuntimeLoadFailed
            | Self::Timeout
            | Self::NetworkUnavailable
            | Self::TransportError => 503,
            Self::Unsupported => 501,
            Self::StorageError | Self::InternalError => 500,
        }
    }

    /// Returns whether retrying the same operation could succeed.
    #[must_use]
    pub const fn retryable(self) -> bool {
        matches!(
            self,
            Self::RuntimeUnavailable
                | Self::ResourceExhausted
                | Self::Timeout
                | Self::TransportError
                | Self::RateLimited
                | Self::NetworkUnavailable
                | Self::DownloadFailedRetryable
                | Self::RuntimeLoadFailed
        )
    }

    /// Returns a fixed, safe default message for this code.
    ///
    /// Wire messages must never include prompts, secrets, raw paths or model content.
    #[must_use]
    pub const fn default_message(self) -> &'static str {
        match self {
            Self::ValidationFailed => "The request was invalid.",
            Self::Unauthenticated => "Authentication is required.",
            Self::PermissionDenied => "The request is not permitted.",
            Self::NotFound => "The requested resource was not found.",
            Self::Conflict => "The request conflicts with current state.",
            Self::ModelNotFound => "The requested model was not found.",
            Self::ModelIncompatible => "The model is not compatible with this host or runtime.",
            Self::RuntimeUnavailable => "The inference runtime is unavailable.",
            Self::ResourceExhausted => "A bounded resource is exhausted.",
            Self::TurnCancelled => "The turn was cancelled.",
            Self::Timeout => "The operation timed out.",
            Self::StorageError => "Storage failed.",
            Self::TransportError => "A transport error occurred.",
            Self::ProtocolError => "A protocol error occurred.",
            Self::Unsupported => "The requested capability is not supported.",
            Self::RateLimited => "Too many requests.",
            Self::InternalError => "An internal error occurred.",
            Self::NoCompatibleCandidates => "No compatible models were found.",
            Self::RecommendationUnavailable => "Recommendations are unavailable.",
            Self::UnsupportedFormat => "The model format is not supported.",
            Self::UnsupportedArchitecture => "The model architecture is not supported.",
            Self::RuntimeIncompatible => "The model is incompatible with the runtime.",
            Self::LicenseNotAccepted => "The model license must be accepted.",
            Self::LicensePolicyBlocked => "The model license is blocked by policy.",
            Self::GatedRepoRequiresToken => "A Hugging Face token is required for this repository.",
            Self::RevisionNotFound => "The pinned revision was not found.",
            Self::MetadataInvalid => "The model metadata is invalid.",
            Self::InsufficientDisk => "There is not enough disk space.",
            Self::InsufficientMemory => "There is not enough memory.",
            Self::NetworkUnavailable => "The network is unavailable.",
            Self::DownloadCancelled => "The download was cancelled.",
            Self::DownloadFailedRetryable => "The download failed and may be retried.",
            Self::ResumeNotSupported => "Resuming is not supported.",
            Self::IntegrityMismatch => "The artifact failed integrity verification.",
            Self::RuntimeLoadFailed => "The runtime failed to load the model.",
            Self::VoiceModelMissing => "The voice model is missing or corrupt.",
            Self::SelectionStale => "The selection estimate is stale.",
            Self::StoragePathInvalid => "The storage path is invalid.",
            Self::LocalAdminRequired => "Local administrator authentication is required.",
            Self::OriginDeviceMismatch => "Only the originating device may perform this action.",
            Self::HashSourceUnavailable => "The hash source is unavailable.",
            Self::PairingFailed => "Pairing failed.",
            Self::PairingUnavailable => "Pairing is unavailable.",
        }
    }
}

impl From<&VeyraError> for ErrorCode {
    fn from(error: &VeyraError) -> Self {
        match error {
            VeyraError::Validation(_) => Self::ValidationFailed,
            VeyraError::NotFound(_) => Self::NotFound,
            VeyraError::Conflict(_) => Self::Conflict,
            VeyraError::PermissionDenied(_) => Self::PermissionDenied,
            VeyraError::Unauthenticated(_) => Self::Unauthenticated,
            VeyraError::RuntimeUnavailable(_) => Self::RuntimeUnavailable,
            VeyraError::ModelIncompatible(_) => Self::ModelIncompatible,
            VeyraError::ModelNotFound(_) => Self::ModelNotFound,
            VeyraError::ResourceExhausted(_) => Self::ResourceExhausted,
            VeyraError::Cancelled(_) => Self::TurnCancelled,
            VeyraError::Timeout(_) => Self::Timeout,
            VeyraError::Storage(_) => Self::StorageError,
            VeyraError::Transport(_) => Self::TransportError,
            VeyraError::Protocol(_) => Self::ProtocolError,
            VeyraError::Unsupported(_) => Self::Unsupported,
            _ => Self::InternalError,
        }
    }
}

/// Wire error payload (`INTERFACE_CONTRACTS` §5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    /// Stable error code.
    pub code: ErrorCode,
    /// Safe, human-readable message.
    pub message: String,
    /// Whether retrying the same operation could succeed.
    pub retryable: bool,
    /// Optional identifier-only structured details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl ApiError {
    /// Creates an API error with the code's default safe message and retryability.
    #[must_use]
    pub fn new(code: ErrorCode) -> Self {
        Self {
            code,
            message: code.default_message().to_owned(),
            retryable: code.retryable(),
            details: None,
        }
    }

    /// Creates an API error with an explicit safe message.
    ///
    /// The message must not contain secrets, prompts, raw paths or model content.
    #[must_use]
    pub fn with_message(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            retryable: code.retryable(),
            details: None,
        }
    }

    /// Attaches identifier-only details.
    #[must_use]
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    /// Maps a core [`VeyraError`] to a safe wire error without copying its payload.
    #[must_use]
    pub fn from_veyra_error(error: &VeyraError) -> Self {
        let code = ErrorCode::from(error);
        Self {
            code,
            message: code.default_message().to_owned(),
            retryable: error.retryable(),
            details: None,
        }
    }

    /// Returns the HTTP status for this error.
    #[must_use]
    pub const fn http_status(&self) -> u16 {
        self.code.http_status()
    }

    /// Wraps this error in the standard `{"error": ...}` envelope.
    #[must_use]
    pub fn into_envelope(self) -> ErrorEnvelope {
        ErrorEnvelope { error: self }
    }
}

/// Standard error response envelope (`{"error": {...}}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorEnvelope {
    /// Error payload.
    pub error: ApiError,
}

impl ErrorEnvelope {
    /// Creates an error envelope.
    #[must_use]
    pub fn new(error: ApiError) -> Self {
        Self { error }
    }

    /// Returns the HTTP status for the wrapped error.
    #[must_use]
    pub const fn http_status(&self) -> u16 {
        self.error.code.http_status()
    }
}

#[cfg(test)]
mod tests {
    use super::{ApiError, ErrorCode, ErrorEnvelope};
    use serde_json::json;
    use veyra_core::error::VeyraError;

    #[test]
    fn wire_codes_are_unique_snake_case_and_roundtrip() {
        let codes = [
            ErrorCode::ValidationFailed,
            ErrorCode::Unauthenticated,
            ErrorCode::PermissionDenied,
            ErrorCode::NotFound,
            ErrorCode::Conflict,
            ErrorCode::ModelNotFound,
            ErrorCode::ModelIncompatible,
            ErrorCode::RuntimeUnavailable,
            ErrorCode::ResourceExhausted,
            ErrorCode::TurnCancelled,
            ErrorCode::Timeout,
            ErrorCode::StorageError,
            ErrorCode::TransportError,
            ErrorCode::ProtocolError,
            ErrorCode::Unsupported,
            ErrorCode::RateLimited,
            ErrorCode::InternalError,
            ErrorCode::NoCompatibleCandidates,
            ErrorCode::RecommendationUnavailable,
            ErrorCode::UnsupportedFormat,
            ErrorCode::UnsupportedArchitecture,
            ErrorCode::RuntimeIncompatible,
            ErrorCode::LicenseNotAccepted,
            ErrorCode::LicensePolicyBlocked,
            ErrorCode::GatedRepoRequiresToken,
            ErrorCode::RevisionNotFound,
            ErrorCode::MetadataInvalid,
            ErrorCode::InsufficientDisk,
            ErrorCode::InsufficientMemory,
            ErrorCode::NetworkUnavailable,
            ErrorCode::DownloadCancelled,
            ErrorCode::DownloadFailedRetryable,
            ErrorCode::ResumeNotSupported,
            ErrorCode::IntegrityMismatch,
            ErrorCode::RuntimeLoadFailed,
            ErrorCode::VoiceModelMissing,
            ErrorCode::SelectionStale,
            ErrorCode::StoragePathInvalid,
            ErrorCode::LocalAdminRequired,
            ErrorCode::OriginDeviceMismatch,
            ErrorCode::HashSourceUnavailable,
            ErrorCode::PairingFailed,
            ErrorCode::PairingUnavailable,
        ];
        let mut seen = std::collections::BTreeSet::new();
        for code in codes {
            let wire = code.as_str();
            assert!(seen.insert(wire), "duplicate wire code {wire}");
            assert!(wire.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'));
            assert_eq!(ErrorCode::from_wire_code(wire), Some(code));
            assert_ne!(code.default_message(), "");
            assert!(code.http_status() >= 400);
        }
        assert_eq!(seen.len(), 43);
        assert_eq!(ErrorCode::from_wire_code("not_a_code"), None);
    }

    #[test]
    fn veyra_errors_map_without_leaking_payload() {
        let error = VeyraError::Validation("secret-token-canary".to_owned());
        let api = ApiError::from_veyra_error(&error);
        assert_eq!(api.code, ErrorCode::ValidationFailed);
        assert_eq!(api.message, "The request was invalid.");
        assert!(!api.retryable);
        assert_eq!(api.http_status(), 422);
        let json = serde_json::to_string(&api.into_envelope()).expect("serialize");
        assert!(!json.contains("secret-token-canary"));
        assert!(json.contains("\"code\":\"validation_failed\""));

        assert_eq!(
            ErrorCode::from(&VeyraError::Cancelled("x".to_owned())),
            ErrorCode::TurnCancelled
        );
        assert_eq!(
            ErrorCode::from(&VeyraError::Transport("x".to_owned())),
            ErrorCode::TransportError
        );
        assert!(ApiError::from_veyra_error(&VeyraError::Timeout("x".to_owned())).retryable);
    }

    #[test]
    fn http_status_and_retryability_match_contract_docs() {
        for (code, status) in [
            (ErrorCode::ValidationFailed, 422),
            (ErrorCode::ResourceExhausted, 429),
            (ErrorCode::Timeout, 503),
            (ErrorCode::TransportError, 503),
            (ErrorCode::ProtocolError, 422),
            (ErrorCode::VoiceModelMissing, 409),
        ] {
            assert_eq!(code.http_status(), status, "status for {}", code.as_str());
        }
        assert!(!ErrorCode::VoiceModelMissing.retryable());
        assert_eq!(
            ErrorCode::VoiceModelMissing.default_message(),
            "The voice model is missing or corrupt."
        );
    }

    #[test]
    fn error_envelope_matches_contract_shape() {
        let envelope = ErrorEnvelope::new(
            ApiError::with_message(ErrorCode::PermissionDenied, "The user denied access.")
                .with_details(json!({ "request_id": "req_00000000-0000-7000-8000-000000000001" })),
        );
        let value = serde_json::to_value(&envelope).expect("serialize");
        assert_eq!(value["error"]["code"], json!("permission_denied"));
        assert_eq!(value["error"]["retryable"], json!(false));
        assert_eq!(envelope.http_status(), 403);
        let roundtrip: ErrorEnvelope = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, envelope);
    }
}
