//! Assistant profiles, role bindings and independent optional voice settings.
//!
//! `docs/INTERFACE_CONTRACTS.md` §2.3 and `docs/adr/ADR-0018-phase1-model-selection-contract-subset.md`:
//! the initial profiles are General Assistant (`General`) and Coding Assistant (`Coding`);
//! voice input (`stt`) and voice output (`tts`) are independent, default off, and enabling
//! one requires a bound installation of the matching role. Missing voice models block
//! only that voice capability and never text chat.

use serde::{Deserialize, Serialize};

use crate::error::VeyraError;
use crate::ids::{InstallationId, ProfileId};
use crate::permissions::ToolPolicy;
use crate::time::Timestamp;

/// Kind of assistant profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileKind {
    /// General Assistant profile.
    General,
    /// Coding Assistant profile.
    Coding,
    /// User-defined profile.
    Custom,
}

/// Role-to-installation bindings for a profile.
///
/// Voice roles are bound through the independent voice settings rather than here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleBindings {
    /// Bound LLM installation (shared by General and Coding profiles if desired).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llm: Option<InstallationId>,
    /// Bound embedding installation (Phase 2 retrieval).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embedding: Option<InstallationId>,
}

/// Independent optional voice-input (STT) settings; disabled by default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceInputSettings {
    /// Whether voice input is enabled; defaults to `false`.
    #[serde(default)]
    pub enabled: bool,
    /// Bound `stt` installation; required when `enabled` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stt_installation_id: Option<InstallationId>,
    /// BCP-47 language tag or `"auto"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Whether raw audio retention is opted in; defaults to `false`.
    #[serde(default)]
    pub retain_audio: bool,
}

/// Independent optional voice-output (TTS) settings; disabled by default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VoiceOutputSettings {
    /// Whether voice output is enabled; defaults to `false`.
    #[serde(default)]
    pub enabled: bool,
    /// Bound `tts` installation; required when `enabled` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts_installation_id: Option<InstallationId>,
    /// Optional voice/speaker identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_id: Option<String>,
    /// Optional playback speed multiplier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
}

/// Assistant profile binding a kind, role bindings, voice settings and tool policy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssistantProfile {
    /// Profile identifier.
    pub id: ProfileId,
    /// Display name.
    pub name: String,
    /// Profile kind (`General`, `Coding`, `Custom`).
    pub kind: ProfileKind,
    /// Optional system instructions authored by the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_instructions: Option<String>,
    /// Role bindings to installations.
    #[serde(default)]
    pub bindings: RoleBindings,
    /// Independent voice-input settings (default disabled).
    #[serde(default)]
    pub voice_input: VoiceInputSettings,
    /// Independent voice-output settings (default disabled).
    #[serde(default)]
    pub voice_output: VoiceOutputSettings,
    /// Tool allowlist and default permission mode.
    #[serde(default)]
    pub tool_policy: ToolPolicy,
    /// Whether explicit long-term memory is enabled (off by default).
    #[serde(default)]
    pub memory_enabled: bool,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last update timestamp.
    pub updated_at: Timestamp,
}

