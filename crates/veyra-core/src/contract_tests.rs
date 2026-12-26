//! Contract tests for the core ports, fakes and M1-08 selection invariants.
//!
//! These tests run in unit-test builds (`cfg(test)`) and exercise the in-memory fakes
//! in [`crate::testing`] without network, runtime or OS dependencies.

use std::sync::Arc;

use futures::StreamExt;
use futures::executor::block_on;
use serde_json::json;
use tokio_util::sync::CancellationToken;

use crate::capabilities::{RuntimeCapabilities, RuntimeDescriptor, RuntimeKind};
use crate::conversation::{
    ConversationFilter, MessageRole, NewConversation, NewMessage, Turn, TurnStatus,
};
use crate::error::VeyraError;
use crate::ids::{ConfirmationId, RequestId, TurnId};
use crate::inference::{InferenceEvent, InferenceRequest, SamplingParams, ToolChoice};
use crate::memory::{
    MemoryFilter, MemoryKind, MemoryPatch, MemoryScope, NewMemoryItem, RetrievalRequest,
    Sensitivity,
};
use crate::permissions::{
    PermissionDecision, PermissionRequest, PermissionScope, RiskLevel, ToolContext, ToolDescriptor,
    ToolPolicy,
};
use crate::ports::InferenceRuntime;
use crate::ports::{
    Clock, ConversationStore, DownloadManager, HardwareProbe, MemoryStore, ModelRegistry,
    ModelSource, PermissionGate, ResourceEstimator, SecretStore, SelectionService, ToolExecutor,
    ToolRegistry, VerificationService,
};
use crate::profile::{AssistantProfile, ProfileKind};
use crate::selection::{
    Actor, ArtifactSpec, DownloadJobState, EstimateInput, EstimateSource, FitClass,
    ModelSearchQuery, SelectionState, VerifiedRegistration,
};
use crate::testing::{
    FakeClock, FakeHardwareProbe, FakeIdGenerator, FakeResourceEstimator, FakeTool,
    FakeVerificationService, InMemoryConversationStore, InMemoryDownloadManager,
    InMemoryMemoryStore, InMemoryModelRegistry, InMemoryModelSource, InMemoryPermissionGate,
    InMemorySecretStore, InMemorySelectionService, InMemoryToolExecutor, InMemoryToolRegistry,
    StubInferenceRuntime, fixture_candidate, fixture_hardware_profile, fixture_installation,
    fixture_license_acceptance, fixture_model_identity, fixture_runtime_capabilities,
    fixture_runtime_descriptor, fixture_selection_session_request, fixture_staged_artifact,
    fixture_target,
};

fn clock() -> Arc<FakeClock> {
    Arc::new(FakeClock::new(
        std::time::UNIX_EPOCH + std::time::Duration::from_hours(490_896),
    ))
}

fn ids() -> Arc<FakeIdGenerator> {
    Arc::new(FakeIdGenerator::new("test"))
}

