//! Pairing message shapes (`INTERFACE_CONTRACTS` §5.5).
//!
//! Shapes only: no production pairing/TLS/authentication implementation or approved
//! PAKE/TLS provider exists. S-2/WP-R3B investigation is complete (CONDITIONAL GO) and
//! WP-R3C research (2026-12-27) is NO-GO for M6/production pairing on current evidence
//! (CONDITIONAL GO only for the RFC 9382 P-256 research direction). D-06/D-21 remain
//! OPEN, ADR-0010 remains Proposed, and cryptographic finalization (TLS suite, SPAKE2
//! group/transcript, token format) and the WP-R3C DTO/validation/secret-hygiene
//! hardening gaps remain gated. Validation here enforces only format/length/structural
//! bounds so untrusted input cannot reach pairing state unchecked.

use serde::{Deserialize, Serialize};

use veyra_core::error::VeyraError;
use veyra_core::ids::{DeviceId, HostId};
use veyra_core::time::Timestamp;

use crate::version::ProtocolVersion;

/// Pairing claim mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairingMode {
    /// QR code high-entropy pairing secret.
    Qr,
    /// Short numeric code with SPAKE2.
    Code,
}

fn validate_hex(value: &str, len: usize, field: &str) -> Result<(), VeyraError> {
    if value.len() != len
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(VeyraError::Validation(format!(
            "{field} must be {len} lowercase hex characters"
        )));
    }
    Ok(())
}

fn validate_base64url(value: &str, len: usize, field: &str) -> Result<(), VeyraError> {
    if value.len() != len
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(VeyraError::Validation(format!(
            "{field} must be {len} unpadded base64url characters"
        )));
    }
    Ok(())
}

fn validate_pairing_id(value: &str) -> Result<(), VeyraError> {
    let Some(rest) = value.strip_prefix("pair_") else {
        return Err(VeyraError::Validation(
            "pairing_id must start with `pair_`".to_owned(),
        ));
    };
    validate_hex(rest, 32, "pairing_id")
}

fn validate_device_name(value: &str) -> Result<(), VeyraError> {
    let count = value.chars().count();
    if count == 0 || count > 64 || value.chars().any(char::is_control) {
        return Err(VeyraError::Validation(
            "device_name must be 1..=64 non-control characters".to_owned(),
        ));
    }
    Ok(())
}

fn validate_scopes(scopes: &[String]) -> Result<(), VeyraError> {
    let mut seen = std::collections::BTreeSet::new();
    for scope in scopes {
        if scope.is_empty()
            || scope.len() > 64
            || !scope.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_')
            })
        {
            return Err(VeyraError::Validation(
                "scope names must be lowercase identifiers".to_owned(),
            ));
        }
        if !seen.insert(scope.as_str()) {
            return Err(VeyraError::Validation(
                "scopes must not contain duplicates".to_owned(),
            ));
        }
    }
    Ok(())
}

/// QR payload returned to the local admin when opening a pairing window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrPayload {
    /// Payload version (`1`).
    pub v: u8,
    /// Host identifier.
    pub host_id: HostId,
    /// Host display name (no OS username by default).
    pub host_name: String,
    /// Reachable host addresses (`host:port`).
    pub addresses: Vec<String>,
    /// SHA-256 of the host certificate SPKI (64 lowercase hex).
    pub spki_sha256: String,
    /// Unpadded base64url encoding of the 32-byte single-use pairing secret.
    pub pairing_secret: String,
    /// Pairing window identifier (`pair_` + 32 hex).
    pub pairing_id: String,
}

impl QrPayload {
    /// Validates payload version, formats and bounds.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when a field is malformed.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.v != 1 {
            return Err(VeyraError::Validation(
                "unsupported QR payload version".to_owned(),
            ));
        }
        if self.host_name.is_empty()
            || self.host_name.chars().count() > 80
            || self.host_name.chars().any(char::is_control)
        {
            return Err(VeyraError::Validation(
                "host_name must be 1..=80 non-control characters".to_owned(),
            ));
        }
        if self.addresses.is_empty() || self.addresses.len() > 16 {
            return Err(VeyraError::Validation(
                "addresses must contain 1..=16 entries".to_owned(),
            ));
        }
        for address in &self.addresses {
            if address.is_empty()
                || address.len() > 255
                || address.chars().any(char::is_control)
                || !address.contains(':')
            {
                return Err(VeyraError::Validation(
                    "address must be a host:port string".to_owned(),
                ));
            }
        }
        validate_hex(&self.spki_sha256, 64, "spki_sha256")?;
        validate_base64url(&self.pairing_secret, 43, "pairing_secret")?;
        validate_pairing_id(&self.pairing_id)?;
        Ok(())
    }
}

