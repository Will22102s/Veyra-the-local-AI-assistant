-- Veyra provisional, unfrozen schema v1 (M1-04 / WP-R2).
--
-- Database at-rest encryption is NOT implemented (D-07 / ADR-0011 remain open).
-- No real user data may be stored until D-07 is decided. Column names, constraints
-- and indexes may change before schema v1 is frozen.

CREATE TABLE model_identity (
    id TEXT PRIMARY KEY,
    source TEXT NOT NULL CHECK (source IN ('huggingface', 'local_file')),
    repo_id TEXT NULL,
    revision TEXT NULL,
    artifact_path TEXT NOT NULL,
    artifact_sha256 TEXT NOT NULL,
    artifact_size_bytes INTEGER NOT NULL,
    artifact_manifest_json TEXT NOT NULL,
    artifact_manifest_sha256 TEXT NOT NULL,
    hash_source TEXT NOT NULL CHECK (hash_source IN ('publisher_lfs', 'locally_computed')),
    format TEXT NOT NULL CHECK (format IN ('gguf', 'safetensors', 'onnx')),
    role TEXT NOT NULL CHECK (role IN ('llm', 'stt', 'tts', 'embedding', 'vision_projector')),
    architecture TEXT NULL,
    quantization TEXT NULL,
    parameter_count INTEGER NULL,
    context_length INTEGER NULL,
    license_id TEXT NULL,
    license_name TEXT NULL,
    license_url TEXT NULL,
    license_gated TEXT NOT NULL CHECK (license_gated IN ('not_gated', 'auto', 'manual')),
    metadata_json TEXT NOT NULL DEFAULT '{}',
    created_at INTEGER NOT NULL,
    UNIQUE (
        source,
        repo_id,
        revision,
        artifact_path,
        artifact_sha256,
        artifact_manifest_sha256,
        format,
        role,
        architecture
    )
);

