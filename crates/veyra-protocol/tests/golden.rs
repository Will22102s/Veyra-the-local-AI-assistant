//! Golden JSON fixtures and v1 compatibility tests (`INTERFACE_CONTRACTS` §5.6).

use serde_json::Value;
use veyra_core::capabilities::RuntimeKind;
use veyra_core::conversation::{ContentPart, FinishReason, InputModality, MessageRole, TurnStatus};
use veyra_core::error::{VeyraError, WireError};
use veyra_core::ids::{
    ConversationId, InstallationId, MessageId, ModelIdentityId, ProfileId, RequestId, TurnId,
};
use veyra_core::inference::ToolChoice;
use veyra_core::model::{ModelFormat, ModelRole, ModelSourceKind};
use veyra_core::selection::{
    CandidateRef, EstimateInputsSnapshot, EstimateSource, FitClass, ModelCardData, RatingTier,
    ResourceEstimate, TargetDeviceId, TargetDeviceRef,
};
use veyra_core::time::Timestamp;
use veyra_protocol::{
    ApiError, ConversationDto, ErrorCode, ErrorEnvelope, EventEnvelope, InfoResponse, MessageDto,
    PairingStartResponse, PlatformCapabilitiesDto, ServerEvent, SseEvent, SseParser,
    StartTurnAccepted, StartTurnRequest, TurnDto, format_envelope_sse, parse_envelope_from_sse,
    parse_sse_frame,
};

#[allow(clippy::expect_used)]
fn fixture(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name);
    std::fs::read_to_string(&path).expect("read fixture file")
}

#[test]
fn event_fixtures_parse_and_roundtrip() {
    let text: EventEnvelope =
        serde_json::from_str(&fixture("event_text_delta.json")).expect("parse text_delta");
    text.validate().expect("valid");
    assert_eq!(text.event_seq, 42);
    assert_eq!(
        text.event,
        ServerEvent::TextDelta {
            text: "Hello".to_owned()
        }
    );
    let json = serde_json::to_value(&text).expect("serialize");
    let original: Value =
        serde_json::from_str(&fixture("event_text_delta.json")).expect("parse fixture");
    assert_eq!(json, original);

    let permission: EventEnvelope =
        serde_json::from_str(&fixture("event_permission_requested.json"))
            .expect("parse permission_requested");
    permission.validate().expect("valid");
    match &permission.event {
        ServerEvent::PermissionRequested { request } => {
            assert_eq!(request.tool, "time.now");
            assert_eq!(
                request.origin_device_id.as_str(),
                "dev_0123456789abcdef0123456789abcdef"
            );
        }
        other => panic!("unexpected event: {other:?}"),
    }

    let host: EventEnvelope = serde_json::from_str(&fixture("event_host_model_installed.json"))
        .expect("parse host event");
    host.validate().expect("valid host event");
    assert!(host.conversation_id.is_none());
    assert!(host.turn_id.is_none());
    match host.event {
        ServerEvent::ModelInstalled {
            ref display_name, ..
        } => assert_eq!(display_name, "Qwen3 8B"),
        ref other => panic!("unexpected event: {other:?}"),
    }
}

#[test]
fn sse_fixture_roundtrips_envelope() {
    let frame = fixture("sse_text_delta.txt");
    let parsed = parse_sse_frame(&frame)
        .expect("parse frame")
        .expect("frame present");
    assert_eq!(parsed.id, Some(42));
    assert_eq!(parsed.event.as_deref(), Some("text_delta"));
    let envelope = parse_envelope_from_sse(&parsed).expect("parse envelope");
    envelope.validate().expect("valid");
    let reformatted = format_envelope_sse(&envelope).expect("format");
    assert_eq!(reformatted, frame);

    let mut parser = SseParser::default_bounded();
    let events = parser.push(&frame).expect("push");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0], parsed);

    let mut wrong_id = parsed.clone();
    wrong_id.id = Some(43);
    assert!(parse_envelope_from_sse(&wrong_id).is_err());
}

#[test]
fn error_fixture_parses_and_maps_status() {
    let envelope: ErrorEnvelope =
        serde_json::from_str(&fixture("error_permission_denied.json")).expect("parse error");
    assert_eq!(envelope.error.code, ErrorCode::PermissionDenied);
    assert_eq!(envelope.http_status(), 403);
    assert!(!envelope.error.retryable);
    let value = serde_json::to_value(&envelope).expect("serialize");
    let original: Value =
        serde_json::from_str(&fixture("error_permission_denied.json")).expect("fixture");
    assert_eq!(value, original);

    let api = ApiError::from_veyra_error(&VeyraError::RuntimeUnavailable("secret".to_owned()));
    assert_eq!(api.code, ErrorCode::RuntimeUnavailable);
    assert_eq!(api.http_status(), 503);
    assert!(api.retryable);
    assert!(!api.message.contains("secret"));
}

