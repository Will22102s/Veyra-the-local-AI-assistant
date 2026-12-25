//! Error mapping helpers for `veyra-storage`.
//!
//! `SQLite` and I/O errors are mapped to the core [`VeyraError`] taxonomy without leaking
//! SQL text, bound values, row content, file paths or secrets into messages or logs.

use rusqlite::ErrorCode;
use veyra_core::error::VeyraError;

/// Maps a `rusqlite` error to a redacted core error category.
pub(crate) fn map_sqlite(error: &rusqlite::Error, context: &'static str) -> VeyraError {
    match error {
        rusqlite::Error::QueryReturnedNoRows => VeyraError::NotFound(context.to_owned()),
        rusqlite::Error::SqliteFailure(code, _) => match code.code {
            ErrorCode::ConstraintViolation => {
                VeyraError::Conflict(format!("{context}: constraint violation"))
            }
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => {
                VeyraError::Storage(format!("{context}: database is busy"))
            }
            ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => {
                VeyraError::Storage(format!("{context}: database file is invalid"))
            }
            ErrorCode::DiskFull => {
                VeyraError::ResourceExhausted(format!("{context}: storage space exhausted"))
            }
            ErrorCode::ReadOnly => VeyraError::Storage(format!("{context}: database is read-only")),
            _ => VeyraError::Storage(format!("{context}: database operation failed")),
        },
        _ => VeyraError::Storage(format!("{context}: database operation failed")),
    }
}

/// Maps a filesystem error for backup/archive operations without leaking paths.
pub(crate) fn map_io(error: &std::io::Error, context: &'static str) -> VeyraError {
    match error.kind() {
        std::io::ErrorKind::AlreadyExists => {
            VeyraError::Conflict(format!("{context}: destination already exists"))
        }
        std::io::ErrorKind::PermissionDenied => {
            VeyraError::Storage(format!("{context}: permission denied"))
        }
        _ => VeyraError::Storage(format!("{context}: file operation failed")),
    }
}

/// Returns a generic error for unreadable or corrupt stored rows.
pub(crate) fn invalid_stored_row() -> VeyraError {
    VeyraError::Storage("stored row is invalid".to_owned())
}

/// Returns an error when serializing a known domain value fails.
pub(crate) fn json_encode_failed(context: &'static str) -> VeyraError {
    VeyraError::Internal(format!("{context}: serialization failed"))
}

/// Returns an error when a stored JSON column cannot be decoded.
pub(crate) fn json_decode_failed(context: &'static str) -> VeyraError {
    VeyraError::Storage(format!("{context}: stored JSON is invalid"))
}