CREATE TABLE installation (
    id TEXT PRIMARY KEY,
    identity_id TEXT NOT NULL REFERENCES model_identity(id),
    role TEXT NOT NULL CHECK (role IN ('llm', 'stt', 'tts', 'embedding', 'vision_projector')),
    display_name TEXT NOT NULL,
    enabled INTEGER NOT NULL CHECK (enabled IN (0, 1)),
    default_for_json TEXT NOT NULL,
    local_rel_path TEXT NOT NULL,
    verification_state TEXT NOT NULL CHECK (verification_state IN ('verified', 'missing', 'corrupt')),
    verified_sha256 TEXT NULL,
    verified_at INTEGER NULL,
    installed_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX idx_installation_identity ON installation(identity_id);
CREATE INDEX idx_installation_display_name ON installation(display_name);

CREATE TABLE hardware_profile_cache (
    id TEXT PRIMARY KEY,
    target_device_id TEXT NOT NULL,
    profile_version INTEGER NOT NULL,
    profile_json TEXT NOT NULL,
    captured_at INTEGER NOT NULL,
    fingerprint TEXT NOT NULL
);

CREATE TABLE host_identity (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    host_id TEXT NOT NULL UNIQUE,
    public_key TEXT NOT NULL,
    key_fingerprint TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    key_storage TEXT NOT NULL CHECK (key_storage IN ('os_keychain', 'file_fallback'))
);

CREATE TABLE device (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    public_key TEXT NOT NULL,
    scopes_json TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last_seen_at INTEGER NULL,
    revoked_at INTEGER NULL,
    paired_by TEXT NOT NULL
);

CREATE TABLE pairing_session (
    id TEXT PRIMARY KEY,
    secret_hash TEXT NOT NULL,
    short_code_hash TEXT NULL,
    state TEXT NOT NULL,
    attempts INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    consumed_at INTEGER NULL
);

CREATE TABLE session (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES device(id) ON DELETE CASCADE,
    issued_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    revoked_at INTEGER NULL,
    last_used_at INTEGER NULL
);

CREATE INDEX idx_session_device ON session(device_id);

CREATE TABLE device_sync_state (
    device_id TEXT NOT NULL REFERENCES device(id) ON DELETE CASCADE,
    conversation_id TEXT NOT NULL REFERENCES conversation(id) ON DELETE CASCADE,
    last_delivered_seq INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (device_id, conversation_id)
);

CREATE TABLE assistant_profile (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('general', 'coding', 'custom')),
    system_instructions TEXT NULL,
    bindings_json TEXT NOT NULL,
    voice_input_json TEXT NOT NULL,
    voice_output_json TEXT NOT NULL,
    tool_policy_json TEXT NOT NULL,
    memory_enabled INTEGER NOT NULL CHECK (memory_enabled IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE conversation (
    id TEXT PRIMARY KEY,
    title TEXT NULL,
    profile_id TEXT NULL REFERENCES assistant_profile(id) ON DELETE SET NULL,
    last_seq INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    deleted_at INTEGER NULL
);

CREATE INDEX idx_conversation_updated_at ON conversation(updated_at);

CREATE TABLE turn (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversation(id) ON DELETE CASCADE,
    seq INTEGER NOT NULL,
    installation_id TEXT NULL REFERENCES installation(id) ON DELETE SET NULL,
    model_identity_id TEXT NOT NULL,
    profile_id TEXT NULL,
    input_modality TEXT NOT NULL CHECK (input_modality IN ('text', 'voice')),
    status TEXT NOT NULL CHECK (status IN ('queued', 'running', 'completed', 'cancelled', 'failed', 'interrupted')),
    finish_reason TEXT NULL,
    error_code TEXT NULL,
    error_message TEXT NULL,
    error_retryable INTEGER NULL,
    error_details_json TEXT NULL,
    prompt_tokens INTEGER NULL,
    completion_tokens INTEGER NULL,
    total_tokens INTEGER NULL,
    created_at INTEGER NOT NULL,
    started_at INTEGER NULL,
    completed_at INTEGER NULL,
    UNIQUE (conversation_id, seq)
);

CREATE INDEX idx_turn_status ON turn(status);

CREATE TABLE message (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversation(id) ON DELETE CASCADE,
    turn_id TEXT NOT NULL REFERENCES turn(id) ON DELETE CASCADE,
    seq INTEGER NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('user', 'assistant', 'tool', 'system')),
    content_json TEXT NOT NULL,
    reasoning_text TEXT NULL,
    tool_call_id TEXT NULL,
    tool_name TEXT NULL,
    created_at INTEGER NOT NULL,
    UNIQUE (conversation_id, seq)
);

CREATE INDEX idx_message_turn ON message(turn_id);

CREATE TABLE memory_item (
    id TEXT PRIMARY KEY,
    scope TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('fact', 'preference', 'summary')),
    content TEXT NOT NULL,
    source_conversation_id TEXT NULL REFERENCES conversation(id) ON DELETE SET NULL,
    source_turn_id TEXT NULL REFERENCES turn(id) ON DELETE SET NULL,
    confidence REAL NULL,
    sensitivity TEXT NOT NULL CHECK (sensitivity IN ('normal', 'sensitive')),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    last_accessed_at INTEGER NULL
);

CREATE INDEX idx_memory_item_scope ON memory_item(scope);

CREATE TABLE permission_grant (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES device(id),
    tool TEXT NOT NULL,
    action TEXT NOT NULL,
    scope_json TEXT NOT NULL,
    risk TEXT NOT NULL CHECK (risk IN ('low', 'medium', 'high')),
    granted_at INTEGER NOT NULL,
    expires_at INTEGER NULL,
    revoked_at INTEGER NULL,
    granted_by_device_id TEXT NULL
);

CREATE INDEX idx_permission_grant_device ON permission_grant(device_id);