#[test]
fn start_turn_and_info_fixtures_parse() {
    let request: StartTurnRequest =
        serde_json::from_str(&fixture("start_turn_request.json")).expect("parse request");
    request.validate().expect("valid request");
    assert_eq!(request.options.temperature, Some(0.7));
    assert_eq!(request.options.max_tokens, Some(1024));
    assert_eq!(request.options.tool_choice, Some(ToolChoice::Auto));

    let accepted: StartTurnAccepted =
        serde_json::from_str(&fixture("start_turn_accepted.json")).expect("parse accepted");
    accepted.validate().expect("valid accepted");
    assert_eq!(accepted.status, TurnStatus::Queued);

    let info: InfoResponse =
        serde_json::from_str(&fixture("info_response.json")).expect("parse info");
    info.validate().expect("valid info");
    assert_eq!(info.protocol_version.as_str(), "1.0");
    assert_eq!(info.capabilities.max_body_bytes, 2_097_152);
}

#[test]
fn pairing_and_platform_capability_fixtures_parse() {
    let pairing: PairingStartResponse =
        serde_json::from_str(&fixture("pairing_start.json")).expect("parse pairing");
    pairing.validate().expect("valid pairing");
    assert_eq!(pairing.short_code, "482913");
    assert_eq!(pairing.qr_payload.addresses.len(), 1);

    let capabilities: PlatformCapabilitiesDto =
        serde_json::from_str(&fixture("platform_capabilities.json")).expect("parse caps");
    assert_eq!(capabilities.capabilities.len(), 2);
}

#[test]
fn selection_candidate_target_and_snapshot_fixtures_roundtrip() {
    let candidate: CandidateRef =
        serde_json::from_str(&fixture("candidate_ref.json")).expect("parse candidate");
    assert_eq!(candidate.source, ModelSourceKind::HuggingFace);
    assert_eq!(candidate.role, ModelRole::Llm);
    assert_eq!(candidate.format, ModelFormat::Gguf);
    assert_eq!(candidate.repo_id.as_deref(), Some("Qwen/Qwen3-8B-GGUF"));
    assert_eq!(candidate.expected_size_bytes, Some(1024));
    let candidate_value = serde_json::to_value(&candidate).expect("serialize candidate");
    let candidate_original: Value =
        serde_json::from_str(&fixture("candidate_ref.json")).expect("fixture");
    assert_eq!(candidate_value, candidate_original);

    let target: TargetDeviceRef =
        serde_json::from_str(&fixture("target_device_ref.json")).expect("parse target");
    assert_eq!(
        target.target,
        TargetDeviceId::Host(
            veyra_core::ids::HostId::parse("host_0123456789abcdef0123456789abcdef").expect("host")
        )
    );
    assert_eq!(target.hardware_fingerprint, "fixture-fingerprint");
    let target_value = serde_json::to_value(&target).expect("serialize target");
    let target_original: Value =
        serde_json::from_str(&fixture("target_device_ref.json")).expect("fixture");
    assert_eq!(target_value, target_original);

    let snapshot: EstimateInputsSnapshot =
        serde_json::from_str(&fixture("estimate_inputs_snapshot.json")).expect("parse snapshot");
    assert_eq!(snapshot.estimator_version, "est-test-v1");
    assert_eq!(snapshot.policy_version, "policy-v1");
    assert_eq!(snapshot.runtime_descriptor.kind, RuntimeKind::Mock);
    assert!(!snapshot.is_stale(&snapshot.clone()));
    let snapshot_value = serde_json::to_value(&snapshot).expect("serialize snapshot");
    let snapshot_original: Value =
        serde_json::from_str(&fixture("estimate_inputs_snapshot.json")).expect("fixture");
    assert_eq!(snapshot_value, snapshot_original);

    // Optional candidate fields may be omitted and additive fields are ignored.
    let minimal_candidate = serde_json::json!({
        "source": "local_file",
        "artifact_path": "model-Q4_K_M.gguf",
        "role": "llm",
        "format": "gguf",
        "future_candidate_field": { "ignored": true }
    });
    let parsed: CandidateRef =
        serde_json::from_value(minimal_candidate).expect("minimal candidate");
    assert_eq!(parsed.source, ModelSourceKind::LocalFile);
    assert!(parsed.repo_id.is_none());
    assert!(parsed.revision.is_none());
    assert!(parsed.expected_size_bytes.is_none());
    assert!(parsed.expected_sha256.is_none());
    assert!(parsed.hash_source.is_none());

    let mut bad_role = candidate_original;
    bad_role["role"] = Value::String("unknown_role".to_owned());
    assert!(serde_json::from_value::<CandidateRef>(bad_role).is_err());
}

