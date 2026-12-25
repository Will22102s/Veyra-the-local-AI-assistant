//! Canonical identifiers from `docs/INTERFACE_CONTRACTS.md` §1.
//!
//! IDs are validated newtypes: construction and deserialization reject malformed values
//! so untrusted wire input cannot introduce invalid identifiers into domain state.

use std::fmt;
use std::str::FromStr;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

use crate::error::VeyraError;
use crate::ports::IdGenerator;

const HOST_PREFIX: &str = "host_";
const DEVICE_PREFIX: &str = "dev_";
const MODEL_IDENTITY_PREFIX: &str = "mid_";
const INSTALLATION_PREFIX: &str = "inst_";
const PROFILE_PREFIX: &str = "prof_";
const PROFILE_SNAPSHOT_PREFIX: &str = "hws_";
const MEMORY_PREFIX: &str = "mem_";
const GRANT_PREFIX: &str = "grt_";
const SELECTION_SESSION_PREFIX: &str = "sel_";
const DOWNLOAD_JOB_PREFIX: &str = "dl_";
const REQUEST_PREFIX: &str = "req_";
const ATTACHMENT_PREFIX: &str = "att_";
const MODEL_HANDLE_PREFIX: &str = "mh_";
const EVENT_PREFIX: &str = "evt_";
const CONFIRMATION_PREFIX: &str = "conf_";

fn is_lower_hex(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn validate_prefixed_hex(value: &str, prefix: &str, hex_len: usize) -> Result<(), VeyraError> {
    let Some(rest) = value.strip_prefix(prefix) else {
        return Err(VeyraError::Validation(format!(
            "identifier must start with `{prefix}`"
        )));
    };
    if rest.len() != hex_len || !is_lower_hex(rest) {
        return Err(VeyraError::Validation(format!(
            "identifier must contain {hex_len} lowercase hex characters after `{prefix}`"
        )));
    }
    Ok(())
}

fn validate_uuid_v7(value: &str) -> Result<(), VeyraError> {
    let parsed =
        Uuid::parse_str(value).map_err(|_| VeyraError::Validation("invalid UUID".to_owned()))?;
    if parsed.get_version_num() != 7 {
        return Err(VeyraError::Validation(
            "identifier must be a `UUIDv7`".to_owned(),
        ));
    }
    if parsed.to_string() != value {
        return Err(VeyraError::Validation(
            "UUID must use canonical hyphenated lowercase form".to_owned(),
        ));
    }
    Ok(())
}

fn validate_prefixed_uuid_v7(value: &str, prefix: &str) -> Result<(), VeyraError> {
    let Some(rest) = value.strip_prefix(prefix) else {
        return Err(VeyraError::Validation(format!(
            "identifier must start with `{prefix}`"
        )));
    };
    validate_uuid_v7(rest)
}

macro_rules! prefixed_hex_id {
    ($(#[$meta:meta])* $name:ident, $prefix:expr, $hex_len:expr) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Validates and wraps an identifier string.
            ///
            /// # Errors
            ///
            /// Returns [`VeyraError::Validation`] when the format is invalid.
            pub fn parse(value: impl AsRef<str>) -> Result<Self, VeyraError> {
                let value = value.as_ref();
                validate_prefixed_hex(value, $prefix, $hex_len)?;
                Ok(Self(value.to_owned()))
            }

            /// Returns the identifier as a string slice.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = VeyraError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::parse(value)
            }
        }

        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.serialize_str(&self.0)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let value = String::deserialize(deserializer)?;
                Self::parse(value).map_err(D::Error::custom)
            }
        }
    };
}

