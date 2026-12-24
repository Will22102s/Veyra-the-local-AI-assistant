# Veyra — Phase 0 Closure Review

- **Status:** Complete (2026-12-24)
- **Date:** 2026-12-24
- **Scope:** Independent review of the complete Phase 0 documentation set (foundation research + Model Intelligence & Selection addendum + governance) and the Phase 1 readiness gate. No Phase 1 implementation was performed.
- **Reviewer:** Primary agent (Principal Software Architect), integrating five independent read-only subagent reviews.
- **Base:** repository at `bddd061` with review-period corrections applied in the working tree (no application code exists).
- **Related:** [AGENTS.md](../../AGENTS.md), [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [ADR_INDEX.md](../ADR_INDEX.md), [ARCHITECTURE.md](../ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [MODEL_SELECTION_AND_ONBOARDING.md](../MODEL_SELECTION_AND_ONBOARDING.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md)

## 1. Executive summary

**Verdict: READY WITH CONDITIONS.**

The Phase 0 documentation is coherent enough to begin Phase 1 M0/M1 once the owner approves
D-01 (license), D-02 (platform priorities), D-03 (Phase 1 scope, including the ADR-0018
contract subset) and D-23 (execution waves). It is **not** unconditionally ready: technical
spikes S-1/S-2/S-3, local-admin authentication (D-21), headless secret-storage fallback
(D-15), encryption-at-rest (D-07/S-3 before schema v1 freeze) and several Phase 2 policy/
voice decisions (D-16…D-20) remain gated on evidence and/or owner approval.

The independent review found real defects in the first blueprint — not just typos. The most
important were:

1. **Phase 1 gate contradiction:** `ROADMAP.md` required all decisions and spikes as entry
   conditions, contradicting the readiness/backlog plan that starts M0/M1 after D-01/D-02/D-03.
2. **Proposed-ADR dependency:** Phase 1 backlog items implemented parts of Proposed
   ADR-0016/0017 without an accepted decision. Resolved by **ADR-0018** (accepted Phase 1
   contract subset) while ADR-0016/0017 remain Proposed for policy/voice engines.
3. **Accepted ADR-0005 contradiction:** `role` and the artifact manifest were added to model
   identity without amending ADR-0005. Resolved by **ADR-0005 Amendment 1**.
4. **Stale/unsafe data flows and contracts:** `DATA_FLOW.md` still documented a nonexistent
   `/v1/models/install` endpoint and local import that skipped preflight/confirmation;
   `ResourceEstimate`/`TargetDeviceRef`/discovery ports had duplicate or contradictory
   definitions; no host-level event stream existed; no idempotency storage; local import had
   no persisted confirmation.
5. **Security boundaries:** local-admin endpoints relied on loopback as authentication (not
   valid for TCP); permission decisions/cancel were not bound to the originating device;
   Phase 1 backups were unencrypted; session/key lifecycle, HF token redirects, import path
   restriction and security-sensitive settings needed explicit controls.
6. **Model intelligence overclaims:** HF search filters were partly client-side only;
   tool-calling cannot be a metadata-only hard filter; Phase 1 performance estimates
   conflicted with the no-fabrication rule; license FK ordering conflicted with
   verification-before-registration; multi-file/split GGUF and missing publisher hashes were
   not representable.
7. **Cross-platform feasibility:** Phase 1 exit required Windows/macOS evidence but backlog
   verified Linux only; platform capability contract was missing; mobile platform boundary,
   notifications (no cloud push), signing/packaging phase, wake-word/Quick Panel scope and
   several native permission/transport contracts were unresolved.

**Corrections applied in this closure review** (all in documentation, no code): ADR-0005
Amendment 1 and ADR-0018; canonical selection order and persisted `InstallPlan`; host-level
`GET /v1/events`; single `ModelSource` port; canonical `ResourceEstimate`/`TargetDeviceRef`/
`CandidateRef`/manifest/hash-source types; idempotency and metadata-cache tables; local-admin
auth (D-21), origin-device binding, HF token redirect/storage, import path restriction,
encrypted backups, key lifecycle (D-22), voice/audio retention scope; HF metadata/filter
limits and evidence-tiered capabilities; Phase 1 backlog restructured (M2 runtime abstraction
+ spikes, estimator performance `Unknown`, local-import selection pipeline, no Phase 1
recommendation engine, pinned CI runners/actions/SBOM, MSRV ≥1.95, unsafe deny, cross-platform
evidence); ROADMAP/PRODUCT_SCOPE/REQUIREMENTS/STORAGE/DATA_FLOW/THREAT_MODEL/RISK/ASSUMPTIONS
reconciled.

**What remains unresolved:** owner approvals D-01/D-02/D-03/D-23; spikes S-1/S-2/S-3 (S-3
before schema v1 freeze); D-21/D-15 before M6/M1-06; D-07 at M1-04/M7; Phase 2 decisions
D-16…D-20 and D-24; host key recovery D-22; voice engine/packaging; no implementation or
runtime evidence exists yet.

## 2. Review methodology

1. Loaded the project `engineering-orchestration` skill and followed its checkpoint/delegation
   workflow (checkpoint: `.opencode/agent-state/active-task.md`, local/gitignored).
2. Read `AGENTS.md`, `docs/ENGINEERING_CONVENTIONS.md`, `docs/Home.md`,
   `docs/status/CURRENT_STATUS.md`, and the authoritative documents in scope.
3. Created a delegated-work ledger and launched **five independent read-only subagents** in
   parallel via the native `subagent` tool (no write scope, no checkpoint access, no code
   implementation):
   - A1 `architect` — systems architecture;
   - A2 `general` — AI & model intelligence;
   - A3 `security-reviewer` — security & privacy;
   - A4 `general` — cross-platform feasibility;
   - A5 `code-reviewer` — independent architecture reviewer.
4. Captured exact child session IDs, waited for reports, reconciled every material finding
   against source files and other reports, and classified findings (confirmed defect, gap,
   inconsistency, hypothesis, improvement).
5. Applied justified corrections to canonical documentation; recorded unresolved items in
   `OPEN_DECISIONS.md` / `ASSUMPTIONS.md` / `RISK_REGISTER.md`; did not accept Proposed ADRs
   on the owner's behalf.
6. Re-ran documentation consistency checks (required files, ADR index/status match, relative
   links, wikilinks, decision/ADR cross-references), refreshed the local Graphify graph, and
   saved durable project notes to Graphify memory.

**Limitations:** documentation-only review; external claims (HF API fields, GitHub metadata,
WCAG, Tauri, OWASP) were not re-fetched during the closure review; no code, tests, CI or
runtime validation exists; no legal review.

## 3. Subagent execution manifest

| Assignment | Agent | Scope | Child session ID | Status | Report received |
|---|---|---|---|---|---|
| A1 | `architect` | Systems architecture | `ses_d576409beffek3pS9jESr3SSf6` | COMPLETED | Yes — F-01…F-28 |
| A2 | `general` | AI & model intelligence | `ses_d576409bdffeCl3q9zWLCL2Lt9` | COMPLETED | Yes — C-01…C-13, U-01…U-06, M-01…M-05 |
| A3 | `security-reviewer` | Security & privacy | `ses_d576409baffeD2INw0x7QECett` | COMPLETED | Yes — F-01…F-18 |
| A4 | `general` | Cross-platform feasibility | `ses_d576409b7ffel273kQYmxc1HFA` | COMPLETED | Yes — A4-01…A4-16 |
| A5 | `code-reviewer` | Independent architecture reviewer | `ses_d576409b5ffe00CBnt0Z71957b` | COMPLETED | Yes — F1…F25 |

All subagents were read-only; none modified files or the checkpoint. Findings were treated as
evidence to verify, not as authoritative decisions. The primary agent owns the corrections
and this report.

## 4. Architecture review findings

Sources: A1 (F-01…F-28), A5 (F1…F25), primary reconciliation. Status: **Resolved** = corrected
in canonical docs; **Accepted condition** = explicitly left as a gate; **Open** = tracked.

| # | Severity | Finding (source) | Resolution / status |
|---|---|---|---|
| AR-1 | High | Engine ↔ runtime-manager ownership unspecified; engine appeared to call adapter `load`/`generate`, bypassing queue/reservations (A1 F-01) | **Resolved:** `InferenceRuntime` is the engine-facing port implemented by `RuntimeManager`; adapters are internal `RuntimeBackend`s; `ensure_loaded`/`generate`/`unload`/`count_tokens`; engine never calls backend `load` (INTERFACE_CONTRACTS §3, ARCHITECTURE §5, DATA_FLOW §3). |
| AR-2 | High | SSE resume contradicted ephemeral events; `seq` mixed per-turn event and per-conversation sequence; no replay buffer definition (A1 F-02) | **Resolved:** `event_seq` per turn/host stream separate from conversation `seq`; bounded per-turn replay buffer; `turn_state` + persisted-message fallback; events not persisted (ARCHITECTURE §7, INTERFACE_CONTRACTS §5.3, DATA_FLOW §3). |
| AR-3 | High | No storage for idempotency keys despite protocol/architecture depending on them (A1 F-03) | **Resolved:** `idempotency_key` table (device+endpoint+key, request hash, response, TTL, survives restart); M1-04 schema; contract tests. |
| AR-4 | High | `license_acceptance` FK conflicted with "recorded before registration" and insert-only identity (A1 F-04, A2 C-07) | **Resolved:** pending acceptance on persisted `InstallPlan`/selection session at confirmation; finalized `license_acceptance` inserted in same transaction as verified `ModelIdentity` + `Installation`; `accepted_by_actor` supports local admin (STORAGE_DESIGN §3.6, MODEL_SELECTION §8.2/§8.4). |
| AR-5 | High/Medium | Local import lacked persisted confirmation and bypassed preflight/InstallPlan; `/v1/models/import` wording allowed direct registration; old `/v1/models/install` flow remained (A1 F-05/F-06, A2 C-03, A5 F4) | **Resolved:** local import is a selection session (`mode=local_import`) → preflight → confirmation → persisted `InstallPlan` → verification → registration; `/v1/models/install` removed; DATA_FLOW §2 rewritten; local-path import restricted to local admin/configured import dir. |
| AR-6 | Medium | Dependency graph had `veyra-models → veyra-hardware` and `→ veyra-inference`, contradicting pure port-only estimator/recommender (A1 F-07) | **Resolved:** `veyra-models` depends only on `veyra-core`; hardware budgets/runtime capabilities passed as core types; diagrams updated (RUST_WORKSPACE_DESIGN, ARCHITECTURE). |
| AR-7 | Medium | Built-in tools placed in engine/tool registry, contradicting engine's no-I/O boundary (A1 F-08) | **Resolved:** tools implemented in `veyra-host` (OS tools via `veyra-platform`); engine consumes `ToolRegistry`/`ToolExecutor` core ports. |
| AR-8 | Medium | Two memory-fit estimator owners (`veyra-hardware` and `veyra-models`); duplicate P1-M3-04/P1-M3-08 (A1 F-09, A5 F6, A2 U-04) | **Resolved:** single `ResourceEstimator` in `veyra-models`; hardware provides budgets only; P1-M3-04 removed/folded into M3-08; SYSTEM_COMPONENTS/HARDWARE docs corrected. |
| AR-9 | Medium | `TargetDeviceRef` typed `DeviceId` but held a `HostId`; `ProfileSnapshotId` undefined; no device→hardware-profile storage; `HardwareProfile` lacked fingerprint (A1 F-10, A2 C-01/C-13, A5 F9) | **Resolved:** tagged `TargetDeviceId::Host(HostId)|Device(DeviceId)`; `ProfileSnapshotId`; `HardwareProfile.fingerprint`/`profile_snapshot_id`/`recommended_max_working_set_bytes`; storage `hardware_profile_cache`/`device_hardware_profile`; selection session stores target snapshot. |
| AR-10 | Medium | Permission gate could not correlate prompt `request_id`, express cancellation/timeout or select origin device (A1 F-11) | **Resolved:** `PermissionRequest.request_id`/`origin_device_id`; `authorize(req, cancel)`; engine emits events; endpoints enforce origin device/local admin (A3 F-02 also resolved). |
| AR-11 | Medium | No token-counting capability for context assembly (A1 F-12) | **Resolved:** optional `InferenceRuntime::count_tokens(handle, messages, tools) -> Option<u32>` with conservative fallback. |
| AR-12 | Medium | `ConversationStore` lacked turn lookup, guarded transitions, list/rename/delete needed by documented flows (A1 F-13) | **Resolved:** trait expanded; STORAGE_DESIGN guards; DATA_FLOW recovery aligned. |
| AR-13 | Medium | No host-level/selection/download event stream; download progress listed without an endpoint (A1 F-14, A5 F8, A2 C-11) | **Resolved:** `GET /v1/events` host-level SSE with scope filtering/resume; download/selection/install events there; turn stream remains per-turn. |
| AR-14 | Medium | `MemoryStore::retrieve` signature lacked scope/score/provenance (A1 F-15) | **Resolved:** `RetrievalRequest { query, scope, limit, threshold, embedding_model? } -> Vec<ScoredMemoryItem>`. |
| AR-15 | Medium | Local-admin auth undefined; loopback incorrectly treated as OS-user auth (A1 F-16, A3 F-01, A5 F11) | **Resolved (design) + decision gate:** D-21 added; contract requires OS-user-bound local-admin credential/peer credential/named-pipe ACL, never loopback alone; threat T-59; negative tests in M6-04; mechanism finalized in D-21/S-2. |
| AR-16 | Medium | Pairing code flow had no SPKI bootstrap before pinning (A1 F-17) | **Resolved (design):** SPKI/cert fingerprint bound into SPAKE2 transcript (or out-of-band verification) in ADR-0010/S-2/SECURITY/DATA_FLOW. |
| AR-17 | Medium | Schema v1 frozen before encryption decision D-07; `StorageCipher` signature missing (A1 F-18) | **Resolved:** S-3 before M1-04 freeze (or neutral ciphertext columns); `StorageCipher` trait defined in STORAGE_DESIGN §7; backlog/readiness gates updated. |
| AR-18 | Medium | Accepted ADR-0005 identity tuple omitted `role` (A1 F-19, A5 F3) | **Resolved:** ADR-0005 Amendment 1 adds `role` + `artifact_manifest_sha256`; glossary/FR-MODEL-01/storage/contracts aligned. |
| AR-19 | Medium | Duplicate discovery trait/API (`ModelSource` vs `ModelDiscovery`; overlapping endpoints) (A5 F7, A2 C-11) | **Resolved:** single `ModelSource`; `ModelDiscovery` removed; endpoints consolidated/marked phase; discovery never ranks. |
| AR-20 | Medium | Phase 1 entry conditions contradicted each other; D-08 listed as entry (A1 F-24, A5 F1) | **Resolved:** ROADMAP Phase 1 entry = D-01/D-02/D-03 (+D-23); spikes/D-05/D-06/D-07 are milestone gates; D-08 Phase 2 only. |
| AR-21 | High | M3 depended on M4 runtime adapter while ordered before it (A1 F-25) | **Resolved:** M2 added for runtime abstraction/mock/contract suite + spikes; M3 consumes `RuntimeCapabilities` fixtures/mock; real adapter probing in M4. |
| AR-22 | High | Phase 1 scope very large / mixed with Phase 2 addendum work (A1 F-26) | **Partially resolved / accepted condition:** backlog restructured (M2, no recommendation engine, execution waves); D-23 asks owner to decide 1A/1B split; scope remains large. |
| AR-23 | Medium | M5 host-mediated prompt plumbing preceded M6; M5 exit assumed real llama.cpp; M7 encryption P0 depends on owner decision/3-OS spike (A1 F-27/F-28) | **Resolved:** M5 uses fake gate, host prompt plumbing in M6; exit wording aligned; S-3 before M1-04/M7, D-07 gate explicit. |
| AR-24 | Medium | `ResourceEstimate` two conflicting definitions; staging/reserve double-counted; missing type catalogue; `CandidateRef` vs `ModelIdentity` (A2 C-01/C-07, A5 F9) | **Resolved:** canonical contract in INTERFACE_CONTRACTS §4.1; installed footprint excludes staging/reserve; `staging_peak`/`free_space_required`; per-field source/confidence; `EstimateInputsSnapshot`/`is_stale`; `SelectionService` trait; `DownloadManager::start(ConfirmationId)`. |
| AR-25 | Medium | Multi-file/split GGUF/projector not representable; missing publisher hash provenance; ETag/Xet resume overclaimed (A2 C-08/C-09, A3 F-10) | **Resolved:** artifact manifest + `artifact_manifest_sha256`; `hash_source`; locally-computed hash warning/ack; resume validation by pinned revision+size+hash, ETag optimization only; redirect Authorization strip; multi-artifact identity/storage. |
| AR-26 | Medium | No Phase 1 schema table list agreement; `download_job` premature; attachments half-defined; `installation_estimate_snapshot` optional; audit kinds incomplete; `tool_audit_log` `auto` mismatch; outbox phase conflict (A1 F-20/F-22/F-23, A5 F12/F14/F15/F18) | **Resolved:** schema v1 list references STORAGE_DESIGN (download_job Phase 2 migration; attachments deferred; estimate snapshot mandatory; audit kinds completed; tool audit decision matches; outbox Phase 2; idempotency/metadata cache added). |
| AR-27 | Low | M2 numbering gap, P1-M6-08 "if time" P0, stale `ModelRole` list, `FR-MODEL-09` downloader wording (A1 F-23, A5 F10/F20/F23) | **Resolved:** M2 exists; P0 task wording cleaned; enum lists aligned; FR-MODEL-09 updated. |
| AR-28 | Low | `apps/veyra-cli` compiled full host stack; `device_sync_state`/estimate snapshot duplication; `veyra-ffi` missing; platform/tool/engine ownership details (A1 complexity, A4 A4-11) | **Resolved/Noted:** CLI host admin feature-gated; `veyra-ffi` added to architecture/inventory/rules; `device_sync_state` retained as low-value diagnostic; snapshot unified. |

## 5. Model intelligence review findings

Source: A2 (C-01…C-13, U-01…U-06, M-01…M-05), A5 (F2/F4/F5/F6/F7/F8/F9/F10/F19/F20/F21/F25), primary.

| # | Severity | Finding | Resolution / status |
|---|---|---|---|
| MI-1 | High | `ResourceEstimate` definitions/provenance/installed-disk semantics conflicted; supporting types undefined (A2 C-01) | **Resolved:** canonical INTERFACE_CONTRACTS §4.1 + MODEL_SELECTION §7; staging separate; per-field source/confidence; types defined. |
| MI-2 | High | Selection order (preflight vs confirmation vs InstallPlan) contradictory across four docs (A2 C-02) | **Resolved:** choose → recompute estimate → preflight → confirm only if preflight ok/not stale → persist InstallPlan → download → verify → register; all docs/API aligned. |
| MI-3 | High | Local import bypassed InstallPlan/preflight; stale `/v1/models/install` (A2 C-03) | **Resolved:** DATA_FLOW §2 rewritten; local import uses selection session; endpoint semantics changed. |
| MI-4 | High | HF search filter requirements overclaimed; protocol endpoints omitted filters; `gated` bool loses auto/manual; role from pipeline_tag misses GGUF repos (A2 C-04/C-09) | **Resolved:** filter coverage documented (server-side vs client post-filter), endpoints expanded, `GatedState`, role inferred from tags/architecture/library; metadata sources explicit; fixture tests required. |
| MI-5 | High | Tool-calling hard filter not implementable from pre-download metadata; gated/license filter placement conflicted; disk filter formula differed (A2 C-05) | **Resolved:** evidence tiers (declared/template → load-verified → benchmarked); tool calling scoring/warning pre-install, runtime gate; gated models visible and blocked at preflight/confirmation until acceptance; disk formula unified. |
| MI-6 | High | General/Coding/STT/TTS profiles had no coherent task weights, rating mapping or auto-selection policy; quality evidence undefined; FR-REC-04 impossible as written (A2 C-06, M-03) | **Resolved:** TaskProfile enum + profile composition weights; rating tier mapping; versioned `SelectionPolicy`; quality evidence schema/unknown handling; FR-REC-04 reworded (measured when available, else labelled estimates); STT/TTS weights deferred to D-16/D-17. |
| MI-7 | High | License FK/order conflict; stale invalidation not deterministic; DownloadManager accepted caller-built plan (A2 C-07) | **Resolved:** pending license on InstallPlan, finalized after verification; `EstimateInputsSnapshot` + `is_stale`; `SelectionService` trait; `DownloadManager::start(ConfirmationId)` server-loaded persisted plan. |
| MI-8 | Medium–High | Download/resume claims exceeded HF API; multi-file/split GGUF/projector not representable; non-LFS hash/ETag; token redirects; storage-location promise (A2 C-08) | **Resolved:** manifest + manifest hash; optional publisher hash with local-compute provenance; resume via size/hash, ETag optimization only; redirect auth strip; job recovery rules; alternate-location promise conditioned on configured storage. |
| MI-9 | Medium | Phase 1 performance estimates conflicted with no-fabrication rule; no heuristic formula (A2 U-01/M-02) | **Resolved:** Phase 1 performance is `Unknown` with null ranges unless a published versioned heuristic is explicitly approved; FR-EST-01/ROADMAP/backlog reworded. |
| MI-10 | High | D-18 fit thresholds/headroom needed in Phase 1 but scheduled for Phase 2; double margin; min-vs-recommended conflict; working-set cap ignored (A2 U-02/M-01) | **Resolved (provisional):** D-18 v0 constants moved to Phase 1 policy (single headroom, comfortable ≤75%, tight ≤95%, will-not-fit >95% on recommended vs post-headroom budget; unified budget uses min(total−OS reserve, Metal working set) minus one headroom); D-18 remains open for final calibration. |
| MI-11 | Medium | KV/overhead/partial-offload formulas under-specified; determinism vs `computed_at` (A2 U-03) | **Resolved:** F16 KV/batch=1 defaults + SWA/MLA/KV-quant caveats; versioned overhead model; partial offload `Unknown` unless runtime exposes planning; timestamp injected/excluded from determinism. |
| MI-12 | Medium | HF metadata/estimator dependency unspecified (config.json/GGUF header, duplicate P1-M3-04, profile plan types) (A2 U-04) | **Resolved:** metadata sources documented; M3-06 includes bounded config/GGUF header; P1-M3-04 folded; `ProfilePlanInput`/`ResourcePlan` defined. |
| MI-13 | Medium | HF API assumptions generalized from one repo; ETag/Xet/signed-commit/pagination/rate limits unverified (A2 U-05) | **Resolved/Noted:** assumptions qualified in MODEL_INTELLIGENCE §2.2; fixture tasks added; readiness wording corrected; no fabricated claims. |
| MI-14 | Low–Medium | `ModelCardData` missing profile/target, rating mandatory, staging semantics; type catalogue incomplete (A2 C-10/C-11/C-13, U-06) | **Resolved:** card includes profile/target, rating may be `Unrated`, staging/free-space fields; type catalogue expanded; snapshot mandatory; metadata cache added. |
| MI-15 | Medium | Voice licensing/resource claims overgeneralized (Kokoro/sherpa-onnx phonemizers, “small/CPU”) and FR-VOICE-05 vs D-19 governance conflict (A2 C-12/M-05) | **Resolved/Noted:** pipeline license inventory required in D-16/S-4; espeak-ng caution added; resource statement qualified; raw-audio discard fixed by FR-VOICE-05, D-19 covers retention UX/storage/TTL/encryption/transport; FR-PROF-03/D-17 wording separated. |
| MI-16 | Low | Enum/naming drift (`unmeasured_class_estimate`, fit casing, `vision_projector`, `auto` audit, turn queued/running) (A5 F25, A2 C-09) | **Resolved:** wire names unified; fit casing consistent; role lists aligned; audit decisions aligned; turn flow Queued→Running. |

## 6. Security review findings

Source: A3 (F-01…F-18), A1 F-11/F-16/F-17, A5 F11, primary.

| # | Severity | Finding | Resolution / status |
|---|---|---|---|
| SEC-1 | High | Local-admin endpoints relied on loopback as authentication; admin token undefined; no local-process threat row (A3 F-01, A1 F-16, A5 F11) | **Resolved (design) + gate:** D-21; explicit OS-user-bound local-admin auth required, loopback claim corrected; threat T-59; negative tests; mechanism finalized in D-21/S-2. |
| SEC-2 | High | Permission decisions/cancel only required `chat` scope, not origin-device binding (A3 F-02) | **Resolved:** `origin_device_id` + `request_id`; endpoints accept only originating device or local admin (`origin_device_mismatch`); contract tests. |
| SEC-3 | Medium–High | Phase 1 backup/export unencrypted while at-rest encryption gates M7; attachments/retained audio outside encryption options (A3 F-03) | **Resolved:** Phase 1 backups passphrase-encrypted (plaintext only explicit opt-in with warning/restrictive perms); attachments deferred from v1; retained audio opt-in, file-level encrypted, excluded from logs/diagnostics/export; S-3 scope updated. |
| SEC-4 | Medium | FR-DATA-05 cited wrong decision D-03, weaker priority/phase (A3 F-04, A5 F5) | **Resolved:** cites D-07/ADR-0011, MUST before real user data, M1-04/M7 gate. |
| SEC-5 | Medium | Challenge freshness, session token TTL, clock skew, bearer binding semantics unspecified (A3 F-05) | **Resolved (design):** single-use nonce + issued-at window, server-authoritative TTL/idle timeout, clock-skew tolerance, immediate revocation/scope effect; bearer semantics reworded; S-2 finalizes token vs mTLS/DPoP. |
| SEC-6 | Medium | Host/device key rotation, recovery, lost-key, cert-repair flows absent (A3 F-06, A1 F-17, A5 F17) | **Resolved/decision gate:** D-22; threats T-61; re-pair consequence documented (HostId/SPKI change); S-2/M6/M7 tests; host-key backup/escrow open. |
| SEC-7 | Medium | HF token had no secret-set path; redirect/cross-origin token forwarding and URL validation unspecified (A3 F-07, A2 C-08) | **Resolved:** write-only `POST /v1/secrets/hf-token` + CLI; SecretStore; `Authorization` stripped on cross-origin redirects; HTTPS/host allowlist; repo/revision/path validation; tests. |
| SEC-8 | Medium | Local-path import allowed for remote `models.manage` clients; no source-path restriction (A3 F-08) | **Resolved:** local path restricted to local admin/configured import dir; remote clients upload to staging only; canonicalize/contain; test. |
| SEC-9 | Medium | Security-sensitive settings writable via default `settings.write` (LAN/bind/retention) (A3 F-09) | **Resolved:** classified; sensitive settings require `host.admin` or local admin; contract updated. |
| SEC-10 | Medium | Missing publisher-hash fallback weakened T-12 residual; conflicting with threat model (A3 F-10) | **Resolved:** `hash_source` provenance; warning + explicit acknowledgment; T-12 residual split (Low publisher-hashed / Medium locally hashed). |
| SEC-11 | Medium | Phase 1 M0 lacked pinned CI actions/SBOM claimed by TB7/T-44 (A3 F-11) | **Resolved:** P1-M0-07 pinned actions, dependency review, SBOM; CI docs updated. |
| SEC-12 | Medium/Low | Sidecar token via argv world-readable on Linux; loopback+token not same-user boundary (A3 F-12) | **Resolved:** token via env/stdin/fd, never argv; test; threat wording corrected. |
| SEC-13 | Medium (hypothesis) | TTS phonemizer GPL (espeak-ng) dependency risk not noted for Apache-2.0 TTS candidates (A3 F-13, A2 C-12) | **Resolved/Noted:** pipeline license inventory in D-16/S-4; LICENSING/MODEL_SELECTION/RISK updated. |
| SEC-14 | Medium/Low | Voice requirement/contract gaps: no-background-listening/indicator missing from FR-VOICE-05; retained audio storage/export/delete undefined; `input_modality` missing (A3 F-14) | **Resolved:** FR-VOICE-05 updated; retained audio rules added; `Turn.input_modality` added; attachments deferred; D-19 scoped. |
| SEC-15 | Low | QR/pairing-secret exposure threat not modeled; scope selection at pairing undefined (A3 F-15) | **Resolved:** T-60; local-admin-gated single-use window; scope selection at pairing in contract/data flow; audit. |
| SEC-16 | Low (hypothesis) | `tool_policy` could auto-allow high-risk tools (A3 F-16) | **Resolved:** contract rule: only low-risk reversible tools may be pre-authorized; high-risk always per-call approval; test. |
| SEC-17 | Low | Audit "append-only" unenforced; device revocation didn't revoke grants; scope-change effect on live tokens undefined (A3 F-17) | **Resolved:** triggers/restricted role; revocation revokes grants; live scope/revocation checks; storage/security updated. |
| SEC-18 | Low | Crypto/TLS provider licenses not in allowlist; SQLCipher OpenSSL; Tauri JS supply chain (A3 F-18, A4 improvements) | **Resolved/Noted:** LICENSING/RUST_WORKSPACE updated; verify per-crate in M0; Phase 2 JS lockfile/audit. |

## 7. Cross-platform review findings

Source: A4 (A4-01…A4-16), A1 (F-24/F-25/F-26), A5 (F1/F2/F20), primary.

| # | Severity | Finding | Resolution / status |
|---|---|---|---|
| XP-1 | High | Phase 1 exit required three-OS evidence but backlog verified Linux only; S-1 Linux-only; CI runners not pinned (A4-01/A4-06) | **Resolved:** M7-06 requires recorded real Windows 11 + macOS 14+ Apple Silicon runs (host, hardware profile, backend probe, llama.cpp smoke); CI runner images pinned; fixtures are not platform evidence. |
| XP-2 | High | Platform capability model absent from INTERFACE_CONTRACTS despite citation (A4-02) | **Resolved:** `PlatformCapability`/`PlatformCapabilityStatus` added; `/v1/info`; cross-reference fixed. |
| XP-3 | High (Phase 3) | Ownership contradiction: `veyra-platform` vs native shells for Keychain/Keystore, NSD/Bonjour, permissions (A4-03/A4-04/A4-11) | **Resolved (design) + decision gate:** D-24; native `PlatformServices` over UniFFI (or cfg modules) as single owner; `veyra-ffi` added with dependency rule; native discovery adapters + manual fallback; Phase 3 real-device spike. |
| XP-4 | Medium | CI `--all-features` conflicted with SQLCipher/OpenSSL; MSRV 1.9x vs 1.94/1.95; unsafe `forbid` vs FFI allow (A4-05/A4-07/A4-13) | **Resolved:** default CI without `--all-features`; dedicated SQLCipher job; MSRV ≥1.95; `unsafe_code = "deny"` with audited module `allow`. |
| XP-5 | Low/Medium | Quick Panel phase conflict/undefined; wake-word restriction inconsistent (A4-08/A4-09) | **Resolved:** Quick Panel/custom phrases defined and Phase 4 only; wake word desktop/eligible host only in requirements/scope/roadmap. |
| XP-6 | Medium | D-15 priority too low for M6-02 host identity storage (A4-10) | **Resolved:** D-15 P0 before M1-06/M6-02; readiness/backlog updated. |
| XP-7 | Low/Medium | Tauri plugins vs `veyra-platform` OS-service ownership ambiguous (A4-12) | **Resolved (design):** `veyra-platform` canonical; Tauri shell delegates or documents plugin mapping; ADR-0012 Phase 2 spike. |
| XP-8 | Medium (hypothesis) | Secure Enclave/Keystore matrix overstates hardware-backed Ed25519 support (A4-14) | **Resolved:** wording: software-protected Ed25519 keys in OS secure storage; hardware-backed P-256 would need ADR; assumption A-31. |
| XP-9 | Medium/High | Mobile notifications promised without background delivery mechanism (A4-15) | **Resolved:** local/foreground notifications only; no FCM/APNs/cloud push in initial product; scope/assumption/risk updated. |
| XP-10 | Medium | Packaging/signing/notarization deferred to Phase 3 while Phase 2 expects desktop client on three OSes (A4-16) | **Resolved:** Phase 2 = developer builds; signing/notarization/distribution packaging = Phase 3; scope/roadmap/platform table updated. |
| XP-11 | Medium | Missing native integration requirements: macOS purpose strings/entitlements, Windows AUMID, Linux WebKitGTK/AppIndicator, desktop mic capture, QR camera permission, App Intents extension, voice audio transport, mobile cache/toolchain, platform traits (A4 §2) | **Resolved/Noted:** added to CROSS_PLATFORM §8 corrections, MODEL_SELECTION D-19, BACKLOG Phase 2/3 preview; platform traits in INTERFACE_CONTRACTS §4; these remain Phase 2/3 design/test tasks. |
| XP-12 | Medium/High future | Quick Invoke/Companions feasibility: Wayland, macOS App Intents extension, iOS/Android restrictions, client-local actions/overlays/accessibility (A4 §3) | **Noted as future prerequisites:** CROSS_PLATFORM §8 items 11–12; client-action capability contract, platform limits, reduced motion; no Phase 1 impact; recorded in risk register R-38. |

## 8. Contradictions and inconsistencies (reconciliation ledger)

| # | Contradiction | Status after closure review |
|---|---|---|
| C-1 | ROADMAP Phase 1 entry required D-05/D-06/D-07/D-08 and completed spikes; readiness/backlog start M0/M1 after D-01/D-02/D-03 | **Resolved** — ROADMAP entry rewritten to match readiness; D-05/D-06/D-07 are milestone gates, D-08 Phase 2. |
| C-2 | Phase 1 backlog implemented Proposed ADR-0016/0017 without accepted decision; condition #6 not resolvable | **Resolved** — ADR-0018 accepted Phase 1 contract subset; ADR-0016/0017 remain Proposed for policy/voice; condition #6 marked resolved. |
| C-3 | ADR-0005 tuple vs contracts/storage with `role` (and manifest) | **Resolved** — ADR-0005 Amendment 1 accepted; glossary/requirements/storage/contracts aligned. |
| C-4 | `DATA_FLOW` §2.1/§2.2 used nonexistent `/v1/models/install`, skipped preflight/confirmation/license; §2.1 local import direct registration | **Resolved** — rewritten to selection-session/InstallPlan/preflight/verification/registration; endpoint removed. |
| C-5 | `FR-DATA-05` cited D-03 and Phase 2/SHOULD; M7/readiness gate encryption | **Resolved** — D-07, MUST before real data, M1-04/M7 gate. |
| C-6 | Memory-fit estimator assigned to both `veyra-hardware` and `veyra-models`; duplicate backlog tasks | **Resolved** — `ResourceEstimator` only; hardware budgets; P1-M3-04 folded. |
| C-7 | Two discovery ports/endpoints (`ModelSource`/`ModelDiscovery`; `/models/discover` vs `/selection/search`) | **Resolved** — single `ModelSource`; endpoints differentiated/clarified, no duplicate recommendation endpoint. |
| C-8 | No host-level event stream for documented host/download events; download progress attached to turn stream | **Resolved** — `GET /v1/events`; turn streams per-turn only. |
| C-9 | `TargetDeviceRef.device_id: DeviceId` held HostId; `ProfileSnapshotId` undefined; HardwareProfile lacked fingerprint | **Resolved** — tagged target id, snapshot id, fingerprint/working-set/disk fields. |
| C-10 | Phase 1 backlog included recommendation engine v0 despite Phase 2 scope | **Resolved** — P1-M3-11 removed; Phase 2 preview only. |
| C-11 | Local-admin auth undefined; loopback claim incorrect | **Resolved (design) + D-21 gate** — explicit auth mechanism required; threat/tests added. |
| C-12 | Attachments in schema v1/ContentPart but no owner/endpoint/phase | **Resolved** — attachments deferred from v1; `ContentPart` text only; future migration. |
| C-13 | Port inventories disagreed across ARCHITECTURE/INTERFACE/BACKLOG; SelectionService/ModelRegistry/BenchmarkService missing | **Resolved** — canonical port table expanded; backlog references it. |
| C-14 | Audit kinds missed verification/download completion/import/blocked | **Resolved** — kinds completed. |
| C-15 | Schema v1 table list omitted addendum tables; download_job premature | **Resolved** — M1-04 references STORAGE_DESIGN; download_job Phase 2 migration. |
| C-16 | `FR-MODEL-09` said downloader optional/later vs Phase 2 MUST; FR-MODEL-08 said speech later; FR-MEM phases; FR-INST-03 ONNX; FR-SEL-08 gesture | **Resolved** — requirements aligned. |
| C-17 | M2 missing; M3→M4 dependency order; M5 host prompt before M6; M7 encryption before S-3 | **Resolved** — M2 added; dependency graph corrected; M5/M6 split; S-3 before M1-04 freeze/M7. |
| C-18 | Stale counts (50 vs 51 threats, six vs 8 proposed ADRs, D-01…D-15, 17 vs 19 ADRs, 31/32 files, 14 vs 19 ADRs) | **Resolved** — counts updated across Home/status/phase record/roadmap/AGENTS. |
| C-19 | `FR-DATA-05` / `NFR-PRIV-01` overclaim (diagnostic upload) | **Resolved** — NFR-PRIV-01 wording corrected (local bundle, no automatic upload). |
| C-20 | Enum/naming drift (`unmeasured_class_estimate`, fit casing, `installation.role` missing vision_projector, `auto` audit decision, turn Queued/Running, `installation_estimate_snapshot` vs `resource_estimate_snapshot`) | **Resolved** — unified names/casing; turn flow Queued→Running; storage/contracts aligned. |
| C-21 | `PROJECT_BRIEF` glossary still said task-profile bindings/speech later; CROSS_PLATFORM referenced wrong §2.6 | **Resolved** — glossary updated; reference corrected to PlatformCapability §2.6/§5.1. |
| C-22 | Model card rating mandatory in Phase 1 while recommendation engine is Phase 2; manual search "discovery only" vs every candidate rating | **Resolved** — `Unrated` allowed; FR-SEL-06/§4.2/§6.1 aligned. |
| C-23 | D-19 listed raw-audio discard as open while FR-VOICE-05 made it MUST; D-17 asked one LLM vs two while FR-PROF-03 mandates one LLM may serve both | **Resolved** — D-19 scoped to retention UX/storage/transport; D-17 wording changed to coding-specific recommendation in addition to shared LLM. |

## 9. Critical risks

| Risk | Severity | Why it matters | Required response |
|---|---|---|---|
| **R-35** Contract drift → unsafe install/selection flow | High (16) | Stale `/v1/models/install`, local-import bypass, duplicate estimator/discovery, missing host events could be implemented as written | Corrections applied; contract tests in M1/M3 must prove no-plan-no-download, verification-before-registration, stale invalidation, host events |
| **R-36** Phase 1 scope too large | High (16) | ~60 tasks + 3 spikes + cross-OS hardware/pairing/encryption; risk of stalled phase | D-23 execution waves (1A/1B); M0/M1 first; owner decides split; keep addendum selection pipeline separable |
| **R-33** Local-admin auth gap | High (15) | Loopback does not identify OS user; pairing start/delete-all/host.admin/local import/security settings could be abused by local process | D-21 mechanism before M6; threat T-59; negative tests; local-admin auth in S-2 prototype |
| **R-06/R-07/R-14** Supply chain / prompt injection / dependencies | High | Model/runtime/dependency compromise and tool misuse remain top security risks | Existing controls + pinned CI actions/SBOM, redirect auth strip, hash provenance, sidecar token not argv, no risky Phase 1 tools |
| **R-05/R-08/R-09** Cross-platform build, pairing, mobile restrictions | High | Three-OS evidence, TLS/pairing crypto, mobile background limits can invalidate plans | S-2 evidence; pinned CI runners; real Windows/macOS evidence in M7; optional capabilities/fallbacks; no background wake word |
| **R-27/R-29/R-30/R-37** Selection trust & voice privacy/licensing | High/Medium | Misleading estimates, manual validation bypass, audio retention, GPL phonemizer risk | Honest `Unknown`/range labels, validation parity, audio discard default/encrypted opt-in, D-16 spike license inventory |
| **R-38/R-39** Mobile boundary/notifications/packaging; multi-file/hash provenance | Medium/High | Phase 2/3 could overpromise notifications/signing; split GGUF/missing publisher hashes weaken verification | D-24 boundary, local/foreground notifications only, Phase 3 packaging, artifact manifest + `hash_source` |

## 10. Remaining decisions

No proposed ADR is accepted by this review on the owner's behalf. Recommendations are not
decisions. D-16…D-20 remain Phase 2 proposals; D-21/D-22/D-24 are newly registered.

### 10.1 Decision analysis (D-01 … D-24)

| ID | Current status | Technical issue | Alternatives | Recommended resolution | Consequences | Owner approval? |
|---|---|---|---|---|---|---|
| **D-01** Core license | Open — Apache-2.0 recommended (ADR-0013) | M0 cannot finalize Cargo metadata, NOTICE and `cargo deny` allowlist | MIT; Apache-2.0; GPL-3.0; dual | Approve **Apache-2.0** core; keep free-core commitment; legal review before public release | Patent grant + permissive Pro/plugins; NOTICE hygiene; no protection from proprietary forks | **Yes** — before M0 |
| **D-02** Platform priority/targets | Open — ADR-0014 | CI matrix, packaging, signing and platform scope depend on targets | Win/Linux/macOS first; Windows-only; mobile-first | Approve **Win11 x64, Linux x64, macOS 14+ (Apple Silicon primary)** P1–2; Android/iOS clients P3; no mobile host | Three-OS effort; mobile waits | **Yes** — before M0 |
| **D-03** Phase 1 scope | Open — updated to include ADR-0018 subset | Old text omitted addendum Phase 1 items; condition #6 ambiguous | Core only; core + addendum subset; include downloader/recommendation/voice | Approve Phase 1 **incl. roles/profile schema, estimator v0, selection interfaces, local-import preflight/verification/license, basic HF metadata**; exclude downloader/recommendation/UI/voice pipeline | Larger but coherent Phase 1; clean Phase 2 | **Yes** — before Phase 1 start |
| **D-04** Runtime binary distribution | Open | `llama-server` binaries not bundled by default; packaging/signing/update/license/provenance | Bundle all; user-installed; verified download; hybrid | Decide after S-1; evaluate **CPU/Metal baseline bundled + verified GPU backend downloads** vs user-supplied; verify hashes/signatures | App size/update/support trade-offs; MIT notice | **Yes** — before M4 packaging / Phase 2 |
| **D-05** Initial inference strategy (ADR-0009) | Proposed — S-1 required | Sidecar loopback/tool/stream/GPU probing unproven | llama.cpp sidecar; mistral.rs; Candle; Ollama bundled | Keep Proposed; run S-1; accept only if criteria pass; else evaluate mistral.rs/Candle | Isolation/breadth vs process complexity | **Yes** — after S-1 |
| **D-06** Transport/pairing crypto (ADR-0010) | Open — S-2 required | TLS/SPAKE2 transcript, SPKI binding, nonce/TTL/skew, cert rotation/repair, local-admin auth, token vs mTLS not finalized | TLS 1.3 pinned + Ed25519 + QR/SPAKE2; Noise; plain HTTP+token; TOFU | Keep Proposed; S-2 with negative tests + SPKI-in-transcript + local-admin prototype + rotation/repair | Standard transport; crypto/pairing work | **No** (architect; owner informed) — before M6 |
| **D-07** Encryption at rest (ADR-0011) | Open — S-3 required | SQLCipher build/attribution vs AEAD search limits; key recovery/headless fallback; file encryption scope | SQLCipher; app AEAD; hybrid | Keep Proposed; S-3 on 3 OSes **before M1-04 schema v1 freeze**; accept option + key/fallback (D-15) before real user data | No real user data until decided; FTS/vector impact | **Yes** (owner+architect) — before M1-04/M7 |
| **D-08** Desktop UI stack (ADR-0012) | Open — Tauri v2 recommended | UI stack affects Phase 2 cost/accessibility/plugins; not Phase 1 | Tauri v2; native Rust toolkit; Electron; native ×3 | Keep Proposed; approve after Phase 2 3-OS spike (WebView, shortcuts, notifications, packaging) | Rust reuse/small bundles; WebKitGTK quirks | **Yes** — before Phase 2 |
| **D-09** Memory scope | Open — recommended | Phase 1 minimal facts vs defer all; embedding dependency | Explicit facts P1; defer all to P2; embeddings P1 | Approve **explicit facts only P1** (save/list/delete, keyword, off by default); embeddings P2 | Small Phase 1 surface; memory usable early | **Yes** — before M5 |
| **D-10** Benchmark evidence/calibration | Open | Which quality sources trusted; calibration provenance; validated thresholds | Model-card eval + local benchmarks; external leaderboards; community | Start **model-card eval tables with provenance + local benchmarks**; no unverified leaderboards; tie D-18 | Conservative ratings; slower calibration | **Yes** (owner+architect) — before Phase 2 |
| **D-11** Pro boundary | Open | Future Pro must not paywall privacy/security/local inference | Define now; defer; never Pro | Keep deferred; record free-core commitment; no Pro work before Phase 2/3 stability | No Phase 1 impact | **Yes** (future) |
| **D-12** Host lifecycle/packaging | Open | Tray vs service vs embedded host | Tray; service; both; embedded host | Phase 2: **tray/menu-bar first**, optional OS service later, optional embedded host single-device | Simpler Phase 1; packaging deferred | **Yes** (owner+architect) — Phase 2 |
| **D-13** Contribution/trademark | Open | DCO vs CLA; trademark policy | DCO; CLA; none | Approve **DCO + explicit trademark policy** before external contributions | Low friction; name protection | **Yes** — before public contributions |
| **D-14** Mobile targets/store | Open | minSdk/iOS version, store vs direct, background/local-network policy | Recent OS + stores; older; direct | Phase 3: recent OS versions, client-first, store compliance review | Bounded mobile scope | **Yes** — Phase 3 |
| **D-15** Headless secret fallback | Open — P0 | Linux headless may lack Secret Service | Passphrase-wrapped key (Argon2id); unencrypted warning; refuse | **Passphrase-wrapped key primary fallback**, unencrypted only explicit warning and never key beside DB; finalize with D-07/S-3 | Usable headless hosts; passphrase UX | **No** (architect+owner) — before M1-06/M6-02 |
| **D-16** Voice engines/phase | Open | No single Rust engine; Piper GPL; TTS phonemizer/espeak-ng GPL; streaming/phase unclear | whisper.cpp + Kokoro/sherpa-onnx; sherpa-onnx both; Candle/ort; defer pipeline P3 | Run time-boxed **Phase 2 spike S-4** with full engine+frontend+phonemizer+model license inventory; keep Phase 2 selection/install/settings unless spike passes; no GPL in-process | Voice pipeline may move to P3; license-safe | **Yes** (owner+architect) — before Phase 2 voice work |
| **D-17** Automatic selection policy | Open | Thresholds undefined; auto-pick can choose poor/incompatible model; shared vs coding-specific model | Conservative auto-pick; always list; per-role thresholds | Conservative: auto-pick only **Best/Good + confidence ≥ medium + comfortable fit + acceptable license + verified metadata**; otherwise list; one LLM may serve both; coding-specific only if clearly better and fits; never auto-download; versioned `SelectionPolicy` | Fewer auto-picks on modest hardware | **Yes** (owner+architect) — before Phase 2 onboarding |
| **D-18** Estimator calibration/thresholds | Open — Phase 1 provisional | Headroom/fit boundaries/measured-similar threshold; double margin; min-vs-recommended | Fixed defaults; configurable policy; measured classes | Phase 1 v0 provisional: **single 15–20% headroom; comfortable ≤75%, tight ≤95%, will-not-fit >95% of post-headroom budget (recommended value); unified budget uses Metal working set cap**; Phase 2 calibration requires exact fingerprint+runtime build for MeasuredThisDevice, matching hardware class + ≥1 record for MeasuredSimilarHardware | Conservative estimates; more Unknown/low confidence until benchmarks | **No** (architect; owner informed) — provisional Phase 1 / final Phase 2 |
| **D-19** Voice packaging/audio retention | Open | In-process vs sidecar; duplex audio transport; retained-audio storage/TTL/encryption; indicator | Host sidecar/CLI; ONNX in-process; client-local; retain vs discard | Host-side speech adapters (sidecar/CLI/ONNX, no GPL in-process); authenticated duplex audio transport (WebSocket/HTTP2/chunked POST); raw audio discard default fixed by FR-VOICE-05; retention opt-in encrypted/TTL/export-excluded; mic permission/indicator on client; no background listening | Needs protocol audio channel if voice is client→host; strong privacy default | **Yes** (owner+architect) — Phase 2/3 |
| **D-20** Candidate catalog | Open | Live HF search quality/provenance vs curated list; Best match evidence bar | Live only; curated seed catalog; both | **Both:** small versioned curated seed catalog (pinned revisions, hashes, licenses, provenance, evidence) as a `ModelSource` for onboarding/auto-selection + live HF search for manual; never rank live search; independent evidence/local benchmark for Best match | Reliable onboarding; catalog maintenance | **Yes** (owner+architect) — before Phase 2 |
| **D-21** Local-admin authentication | Open — new P0 | Loopback does not identify OS user; admin endpoints undefined auth | SecretStore credential; Unix peer cred; named-pipe ACL | Explicit OS-user-bound local-admin credential required for pairing start, delete-all, host.admin, local import, security-sensitive settings; verify every request; S-2 prototype + M6 tests | Real local-admin boundary; headless UX needs credential setup | **Yes** (owner+architect) — before M6-02/M6-04 |
| **D-22** Host key recovery/rotation/repair | Open | Host key loss changes HostId/SPKI and unpairs devices; no rotation/escrow; data-key recovery | Backup/escrow host key; accept re-pair; passphrase identity backup | Decide in S-2/M6: default **no silent escrow; document re-pair**; optional encrypted identity backup; rotation/repair flow + tests; data-key recovery explicit | Reinstall/loss requires re-pair; encrypted data may be irrecoverable | **Yes** (owner+architect) — S-2/M6/M7 |
| **D-23** Phase 1 execution split | Open — new | Phase 1 backlog large; risk of stalled phase | One phase; 1A core host/CLI + 1B model intelligence/selection | Owner decides before start; recommended if schedule risk high: **1A (M0–M2, M4–M7 core) + 1B (M3 addendum/selection/profile)**; dependency order unchanged | Smaller reviewable milestones; slightly more coordination | **Yes** — before Phase 1 start |
| **D-24** Mobile platform boundary/`veyra-ffi` | Open — new | Keychain/Keystore, NSD/Bonjour, permission ownership ambiguous; `veyra-ffi` absent | Native PlatformServices over UniFFI; cfg modules; mixed | Native Swift/Kotlin `PlatformServices` + native NSD/Bonjour adapters passed into `veyra-client` over UniFFI; `veyra-ffi` depends only on client + protocol/core; Phase 3 real-device spike | Clear mobile boundary; some native code required | **Yes** (owner+architect) — Phase 3 design |

### 10.2 Proposed ADRs — review position

| ADR | Position |
|---|---|
| ADR-0009 llama.cpp sidecar | Keep **Proposed**; S-1 must prove loopback/token (not argv), streaming, tool JSON, cancellation, measurements, orphan cleanup. |
| ADR-0010 transport/discovery/pairing | Keep **Proposed**; S-2 must finalize transcript/SPKI binding, nonce/TTL/skew, local-admin auth, cert rotation/repair and negative tests. |
| ADR-0011 encryption at rest | Keep **Proposed**; S-3 must compare build/performance/key recovery/file encryption; complete before M1-04 freeze. |
| ADR-0012 Tauri v2 | Keep **Proposed**; Phase 2 3-OS spike; no Phase 1 dependency. |
| ADR-0013 Apache-2.0 | Keep **Proposed** until owner D-01 approval; legal review before public release. |
| ADR-0014 platform priorities | Keep **Proposed** until owner D-02 approval. |
| ADR-0016 selection modes/onboarding | Keep **Proposed** for policy thresholds/catalog/calibration/UI; Phase 1 contract subset accepted in ADR-0018. |
| ADR-0017 independent voice components | Keep **Proposed** for engine selection/packaging/audio retention/phase; Phase 1 contract subset accepted in ADR-0018. |
| ADR-0018 Phase 1 contract subset | **Accepted** (architect, closure review); technical invariants required by the addendum; no owner policy decision taken. |
| ADR-0005 Amendment 1 | **Accepted** (architect, closure review); `role` + manifest hash in identity tuple. |

## 11. Required corrections

### 11.1 Applied in this closure review (documentation only)

| Area | Correction | Files |
|---|---|---|
| ADR governance | ADR-0005 Amendment 1 (role + artifact manifest in identity tuple); ADR-0018 accepted Phase 1 contract subset; ADR-0016/0017 remain Proposed | `docs/adr/ADR-0005-amendment-1-*.md`, `docs/adr/ADR-0018-*.md`, `ADR_INDEX.md`, `Home.md` |
| Phase 1 gate | ROADMAP entry/exit aligned with readiness; D-08 removed from entry; spikes as milestone gates; Phase 2 developer builds vs Phase 3 packaging; Quick Panel Phase 4; wake word restriction | `ROADMAP.md`, `PRODUCT_SCOPE.md`, `PRODUCT_REQUIREMENTS.md` |
| Selection/install flow | Canonical order (choose → estimate → preflight → confirm → persisted InstallPlan → download/import → verify → register); `/v1/models/install` removed; local import via selection session; license acceptance finalized in registration transaction | `DATA_FLOW.md`, `MODEL_SELECTION_AND_ONBOARDING.md`, `INTERFACE_CONTRACTS.md`, `STORAGE_DESIGN.md`, `ADR-0018` |
| Contracts/types | Single `ModelSource`; canonical `ResourceEstimate`/`CandidateRef`/`TargetDeviceRef`/`EstimateInputsSnapshot`/`SelectionService`/`DownloadManager::start(ConfirmationId)`; artifact manifest/hash_source; `InputModality`; `PlatformCapability`; host `/v1/events`; permission origin binding; idempotency; HF token endpoint; settings authz | `INTERFACE_CONTRACTS.md`, `STORAGE_DESIGN.md`, `MODEL_SELECTION_AND_ONBOARDING.md` |
| Estimator | Installed footprint vs staging/reserve; per-field source/confidence; performance `Unknown` in Phase 1 unless published heuristic; D-18 provisional constants; unified-memory single headroom; KV caveats; partial offload `Unknown` unless runtime supports | `MODEL_SELECTION_AND_ONBOARDING.md`, `MODEL_INTELLIGENCE_RESEARCH.md`, `HARDWARE_PROFILING_RESEARCH.md`, `PRODUCT_REQUIREMENTS.md` |
| Security | D-21 local-admin auth; D-22 key recovery; D-15 gate; origin-device permission binding; encrypted backups; retained-audio encryption/export exclusion; HF redirect strip; local import restriction; security settings authz; T-59…T-62; session TTL/nonce/skew; SPKI in transcript; sidecar token not argv; CI actions/SBOM | `SECURITY_RESEARCH.md`, `THREAT_MODEL.md`, `INTERFACE_CONTRACTS.md`, `STORAGE_DESIGN.md`, `MODEL_SELECTION_AND_ONBOARDING.md`, `RISK_REGISTER.md`, `ASSUMPTIONS.md`, `LICENSING_RESEARCH.md` |
| Cross-platform | Real Windows/macOS evidence required; pinned CI runners; MSRV ≥1.95; `unsafe_code = "deny"`; `--all-features` removed from default CI; mobile boundary D-24/`veyra-ffi`; local/foreground notifications; Phase 3 packaging; platform permission/transport notes | `CROSS_PLATFORM_RESEARCH.md`, `RUST_WORKSPACE_DESIGN.md`, `ROADMAP.md`, `PRODUCT_SCOPE.md`, `PHASE_1_BACKLOG.md`, `SYSTEM_COMPONENTS.md` |
| Backlog | M2 runtime abstraction + spikes; M3 consumes fixtures; local-import pipeline; estimator v0; no recommendation engine in Phase 1; local-admin auth/events/idempotency; cross-platform evidence; Graphify memory notes; execution waves D-23 | `PHASE_1_BACKLOG.md` |
| Counts/links/glossary | 19 ADR files (11 accepted/8 proposed), D-01…D-24, 32 required docs, 51 threats; glossary role bindings/Quick Panel; counts/links synced | `AGENTS.md`, `Home.md`, `CURRENT_STATUS.md`, `PHASE_0_FOUNDATION.md`, `ROADMAP.md`, `PROJECT_BRIEF.md`, `OPEN_DECISIONS.md` |

### 11.2 Remaining before or during Phase 1

1. **Owner approvals:** D-01, D-02, D-03 (incl. ADR-0018 subset), D-23.
2. **Spikes:** S-1 before M4; S-2 before M6 pairing; S-3 before M1-04 schema v1 freeze/M7.
3. **Decisions at gates:** D-21 before M6-02/M6-04; D-15 before M1-06/M6-02; D-09 before M5; D-07 at M1-04/M7; D-05/D-06 at M4/M6; D-22 at S-2/M6/M7; D-04 before M4 packaging.
4. **Implementation obligations:** contract tests for every resolved finding (no-plan-no-download, verification-before-registration, origin-device binding, local-admin refusal, hash provenance, stale invalidation, host events, idempotency, manifest/split GGUF, estimator determinism); real Windows/macOS evidence in M7; independent security review M7.
5. **Phase 2/3 decisions:** D-08, D-10, D-16…D-20, D-24, D-12, D-14; mobile permission/manifest matrix, audio transport, desktop capture, packaging prerequisites, Quick Invoke/Companions client-action contract.
6. **No code or runtime evidence yet:** Phase 1 must build and verify it; documentation alone does not establish readiness.

## 12. Phase 1 readiness assessment

| Area | Classification | Evidence / condition |
|---|---|---|
| Product requirements | **PROPOSED** | PRODUCT_REQUIREMENTS (104+ IDs) reconciled with addendum and closure corrections; owner sign-off D-03 still required |
| Rust workspace architecture | **ACCEPTED** | ADR-0001; corrected dependency graph (models core-only, CLI host-admin feature-gated, `veyra-ffi` boundary); M0 guard tests |
| Crate responsibilities | **ACCEPTED** | ADR-0015/0018; SYSTEM_COMPONENTS/RUST_WORKSPACE aligned; hardware budgets vs estimator ownership resolved |
| Core interface contracts | **PROPOSED** | Canonical INTERFACE_CONTRACTS after corrections; must be validated by M1 contract tests and S-1/S-2 |
| Initial inference strategy | **PROPOSED** | ADR-0009; S-1 must pass; D-05 after S-1; D-04 binary distribution |
| Hardware profiling | **PROPOSED** | Profile v1 contract with fingerprint/snapshot/working set/budgets; M3 fixtures + real Windows/macOS evidence in M7 |
| Model intelligence | **PROPOSED** | HF metadata/filter limits documented; metadata sources/config/GGUF header; Phase 1 metadata only; Phase 2 recommendation |
| Resource estimation | **PROPOSED** | Canonical ResourceEstimate; estimator v0 in M3; performance `Unknown` allowed; D-18 provisional constants |
| Model selection/installation architecture | **ACCEPTED (contract) / PROPOSED (policy)** | ADR-0018 accepted Phase 1 invariants; ADR-0016/0017 policy/engines Proposed; local import pipeline corrected |
| Centralized host architecture | **ACCEPTED** | ADR-0003; host API/events/pairing/sync corrected; no cloud/remote default |
| Device communication | **PROPOSED** | TLS/SPKI/SPAKE2/local-admin/session lifecycle/events specified; S-2 evidence required before M6 |
| Storage and memory | **ACCEPTED / UNRESOLVED** | ADR-0006 SQLite + corrected schema; encryption at rest D-07/S-3 unresolved before schema freeze/real data; D-09 memory scope |
| Security boundaries | **ACCEPTED (principles) / PROPOSED (mechanisms)** | ADR-0007 + threat model 51 threats; D-21 local-admin auth, D-15 fallback, S-2 crypto, origin binding, hash policy, backup/audio encryption pending evidence |
| Dependency and licensing strategy | **UNRESOLVED** | ADR-0013 Apache-2.0 recommended; D-01 owner approval; DCO/trademark D-13; license allowlist incl. TLS/JS/voice pipeline |
| Testing and verification | **ACCEPTED** | ENGINEERING_CONVENTIONS; contract-test table expanded; CI matrix/pinned runners/MSRV/actions/SBOM corrections; no tests exist yet |
| Phase 1 backlog | **PROPOSED** | Corrected M0–M7 with M2, gates, waves D-23; owner approval D-03/D-23 |
| Environment readiness | **READY** | Rust 1.100.1 at `~/.cargo/bin`, Linux x86_64, 8 CPUs, 18 GiB RAM, NVIDIA MX250 2 GiB; Graphify/Obsidian configured; Windows/macOS real hardware evidence still needed in M7 |

**Classification summary:** ACCEPTED: workspace architecture, crate responsibilities, centralized
host architecture, core security principles, testing/verification conventions, Phase 1
selection/install contract subset (ADR-0018), identity amendment (ADR-0005a). PROPOSED:
requirements, interfaces, inference strategy, hardware/model intelligence/estimation,
host–client mechanisms, backlog. UNRESOLVED: dependency/licensing (D-01), encryption at rest
(D-07), memory scope (D-09), and Phase 2 policy/voice decisions. BLOCKED: none for M0/M1
after D-01/D-02/D-03/D-23; M1-04 is blocked on S-3, M4 on S-1/D-05, M6 on S-2/D-06/D-21, M7 on
D-07/D-15.

## Final verdict

# READY WITH CONDITIONS

**Reasoning:** the architecture is now internally consistent after the closure-review
corrections, with explicit ownership, canonical selection/install invariants, security
boundaries and a corrected Phase 1 backlog. Phase 1 **M0/M1 can start** once the owner
approves D-01, D-02, D-03 (including ADR-0018) and D-23. It is not unconditionally ready
because the remaining conditions are real engineering evidence gates, not paperwork:

| Condition | Owner | Resolution required |
|---|---|---|
| D-01 license, D-02 platforms, D-03 Phase 1 scope (incl. ADR-0018), D-23 waves | Project owner | Approve before Phase 1 start |
| S-3 encryption-at-rest spike + D-07 (and D-15 fallback) | Architect + owner | Complete before M1-04 schema v1 freeze / M7 |
| S-1 llama.cpp sidecar + D-05 (and D-04 distribution) | Architect + owner | Complete before M4 |
| S-2 pairing/TLS + D-06 + D-21 local-admin auth (D-22 key recovery) | Architect + owner | Complete before M6-02/M6-03/M6-04 |
| D-09 memory scope | Project owner | Before M5 minimal memory |
| D-16…D-20 voice engines/auto-selection/calibration/catalog | Architect + owner | Before Phase 2 selection/voice work |
| D-24 mobile boundary, D-14 mobile targets, D-08/D-10/D-12 | Owner + architect | Phase 2/3 gates |
| Real Windows 11 + macOS 14+ Apple Silicon evidence; independent security review | Architect/security | M7 exit |

**Phase 1 implementation recommendation:** approve D-01/D-02/D-03/D-23, start M0 + M1 core
in parallel with S-3 (first, before M1-04 freeze), S-1 and S-2; run M2 runtime abstraction
and spikes; then M3 (hardware/model import/estimator/selection) → M4 (adapters) → M5 (engine)
→ M6 (host/pairing/CLI) → M7 (hardening/review). If D-23 splits the phase, deliver 1A
(core host/CLI) before 1B (model intelligence/selection/profile) without changing the
dependency gates. Do not begin dependent implementation on unresolved decisions or before
their spike evidence.
