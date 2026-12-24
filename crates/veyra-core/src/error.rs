//! High-level error taxonomy for Veyra operations.
//!
//! This is the M0 skeleton of the `VeyraError` taxonomy described in
//! `docs/ARCHITECTURE.md` §8. The variants follow that taxonomy; payloads, structured
//! details, protocol DTO mapping and any additional protocol-specific codes are
//! completed in M1-01 and M1-03. Wire codes are stable identifiers from
//! `docs/INTERFACE_CONTRACTS.md` §5.4.
//!
//! Payload contract: the `String` payload is context for developers and tests only. It
//! must contain identifiers, stable codes or static reasons — never prompts, message
//! bodies, model content, secrets, tokens or user-data paths. Wire responses map to a
//! fixed safe message plus structured `details` identifiers in M1-03
//! (`docs/INTERFACE_CONTRACTS.md` §5.4); logging must respect the redaction rules in
//! `docs/RUST_WORKSPACE_DESIGN.md` §7.

use thiserror::Error;

/// Stable error categories shared by Veyra libraries and boundaries.
///
/// Each variant maps to a stable protocol wire code via [`VeyraError::code`] and
/// declares whether the same operation may be retried via [`VeyraError::retryable`].
/// Callers must not inspect error message text to make control-flow decisions.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum VeyraError {
    /// Input, configuration or domain validation failed.
    #[error("validation failed: {0}")]
    Validation(String),
    /// A requested resource does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The operation conflicts with current state (including idempotency conflicts).
    #[error("conflict: {0}")]
    Conflict(String),
    /// The actor is authenticated but not permitted to perform the operation.
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    /// The actor could not be authenticated.
    #[error("unauthenticated: {0}")]
    Unauthenticated(String),
    /// The inference runtime is unavailable or unhealthy.
    #[error("runtime unavailable: {0}")]
    RuntimeUnavailable(String),
    /// A model is incompatible with the requested runtime, role or host.
    #[error("model incompatible: {0}")]
    ModelIncompatible(String),
    /// A referenced model identity or installation was not found.
    #[error("model not found: {0}")]
    ModelNotFound(String),
    /// A bounded resource (memory, disk, queue or rate limit) is exhausted.
    #[error("resource exhausted: {0}")]
    ResourceExhausted(String),
    /// The operation was cancelled by the caller or user.
    #[error("cancelled: {0}")]
    Cancelled(String),
    /// The operation exceeded its deadline.
    #[error("timed out: {0}")]
    Timeout(String),
    /// Storage or persistence failed.
    #[error("storage error: {0}")]
    Storage(String),
    /// Transport or network communication failed.
    #[error("transport error: {0}")]
    Transport(String),
    /// A wire protocol message or version was invalid.
    #[error("protocol error: {0}")]
    Protocol(String),
    /// The requested capability or operation is not supported.
    #[error("unsupported: {0}")]
    Unsupported(String),
    /// An unexpected internal error occurred.
    #[error("internal error: {0}")]
    Internal(String),
}

impl VeyraError {
    /// Returns the stable protocol wire code associated with this error category.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "validation_failed",
            Self::NotFound(_) => "not_found",
            Self::Conflict(_) => "conflict",
            Self::PermissionDenied(_) => "permission_denied",
            Self::Unauthenticated(_) => "unauthenticated",
            Self::RuntimeUnavailable(_) => "runtime_unavailable",
            Self::ModelIncompatible(_) => "model_incompatible",
            Self::ModelNotFound(_) => "model_not_found",
            Self::ResourceExhausted(_) => "resource_exhausted",
            Self::Cancelled(_) => "turn_cancelled",
            Self::Timeout(_) => "timeout",
            Self::Storage(_) => "storage_error",
            Self::Transport(_) => "transport_error",
            Self::Protocol(_) => "protocol_error",
            Self::Unsupported(_) => "unsupported",
            Self::Internal(_) => "internal_error",
        }
    }

    /// Returns whether retrying the same operation could succeed.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        matches!(
            self,
            Self::RuntimeUnavailable(_)
                | Self::ResourceExhausted(_)
                | Self::Timeout(_)
                | Self::Transport(_)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::VeyraError;
    use std::collections::BTreeSet;

    fn all_variants() -> Vec<VeyraError> {
        vec![
            VeyraError::Validation("bad input".to_owned()),
            VeyraError::NotFound("missing".to_owned()),
            VeyraError::Conflict("already exists".to_owned()),
            VeyraError::PermissionDenied("denied".to_owned()),
            VeyraError::Unauthenticated("no session".to_owned()),
            VeyraError::RuntimeUnavailable("not loaded".to_owned()),
            VeyraError::ModelIncompatible("too large".to_owned()),
            VeyraError::ModelNotFound("no model".to_owned()),
            VeyraError::ResourceExhausted("out of memory".to_owned()),
            VeyraError::Cancelled("user cancelled".to_owned()),
            VeyraError::Timeout("deadline".to_owned()),
            VeyraError::Storage("disk".to_owned()),
            VeyraError::Transport("connection".to_owned()),
            VeyraError::Protocol("bad frame".to_owned()),
            VeyraError::Unsupported("not implemented".to_owned()),
            VeyraError::Internal("unexpected".to_owned()),
        ]
    }

    #[test]
    fn wire_codes_are_unique_and_stable() {
        let mut seen = BTreeSet::new();
        for error in all_variants() {
            let code = error.code();
            assert!(seen.insert(code), "duplicate wire code: {code}");
            assert!(
                code.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'),
                "wire code must be snake_case: {code}"
            );
        }
        assert_eq!(seen.len(), 16);
    }

    #[test]
    fn retryable_policy_is_explicit() {
        let retryable: Vec<&str> = all_variants()
            .iter()
            .filter(|error| error.retryable())
            .map(VeyraError::code)
            .collect();
        assert_eq!(
            retryable,
            vec![
                "runtime_unavailable",
                "resource_exhausted",
                "timeout",
                "transport_error"
            ]
        );
    }

    #[test]
    fn display_includes_context_without_claiming_structure() {
        let error = VeyraError::Validation("missing field".to_owned());
        assert_eq!(error.to_string(), "validation failed: missing field");
        assert_eq!(error.code(), "validation_failed");
        assert!(!error.retryable());
    }
}
