//! Operating-system-backed secure random bytes.
//!
//! Wraps `getrandom` 0.4 and maps failures to [`PlatformError`]. There is no fallback to
//! weak randomness. Single requests are capped at [`MAX_RANDOM_BYTES`] to bound memory
//! use.

use veyra_core::error::PlatformError;

/// Maximum number of random bytes accepted in one request (1 MiB).
pub const MAX_RANDOM_BYTES: usize = 1024 * 1024;

const UNSUPPORTED_REASON: &str = "secure random is unsupported on this platform";
const UNAVAILABLE_REASON: &str = "secure random is unavailable from the operating system";

/// Source of cryptographically secure random bytes backed by the operating system.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SecureRandom;

impl SecureRandom {
    /// Creates a secure random source.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Fills `dest` with cryptographically secure random bytes.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Invalid`] when `dest.len()` exceeds
    /// [`MAX_RANDOM_BYTES`], [`PlatformError::Unsupported`] when the OS backend is
    /// unsupported, or [`PlatformError::Unavailable`] when it fails.
    pub fn fill(&self, dest: &mut [u8]) -> Result<(), PlatformError> {
        if dest.len() > MAX_RANDOM_BYTES {
            return Err(PlatformError::Invalid(format!(
                "secure random request exceeds {MAX_RANDOM_BYTES} bytes"
            )));
        }
        if dest.is_empty() {
            return Ok(());
        }
        getrandom::fill(dest).map_err(map_getrandom_error)
    }

    /// Returns `len` cryptographically secure random bytes.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Invalid`] when `len` exceeds [`MAX_RANDOM_BYTES`], or
    /// the same errors as [`Self::fill`] when the OS source fails.
    pub fn bytes(&self, len: usize) -> Result<Vec<u8>, PlatformError> {
        if len > MAX_RANDOM_BYTES {
            return Err(PlatformError::Invalid(format!(
                "secure random request exceeds {MAX_RANDOM_BYTES} bytes"
            )));
        }
        let mut buffer = vec![0_u8; len];
        self.fill(&mut buffer)?;
        Ok(buffer)
    }
}

fn map_getrandom_error(error: getrandom::Error) -> PlatformError {
    if error == getrandom::Error::UNSUPPORTED {
        PlatformError::Unsupported(UNSUPPORTED_REASON.to_owned())
    } else {
        PlatformError::Unavailable(UNAVAILABLE_REASON.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_RANDOM_BYTES, SecureRandom, map_getrandom_error};
    use veyra_core::error::PlatformError;

    #[test]
    fn returns_requested_lengths_of_non_zero_bytes() {
        let random = SecureRandom::new();
        for len in [32_usize, 64] {
            let bytes = random.bytes(len).expect("random bytes");
            assert_eq!(bytes.len(), len);
            assert!(bytes.iter().any(|byte| *byte != 0));
        }
    }

    #[test]
    fn successive_requests_differ() {
        let random = SecureRandom::new();
        let first = random.bytes(64).expect("first random");
        let second = random.bytes(64).expect("second random");
        assert_ne!(first, second);
    }

    #[test]
    fn fill_writes_into_existing_buffer() {
        let random = SecureRandom::new();
        let mut buffer = [0_u8; 32];
        random.fill(&mut buffer).expect("fill random");
        assert!(buffer.iter().any(|byte| *byte != 0));
    }

    #[test]
    fn zero_length_requests_are_allowed() {
        let random = SecureRandom;
        assert_eq!(random.bytes(0).expect("empty bytes"), Vec::<u8>::new());
        random.fill(&mut []).expect("empty fill");
    }

    #[test]
    fn oversize_requests_are_rejected_before_generation() {
        let random = SecureRandom::new();
        assert!(matches!(
            random.bytes(MAX_RANDOM_BYTES + 1),
            Err(PlatformError::Invalid(_))
        ));
        let mut buffer = vec![0_u8; MAX_RANDOM_BYTES + 1];
        assert!(matches!(
            random.fill(&mut buffer),
            Err(PlatformError::Invalid(_))
        ));
    }

    #[test]
    fn getrandom_errors_map_to_static_safe_reasons() {
        let unsupported = map_getrandom_error(getrandom::Error::UNSUPPORTED);
        assert!(matches!(unsupported, PlatformError::Unsupported(_)));
        assert_eq!(
            unsupported,
            PlatformError::Unsupported("secure random is unsupported on this platform".to_owned())
        );

        let unavailable = map_getrandom_error(getrandom::Error::UNEXPECTED);
        assert!(matches!(unavailable, PlatformError::Unavailable(_)));
        assert_eq!(
            unavailable,
            PlatformError::Unavailable(
                "secure random is unavailable from the operating system".to_owned()
            )
        );
    }
}