CREATE TABLE tool_audit_log (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NULL,
    turn_id TEXT NULL,
    device_id TEXT NULL,
    tool TEXT NOT NULL,
    action TEXT NOT NULL,
    scope_json TEXT NULL,
    decision TEXT NOT NULL,
    outcome TEXT NOT NULL,
    summary TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX idx_tool_audit_conversation ON tool_audit_log(conversation_id, created_at);

-- Append-only triggers are application-integrity controls, not tamper-proof logging
-- against a direct database writer (a schema owner can drop or modify triggers).
CREATE TRIGGER tool_audit_log_no_update
BEFORE UPDATE ON tool_audit_log
BEGIN
    SELECT RAISE(ABORT, 'tool_audit_log is append-only');
END;

CREATE TRIGGER tool_audit_log_no_delete
BEFORE DELETE ON tool_audit_log
BEGIN
    SELECT RAISE(ABORT, 'tool_audit_log is append-only');
END;

CREATE TRIGGER tool_audit_log_no_replace
BEFORE INSERT ON tool_audit_log
WHEN EXISTS (SELECT 1 FROM tool_audit_log WHERE id = NEW.id)
BEGIN
    SELECT RAISE(ABORT, 'tool_audit_log is append-only');
END;

CREATE TABLE setting (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE audit_event (
    id TEXT PRIMARY KEY,
    ts INTEGER NOT NULL,
    actor TEXT NOT NULL,
    kind TEXT NOT NULL,
    summary_json TEXT NOT NULL
);

CREATE INDEX idx_audit_event_ts ON audit_event(ts, id);

CREATE TRIGGER audit_event_no_update
BEFORE UPDATE ON audit_event
BEGIN
    SELECT RAISE(ABORT, 'audit_event is append-only');
END;

CREATE TRIGGER audit_event_no_delete
BEFORE DELETE ON audit_event
BEGIN
    SELECT RAISE(ABORT, 'audit_event is append-only');
END;

CREATE TRIGGER audit_event_no_replace
BEFORE INSERT ON audit_event
WHEN EXISTS (SELECT 1 FROM audit_event WHERE id = NEW.id)
BEGIN
    SELECT RAISE(ABORT, 'audit_event is append-only');
END;

CREATE TABLE license_acceptance (
    id TEXT PRIMARY KEY,
    identity_id TEXT NOT NULL REFERENCES model_identity(id),
    revision TEXT NULL,
    license_id TEXT NOT NULL,
    license_name TEXT NULL,
    license_url TEXT NULL,
    accepted_at INTEGER NOT NULL,
    accepted_by_actor TEXT NOT NULL,
    accepted_via TEXT NOT NULL,
    license_text_hash TEXT NULL
);

CREATE UNIQUE INDEX idx_license_acceptance_unique
    ON license_acceptance (identity_id, IFNULL(revision, ''), license_id, accepted_by_actor);

CREATE TABLE selection_session (
    id TEXT PRIMARY KEY,
    target_device_kind TEXT NOT NULL,
    target_device_id TEXT NOT NULL,
    target_hardware_profile_id TEXT NOT NULL,
    target_hardware_fingerprint TEXT NOT NULL,
    profile_id TEXT NULL,
    role TEXT NOT NULL CHECK (role IN ('llm', 'stt', 'tts', 'embedding', 'vision_projector')),
    mode TEXT NOT NULL CHECK (mode IN ('hardware_recommended', 'manual_search', 'local_import')),
    state TEXT NOT NULL CHECK (state IN ('draft', 'candidates_ready', 'candidate_chosen', 'preflight_passed', 'confirmed', 'downloading', 'verifying', 'installed', 'cancelled', 'failed')),
    candidates_json TEXT NOT NULL DEFAULT '[]',
    chosen_json TEXT NULL,
    estimate_json TEXT NULL,
    estimate_inputs_json TEXT NULL,
    preflight_json TEXT NULL,
    install_plan_json TEXT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL
);

CREATE INDEX idx_selection_session_state ON selection_session(state);

CREATE TABLE installation_estimate_snapshot (
    id TEXT PRIMARY KEY,
    installation_id TEXT NULL,
    selection_session_id TEXT NULL,
    estimator_version TEXT NOT NULL,
    policy_version TEXT NOT NULL,
    estimate_json TEXT NOT NULL,
    estimate_inputs_json TEXT NOT NULL,
    assumptions_json TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    CHECK (installation_id IS NOT NULL OR selection_session_id IS NOT NULL)
);

CREATE INDEX idx_estimate_snapshot_installation ON installation_estimate_snapshot(installation_id);
CREATE INDEX idx_estimate_snapshot_session ON installation_estimate_snapshot(selection_session_id);

CREATE TABLE idempotency_key (
    device_id TEXT NOT NULL,
    endpoint TEXT NOT NULL,
    key TEXT NOT NULL,
    request_hash TEXT NOT NULL,
    response_json TEXT NULL,
    turn_id TEXT NULL,
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    PRIMARY KEY (device_id, endpoint, key)
);

CREATE INDEX idx_idempotency_expires ON idempotency_key(expires_at);

CREATE TABLE metadata_cache (
    source TEXT NOT NULL,
    repo_id TEXT NOT NULL,
    revision TEXT NOT NULL,
    metadata_json TEXT NOT NULL,
    fetched_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    PRIMARY KEY (source, repo_id, revision)
);
