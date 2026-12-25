//! JSON column encode/decode helpers with redacted error mapping.

use serde::Serialize;
use serde::de::DeserializeOwned;
use veyra_core::error::VeyraError;

use crate::error::{json_decode_failed, json_encode_failed};

pub(crate) fn encode<T: Serialize>(value: &T, what: &'static str) -> Result<String, VeyraError> {
    serde_json::to_string(value).map_err(|_| json_encode_failed(what))
}

pub(crate) fn encode_optional<T: Serialize>(
    value: Option<&T>,
    what: &'static str,
) -> Result<Option<String>, VeyraError> {
    value.map(|value| encode(value, what)).transpose()
}

pub(crate) fn decode<T: DeserializeOwned>(
    value: &str,
    what: &'static str,
) -> Result<T, VeyraError> {
    serde_json::from_str(value).map_err(|_| json_decode_failed(what))
}

pub(crate) fn decode_optional<T: DeserializeOwned>(
    value: Option<String>,
    what: &'static str,
) -> Result<Option<T>, VeyraError> {
    value.map(|value| decode(&value, what)).transpose()
}
