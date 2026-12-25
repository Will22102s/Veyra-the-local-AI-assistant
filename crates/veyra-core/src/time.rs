//! UTC timestamps stored as integer milliseconds and rendered as RFC 3339.
//!
//! `docs/STORAGE_DESIGN.md` §2.7 recommends integer milliseconds for sorting with
//! RFC 3339 rendering on the wire; `docs/INTERFACE_CONTRACTS.md` §1 specifies RFC 3339
//! UTC with millisecond precision (for example `2026-12-24T21:00:00.000Z`).

use std::fmt;
use std::str::FromStr;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::OffsetDateTime;
use time::format_description::BorrowedFormatItem;
use time::macros::format_description;

use crate::error::VeyraError;

/// Format used for RFC 3339 UTC timestamps with exactly three fractional digits.
const RFC3339_MILLIS: &[BorrowedFormatItem<'static>] =
    format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z");

/// Minimum representable timestamp (year 1) in milliseconds since the Unix epoch.
const MIN_TIMESTAMP_MILLIS: i64 = -62_135_596_800_000;

/// Maximum representable timestamp (year 9999) in milliseconds since the Unix epoch.
const MAX_TIMESTAMP_MILLIS: i64 = 253_402_300_799_999;

/// A UTC instant represented as milliseconds since the Unix epoch.
///
/// Serializes as an RFC 3339 UTC string with millisecond precision. Timestamps before
/// the epoch are representable as negative millisecond values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Timestamp(i64);

impl Timestamp {
    /// Creates a timestamp from milliseconds since `1970-01-01T00:00:00.000Z`.
    ///
    /// Values outside the representable RFC 3339 range (years 1 through 9999) are
    /// clamped so formatting always produces a valid RFC 3339 UTC string.
    #[must_use]
    pub const fn from_unix_millis(millis: i64) -> Self {
        if millis < MIN_TIMESTAMP_MILLIS {
            Self(MIN_TIMESTAMP_MILLIS)
        } else if millis > MAX_TIMESTAMP_MILLIS {
            Self(MAX_TIMESTAMP_MILLIS)
        } else {
            Self(millis)
        }
    }

    /// Returns milliseconds since `1970-01-01T00:00:00.000Z`.
    #[must_use]
    pub const fn unix_millis(self) -> i64 {
        self.0
    }

    /// Formats the timestamp as RFC 3339 UTC with millisecond precision.
    #[must_use]
    pub fn to_rfc3339(self) -> String {
        match OffsetDateTime::from_unix_timestamp_nanos(i128::from(self.0) * 1_000_000) {
            Ok(datetime) => datetime
                .to_offset(time::UtcOffset::UTC)
                .format(RFC3339_MILLIS)
                .unwrap_or_else(|_| self.0.to_string()),
            Err(_) => self.0.to_string(),
        }
    }

    /// Parses an RFC 3339 timestamp and normalizes it to UTC milliseconds.
    ///
    /// Sub-millisecond precision is truncated toward the Unix epoch boundary.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the input is not a valid RFC 3339 timestamp
    /// or is outside the representable millisecond range.
    pub fn parse_rfc3339(input: &str) -> Result<Self, VeyraError> {
        let datetime = OffsetDateTime::parse(input, &time::format_description::well_known::Rfc3339)
            .map_err(|error| {
                VeyraError::Validation(format!("invalid RFC 3339 timestamp: {error}"))
            })?;
        let nanos = datetime.unix_timestamp_nanos();
        let millis = nanos.div_euclid(1_000_000);
        let millis = i64::try_from(millis)
            .map_err(|_| VeyraError::Validation("timestamp out of range".to_owned()))?;
        Ok(Self(millis))
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_rfc3339())
    }
}

impl FromStr for Timestamp {
    type Err = VeyraError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse_rfc3339(input)
    }
}

impl Serialize for Timestamp {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_rfc3339())
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::parse_rfc3339(&value).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::Timestamp;
    use serde_json::json;

    #[test]
    fn formats_with_millisecond_precision_utc() {
        let timestamp = Timestamp::from_unix_millis(1_767_225_600_000);
        assert_eq!(timestamp.to_rfc3339(), "2026-01-01T00:00:00.000Z");
        let rendered = serde_json::to_value(timestamp).expect("serialize");
        assert_eq!(rendered, json!("2026-01-01T00:00:00.000Z"));
    }

    #[test]
    fn parses_offsets_and_normalizes_to_utc() {
        let parsed = Timestamp::parse_rfc3339("2026-12-24T22:00:00.123+01:00").expect("parse");
        assert_eq!(parsed.to_rfc3339(), "2026-12-24T21:00:00.123Z");
        let roundtrip: Timestamp =
            serde_json::from_value(json!("2026-12-24T21:00:00.123Z")).expect("deserialize");
        assert_eq!(roundtrip, parsed);
    }

    #[test]
    fn rejects_invalid_timestamps() {
        assert!(Timestamp::parse_rfc3339("not a timestamp").is_err());
        assert!(serde_json::from_value::<Timestamp>(json!(123)).is_err());
    }
}