#[test]
fn model_role_and_rating_tier_use_stable_snake_case() {
    for (role, wire) in [
        (ModelRole::Llm, "llm"),
        (ModelRole::Stt, "stt"),
        (ModelRole::Tts, "tts"),
        (ModelRole::Embedding, "embedding"),
        (ModelRole::VisionProjector, "vision_projector"),
    ] {
        assert_eq!(
            serde_json::to_value(role).expect("role"),
            Value::String(wire.to_owned())
        );
        assert_eq!(
            serde_json::from_value::<ModelRole>(Value::String(wire.to_owned())).expect("parse"),
            role
        );
    }
    for (tier, wire) in [
        (RatingTier::BestMatch, "best_match"),
        (RatingTier::GoodMatch, "good_match"),
        (RatingTier::Acceptable, "acceptable"),
        (RatingTier::NotRecommended, "not_recommended"),
        (RatingTier::Unrated, "unrated"),
    ] {
        assert_eq!(
            serde_json::to_value(tier).expect("tier"),
            Value::String(wire.to_owned())
        );
        assert_eq!(
            serde_json::from_value::<RatingTier>(Value::String(wire.to_owned())).expect("parse"),
            tier
        );
    }
}

#[test]
fn resource_estimate_fixture_roundtrips() {
    let estimate: ResourceEstimate =
        serde_json::from_str(&fixture("resource_estimate.json")).expect("parse estimate");
    assert_eq!(estimate.fit, FitClass::Tight);
    assert_eq!(estimate.download.source, EstimateSource::EstimatedClass);
    assert!(estimate.unified_memory);
    assert_eq!(estimate.assumptions.len(), 1);
    assert_eq!(estimate.warnings.len(), 1);
    let value = serde_json::to_value(&estimate).expect("serialize estimate");
    let original: Value =
        serde_json::from_str(&fixture("resource_estimate.json")).expect("fixture");
    assert_eq!(value, original);
}

#[test]
fn model_card_fixture_roundtrips_and_tolerates_additive_fields() {
    let card: ModelCardData =
        serde_json::from_str(&fixture("model_card_data.json")).expect("parse model card");
    assert_eq!(card.rating.tier, RatingTier::Unrated);
    assert_eq!(card.candidate.role, ModelRole::Llm);
    assert_eq!(card.intended_purpose.role, ModelRole::Llm);
    assert_eq!(
        card.repository.repo_id.as_deref(),
        Some("Qwen/Qwen3-8B-GGUF")
    );
    assert_eq!(card.provenance.source, ModelSourceKind::HuggingFace);
    assert!(!card.provenance.verified);
    assert!(card.capabilities.streaming);
    assert!(card.assumptions.len() == 1 && card.warnings.len() == 1);
    let value = serde_json::to_value(&card).expect("serialize model card");
    assert_eq!(value["rating"]["tier"], Value::String("unrated".to_owned()));
    let original: Value = serde_json::from_str(&fixture("model_card_data.json")).expect("fixture");
    assert_eq!(value, original);

    let mut additive = original;
    additive["future_card_field"] = Value::Bool(true);
    additive["capabilities"]["future_capability"] = Value::Bool(true);
    additive["repository"]["future_provenance_field"] = Value::String("ignored".to_owned());
    let parsed: ModelCardData = serde_json::from_value(additive).expect("additive fields ignored");
    assert_eq!(parsed, card);

    // Optional fields may be omitted; defaults never fabricate ratings or scores.
    let mut minimal = serde_json::to_value(&card).expect("serialize");
    minimal
        .as_object_mut()
        .expect("object")
        .remove("profile_id");
    let minimal_parsed: ModelCardData =
        serde_json::from_value(minimal).expect("profile_id optional");
    assert!(minimal_parsed.profile_id.is_none());
    assert_eq!(minimal_parsed.rating.tier, RatingTier::Unrated);
}