#[test]
#[allow(clippy::too_many_lines)]
fn conversation_store_contract_sequence_transitions_and_cascade() {
    block_on(async {
        let store = InMemoryConversationStore::new(clock(), ids());
        let conversation = store
            .create_conversation(NewConversation {
                title: Some("Test".to_owned()),
                profile_id: None,
            })
            .await
            .expect("create conversation");
        assert_eq!(conversation.last_seq, 0);

        let now = Clock::now(clock().as_ref());
        let identity = fixture_model_identity(now);
        let turn = Turn {
            id: TurnId::new_v7(ids().as_ref()),
            conversation_id: conversation.id.clone(),
            seq: 0,
            model_identity_id: identity.id.clone(),
            installation_id: None,
            profile_id: None,
            input_modality: crate::conversation::InputModality::Text,
            status: TurnStatus::Queued,
            finish_reason: None,
            error: None,
            usage: None,
            created_at: now,
            started_at: None,
            completed_at: None,
        };
        store.upsert_turn(turn.clone()).await.expect("insert turn");
        let stored = store
            .get_turn(&turn.id)
            .await
            .expect("get turn")
            .expect("turn exists");
        assert_eq!(stored.seq, 1);

        let message = store
            .append_message(NewMessage::text(
                conversation.id.clone(),
                turn.id.clone(),
                MessageRole::User,
                "Hello",
            ))
            .await
            .expect("append message");
        assert_eq!(message.seq, 2);

        assert!(
            store
                .transition_turn(&turn.id, &[TurnStatus::Queued], TurnStatus::Running)
                .await
                .expect("transition")
        );
        assert!(
            store
                .transition_turn(&turn.id, &[TurnStatus::Running], TurnStatus::Completed)
                .await
                .expect("transition")
        );
        assert!(
            !store
                .transition_turn(&turn.id, &[TurnStatus::Completed], TurnStatus::Cancelled)
                .await
                .expect("guarded transition")
        );
        assert_eq!(
            store
                .get_turn(&turn.id)
                .await
                .expect("get turn")
                .expect("turn exists")
                .status,
            TurnStatus::Completed
        );

        let messages = store
            .messages_after(&conversation.id, 1, 10)
            .await
            .expect("messages");
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].content[0].as_text(), "Hello");

        let listed = store
            .list_conversations(ConversationFilter::default())
            .await
            .expect("list");
        assert_eq!(listed.len(), 1);

        store
            .delete_conversation(&conversation.id)
            .await
            .expect("delete");
        assert!(
            store
                .get_conversation(&conversation.id)
                .await
                .expect("get")
                .is_none()
        );
        assert_eq!(
            store
                .messages_after(&conversation.id, 0, 10)
                .await
                .expect("messages"),
            Vec::new()
        );
        assert_eq!(
            store
                .list_turns_by_status(TurnStatus::Completed)
                .await
                .expect("turns"),
            Vec::new()
        );
    });
}

#[test]
fn memory_store_contract_scoped_keyword_retrieval() {
    block_on(async {
        let store = InMemoryMemoryStore::new(clock(), ids());
        let item = store
            .remember(NewMemoryItem {
                scope: MemoryScope::Global,
                kind: MemoryKind::Fact,
                content: "The user prefers dark mode".to_owned(),
                source_conversation_id: None,
                source_turn_id: None,
                confidence: None,
                sensitivity: Sensitivity::Normal,
            })
            .await
            .expect("remember");
        assert!(
            store
                .remember(NewMemoryItem {
                    scope: MemoryScope::Global,
                    kind: MemoryKind::Fact,
                    content: "   ".to_owned(),
                    source_conversation_id: None,
                    source_turn_id: None,
                    confidence: None,
                    sensitivity: Sensitivity::Normal,
                })
                .await
                .is_err()
        );

        let results = store
            .retrieve(RetrievalRequest {
                query: "DARK".to_owned(),
                scope: None,
                limit: 5,
                threshold: Some(0.5),
                embedding_model: None,
            })
            .await
            .expect("retrieve");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].item.id, item.id);
        assert_eq!(results[0].provenance, "keyword");

        let updated = store
            .update(
                &item.id,
                MemoryPatch {
                    content: Some("The user prefers light mode".to_owned()),
                    sensitivity: Some(Sensitivity::Sensitive),
                },
            )
            .await
            .expect("update");
        assert_eq!(updated.sensitivity, Sensitivity::Sensitive);
        assert_eq!(
            store
                .list(MemoryFilter {
                    scope: Some(MemoryScope::Global),
                    kind: Some(MemoryKind::Fact),
                })
                .await
                .expect("list")
                .len(),
            1
        );
        store.delete(&item.id).await.expect("delete");
        assert!(store.delete(&item.id).await.is_err());
    });
}