impl AssistantProfile {
    /// Creates a General or Coding profile with safe defaults: voice disabled, no
    /// bindings, memory disabled and deny-by-default tool policy.
    #[must_use]
    pub fn new_default(
        id: ProfileId,
        kind: ProfileKind,
        name: impl Into<String>,
        now: Timestamp,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            system_instructions: None,
            bindings: RoleBindings::default(),
            voice_input: VoiceInputSettings::default(),
            voice_output: VoiceOutputSettings::default(),
            tool_policy: ToolPolicy::default(),
            memory_enabled: false,
            created_at: now,
            updated_at: now,
        }
    }

    /// Validates profile invariants.
    ///
    /// Enabling voice input requires a bound `stt` installation; enabling voice output
    /// requires a bound `tts` installation. The two settings are independent. Missing
    /// voice models therefore block only the affected voice capability.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Validation`] when the name, bindings, voice settings or tool
    /// policy are invalid.
    pub fn validate(&self) -> Result<(), VeyraError> {
        crate::installation::validate_display_name(&self.name)?;
        if self.voice_input.enabled && self.voice_input.stt_installation_id.is_none() {
            return Err(VeyraError::Validation(
                "voice_input requires an stt installation binding".to_owned(),
            ));
        }
        if self.voice_output.enabled && self.voice_output.tts_installation_id.is_none() {
            return Err(VeyraError::Validation(
                "voice_output requires a tts installation binding".to_owned(),
            ));
        }
        if let Some(language) = &self.voice_input.language
            && language.trim().is_empty()
        {
            return Err(VeyraError::Validation(
                "voice_input language must not be empty".to_owned(),
            ));
        }
        if let Some(speed) = self.voice_output.speed
            && (!speed.is_finite() || speed <= 0.0)
        {
            return Err(VeyraError::Validation(
                "voice_output speed must be a positive finite number".to_owned(),
            ));
        }
        self.tool_policy.validate()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AssistantProfile, ProfileKind, RoleBindings, VoiceInputSettings, VoiceOutputSettings,
    };
    use crate::ids::{InstallationId, ProfileId};
    use crate::time::Timestamp;
    use serde_json::json;

    fn profile() -> AssistantProfile {
        AssistantProfile::new_default(
            ProfileId::parse("prof_00000000-0000-7000-8000-000000000001").expect("id"),
            ProfileKind::General,
            "General Assistant",
            Timestamp::from_unix_millis(1_767_225_600_000),
        )
    }

    fn installation(n: u8) -> InstallationId {
        InstallationId::parse(format!("inst_00000000-0000-7000-8000-00000000000{n}"))
            .expect("installation id")
    }

    #[test]
    fn voice_defaults_are_independent_and_off() {
        let profile = profile();
        assert!(!profile.voice_input.enabled);
        assert!(!profile.voice_output.enabled);
        assert!(!profile.voice_input.retain_audio);
        assert!(!profile.memory_enabled);
        profile.validate().expect("default profile valid");

        let value = serde_json::to_value(&profile).expect("serialize");
        assert_eq!(value["voice_input"]["enabled"], json!(false));
        assert_eq!(value["voice_output"]["enabled"], json!(false));
        assert_eq!(value["kind"], json!("general"));
        let roundtrip: AssistantProfile = serde_json::from_value(value).expect("deserialize");
        assert_eq!(roundtrip, profile);
    }

    #[test]
    fn enabling_voice_requires_matching_binding_and_is_independent() {
        let mut profile = profile();
        profile.voice_input.enabled = true;
        assert!(profile.validate().is_err());

        profile.voice_input.stt_installation_id = Some(installation(1));
        profile.validate().expect("voice input bound");
        assert!(!profile.voice_output.enabled);

        let mut output_only = self::profile();
        output_only.voice_output.enabled = true;
        output_only.voice_output.tts_installation_id = Some(installation(2));
        output_only
            .validate()
            .expect("voice output bound independently");

        let mut bad_speed = self::profile();
        bad_speed.voice_output.speed = Some(0.0);
        assert!(bad_speed.validate().is_err());
    }

    #[test]
    fn serde_defaults_keep_voice_off_for_legacy_profiles() {
        let value = json!({
            "id": "prof_00000000-0000-7000-8000-000000000001",
            "name": "General Assistant",
            "kind": "general",
            "created_at": "2026-01-01T00:00:00.000Z",
            "updated_at": "2026-01-01T00:00:00.000Z"
        });
        let parsed: AssistantProfile = serde_json::from_value(value).expect("deserialize");
        assert_eq!(parsed.bindings, RoleBindings::default());
        assert_eq!(parsed.voice_input, VoiceInputSettings::default());
        assert_eq!(parsed.voice_output, VoiceOutputSettings::default());
        assert!(!parsed.voice_input.enabled);
        assert!(!parsed.voice_output.enabled);
        parsed.validate().expect("valid");
    }
}