macro_rules! plain_uuid_v7_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Creates a new host-generated `UUIDv7` identifier using `generator`.
            #[must_use]
            pub fn new_v7(generator: &dyn IdGenerator) -> Self {
                Self(generator.next_uuid_v7())
            }

            /// Validates and wraps an existing `UUIDv7` string.
            ///
            /// # Errors
            ///
            /// Returns [`VeyraError::Validation`] when the value is not a canonical
            /// hyphenated lowercase `UUIDv7`.
            pub fn parse(value: impl AsRef<str>) -> Result<Self, VeyraError> {
                let value = value.as_ref();
                validate_uuid_v7(value)?;
                Ok(Self(value.to_owned()))
            }

            /// Returns the identifier as a string slice.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = VeyraError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::parse(value)
            }
        }

        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.serialize_str(&self.0)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let value = String::deserialize(deserializer)?;
                Self::parse(value).map_err(D::Error::custom)
            }
        }
    };
}

macro_rules! prefixed_uuid_v7_id {
    ($(#[$meta:meta])* $name:ident, $prefix:expr) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Creates a new prefixed `UUIDv7` identifier using `generator`.
            #[must_use]
            pub fn new_v7(generator: &dyn IdGenerator) -> Self {
                Self(format!("{}{}", $prefix, generator.next_uuid_v7()))
            }

            /// Validates and wraps an existing prefixed `UUIDv7` string.
            ///
            /// # Errors
            ///
            /// Returns [`VeyraError::Validation`] when the prefix or `UUIDv7` is invalid.
            pub fn parse(value: impl AsRef<str>) -> Result<Self, VeyraError> {
                let value = value.as_ref();
                validate_prefixed_uuid_v7(value, $prefix)?;
                Ok(Self(value.to_owned()))
            }

            /// Returns the identifier as a string slice.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = VeyraError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::parse(value)
            }
        }

        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.serialize_str(&self.0)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let value = String::deserialize(deserializer)?;
                Self::parse(value).map_err(D::Error::custom)
            }
        }
    };
}

prefixed_hex_id!(
    /// Stable host identifier (`host_` + 32 lowercase hex characters), derived from the
    /// host public key fingerprint.
    HostId,
    HOST_PREFIX,
    32
);
prefixed_hex_id!(
    /// Paired device identifier (`dev_` + 32 lowercase hex characters), bound to the
    /// device public key.
    DeviceId,
    DEVICE_PREFIX,
    32
);
prefixed_hex_id!(
    /// Immutable model identity identifier (`mid_` + 64 lowercase hex characters),
    /// computed from the canonical model identity tuple.
    ModelIdentityId,
    MODEL_IDENTITY_PREFIX,
    64
);

plain_uuid_v7_id!(
    /// Host-generated conversation identifier (`UUIDv7` string).
    ConversationId
);
plain_uuid_v7_id!(
    /// Host-generated turn identifier (`UUIDv7` string).
    TurnId
);
plain_uuid_v7_id!(
    /// Host-generated message identifier (`UUIDv7` string).
    MessageId
);