#[test]
fn unknown_fields_and_unknown_events_are_ignored() {
    let mut request_value: Value =
        serde_json::from_str(&fixture("start_turn_request.json")).expect("fixture");
    request_value["future_field"] = Value::String("ignored".to_owned());
    request_value["message"]["future_content_field"] = Value::Bool(true);
    let request: StartTurnRequest =
        serde_json::from_value(request_value).expect("unknown fields ignored");
    request.validate().expect("valid");

    let unknown_event = serde_json::json!({
        "protocol_version": "1.0",
        "event_id": "evt_00000000-0000-7000-8000-000000000004",
        "event_seq": 9,
        "host_id": "host_0123456789abcdef0123456789abcdef",
        "ts": "2026-12-24T21:00:00.000Z",
        "type": "future_host_event",
        "data": { "payload": [1, 2, 3] },
        "unknown_envelope_field": true
    });
    let envelope: EventEnvelope =
        serde_json::from_value(unknown_event).expect("unknown event tolerated");
    assert_eq!(envelope.event, ServerEvent::Unknown);
    envelope.validate().expect("unknown event valid");
    assert!(format_envelope_sse(&envelope).is_err());

    // A v1 client must still parse a response after additive fields are added.
    let mut info_value: Value =
        serde_json::from_str(&fixture("info_response.json")).expect("fixture");
    info_value["capabilities"]["future_capability"] = Value::Bool(true);
    let info: InfoResponse =
        serde_json::from_value(info_value).expect("additive capability field ignored");
    info.validate().expect("valid");
}

#[test]
fn domain_dtos_convert_explicitly() {
    let conversation_id =
        ConversationId::parse("00000000-0000-7000-8000-000000000010").expect("conversation");
    let turn_id = TurnId::parse("00000000-0000-7000-8000-000000000020").expect("turn");
    let message_id = MessageId::parse("00000000-0000-7000-8000-000000000030").expect("message");
    let identity_id = ModelIdentityId::parse(format!("mid_{}", "a".repeat(64))).expect("identity");
    let installation_id =
        InstallationId::parse("inst_00000000-0000-7000-8000-000000000001").expect("installation");
    let profile_id =
        ProfileId::parse("prof_00000000-0000-7000-8000-000000000001").expect("profile");
    let now = Timestamp::from_unix_millis(1_767_225_600_000);

    let conversation = veyra_core::conversation::Conversation {
        id: conversation_id.clone(),
        title: Some("Test".to_owned()),
        profile_id: Some(profile_id.clone()),
        created_at: now,
        updated_at: now,
        last_seq: 2,
        deleted_at: None,
    };
    let dto = ConversationDto::from(&conversation);
    assert_eq!(
        veyra_core::conversation::Conversation::from(dto),
        conversation
    );

    let message = veyra_core::conversation::Message {
        id: message_id,
        conversation_id: conversation_id.clone(),
        turn_id: turn_id.clone(),
        seq: 2,
        role: MessageRole::User,
        content: vec![ContentPart::Text("Hi".to_owned())],
        reasoning: None,
        tool_call_id: None,
        tool_name: None,
        created_at: now,
    };
    let dto = MessageDto::from(&message);
    let roundtrip = veyra_core::conversation::Message::try_from(dto).expect("convert");
    assert_eq!(roundtrip, message);

    let turn = veyra_core::conversation::Turn {
        id: turn_id,
        conversation_id,
        seq: 1,
        model_identity_id: identity_id,
        installation_id: Some(installation_id),
        profile_id: Some(profile_id),
        input_modality: InputModality::Text,
        status: TurnStatus::Failed,
        finish_reason: Some(FinishReason::Stop),
        error: Some(WireError::new("internal_error", "safe", false, None)),
        usage: None,
        created_at: now,
        started_at: Some(now),
        completed_at: Some(now),
    };
    let dto = TurnDto::from(&turn);
    assert_eq!(veyra_core::conversation::Turn::from(dto), turn);

    let request_id = RequestId::parse("req_00000000-0000-7000-8000-000000000001").expect("req");
    let decision = veyra_protocol::PermissionDecisionRequest {
        request_id,
        decision: veyra_core::permissions::PermissionDecision::AllowOnce,
    };
    let value = serde_json::to_value(&decision).expect("serialize");
    assert_eq!(value["decision"]["type"], "allow_once");

    let _ = SseEvent::default();
}