#[test]
fn permission_gate_contract_deny_default_cancel_and_high_risk() {
    block_on(async {
        let gate = InMemoryPermissionGate::new(clock(), PermissionDecision::Deny { reason: None });
        let request = PermissionRequest {
            request_id: RequestId::parse("req_00000000-0000-7000-8000-000000000001")
                .expect("request id"),
            origin_device_id: crate::ids::DeviceId::parse("dev_0123456789abcdef0123456789abcdef")
                .expect("device"),
            conversation_id: crate::ids::ConversationId::parse(
                "00000000-0000-7000-8000-000000000001",
            )
            .expect("conversation"),
            turn_id: crate::ids::TurnId::parse("00000000-0000-7000-8000-000000000002")
                .expect("turn"),
            tool: "time.now".to_owned(),
            action: "read".to_owned(),
            scope: PermissionScope::ClipboardRead,
            risk: RiskLevel::Low,
            summary: "Read clipboard".to_owned(),
            arguments_preview: None,
        };
        let denied = gate
            .authorize(request.clone(), CancellationToken::new())
            .await
            .expect("authorize");
        assert!(matches!(denied, PermissionDecision::Deny { .. }));

        let cancelled = CancellationToken::new();
        cancelled.cancel();
        assert!(matches!(
            gate.authorize(request.clone(), cancelled).await,
            Err(VeyraError::Cancelled(_))
        ));

        let scope_gate = InMemoryPermissionGate::new(
            clock(),
            PermissionDecision::AllowForScope { expires_at: None },
        );
        let high_risk = PermissionRequest {
            risk: RiskLevel::High,
            ..request
        };
        let decision = scope_gate
            .authorize(high_risk, CancellationToken::new())
            .await
            .expect("authorize");
        assert!(matches!(decision, PermissionDecision::Deny { .. }));
        assert_eq!(scope_gate.list_grants().await.expect("grants"), Vec::new());
        let grant_id =
            crate::ids::GrantId::parse("grt_00000000-0000-7000-8000-000000000001").expect("grant");
        assert!(scope_gate.revoke(&grant_id).await.is_err());
    });
}

#[test]
fn tool_registry_and_executor_contract() {
    block_on(async {
        let registry = Arc::new(InMemoryToolRegistry::new());
        let tool = FakeTool::new(
            ToolDescriptor {
                name: "time.now".to_owned(),
                description: "Current time".to_owned(),
                input_schema: json!({"type": "object"}),
                required_permissions: Vec::new(),
                risk: RiskLevel::Low,
                reversible: true,
            },
            crate::permissions::ToolOutput::text("2026-01-01T00:00:00.000Z"),
        );
        registry.register(Arc::new(tool)).expect("register");
        let duplicate = FakeTool::new(
            ToolDescriptor {
                name: "time.now".to_owned(),
                description: "Dup".to_owned(),
                input_schema: json!({"type": "object"}),
                required_permissions: Vec::new(),
                risk: RiskLevel::Low,
                reversible: true,
            },
            crate::permissions::ToolOutput::text("dup"),
        );
        assert!(registry.register(Arc::new(duplicate)).is_err());

        let empty_policy = ToolPolicy::default();
        assert_eq!(registry.descriptors(&empty_policy), Vec::new());
        let policy = ToolPolicy {
            allowed_tools: vec!["time.now".to_owned()],
            default_mode: crate::permissions::PermissionMode::Ask,
        };
        assert_eq!(registry.descriptors(&policy).len(), 1);
        assert!(registry.get("time.now").is_some());
        assert!(registry.get("missing").is_none());

        let executor = InMemoryToolExecutor::new(registry);
        let ctx = ToolContext {
            request_id: RequestId::parse("req_00000000-0000-7000-8000-000000000001")
                .expect("request"),
            conversation_id: crate::ids::ConversationId::parse(
                "00000000-0000-7000-8000-000000000001",
            )
            .expect("conversation"),
            turn_id: crate::ids::TurnId::parse("00000000-0000-7000-8000-000000000002")
                .expect("turn"),
            origin_device_id: crate::ids::DeviceId::parse("dev_0123456789abcdef0123456789abcdef")
                .expect("device"),
        };
        let output = executor
            .execute("time.now", ctx.clone(), json!({}))
            .await
            .expect("execute");
        assert_eq!(output.content, "2026-01-01T00:00:00.000Z");
        assert!(executor.execute("missing", ctx, json!({})).await.is_err());
    });
}

