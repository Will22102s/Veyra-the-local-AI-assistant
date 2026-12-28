# Veyra — WP-R6 M1-07 Acceptance Closure and D-06-Independent Contract Hardening Report

- **Status:** **WP-R6 COMPLETE — M1-07 contract/storage acceptance evidence closed; no later milestone or decision authorized.**
- **Date:** 2026-12-27
- **Work package:** Phase 1 Wave 1A — WP-R6 M1-07 Acceptance Closure and D-06-Independent Contract Hardening
- **Reviewed repository state:** branch `main`, HEAD `616c961993d1a3689385789123ad76c7d2184a91` (`docs: record WP-R3C cryptographic remediation research and alignment`), ahead 3 of `origin/main` (`4c5bd3d`)
- **Scope:** D-06-independent M1-07 acceptance evidence and contract/comment hardening only: protocol golden fixtures/tests for selection/estimate/model-card contracts, dedicated `ModelCardData` tests, voice-profile/installation-state storage tests with the M5-09 boundary, `ModelRepoInfo`/`RepositoryInfo` Phase 1 subset clarification, stale source-comment/API-doc corrections, and canonical status/docs sync. No pairing DTO/validation, crypto dependency, pairing/TLS/auth implementation, `/v1/auth/*` DTO, schema/migration/SQLCipher, host-identity behavior, inference/engine/host implementation, or ADR/decision status was changed. All changes are unstaged/uncommitted.
- **Related:** [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [status/CURRENT_STATUS.md](../status/CURRENT_STATUS.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [ADR_INDEX.md](../ADR_INDEX.md), [WP_R4_M1_M2_INTEGRATION_REVIEW.md](WP_R4_M1_M2_INTEGRATION_REVIEW.md), [WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md), [ADR-0015](../adr/ADR-0015-model-intelligence-responsibility-separation.md), [ADR-0018](../adr/ADR-0018-phase1-model-selection-contract-subset.md)

> **Purpose:** close the M1-07 evidence gaps identified by WP-R4/WP-R5 and clean up D-06-independent stale comments/contract-subset wording without implementing later milestones, changing owner decisions, or bypassing gates. This report records actual commands/results, including the `cargo deny check` advisory failure found during verification.

---

## 1. Executive verdict

**WP-R6 is COMPLETE for its authorized scope.** M1-07's contract/storage acceptance evidence gaps are closed:

| Area | Verdict | Evidence |
|---|---|---|
| **Protocol selection/estimate/model-card golden fixtures/tests** | **CLOSED** | 5 new fixtures (`candidate_ref`, `target_device_ref`, `estimate_inputs_snapshot`, `resource_estimate`, `model_card_data`) and 4 new golden tests in `crates/veyra-protocol/tests/golden.rs` (11 golden tests total) |
| **`ModelCardData` dedicated tests** | **CLOSED** | 3 new core unit tests in `crates/veyra-core/src/selection.rs`: full construction/round-trip with `Unrated`, optional-field omission/no-fabricated-values, and Phase 1 repository subset round-trip |
| **Voice profile/storage evidence + M5-09 boundary** | **CLOSED at M1 scope** | New storage test in `crates/veyra-storage/tests/models_profiles.rs` proves missing/corrupt bound STT/TTS rejects only that voice-binding profile save while text chat and independent voice capabilities remain saveable; runtime engine behavior remains **M5-09, not implemented** |
| **`ModelRepoInfo`/`RepositoryInfo` contract clarification** | **CLOSED as documented Phase 1 subset** | Doc comments in `selection.rs` + `INTERFACE_CONTRACTS.md` §6.1/§7 explicitly list implemented vs deferred fields; no public type/field change; richer metadata remains M3-06/M3-10 |
| **Stale source-comment/API-doc cleanup** | **CLOSED for Rust source** | `ErrorCode` HTTP-status docs/test, pairing module status, DTO/domain wording, D-15/D-07/D-22 storage/platform/ports comments, `set_setting`, `put_host_identity` warning, `SecretBytes` zeroization wording qualified; migration `0001` SQL comment intentionally untouched (checksum/schema boundary) |
| **Dual-toolchain verification** | **PASS except `cargo deny` advisories** | Rust 1.95.0 and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`): fmt/clippy/tests/docs pass — **231 passed, 0 failed, 1 ignored** default and `--no-default-features`; platform-only `-p veyra-platform --no-default-features` **59 passed, 0 failed, 0 ignored**. **`cargo deny check` fails advisories on pre-existing `zbus 5.19.0` (`RUSTSEC-2026-0724`)**; bans/licenses/sources ok; no Cargo/deny/CI/toolchain change in WP-R6 |
| **Independent reviews** | **4 read-only reviewers completed** | Protocol fixtures, core/storage tests, contract/comments, security boundaries; blocking clippy findings fixed without lint suppression; minor accuracy notes addressed; security reviewer verdict **PASS with limitations** |

**M1-07 acceptance status:** contract/storage acceptance evidence is closed for M1 scope, with end-to-end runtime voice-blocked-only behavior explicitly owned by **M5-09** (engine not implemented). **M1 itself remains PARTIAL / NOT COMPLETE** because of still-open gates: D-07 conditionally approved but **NOT closed** / ADR-0011 **Proposed** / schema v1 unfrozen; schema v1 conflicts (D-15 memory-only pairing, D-22 host-identity upsert, device/session/audit/origin gaps) and future additive migration `0002`; M1-06 platform conditions; current HEAD unpushed with no remote CI. **M2 remains PARTIAL / NOT COMPLETE.** No milestone was promoted and no decision/gate was closed.

**New supply-chain finding (pre-existing dependency, not caused by WP-R6):** `cargo deny check` now reports `RUSTSEC-2026-0724` against `zbus 5.19.0` (via `secret-service 5.2.0` / `zbus-secret-service-keyring-store 1.0.1` / `veyra-platform` / `veyra-hostd`). WP-R4's earlier `cargo deny` pass used the advisory database available then; the current run fails `advisories` while `bans`, `licenses` and `sources` pass. WP-R6 changed no Cargo manifest, lockfile, `deny.toml`, or dependency. This requires owner supply-chain follow-up (assess/update the dependency or record an approved exception/decision) before claiming a clean supply-chain gate.

---

## 2. HEAD and working-tree baseline

Verified before WP-R6 edits (2026-12-27):

| Item | Value |
|---|---|
| Branch | `main` |
| HEAD | `616c961993d1a3689385789123ad76c7d2184a91` — `docs: record WP-R3C cryptographic remediation research and alignment` |
| Tracking | `main...origin/main [ahead 3]`; `origin/main` = `4c5bd3d` |
| Unpushed local commits | `40fb029` (M1-06), `3e51dbb` (WP-R3B), `616c961` (WP-R3C) |
| Pre-existing tracked modifications | `.obsidian/app.json`, `.obsidian/appearance.json`, `.obsidian/core-plugins.json` (external Obsidian modifications; preserved untouched) |
| Pre-existing unstaged WP-R5 docs | `AGENTS.md`, `docs/ADR_INDEX.md`, `docs/ARCHITECTURE.md`, `docs/DATA_FLOW.md`, `docs/Home.md`, `docs/INTERFACE_CONTRACTS.md`, `docs/OPEN_DECISIONS.md`, `docs/PHASE_0_READINESS.md`, `docs/PHASE_1_BACKLOG.md`, `docs/ROADMAP.md`, `docs/SYSTEM_COMPONENTS.md`, `docs/agent-context.md`, `docs/reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md`, `docs/status/CURRENT_STATUS.md` (preserved; WP-R6 only edited the current-status docs listed in §14) |
| Pre-existing untracked | `.commandcode/` (`settings.json`, `taste/taste.md`), `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`, `docs/reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md`, `docs/reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md`; ignored `.opencode/`, `graphify-out/`, `target/` |
| `.DataByte AI/` | Not present in the current working tree (checked with `ls -la` and `git status --porcelain=v1 -uall`); no such path was created or modified |
| Report path | `docs/reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md` was absent at start; created by WP-R6 |
| Remote CI (read-only API) | Run #3 (`51891443224`) on `4c5bd3d` succeeded (6 executed jobs; Optional SQLCipher + Dependency review skipped); **no run for current HEAD `616c961`** |
| Scope discipline | No staging/commit/push; no destructive Git; no owner artifact overwritten; no Cargo manifest/lockfile/`deny.toml`/CI/toolchain/schema/ADR change |

---

## 3. M1-07 acceptance matrix

Status vocabulary: **CLOSED** / **CLOSED AT M1 SCOPE (LATER MILESTONE)** / **OPEN / GATED**.

| M1-07 acceptance element | WP-R4 state | WP-R6 state | Evidence |
|---|---|---|---|
| `ModelRole` (`llm`, `stt`, `tts`, `embedding`; `vision_projector` reserved) | Implemented | **CLOSED** | `crates/veyra-core/src/model.rs`; new golden test verifies all five wire names (`llm`, `stt`, `tts`, `embedding`, `vision_projector`) and round-trip |
| General/Coding `AssistantProfile` kinds, role bindings | Implemented | **CLOSED** | `crates/veyra-core/src/profile.rs` existing tests (`general`/`coding`/`custom`, role bindings, defaults) + storage profile tests |
| Independent voice input/output default off | Implemented + tested | **CLOSED** | `profile.rs` `voice_defaults_are_independent_and_off`, `enabling_voice_requires_matching_binding_and_is_independent`, `serde_defaults_keep_voice_off_for_legacy_profiles`; storage profile contract test |
| Selection/estimate DTOs (`CandidateRef`, `TargetDeviceRef`, `EstimateInputsSnapshot`) protocol golden fixtures | **Missing** | **CLOSED** | New fixtures `candidate_ref.json`, `target_device_ref.json`, `estimate_inputs_snapshot.json`, `resource_estimate.json`; golden tests assert exact round-trip, optional-field omission, unknown-field tolerance, `ModelRole`/`RatingTier` wire names, invalid role rejection; `TargetDeviceId::Device` shape asserted in core test |
| `ModelCardData` protocol golden fixture + dedicated tests (rating may be `Unrated`) | **Missing** | **CLOSED** | New fixture `model_card_data.json` (`rating.tier = "unrated"`); golden test asserts round-trip, `Unrated`, additive-field tolerance, optional `profile_id`; 3 dedicated core tests in `selection.rs` cover full construction/round-trip, optional omission/no-fabricated-values, and Phase 1 repository subset |
| Voice default off + storage/profile evidence | Defaults tested; storage profile binding tests existed | **CLOSED** | Storage test `missing_or_corrupt_voice_installation_blocks_only_voice_binding_save` covers `missing` and `corrupt` states for bound STT and TTS: existing profile loads unchanged; saving a profile still binding unavailable voice is rejected (`Validation`); disabling/unbinding the affected voice capability allows text chat and independent verified voice binding saves |
| Missing/corrupt voice model blocks only voice | **Not evidenced end-to-end** | **CLOSED AT M1 SCOPE; M5-09 RETAINS RUNTIME BEHAVIOR** | M1 proves profile/storage invariant: missing/corrupt STT blocks only STT-bound save; text chat + verified TTS save succeeds; missing/corrupt TTS blocks only TTS-bound save; text-only profile save succeeds. **No engine/runtime exists; actual chat turn execution / `voice_model_missing` runtime behavior remains M5-09 and is not claimed implemented** |
| `ModelRepoInfo`/`RepositoryInfo` contract detail vs `INTERFACE_CONTRACTS` §6/§7 | **Drift recorded (I-13)** | **CLOSED as documented Phase 1 subset** | Doc comments on both structs + `INTERFACE_CONTRACTS.md` §6.1/§7 list implemented fields and deferred fields (M3-06 metadata normalization / M3-10 card assembly); no public type change; test `repository_and_model_repo_info_phase1_subset_roundtrip` verifies current fields/defaults |
| Stale source-comment/API-doc cleanup | **Open (G-18)** | **CLOSED for Rust source** | `ErrorCode` status docs aligned with `http_status()` + test; pairing module docs updated to S-2/WP-R3B + WP-R3C/D-06 status; `dto.rs` DTO/domain wording corrected; D-15/D-07/D-22 comments updated in `ports.rs`, storage modules, `platform/lib.rs`; `set_setting` and `put_host_identity` docs corrected; `SecretBytes` zeroization wording qualified. Migration `0001` SQL header comment intentionally untouched (§12) |
| M1 exit / M1 completion | **BLOCKED** | **STILL NOT COMPLETE** | WP-R6 closes only M1-07 evidence gaps; M1 remains blocked by D-07/schema freeze/ADR-0011 Proposed, schema v1 conflicts/reconciliation (`0002` blocked), M1-06 conditions, and remote CI on current HEAD |

---

## 4. New fixtures and tests

### 4.1 Protocol golden fixtures (`crates/veyra-protocol/tests/fixtures/`)

| Fixture | Contract exercised | Key contents |
|---|---|---|
| `candidate_ref.json` | `CandidateRef` | Hugging Face candidate, `llm`, `gguf`, pinned 40-char revision, expected size/SHA-256, `hash_source = publisher_lfs` |
| `target_device_ref.json` | `TargetDeviceRef` / tagged `TargetDeviceId` | Host target (`{"kind":"host","id":"host_..."}`), profile snapshot ID, fingerprint |
| `estimate_inputs_snapshot.json` | `EstimateInputsSnapshot` | Hardware profile/fingerprint, `RuntimeDescriptor` (`kind = mock`), candidate, estimator/policy versions |
| `resource_estimate.json` | `ResourceEstimate` | Sizes/ranges/memory/performance ranges, `fit = tight`, assumptions/warnings, `computed_at`; unified-memory VRAM represented as explicit `unknown` with basis (no fabricated dedicated VRAM value) |
| `model_card_data.json` | `ModelCardData` + nested card types | Full card with `rating.tier = unrated`, `confidence = unknown`, repository subset, purpose, capabilities (`tool_calling` tagged `native`), estimates, context, runtime compatibility, quantization, license, provenance (`verified = false`), fit, performance, assumptions, warnings, estimator version/timestamp |

### 4.2 New golden tests (`crates/veyra-protocol/tests/golden.rs`; 7 → 11 tests)

1. `selection_candidate_target_and_snapshot_fixtures_roundtrip` — parses/re-serializes the four selection/estimate fixtures with exact `Value` equality; checks optional candidate omission and additive-field tolerance; rejects invalid `ModelRole`; asserts snapshot staleness helper behavior via fixture fields.
2. `model_role_and_rating_tier_use_stable_snake_case` — all 5 `ModelRole` and all 5 `RatingTier` wire names including `unrated`.
3. `resource_estimate_fixture_roundtrips` — exact `ResourceEstimate` round-trip and key value assertions.
4. `model_card_fixture_roundtrips_and_tolerates_additive_fields` — exact `ModelCardData` round-trip, `Unrated` preservation, nested additive-field tolerance, optional `profile_id` omission.

### 4.3 New core tests (`crates/veyra-core/src/selection.rs`; 52 → 55 unit tests)

- `model_card_data_roundtrips_and_preserves_unrated`
- `model_card_data_optional_fields_omit_and_defaults_do_not_fabricate`
- `repository_and_model_repo_info_phase1_subset_roundtrip`
- Extended `target_device_and_actor_are_tagged` to assert `TargetDeviceId::Device` wire shape.

### 4.4 New protocol error test (`crates/veyra-protocol/src/error.rs`; 14 → 15 unit tests)

- `http_status_and_retryability_match_contract_docs` — locks corrected HTTP status mappings (`validation_failed` 422, `resource_exhausted` 429, `timeout`/`transport_error` 503, `protocol_error` 422, `voice_model_missing` 409), non-retryability, and safe message for `voice_model_missing`.

### 4.5 New storage test (`crates/veyra-storage/tests/models_profiles.rs`; 3 → 4 tests)

- `missing_or_corrupt_voice_installation_blocks_only_voice_binding_save` with helpers `seed_voice_profile`, `set_installation_state`, `assert_stt_unavailable`, `assert_tts_unavailable` (no lint suppression).

**Test totals:** workspace default and `--no-default-features` **231 passed, 0 failed, 1 ignored** (was 222/0/1 in WP-R4; +9 tests: 3 core, 1 protocol unit, 4 golden, 1 storage integration). The single ignored test is the existing explicit real Linux Secret Service integration test (`os_keychain_real_integration_round_trip`), not rerun. Breakdown: core 55 unit + 14 architecture; protocol 15 unit + 11 golden; platform 48 unit + 6 `platform_foundation` + 5 `secret_store` (1 ignored); inference 6 + 6 + 7 = 19; storage 19 unit + 8 conversations + 6 export_backup + 3 memory_store + 12 migrations + 4 models_profiles + 5 operations + 1 selection_store = 58; doc-tests 0.

---

## 5. `ModelCardData` results

- **Construction/serialization/round-trip:** `sample_model_card()` (split into small helpers to satisfy clippy `too_many_lines` without suppression) constructs a full card; `serde_json::to_value` asserts `rating.tier == "unrated"`, `candidate.role == "llm"`, repository repo_id, provenance hash source, fit, and warning code; deserializing returns the exact same card.
- **`Unrated` semantics preserved:** `RatingTier::Unrated` is serialized as `"unrated"`, deserializes back to `Unrated`, and the card's `confidence` remains `Unknown`; no score/rating is fabricated. All `RatingTier` variants are verified snake_case in golden tests.
- **Optional fields and no fabricated values:** with `profile_id = None`, empty/default repository, `Unknown` size/memory/performance, `ContextInfo::default()`, `RuntimeCompatibility::default()`, and empty assumptions/warnings, serialization omits `profile_id`, optional `bytes`/ranges/conditions and optional nested fields; `estimated_ram`/`performance` sources remain `"unknown"`; `rating.tier` remains `"unrated"`; assumptions/warnings serialize as `[]` and may be omitted on input (deserialize to empty).
- **Additive compatibility:** unknown fields at the card root, in `capabilities`, and in `repository` are ignored by serde without changing typed equality (consistent with v1 additive-change policy).
- **Phase 1 subset:** `RepositoryInfo` defaults/optional omission and `ModelRepoInfo` current subset fields round-trip; no deferred metadata field (`library_name`, etc.) is silently invented.

---

## 6. Voice-profile findings and M5-09 boundary

**What M1 evidence proves (profile/storage scope):**

- A General profile with verified LLM, STT and TTS installations can be saved with voice input and voice output enabled independently.
- When the bound STT installation transitions to `missing` or `corrupt` after profile save:
  - existing profile rows still load unchanged (profile-level validation only requires the binding ID; it does not invalidate the stored profile);
  - saving any profile update that still binds the unavailable STT is rejected with `VeyraError::Validation` (`validate_profile_bindings` requires existing/matching-role/`verified` installation);
  - disabling voice input and clearing the STT binding allows saving the same profile with the LLM binding intact and the independent verified TTS binding still enabled;
  - LLM and TTS installations remain `verified`.
- When the bound TTS installation also transitions to `missing` or `corrupt`, a profile still binding TTS is rejected; disabling both optional voice capabilities and clearing both voice bindings allows a text-only profile to save with the LLM binding intact.
- Both `missing` and `corrupt` states are exercised.

**What M1 does NOT implement/claim (M5-09 boundary):**

- There is no engine or turn pipeline; no runtime test can execute a chat turn or a voice turn. The protocol defines `voice_model_missing` (HTTP 409, non-retryable; tested), but actual runtime selection/execution that returns `voice_model_missing` when STT/TTS is missing/corrupt while text chat continues is **M5-09** work and remains unimplemented.
- Storage does not revalidate bound installations on `get_profile`; it validates on save (`upsert_profile`) and installation registration/removal leaves profile bindings intact by design. Runtime callers must re-check installation availability/verification before using a voice capability; that enforcement belongs to M5-09.
- No cloud fallback, voice capture/playback pipeline, or UI is implemented.

---

## 7. `ModelRepoInfo`/`RepositoryInfo` reconciliation

**Decision:** clarify the intentional Phase 1 subset rather than add unused fields to public structs (no M1 defect in the implemented fields; adding fields would be premature M3 metadata/card work and potentially source-breaking for struct literals).

- **`RepositoryInfo` (`veyra-core::selection`):** implemented Phase 1 fields are `repo_id`, `revision_sha`, `publisher`, `commit_date`, `base_model`, `signed_commit`. A repository-level `provenance` block listed in the broader addendum is deferred to M3-06 metadata normalization / M3-10 card assembly; artifact verification provenance is carried separately by top-level `ModelCardData::provenance` (`ProvenanceInfo`: hash presence/source, verified, source kind, warnings).
- **`ModelRepoInfo` (`veyra-core::selection`):** implemented Phase 1 discovery subset is `repo_id`, `revision_sha`, `last_modified`, `gated`, `private`, `license`, `tags`, `pipeline_tag`. Deferred fields (`library_name`, `base_models`, `languages`, `downloads`/`likes`, `artifacts`, `chat_template_present`, `readme_excerpt`, `metadata_sources`) remain documented for M3-06/M3-10; no network/metadata fetching exists in M1.
- **Docs/comments updated:** `crates/veyra-core/src/selection.rs` struct docs; `docs/INTERFACE_CONTRACTS.md` §6.1 card comment and §7 implementation note; `docs/PHASE_1_BACKLOG.md` M1-07/contract wording. Public types/fields were not changed; existing serde compatibility is preserved.

---

## 8. Source-comment and API-doc corrections

All are comment/doc-only unless noted as new tests; no production behavior changed.

| Location | Correction |
|---|---|
| `crates/veyra-protocol/src/error.rs` | Aligned variant docs with `http_status()`/`INTERFACE_CONTRACTS` §5.4: `ValidationFailed` 422, `ResourceExhausted` 429, `Timeout` 503, `TransportError` 503, `ProtocolError` 422; clarified `PairingFailed`/`PairingUnavailable` as additive wire codes with D-06 behavior unimplemented and ADR-0010 Proposed. Added status/retryability/message test |
| `crates/veyra-protocol/src/pairing.rs` | Replaced stale “pending spike S-2 and D-06” module doc with S-2/WP-R3B CONDITIONAL GO + WP-R3C NO-GO for M6/production (CONDITIONAL GO RFC 9382 P-256 research only), D-06/D-21 OPEN, ADR-0010 Proposed, no approved PAKE/TLS provider, WP-R3C DTO/validation/secret-hygiene gaps gated, format/length/structural bounds only. No DTO fields/validation changed |
| `crates/veyra-protocol/src/dto.rs` | Corrected module doc: conversation/message/turn DTOs are separate structs with explicit conversions; events and selection/estimate/model-card contracts reuse core value types directly |
| `crates/veyra-core/src/ports.rs` | `SecretStoreCapability::FileFallback` and `SecretStore` docs reflect D-15 approved 2026-12-25 with conditions (M6-02 UX/platform conditions remain; pairing secrets memory-only); `SecretBytes` doc qualified as best-effort manual non-volatile overwrite, not a hard zeroization guarantee (no `zeroize` dependency in core) |
| `crates/veyra-core/src/selection.rs` | Phase 1 subset docs on `RepositoryInfo`/`ModelRepoInfo` (M3-06/M3-10 deferred fields); new tests in §4/§5 |
| `crates/veyra-storage/src/{lib,storage,migrations,memory_store,backup}.rs` | D-07 wording corrected from “open/undecided” to conditionally approved (Option A `SQLCipher` direction, 2026-12-25) but **NOT closed**, ADR-0011 Proposed, schema v1 provisional/unfrozen, no real user data until D-07 conditions closed and ADR-0011 accepted; `SQLCipher` identifiers backticked for clippy |
| `crates/veyra-storage/src/operations.rs` | `KeyStorage::FileFallback` reflects D-15 approved + platform secret-store implementation + M6/M7 host-identity usage; `set_setting` doc corrected to “stores or replaces” (matches UPSERT); `put_host_identity` doc warns current UPSERT conflicts with D-22 create-only/fail-closed reset semantics (behavior unchanged; WP-R9/M6/M7 gated) |
| `crates/veyra-platform/src/lib.rs` | D-07 wording corrected to conditionally approved but NOT closed / ADR-0011 Proposed / schema freeze out of scope; D-22 M6/M7 |
| `crates/veyra-storage/src/migrations/0001_initial.sql` | **Intentionally not edited.** Header comment still says “D-07 / ADR-0011 remain open”/“until D-07 is decided”; `migrations.rs` hashes the entire embedded SQL string including comments (`migration_checksum`), so editing it would change the schema migration checksum and violate the no-schema/migration-change boundary. Recorded as follow-up for the authorized additive migration/schema-freeze package (WP-R9) |

---

## 9. Independent review findings

Four independent read-only reviewer subagents were launched in parallel after implementation. All completed and reported no edits/staging/commits; the primary agent reconciled findings against source and fixed the blocking items without lint suppression.

| Reviewer | Agent / session | Verdict | Findings and resolution |
|---|---|---|---|
| **P1** | `code-reviewer` / `ses_d47d1eeecffeblH9ikbIONRtWV` | Findings present (fixed) | **Blocking:** `sample_model_card()` 119 lines triggered `clippy::too_many_lines`. **Fixed** by splitting into `sample_repository`, `sample_capabilities`, `sample_performance`, `sample_runtime_compatibility`, `sample_quantization`, `sample_license`, `sample_provenance` helpers (no allow). Low: status docs stale (fixed §10–§14); `TargetDeviceId::Device` wire shape not exercised (added assertion in core test); unified-memory VRAM fixture `min_bytes: 0` risked implying fabricated dedicated VRAM (changed fixture/core to explicit unknown with basis). |
| **C1** | `code-reviewer` / `ses_d47d1eeebffeg1IL9y2s4mY5wB` | Findings present (fixed) | **Blocking:** unbackticked `SQLCipher` doc-markdown errors in `storage/lib.rs` and `storage/storage.rs`; `sample_model_card()` and voice storage test exceeded `too_many_lines`. **Fixed** with backticks and helper extraction (no lint suppression); primary also fixed `expect_used` in the non-test state helper by returning `Result`. Confirmed tests cover `ModelCardData`, `Unrated`, optional/no-fabricated values, repository subset, and missing/corrupt voice behavior with M5-09 scope. |
| **D1** | `architect` / `ses_d47d1eee9ffeASA2d4mEzG3jyT` | **PASS** | Comments match code/decision states; no pairing DTO/validation or behavior change; migration `0001` untouched correctly. Minor: pairing validation wording narrowed to “format/length/structural bounds” (fixed); M3-06 vs M3-10 metadata/card ownership clarified in comments/docs (fixed); optional D-21 mention not required. |
| **S1** | `security-reviewer` / `ses_d47d1eee8ffeC7nEJKPdaxAHbr` | **PASS with limitations** | No D-06/D-07/D-22 boundary violations; no crypto/deps/schema/pairing validation change; decision statuses preserved; tests statically consistent. Minor: `SecretBytes` doc overclaimed guaranteed zeroization (qualified as best-effort non-volatile overwrite); status/contract docs still recorded M1-07 gap (synced). Did not execute builds/tests (primary did). |

**Additional primary verification fixes:** Rust 1.100.1 Clippy flagged `assert!(...is_empty())` in the new optional-field test (`assert_is_empty`); changed to `assert_eq!(..., Vec::<...>::new())`. Rust 1.95.0 Clippy also flagged `expect_used` in the helper `set_installation_state`; changed it to return `Result<(), VeyraError>`. No lint suppression was added.

---

## 10. Exact commands and results

All commands ran from `/home/rin9111/Documents/Project_Veyra` with `PATH="$HOME/.cargo/bin:$PATH"`. Logs are under gitignored `target/wp-r6-verify/` (Rust 1.95.0) and `target/wp-r6-verify-stable/` (`RUSTUP_TOOLCHAIN=stable`, Rust 1.100.1).

### 10.1 Rust 1.95.0 (pinned toolchain; `rustc 1.95.0 (59807616e 2026-04-14)`, `cargo 1.95.0`)

| Command | Actual result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 (0 warnings) |
| `cargo test --workspace --locked` | exit 0 — **231 passed, 0 failed, 1 ignored** (36 test/doc-test groups; ignored = `os_keychain_real_integration_round_trip`) |
| `cargo test --workspace --locked --no-default-features` | exit 0 — **231 passed, 0 failed, 1 ignored** |
| `cargo test -p veyra-platform --no-default-features` | exit 0 — **59 passed, 0 failed, 0 ignored** |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | exit 0 |
| `cargo deny check` (cargo-deny 0.22.2) | **exit 1 — `advisories FAILED, bans ok, licenses ok, sources ok`**; `RUSTSEC-2026-0724` on `zbus 5.19.0` (via `secret-service 5.2.0` / `zbus-secret-service-keyring-store 1.0.1` / `veyra-platform` / `veyra-hostd`). Non-fatal warnings remain: unmatched `sqlcipher-src@421.0.0` exception, five unmatched license allowances (`BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `ISC`, `Zlib`), three duplicate crates (`syn`, `windows-link`, `windows-sys`). No Cargo/deny changes in WP-R6 |

### 10.2 Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`; `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`, clippy 0.1.100/rustfmt 1.11.0-stable)

| Command | Actual result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 (0 warnings) |
| `cargo test --workspace --locked` | exit 0 — **231 passed, 0 failed, 1 ignored** (36 test/doc-test groups) |
| `cargo test --workspace --locked --no-default-features` | exit 0 — **231 passed, 0 failed, 1 ignored** |
| `cargo test -p veyra-platform --no-default-features` | exit 0 — **59 passed, 0 failed, 0 ignored** |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | exit 0 |

`cargo deny check` is tool/lockfile-based, not toolchain-specific; it was run once (above) and failed on the advisory. No Cargo manifest, `Cargo.lock`, `deny.toml`, CI workflow, toolchain file, or schema file was modified (`git diff --name-only -- Cargo.toml Cargo.lock deny.toml rust-toolchain.toml .github crates/*/Cargo.toml` is empty).

### 10.3 Other checks

- `git diff --check` → **exit 0**, no whitespace errors.
- Full diff review performed across all modified/untracked WP-R6 files; `git diff --cached --name-only` empty (no staged changes).
- **Not executed/available:** native Windows/macOS runtime; real Linux Secret Service integration test (`#[ignore]`d, not rerun); cross-target compile checks (prior artifacts only); release SBOM; Graphify/Obsidian MCP refresh (not performed/claimed); cryptographic harnesses (prior report evidence only); SQLCipher job (inactive).

---

## 11. Decision-state verification

Verified after WP-R6 edits against authoritative files (all unchanged):

| Decision / ADR | Required state | Verified state | Evidence |
|---|---|---|---|
| **D-06** | OPEN | **OPEN** | `docs/OPEN_DECISIONS.md` D-06 row unchanged from WP-R5 (WP-R3B CONDITIONAL GO + WP-R3C NO-GO for M6/production; no approved PAKE/TLS provider; ADR-0010 Proposed); no pairing DTO/validation/crypto change |
| **D-21** | OPEN | **OPEN** | `docs/OPEN_DECISIONS.md` D-21 row unchanged; no local-admin auth implementation |
| **D-07** | Conditionally approved, NOT closed | **Conditionally approved — NOT closed** | `docs/OPEN_DECISIONS.md` D-07 row unchanged; `ADR-0011` Proposed; source comments corrected to match; no SQLCipher activation/schema freeze |
| **D-22** | Policy approved; implementation pending | **Approved (2026-12-25) — implementation pending (M6/M7)** | `docs/OPEN_DECISIONS.md` D-22 row unchanged; `put_host_identity` UPSERT behavior unchanged (doc warning added); no reset/recovery implementation |
| **D-15** | Approved policy; implementation complete with conditions | **Approved (2026-12-25) — M1-06 implementation complete with conditions** | `docs/OPEN_DECISIONS.md` D-15 row unchanged; source comments corrected; platform conditions/M6-02 UX remain |
| **ADR-0009** | Proposed | **Proposed** | `docs/ADR_INDEX.md` unchanged; no ADR file modified; D-05 open |
| **ADR-0010** | Proposed | **Proposed** | `docs/ADR_INDEX.md` unchanged; pairing module docs state Proposed; no pairing implementation |
| **ADR-0011** | Proposed | **Proposed** | `docs/ADR_INDEX.md` unchanged; storage/platform comments state Proposed; no encryption implementation |
| **Schema v1** | Unfrozen | **Unfrozen** | No schema/migration file changed; `0001_initial.sql` checksum input untouched; plaintext at rest; no real user data |
| **M2 exit wording** | Proposed for owner confirmation | **Still proposed** | `docs/PHASE_1_BACKLOG.md` proposed wording unchanged; M2 NOT complete |
| **PAKE/TLS provider / WP-R3C candidates** | No provider approved; `pakery-spake2 0.6.2` P-256 unaudited candidate only; legacy rejected | **Unchanged** | No dependency changes; `Cargo.lock`/`Cargo.toml` unchanged; pairing docs updated to match |
| **Milestone authorization** | No M3/Wave 1B, M4–M7, Phase 1 completion authorization | **Unchanged** | No new authorization recorded; WP-R6 report explicitly grants none |

---

## 12. Remaining gaps and follow-ups

1. **Supply-chain advisory (`cargo deny` failure):** `RUSTSEC-2026-0724` affects pre-existing `zbus 5.19.0` through M1-06 keyring support (`secret-service`/`zbus-secret-service-keyring-store`). WP-R6 made no dependency change; owner must assess/update dependency versions or record an approved exception/decision, then re-run `cargo deny check`/remote CI. Do not claim a clean `cargo deny` gate until resolved.
2. **M1 remains NOT complete:** D-07 conditions + ADR-0011 acceptance before schema v1 freeze/real user data/M7; schema v1 conflicts with D-15 memory-only pairing (`pairing_session.secret_hash`/`short_code_hash`), D-22 host-identity upsert, and device/session/audit/origin gaps; future additive migration `0002` is design-only/blocked; M1-06 Windows ACL/reparse-point hardening, macOS extended ACL check, native Windows/macOS keychain/fallback evidence, and M6-02 unlock/passphrase UX remain conditions.
3. **M5-09 runtime voice behavior:** M1-07 closes profile/storage evidence only; engine-level missing/corrupt voice-model handling (`voice_model_missing`) while text chat remains usable is M5-09 and not implemented. Runtime callers must re-check installation availability before voice capability use.
4. **M3 metadata/card follow-up:** `ModelRepoInfo` richer fields (`library_name`, `base_models`, `languages`, `downloads`/`likes`, `artifacts`, `chat_template_present`, `readme_excerpt`, `metadata_sources`) and repository-level provenance remain deferred to M3-06/M3-10; `ModelCardData` assembly remains M3-10.
5. **Migration `0001` SQL header comment:** still says D-07/ADR-0011 “remain open”/“until D-07 is decided”; intentionally untouched because editing it changes the migration checksum and violates the no-schema/migration boundary. Address via authorized additive migration/schema-freeze package (WP-R9), not by editing frozen/embedded SQL in WP-R6.
6. **Pairing DTO/validation gaps:** WP-R3C-confirmed strict canonical validation/address/host_name/role tags, additive fields, secret wrapper/redaction/zeroization, `/v1/auth/*` DTOs remain D-06-gated (WP-R9); no change attempted.
7. **Other M1/M2 follow-ups unchanged:** selection storage state-machine guards (WP-R7), M2 contract-suite/engine-fake hardening (WP-R7), storage→inference/platform→protocol integration tests (WP-R7), M1-06 platform conditions (WP-R8), remote CI on current HEAD (owner push), real Linux Secret Service test rerun, native Windows/macOS evidence, Graphify/Obsidian refresh.
8. **Current HEAD remote CI:** run #3 passed only on `4c5bd3d`; `40fb029`/`3e51dbb`/`616c961` remain local/unpushed (ahead 3); WP-R6 changes are unstaged/uncommitted; owner handles staging/commit/push/CI.

---

## 13. No later milestone authorization

WP-R6 grants **no** authorization and changes no decision/gate. Specifically it does **not** authorize or implement:

- M6 pairing/TLS/auth, pairing DTO/validation changes, `/v1/auth/*` DTOs, local-admin authentication, PAKE/TLS provider approval, or any production cryptographic dependency;
- D-06/D-21 decisions, D-07 closure, ADR-0010/0011 acceptance, SQLCipher activation, `StorageCipher`, schema v1 freeze, migration `0002`, or real user data;
- D-22 host-identity reset/recovery/re-pairing implementation or `put_host_identity` behavior change;
- M3/Wave 1B hardware probes, model import, estimator/recommendation/selection implementation, metadata fetching, or `ModelCardData` assembly;
- M4 real inference adapters/runtime management, M5 engine/permissions/tools/runtime voice pipeline (including M5-09), M6 host/CLI, or M7 hardening/native evidence;
- Phase 1 completion, milestone promotion, or any new dependency/CI/toolchain change.

M1 and M2 remain **NOT complete**; Wave 1B/M3, M4–M7 and Phase 1 completion remain gated.

---

## 14. Final working-tree status and files changed

All changes are unstaged/uncommitted; no staged changes; no commit/push. Pre-existing `.obsidian/*.json` modifications and owner artifacts were preserved untouched. `.DataByte AI/` is not present in the current tree.

### 14.1 WP-R6 code/test/fixture files

Modified:
- `crates/veyra-core/src/ports.rs`
- `crates/veyra-core/src/selection.rs`
- `crates/veyra-platform/src/lib.rs`
- `crates/veyra-protocol/src/dto.rs`
- `crates/veyra-protocol/src/error.rs`
- `crates/veyra-protocol/src/pairing.rs`
- `crates/veyra-protocol/tests/golden.rs`
- `crates/veyra-storage/src/backup.rs`
- `crates/veyra-storage/src/lib.rs`
- `crates/veyra-storage/src/memory_store.rs`
- `crates/veyra-storage/src/migrations.rs`
- `crates/veyra-storage/src/operations.rs`
- `crates/veyra-storage/src/storage.rs`
- `crates/veyra-storage/tests/models_profiles.rs`

Created (untracked):
- `crates/veyra-protocol/tests/fixtures/candidate_ref.json`
- `crates/veyra-protocol/tests/fixtures/target_device_ref.json`
- `crates/veyra-protocol/tests/fixtures/estimate_inputs_snapshot.json`
- `crates/veyra-protocol/tests/fixtures/resource_estimate.json`
- `crates/veyra-protocol/tests/fixtures/model_card_data.json`

### 14.2 WP-R6 docs/report

Modified:
- `AGENTS.md`
- `docs/ARCHITECTURE.md`
- `docs/Home.md`
- `docs/INTERFACE_CONTRACTS.md`
- `docs/PHASE_0_READINESS.md`
- `docs/PHASE_1_BACKLOG.md`
- `docs/ROADMAP.md`
- `docs/agent-context.md`
- `docs/status/CURRENT_STATUS.md`

Created (untracked):
- `docs/reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md` (this report)

Still modified in the working tree from pre-existing WP-R5 (not edited by WP-R6):
- `docs/ADR_INDEX.md`, `docs/DATA_FLOW.md`, `docs/OPEN_DECISIONS.md`, `docs/SYSTEM_COMPONENTS.md`, `docs/reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md` (plus WP-R5 edits within files listed above)

Ignored local checkpoint created:
- `.opencode/agent-state/active-task-wp-r6.md`

### 14.3 Final `git status --porcelain=v1 -uall` snapshot

```
 M .obsidian/app.json
 M .obsidian/appearance.json
 M .obsidian/core-plugins.json
 M AGENTS.md
 M crates/veyra-core/src/ports.rs
 M crates/veyra-core/src/selection.rs
 M crates/veyra-platform/src/lib.rs
 M crates/veyra-protocol/src/dto.rs
 M crates/veyra-protocol/src/error.rs
 M crates/veyra-protocol/src/pairing.rs
 M crates/veyra-protocol/tests/golden.rs
 M crates/veyra-storage/src/backup.rs
 M crates/veyra-storage/src/lib.rs
 M crates/veyra-storage/src/memory_store.rs
 M crates/veyra-storage/src/migrations.rs
 M crates/veyra-storage/src/operations.rs
 M crates/veyra-storage/src/storage.rs
 M crates/veyra-storage/tests/models_profiles.rs
 M docs/ADR_INDEX.md
 M docs/ARCHITECTURE.md
 M docs/DATA_FLOW.md
 M docs/Home.md
 M docs/INTERFACE_CONTRACTS.md
 M docs/OPEN_DECISIONS.md
 M docs/PHASE_0_READINESS.md
 M docs/PHASE_1_BACKLOG.md
 M docs/ROADMAP.md
 M docs/SYSTEM_COMPONENTS.md
 M docs/agent-context.md
 M docs/reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md
 M docs/status/CURRENT_STATUS.md
?? .commandcode/settings.json
?? .commandcode/taste/taste.md
?? crates/veyra-protocol/tests/fixtures/candidate_ref.json
?? crates/veyra-protocol/tests/fixtures/estimate_inputs_snapshot.json
?? crates/veyra-protocol/tests/fixtures/model_card_data.json
?? crates/veyra-protocol/tests/fixtures/resource_estimate.json
?? crates/veyra-protocol/tests/fixtures/target_device_ref.json
?? docs/reviews/GIT_COMMIT_PUSH_REPORT.md
?? docs/reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md
?? docs/reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md
?? docs/reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT.md
```

Ignored/preserved: `.opencode/`, `graphify-out/`, `target/`, `.obsidian/workspace.json`. `git diff --cached --name-only` is empty; `git diff --check` exit 0. No staging, commit, push, reset, clean, stash, or destructive Git operation occurred.