/// Request body for `POST /v1/pairing/start` (local admin only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingStartRequest {
    /// Request version (`1`).
    #[serde(default = "default_v")]
    pub v: u8,
    /// Requested window TTL in seconds (clamped by the host).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_seconds: Option<u32>,
    /// Optional allowed scopes for the window (least privilege by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_scopes: Option<Vec<String>>,
}

const fn default_v() -> u8 {
    1
}

/// Response body for `POST /v1/pairing/start`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingStartResponse {
    /// Pairing window identifier.
    pub pairing_id: String,
    /// Window expiry timestamp.
    pub expires_at: Timestamp,
    /// QR payload for the high-entropy secret flow.
    pub qr_payload: QrPayload,
    /// Six-digit short code for the SPAKE2 flow (displayed locally, never logged).
    pub short_code: String,
}

impl PairingStartResponse {
    /// Validates pairing id, short code and QR payload.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when a field is malformed.
    pub fn validate(&self) -> Result<(), VeyraError> {
        validate_pairing_id(&self.pairing_id)?;
        if self.short_code.len() != 6 || !self.short_code.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(VeyraError::Validation(
                "short_code must be six decimal digits".to_owned(),
            ));
        }
        self.qr_payload.validate()?;
        if self.qr_payload.pairing_id != self.pairing_id {
            return Err(VeyraError::Validation(
                "qr_payload.pairing_id must match pairing_id".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Request body for `POST /v1/pairing/claim` (pairing window).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingClaimRequest {
    /// Request version (`1`).
    #[serde(default = "default_v")]
    pub v: u8,
    /// Claim mode.
    pub mode: PairingMode,
    /// Pairing window id (required for `qr`, optional for `code`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pairing_id: Option<String>,
    /// 32-byte client nonce (unpadded base64url, 43 chars).
    pub client_nonce: String,
    /// 32-byte Ed25519 device public key (unpadded base64url, 43 chars).
    pub device_public_key: String,
    /// Device display name (1..=64 non-control characters).
    pub device_name: String,
    /// Requested scopes (intersected with the window's allowed scopes).
    #[serde(default)]
    pub requested_scopes: Vec<String>,
    /// QR-mode proof of the pairing secret (unpadded base64url, 43 chars).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_proof: Option<String>,
    /// Code-mode SPAKE2 message (`'A'` + 32-byte element, unpadded base64url, 44 chars).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spake2_msg: Option<String>,
}

impl PairingClaimRequest {
    /// Validates version, mode-specific fields and lengths.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when a field is malformed.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.v != 1 {
            return Err(VeyraError::Validation(
                "unsupported pairing request version".to_owned(),
            ));
        }
        validate_base64url(&self.client_nonce, 43, "client_nonce")?;
        validate_base64url(&self.device_public_key, 43, "device_public_key")?;
        validate_device_name(&self.device_name)?;
        validate_scopes(&self.requested_scopes)?;
        if let Some(pairing_id) = &self.pairing_id {
            validate_pairing_id(pairing_id)?;
        }
        match self.mode {
            PairingMode::Qr => {
                if self.pairing_id.is_none() {
                    return Err(VeyraError::Validation(
                        "qr mode requires pairing_id".to_owned(),
                    ));
                }
                let Some(proof) = &self.client_proof else {
                    return Err(VeyraError::Validation(
                        "qr mode requires client_proof".to_owned(),
                    ));
                };
                validate_base64url(proof, 43, "client_proof")?;
                if self.spake2_msg.is_some() {
                    return Err(VeyraError::Validation(
                        "qr mode must not include spake2_msg".to_owned(),
                    ));
                }
            }
            PairingMode::Code => {
                let Some(message) = &self.spake2_msg else {
                    return Err(VeyraError::Validation(
                        "code mode requires spake2_msg".to_owned(),
                    ));
                };
                validate_base64url(message, 44, "spake2_msg")?;
                if self.client_proof.is_some() {
                    return Err(VeyraError::Validation(
                        "code mode must not include client_proof".to_owned(),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Response body for `POST /v1/pairing/claim`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingClaimResponse {
    /// Response version (`1`).
    pub v: u8,
    /// Pairing window id.
    pub pairing_id: String,
    /// Host identifier.
    pub host_id: HostId,
    /// Host display name.
    pub host_name: String,
    /// 32-byte Ed25519 host public key (unpadded base64url, 43 chars).
    pub host_public_key: String,
    /// SHA-256 of the host certificate SPKI (64 lowercase hex).
    pub spki_sha256: String,
    /// 32-byte host nonce (unpadded base64url, 43 chars).
    pub host_nonce: String,
    /// Granted scopes (intersection with allowed scopes).
    pub granted_scopes: Vec<String>,
    /// 64-byte Ed25519 host signature over the transcript (base64url, 86 chars).
    pub host_signature: String,
    /// 32-byte host key-confirmation MAC (base64url, 43 chars).
    pub host_confirm: String,
    /// Code-mode SPAKE2 response (`'B'` + 32-byte element, base64url, 44 chars).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spake2_msg: Option<String>,
}

impl PairingClaimResponse {
    /// Validates formats and lengths.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when a field is malformed.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.v != 1 {
            return Err(VeyraError::Validation(
                "unsupported pairing response version".to_owned(),
            ));
        }
        validate_pairing_id(&self.pairing_id)?;
        validate_base64url(&self.host_public_key, 43, "host_public_key")?;
        validate_hex(&self.spki_sha256, 64, "spki_sha256")?;
        validate_base64url(&self.host_nonce, 43, "host_nonce")?;
        validate_scopes(&self.granted_scopes)?;
        validate_base64url(&self.host_signature, 86, "host_signature")?;
        validate_base64url(&self.host_confirm, 43, "host_confirm")?;
        if let Some(message) = &self.spake2_msg {
            validate_base64url(message, 44, "spake2_msg")?;
        }
        Ok(())
    }
}

/// Request body for `POST /v1/pairing/confirm`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingConfirmRequest {
    /// Request version (`1`).
    #[serde(default = "default_v")]
    pub v: u8,
    /// Pairing window id.
    pub pairing_id: String,
    /// 32-byte client key-confirmation MAC (base64url, 43 chars).
    pub client_confirm: String,
    /// 64-byte Ed25519 device signature (base64url, 86 chars).
    pub device_signature: String,
}

impl PairingConfirmRequest {
    /// Validates formats and lengths.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when a field is malformed.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.v != 1 {
            return Err(VeyraError::Validation(
                "unsupported pairing confirm version".to_owned(),
            ));
        }
        validate_pairing_id(&self.pairing_id)?;
        validate_base64url(&self.client_confirm, 43, "client_confirm")?;
        validate_base64url(&self.device_signature, 86, "device_signature")?;
        Ok(())
    }
}

/// Non-secret device credential record returned to the client after pairing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceCredentialDto {
    /// Credential version (`1`).
    pub v: u8,
    /// Host identifier.
    pub host_id: HostId,
    /// Device identifier.
    pub device_id: DeviceId,
    /// 32-byte device public key (base64url, 43 chars).
    pub device_public_key: String,
    /// Granted scopes.
    pub granted_scopes: Vec<String>,
    /// Pairing timestamp.
    pub paired_at: Timestamp,
    /// 64-byte host signature over the credential (base64url, 86 chars).
    pub signature: String,
}

impl DeviceCredentialDto {
    /// Validates formats and lengths.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when a field is malformed.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.v != 1 {
            return Err(VeyraError::Validation(
                "unsupported credential version".to_owned(),
            ));
        }
        validate_base64url(&self.device_public_key, 43, "device_public_key")?;
        validate_scopes(&self.granted_scopes)?;
        validate_base64url(&self.signature, 86, "signature")?;
        Ok(())
    }
}

/// Response body for `POST /v1/pairing/confirm`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingConfirmResponse {
    /// Response version (`1`).
    pub v: u8,
    /// Host identifier.
    pub host_id: HostId,
    /// Assigned device identifier.
    pub device_id: DeviceId,
    /// Device display name.
    pub device_name: String,
    /// Granted scopes.
    pub granted_scopes: Vec<String>,
    /// Pairing timestamp.
    pub paired_at: Timestamp,
    /// Negotiated protocol version.
    pub protocol_version: ProtocolVersion,
    /// Non-secret device credential record.
    pub credential: DeviceCredentialDto,
}