#[test]
#[allow(clippy::too_many_lines)]
fn selection_contract_no_download_without_confirmed_plan_and_stale_invalidation() {
    block_on(async {
        let clock = clock();
        let ids = ids();
        let hardware = fixture_hardware_profile(clock.as_ref(), ids.as_ref());
        let target = fixture_target(ids.as_ref(), &hardware);
        let estimator = Arc::new(FakeResourceEstimator::new(
            "est-test-v1",
            FitClass::Comfortable,
        ));
        let selection = Arc::new(InMemorySelectionService::new(
            clock.clone(),
            ids.clone(),
            estimator,
            hardware,
            fixture_runtime_capabilities(),
            fixture_runtime_descriptor(),
            "policy-v1",
        ));
        let downloads = InMemoryDownloadManager::new(selection.clone(), clock.clone(), ids.clone());

        // No plan can be downloaded before confirmation.
        let unknown = ConfirmationId::parse("conf_00000000-0000-7000-8000-000000000001")
            .expect("confirmation");
        assert!(downloads.start(&unknown).await.is_err());

        let session = selection
            .create_session(fixture_selection_session_request(target.clone()))
            .await
            .expect("create session");
        assert_eq!(session.state, SelectionState::Draft);

        // Confirm before choose/preflight fails.
        assert!(
            selection
                .confirm(&session.id, Actor::LocalAdmin, None)
                .await
                .is_err()
        );

        // Candidate role mismatch is rejected.
        let mut wrong_role = fixture_candidate();
        wrong_role.role = crate::model::ModelRole::Stt;
        assert!(selection.choose(&session.id, wrong_role).await.is_err());

        let chosen = selection
            .choose(&session.id, fixture_candidate())
            .await
            .expect("choose");
        assert_eq!(chosen.state, SelectionState::CandidateChosen);
        let estimate = chosen.estimate.clone().expect("estimate");
        assert_eq!(estimate.estimator_version, "est-test-v1");
        assert_eq!(estimate.policy_version, "policy-v1");
        assert_eq!(estimate.download.bytes, Some(1024));
        assert_eq!(estimate.performance.source, EstimateSource::Unknown);
        assert!(estimate.performance.ttft_ms.is_none());

        // Confirm before preflight fails.
        assert!(
            selection
                .confirm(&session.id, Actor::LocalAdmin, None)
                .await
                .is_err()
        );

        let preflight = selection.preflight(&session.id).await.expect("preflight");
        assert!(preflight.ok);
        assert!(
            preflight
                .warnings
                .iter()
                .any(|warning| warning.code == "performance_unmeasured")
        );
        assert_eq!(
            selection.session(&session.id).await.expect("session").state,
            SelectionState::PreflightPassed
        );

        let license = fixture_license_acceptance(Clock::now(clock.as_ref()));
        let plan = selection
            .confirm(&session.id, Actor::LocalAdmin, Some(license.clone()))
            .await
            .expect("confirm");
        assert_eq!(plan.confirmed_by, Actor::LocalAdmin);
        assert_eq!(plan.license_acceptance, Some(license));
        assert_eq!(plan.artifacts.len(), 1);
        assert_eq!(plan.artifacts[0].size_bytes, 1024);
        assert!(selection.get_plan(&plan.id).is_some());

        // Download starts only with the persisted confirmed plan.
        let job = downloads.start(&plan.id).await.expect("start download");
        assert_eq!(job.state, DownloadJobState::Queued);
        assert_eq!(job.confirmation_id, plan.id);
        assert_eq!(job.bytes_total, Some(1024));
        downloads.pause(&job.id).await.expect("pause");
        assert_eq!(
            downloads.job(&job.id).await.expect("job").state,
            DownloadJobState::Paused
        );
        downloads.resume(&job.id).await.expect("resume");
        downloads.cancel(&job.id, true).await.expect("cancel");
        assert_eq!(
            downloads.job(&job.id).await.expect("job").state,
            DownloadJobState::Cancelled
        );
        assert!(downloads.pause(&job.id).await.is_err());

        // Stale hardware fingerprint invalidates the estimate and blocks new downloads.
        let second_session = selection
            .create_session(fixture_selection_session_request(target))
            .await
            .expect("session");
        selection
            .choose(&second_session.id, fixture_candidate())
            .await
            .expect("choose");
        selection
            .preflight(&second_session.id)
            .await
            .expect("preflight");
        selection.set_current_hardware_fingerprint("changed-hardware");
        assert!(matches!(
            selection
                .confirm(&second_session.id, Actor::LocalAdmin, None)
                .await,
            Err(VeyraError::Conflict(code)) if code == "selection_stale"
        ));
        let stale_preflight = selection
            .preflight(&second_session.id)
            .await
            .expect("stale preflight");
        assert!(!stale_preflight.ok);
        assert!(
            stale_preflight
                .blockers
                .iter()
                .any(|blocker| blocker.code == "selection_stale")
        );
        assert!(downloads.start(&plan.id).await.is_err());
    });
}

