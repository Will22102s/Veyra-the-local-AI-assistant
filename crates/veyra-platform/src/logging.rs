//! Process logging initialization scaffold (M0).
//!
//! Initializes structured `tracing` output to stderr using the `RUST_LOG` environment
//! filter (default `info`). File appenders, rotation, redaction and diagnostics bundles
//! are deferred to M7-03; this scaffold never logs message content or secrets by itself.

use thiserror::Error;
use tracing_subscriber::EnvFilter;

/// Errors returned when initializing process logging.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LoggingError {
    /// The `RUST_LOG` filter expression was invalid.
    #[error("invalid RUST_LOG filter: {0}")]
    InvalidFilter(String),
    /// A global tracing subscriber was already installed.
    #[error("logging subscriber already initialized")]
    AlreadyInitialized,
}

fn parse_filter(value: &str) -> Result<EnvFilter, LoggingError> {
    EnvFilter::try_new(value).map_err(|error| LoggingError::InvalidFilter(error.to_string()))
}

fn filter_from_env() -> Result<EnvFilter, LoggingError> {
    match std::env::var("RUST_LOG") {
        Ok(value) => parse_filter(&value),
        Err(_) => Ok(EnvFilter::new("info")),
    }
}

/// Initializes structured logging to stderr using `RUST_LOG` (default `info`).
///
/// # Errors
/// Returns [`LoggingError::InvalidFilter`] when `RUST_LOG` is set to an invalid filter
/// expression, or [`LoggingError::AlreadyInitialized`] when a global subscriber already
/// exists.
pub fn init_logging() -> Result<(), LoggingError> {
    let filter = filter_from_env()?;
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .map_err(|_| LoggingError::AlreadyInitialized)
}

#[cfg(test)]
mod tests {
    use super::{LoggingError, parse_filter};

    #[test]
    fn accepts_valid_filters() {
        assert!(parse_filter("info").is_ok());
        assert!(parse_filter("veyra_core=debug,warn").is_ok());
    }

    #[test]
    fn rejects_invalid_filters() {
        assert!(matches!(
            parse_filter("[[["),
            Err(LoggingError::InvalidFilter(_))
        ));
    }

    #[test]
    fn error_display_is_actionable() {
        let error = LoggingError::AlreadyInitialized;
        assert_eq!(error.to_string(), "logging subscriber already initialized");
    }
}