impl PairingConfirmResponse {
    /// Validates fields and consistency between response and credential.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when a field is malformed or inconsistent.
    pub fn validate(&self) -> Result<(), VeyraError> {
        if self.v != 1 {
            return Err(VeyraError::Validation(
                "unsupported pairing confirm response version".to_owned(),
            ));
        }
        validate_device_name(&self.device_name)?;
        validate_scopes(&self.granted_scopes)?;
        self.credential.validate()?;
        if self.credential.host_id != self.host_id
            || self.credential.device_id != self.device_id
            || self.credential.granted_scopes != self.granted_scopes
            || self.credential.paired_at != self.paired_at
        {
            return Err(VeyraError::Validation(
                "credential does not match pairing response".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PairingClaimRequest, PairingConfirmResponse, PairingMode, PairingStartResponse, QrPayload,
    };
    use crate::version::ProtocolVersion;
    use serde_json::json;
    use veyra_core::ids::{DeviceId, HostId};
    use veyra_core::time::Timestamp;

    fn host_id() -> HostId {
        HostId::parse("host_0123456789abcdef0123456789abcdef").expect("host")
    }

    fn b64(len: usize) -> String {
        "A".repeat(len)
    }

    #[test]
    fn qr_payload_and_start_response_validate() {
        let pairing_id = format!("pair_{}", "a".repeat(32));
        let payload = QrPayload {
            v: 1,
            host_id: host_id(),
            host_name: "Living Room PC".to_owned(),
            addresses: vec!["192.168.1.20:7443".to_owned()],
            spki_sha256: "b".repeat(64),
            pairing_secret: b64(43),
            pairing_id: pairing_id.clone(),
        };
        payload.validate().expect("valid qr");
        let response = PairingStartResponse {
            pairing_id,
            expires_at: Timestamp::from_unix_millis(1_767_225_600_000),
            qr_payload: payload,
            short_code: "482913".to_owned(),
        };
        response.validate().expect("valid start");
        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(value["qr_payload"]["v"], json!(1));
        assert_eq!(value["short_code"], json!("482913"));

        let mut bad = response;
        bad.short_code = "12345".to_owned();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn claim_request_mode_rules() {
        let qr = PairingClaimRequest {
            v: 1,
            mode: PairingMode::Qr,
            pairing_id: Some(format!("pair_{}", "a".repeat(32))),
            client_nonce: b64(43),
            device_public_key: b64(43),
            device_name: "Phone".to_owned(),
            requested_scopes: vec!["chat".to_owned()],
            client_proof: Some(b64(43)),
            spake2_msg: None,
        };
        qr.validate().expect("valid qr claim");
        let mut missing_proof = qr.clone();
        missing_proof.client_proof = None;
        assert!(missing_proof.validate().is_err());

        let code = PairingClaimRequest {
            mode: PairingMode::Code,
            pairing_id: None,
            client_proof: None,
            spake2_msg: Some(b64(44)),
            ..qr
        };
        code.validate().expect("valid code claim");
        let mut bad_scope = code;
        bad_scope.requested_scopes = vec!["Chat".to_owned()];
        assert!(bad_scope.validate().is_err());
    }

    #[test]
    fn confirm_response_consistency() {
        let device_id = DeviceId::parse("dev_0123456789abcdef0123456789abcdef").expect("device");
        let now = Timestamp::from_unix_millis(1_767_225_600_000);
        let response = PairingConfirmResponse {
            v: 1,
            host_id: host_id(),
            device_id: device_id.clone(),
            device_name: "Phone".to_owned(),
            granted_scopes: vec!["chat".to_owned()],
            paired_at: now,
            protocol_version: ProtocolVersion::v1(),
            credential: super::DeviceCredentialDto {
                v: 1,
                host_id: host_id(),
                device_id,
                device_public_key: b64(43),
                granted_scopes: vec!["chat".to_owned()],
                paired_at: now,
                signature: b64(86),
            },
        };
        response.validate().expect("valid confirm");
        let mut mismatch = response;
        mismatch.granted_scopes = vec!["models.read".to_owned()];
        assert!(mismatch.validate().is_err());
    }
}