#[test]
fn selection_preflight_blocker_prevents_confirmation() {
    block_on(async {
        let clock = clock();
        let ids = ids();
        let hardware = fixture_hardware_profile(clock.as_ref(), ids.as_ref());
        let target = fixture_target(ids.as_ref(), &hardware);
        let estimator = Arc::new(FakeResourceEstimator::new(
            "est-test-v1",
            FitClass::WillNotFit,
        ));
        let selection = InMemorySelectionService::new(
            clock,
            ids,
            estimator,
            hardware,
            fixture_runtime_capabilities(),
            fixture_runtime_descriptor(),
            "policy-v1",
        );
        let session = selection
            .create_session(fixture_selection_session_request(target))
            .await
            .expect("session");
        selection
            .choose(&session.id, fixture_candidate())
            .await
            .expect("choose");
        let preflight = selection.preflight(&session.id).await.expect("preflight");
        assert!(!preflight.ok);
        assert!(
            preflight
                .blockers
                .iter()
                .any(|blocker| blocker.code == "insufficient_memory")
        );
        assert!(
            selection
                .confirm(&session.id, Actor::LocalAdmin, None)
                .await
                .is_err()
        );
        assert_eq!(
            selection.session(&session.id).await.expect("session").state,
            SelectionState::CandidateChosen
        );
    });
}

#[test]
fn estimator_fake_is_deterministic_per_version() {
    let clock = clock();
    let ids = ids();
    let hardware = fixture_hardware_profile(clock.as_ref(), ids.as_ref());
    let target = fixture_target(ids.as_ref(), &hardware);
    let estimator = FakeResourceEstimator::new("est-test-v1", FitClass::Comfortable);
    let now = Clock::now(clock.as_ref());
    let input = EstimateInput {
        candidate: fixture_candidate(),
        artifact_metadata: crate::selection::ModelArtifactMetadata {
            file_size_bytes: Some(1024),
            format: Some(crate::model::ModelFormat::Gguf),
            ..crate::selection::ModelArtifactMetadata::default()
        },
        hardware,
        target,
        runtime: fixture_runtime_capabilities(),
        calibration: crate::selection::CalibrationSnapshot::default(),
        policy: crate::selection::EstimationPolicy {
            policy_version: "policy-v1".to_owned(),
        },
        now,
    };
    let first = estimator.estimate(input.clone()).expect("estimate");
    let second = estimator.estimate(input).expect("estimate");
    assert_eq!(first, second);
    assert_eq!(estimator.estimator_version(), "est-test-v1");

    let other_version = FakeResourceEstimator::new("est-test-v2", FitClass::Comfortable);
    let third = other_version
        .estimate(EstimateInput {
            candidate: fixture_candidate(),
            artifact_metadata: crate::selection::ModelArtifactMetadata {
                file_size_bytes: Some(1024),
                format: Some(crate::model::ModelFormat::Gguf),
                ..crate::selection::ModelArtifactMetadata::default()
            },
            hardware: fixture_hardware_profile(clock.as_ref(), ids.as_ref()),
            target: fixture_target(
                ids.as_ref(),
                &fixture_hardware_profile(clock.as_ref(), ids.as_ref()),
            ),
            runtime: fixture_runtime_capabilities(),
            calibration: crate::selection::CalibrationSnapshot::default(),
            policy: crate::selection::EstimationPolicy {
                policy_version: "policy-v1".to_owned(),
            },
            now,
        })
        .expect("estimate");
    assert_eq!(third.estimator_version, "est-test-v2");
}

