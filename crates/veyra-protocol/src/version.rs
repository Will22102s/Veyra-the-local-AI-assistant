//! Protocol version type and versioning rules.
//!
//! `docs/INTERFACE_CONTRACTS.md` §5.6: `protocol_version` is `MAJOR.MINOR`; the HTTP path
//! uses the major version (`/v1`). Within a major version changes are additive.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use veyra_core::error::VeyraError;

/// The current protocol version (`"1.0"`).
pub const PROTOCOL_VERSION_V1: &str = "1.0";

/// A validated protocol version of the form `MAJOR.MINOR`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProtocolVersion(String);

impl ProtocolVersion {
    /// Returns the current protocol version (`1.0`).
    #[must_use]
    pub fn v1() -> Self {
        Self(PROTOCOL_VERSION_V1.to_owned())
    }

    /// Parses and validates a `MAJOR.MINOR` protocol version.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the format is invalid.
    pub fn parse(value: impl AsRef<str>) -> Result<Self, VeyraError> {
        let value = value.as_ref();
        let Some((major, minor)) = value.split_once('.') else {
            return Err(VeyraError::Validation(
                "protocol_version must be MAJOR.MINOR".to_owned(),
            ));
        };
        let valid_part = |part: &str| {
            !part.is_empty()
                && part.len() <= 9
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && (part == "0" || !part.starts_with('0'))
        };
        if !valid_part(major) || !valid_part(minor) {
            return Err(VeyraError::Validation(
                "protocol_version parts must be canonical decimal integers".to_owned(),
            ));
        }
        Ok(Self(value.to_owned()))
    }

    /// Returns the major version number.
    #[must_use]
    pub fn major(&self) -> u32 {
        self.0
            .split_once('.')
            .and_then(|(major, _)| major.parse().ok())
            .unwrap_or(0)
    }

    /// Returns the minor version number.
    #[must_use]
    pub fn minor(&self) -> u32 {
        self.0
            .split_once('.')
            .and_then(|(_, minor)| minor.parse().ok())
            .unwrap_or(0)
    }

    /// Returns whether this version has the same major version as `other`.
    #[must_use]
    pub fn is_compatible_with(&self, other: &Self) -> bool {
        self.major() == other.major()
    }

    /// Returns the version as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProtocolVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for ProtocolVersion {
    type Err = VeyraError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

#[cfg(test)]
mod tests {
    use super::ProtocolVersion;

    #[test]
    fn parses_and_compares_versions() {
        let version = ProtocolVersion::parse("1.0").expect("valid");
        assert_eq!(version, ProtocolVersion::v1());
        assert_eq!(version.major(), 1);
        assert_eq!(version.minor(), 0);
        assert_eq!(version.to_string(), "1.0");
        assert!(version.is_compatible_with(&ProtocolVersion::parse("1.3").expect("valid")));
        assert!(!version.is_compatible_with(&ProtocolVersion::parse("2.0").expect("valid")));
        assert!(ProtocolVersion::parse("1").is_err());
        assert!(ProtocolVersion::parse("01.0").is_err());
        assert!(ProtocolVersion::parse("1.0.0").is_err());
        assert!(ProtocolVersion::parse("a.b").is_err());
    }
}