prefixed_uuid_v7_id!(
    /// Local model installation record identifier (`inst_` + `UUIDv7`).
    InstallationId,
    INSTALLATION_PREFIX
);
prefixed_uuid_v7_id!(
    /// Assistant profile record identifier (`prof_` + `UUIDv7`).
    ProfileId,
    PROFILE_PREFIX
);
prefixed_uuid_v7_id!(
    /// Persisted hardware-profile snapshot identifier (`hws_` + `UUIDv7`).
    ProfileSnapshotId,
    PROFILE_SNAPSHOT_PREFIX
);
prefixed_uuid_v7_id!(
    /// Long-term memory item identifier (`mem_` + `UUIDv7`).
    MemoryId,
    MEMORY_PREFIX
);
prefixed_uuid_v7_id!(
    /// Permission grant identifier (`grt_` + `UUIDv7`).
    GrantId,
    GRANT_PREFIX
);
prefixed_uuid_v7_id!(
    /// Model selection/onboarding session identifier (`sel_` + `UUIDv7`).
    SelectionSessionId,
    SELECTION_SESSION_PREFIX
);
prefixed_uuid_v7_id!(
    /// Download job identifier (`dl_` + `UUIDv7`; downloader is Phase 2).
    DownloadJobId,
    DOWNLOAD_JOB_PREFIX
);
prefixed_uuid_v7_id!(
    /// Request correlation/idempotency identifier (`req_` + `UUIDv7`).
    RequestId,
    REQUEST_PREFIX
);
prefixed_uuid_v7_id!(
    /// Attachment identifier (`att_` + `UUIDv7`; reserved for future attachments, not in
    /// schema v1).
    AttachmentId,
    ATTACHMENT_PREFIX
);
prefixed_uuid_v7_id!(
    /// Ephemeral runtime load handle identifier (`mh_` + `UUIDv7`).
    ModelHandleId,
    MODEL_HANDLE_PREFIX
);
prefixed_uuid_v7_id!(
    /// Per emitted event identifier (`evt_` + `UUIDv7`).
    EventId,
    EVENT_PREFIX
);
prefixed_uuid_v7_id!(
    /// Persisted installation-plan confirmation identifier (`conf_` + `UUIDv7`).
    ///
    /// Referenced by `InstallPlan` and the downloader; see `INTERFACE_CONTRACTS` §4.1.
    ConfirmationId,
    CONFIRMATION_PREFIX
);

#[cfg(test)]
mod tests {
    use super::{
        ConfirmationId, ConversationId, DeviceId, HostId, InstallationId, ModelIdentityId,
        RequestId,
    };
    use crate::testing::FakeIdGenerator;
    use serde_json::json;

    #[test]
    fn validates_prefixed_hex_ids() {
        let host = HostId::parse("host_0123456789abcdef0123456789abcdef").expect("valid host");
        assert_eq!(host.as_str(), "host_0123456789abcdef0123456789abcdef");
        assert!(HostId::parse("host_0123").is_err());
        assert!(HostId::parse("host_0123456789ABCDEF0123456789abcdef").is_err());
        assert!(HostId::parse("dev_0123456789abcdef0123456789abcdef").is_err());

        let device = DeviceId::parse("dev_0123456789abcdef0123456789abcdef").expect("valid device");
        assert_eq!(
            serde_json::to_value(&device).expect("serialize"),
            json!("dev_0123456789abcdef0123456789abcdef")
        );

        let mid = "a".repeat(64);
        let identity =
            ModelIdentityId::parse(format!("mid_{mid}")).expect("valid model identity id");
        assert_eq!(identity.as_str(), format!("mid_{mid}"));
        assert!(ModelIdentityId::parse(format!("mid_{}", "A".repeat(64))).is_err());
    }

    #[test]
    fn generates_and_validates_uuid_v7_ids() {
        let generator = FakeIdGenerator::new("test");
        let conversation = ConversationId::new_v7(&generator);
        assert_eq!(
            conversation.as_str(),
            "00000000-0000-7000-8000-000000000001"
        );
        let parsed = ConversationId::parse(conversation.as_str()).expect("roundtrip");
        assert_eq!(parsed, conversation);

        let installation = InstallationId::new_v7(&generator);
        assert_eq!(
            installation.as_str(),
            "inst_00000000-0000-7000-8000-000000000002"
        );
        let request = RequestId::new_v7(&generator);
        assert!(request.as_str().starts_with("req_"));

        let confirmation = ConfirmationId::new_v7(&generator);
        assert!(confirmation.as_str().starts_with("conf_"));
    }

    #[test]
    fn rejects_non_v7_or_malformed_uuid() {
        assert!(ConversationId::parse("0193e1b2-3c4d-4e5f-8a9b-0c1d2e3f4a5b").is_err());
        assert!(ConversationId::parse("not-a-uuid").is_err());
        assert!(serde_json::from_value::<ConversationId>(json!("not-a-uuid")).is_err());
        assert!(InstallationId::parse("inst_not-a-uuid").is_err());
    }
}