#[test]
fn verification_and_registration_contract() {
    block_on(async {
        let clock = clock();
        let ids = ids();
        let now = Clock::now(clock.as_ref());
        let identity = fixture_model_identity(now);
        let installation = fixture_installation(
            crate::ids::InstallationId::new_v7(ids.as_ref()),
            identity.id.clone(),
            now,
        );
        let planned = crate::selection::PlannedArtifact {
            path: identity.artifact_path.clone(),
            size_bytes: identity.artifact_size_bytes,
            expected_sha256: Some(identity.artifact_sha256.clone()),
            hash_source: Some(identity.hash_source),
        };
        let staged = fixture_staged_artifact(&planned);
        let verifier = FakeVerificationService;
        let checked = verifier.verify(&staged, &planned).expect("verify");
        assert_eq!(checked.sha256, identity.artifact_sha256);
        assert_eq!(
            checked.hash_source,
            crate::model::HashSource::LocallyComputed
        );

        let mut bad_hash = staged.clone();
        bad_hash.sha256 = Some("b".repeat(64));
        assert!(matches!(
            verifier.verify(&bad_hash, &planned),
            Err(VeyraError::Validation(code)) if code == "integrity_mismatch"
        ));
        let mut bad_size = staged;
        bad_size.size_bytes = Some(1);
        assert!(verifier.verify(&bad_size, &planned).is_err());

        let registry = InMemoryModelRegistry::new();
        assert_eq!(registry.installation_count(), 0);
        let license = fixture_license_acceptance(now);
        let registration = VerifiedRegistration {
            identity: identity.clone(),
            installation: installation.clone(),
            license_acceptance: Some(license),
            verified_artifact: checked.clone(),
        };
        let registered = registry.register(registration).await.expect("register");
        assert_eq!(registered, installation);
        assert_eq!(registry.installation_count(), 1);
        assert_eq!(registry.license_acceptances().len(), 1);
        assert_eq!(
            registry
                .get_installation(&installation.id)
                .await
                .expect("get")
                .expect("installation"),
            installation
        );
        assert_eq!(
            registry
                .get_profile(
                    &crate::ids::ProfileId::parse("prof_00000000-0000-7000-8000-000000000001")
                        .expect("profile id")
                )
                .await
                .expect("get profile"),
            None
        );

        let mut wrong_identity = identity;
        wrong_identity.role = crate::model::ModelRole::Stt;
        wrong_identity.id = wrong_identity.compute_id().expect("id");
        let bad_registration = VerifiedRegistration {
            identity: wrong_identity,
            installation: installation.clone(),
            license_acceptance: None,
            verified_artifact: checked,
        };
        assert!(registry.register(bad_registration).await.is_err());
        assert_eq!(registry.installation_count(), 1);

        let profile = AssistantProfile::new_default(
            crate::ids::ProfileId::new_v7(ids.as_ref()),
            ProfileKind::General,
            "General Assistant",
            now,
        );
        profile.validate().expect("valid profile");
        registry.insert_profile(profile.clone());
        assert_eq!(
            registry.get_profile(&profile.id).await.expect("profile"),
            Some(profile)
        );
    });
}

#[test]
fn model_source_hardware_probe_and_secret_store_fakes() {
    block_on(async {
        let repo = crate::selection::ModelRepoInfo {
            repo_id: "Qwen/Qwen3-8B-GGUF".to_owned(),
            revision_sha: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
            last_modified: None,
            gated: crate::model::GatedState::NotGated,
            private: false,
            license: Some(crate::model::LicenseInfo {
                id: "apache-2.0".to_owned(),
                name: None,
                url: None,
                gated: crate::model::GatedState::NotGated,
            }),
            tags: vec!["gguf".to_owned()],
            pipeline_tag: Some("text-generation".to_owned()),
        };
        let source = InMemoryModelSource::new(vec![repo.clone()]);
        assert_eq!(source.id(), "in-memory");
        let page = source
            .search(ModelSearchQuery {
                query: "qwen".to_owned(),
                limit: Some(10),
                ..ModelSearchQuery::default()
            })
            .await
            .expect("search");
        assert_eq!(page.items.len(), 1);
        assert!(page.next_cursor.is_none());
        assert_eq!(
            source
                .inspect("Qwen/Qwen3-8B-GGUF", repo.revision_sha.as_deref())
                .await
                .expect("inspect"),
            repo
        );
        assert!(source.inspect("missing/repo", None).await.is_err());
        let resolved = source
            .resolve_artifact(ArtifactSpec {
                repo_id: "Qwen/Qwen3-8B-GGUF".to_owned(),
                revision: "0123456789abcdef0123456789abcdef01234567".to_owned(),
                path: "model-Q4_K_M.gguf".to_owned(),
            })
            .await
            .expect("resolve");
        assert_eq!(resolved.path, "model-Q4_K_M.gguf");
        assert!(resolved.sha256.is_none());

        let clock = clock();
        let ids = ids();
        let hardware = fixture_hardware_profile(clock.as_ref(), ids.as_ref());
        let probe = FakeHardwareProbe::new(hardware.clone());
        assert_eq!(probe.profile(false).await.expect("profile"), hardware);
        assert_eq!(probe.calls(), 1);

        let secrets = InMemorySecretStore::new(crate::ports::SecretStoreCapability::None);
        let key = crate::ports::SecretKey::parse("host_identity").expect("key");
        assert!(secrets.get(&key).expect("get").is_none());
        secrets
            .set(&key, &crate::ports::SecretBytes::new(b"secret".to_vec()))
            .expect("set");
        let value = secrets.get(&key).expect("get").expect("value");
        assert_eq!(value.expose_secret(), b"secret");
        secrets.delete(&key).expect("delete");
        assert!(secrets.get(&key).expect("get").is_none());
        assert_eq!(
            secrets.capability(),
            crate::ports::SecretStoreCapability::None
        );
    });
}

#[test]
#[allow(clippy::too_many_lines)]
fn stub_runtime_stream_contract_smoke() {
    block_on(async {
        let clock = clock();
        let ids = ids();
        let now = Clock::now(clock.as_ref());
        let identity = fixture_model_identity(now);
        let installation = fixture_installation(
            crate::ids::InstallationId::new_v7(ids.as_ref()),
            identity.id.clone(),
            now,
        );
        let handle = crate::capabilities::ModelHandle {
            id: crate::ids::ModelHandleId::new_v7(ids.as_ref()),
            installation_id: installation.id.clone(),
            model_identity_id: identity.id.clone(),
        };
        let descriptor = RuntimeDescriptor {
            id: "stub".to_owned(),
            name: "Stub".to_owned(),
            version: "0.1.0".to_owned(),
            kind: RuntimeKind::Mock,
        };
        let runtime = StubInferenceRuntime::new(
            descriptor.clone(),
            handle.clone(),
            InferenceEvent::Finished {
                reason: crate::conversation::FinishReason::Stop,
            },
        );
        assert_eq!(runtime.descriptor(), descriptor);
        assert!(runtime.probe().await.expect("probe").healthy);
        let caps = runtime.capabilities(&identity).await.expect("caps");
        assert_eq!(caps, RuntimeCapabilities::minimal(4096));
        let loaded = runtime.ensure_loaded(&installation).await.expect("load");
        assert_eq!(loaded, handle);
        let request = InferenceRequest {
            request_id: RequestId::parse("req_00000000-0000-7000-8000-000000000001")
                .expect("request"),
            messages: vec![crate::inference::ChatMessage::user("Hi")],
            tools: Vec::new(),
            tool_choice: ToolChoice::Auto,
            response_format: None,
            sampling: SamplingParams::default(),
            context_window: None,
        };
        let mut stream = runtime
            .generate(&handle, request, CancellationToken::new())
            .await
            .expect("generate");
        let first = stream.next().await.expect("event");
        assert!(matches!(first, InferenceEvent::Finished { .. }));
        assert!(stream.next().await.is_none());
        assert!(
            runtime
                .count_tokens(&handle, &[], &[])
                .await
                .expect("count")
                .is_none()
        );
        assert!(matches!(
            runtime
                .embed(&handle, crate::inference::EmbedRequest { input: vec![] })
                .await,
            Err(VeyraError::Unsupported(_))
        ));
        runtime.unload(&handle).await.expect("unload");
    });
}
