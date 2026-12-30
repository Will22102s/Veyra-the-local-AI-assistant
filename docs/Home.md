# Veyra — Vault Home

Private by design. Local by default. Cross-platform personal AI assistant built around local
inference, user-controlled data, hardware-aware model recommendations and interoperability.

## Start here

- [[AGENTS|Agent contract]] — mandatory workflow, non-negotiables, doc map, completion checklist
- [[agent-context]] — persistent brief for agents (loaded by `opencode.json`)
- [[ENGINEERING_CONVENTIONS]] — documentation, testing, architecture governance, knowledge management
- [[status/CURRENT_STATUS|Current status]] — verified state (Phase 1 M0 COMPLETE; Wave 1A in progress: WP-R1/WP-R2/M1-06/WP-R3A/WP-R3B/WP-R3C/WP-R4/WP-R5/WP-R6/WP-R6A/WP-R7/WP-R8 recorded; M1-07 contract/storage acceptance evidence closed by WP-R6; WP-R6A resolved zbus RUSTSEC-2026-0724 and cargo-deny passes; WP-R7 hardened the 22-case inference contract suite, `mock` feature policy, core `ScriptedInferenceRuntime` and storage→inference/platform→protocol integration tests (no real adapter, CI proposal only); WP-R8 implemented macOS extended-ACL verification and Windows feature-gated ACL/DACL/reparse/safe-file hardening (Windows fallback remains fail-closed by default; native Windows/macOS runtime evidence remains); M1/M2 still PARTIAL and NOT complete per WP-R4; WP-R3C NO-GO for M6/production pairing on current evidence; provisional plaintext storage baseline; D-15/D-22 approved and D-07 conditionally approved 2026-12-25; schema v1 unfrozen)
- [[PHASE_0_READINESS|Phase 0 readiness assessment]] — verdict: **PHASE 0 FINALIZED — PHASE 1 PARTIALLY AUTHORIZED** (M0/Wave 1A start authorized; gated milestones pending)
- [[reviews/PHASE_0_FINALIZATION_REPORT|Phase 0 finalization report]] — owner approvals D-01/D-02/D-03/D-23 and authorization matrix
- [[reviews/PHASE_1_M0_COMPLETION_REPORT|Phase 1 M0 completion report]] — **M0 COMPLETE** (workspace, toolchain, quality gates, CI/SBOM, verification)
- [[reviews/PHASE_1_M0_CLOSURE_UPDATE|Phase 1 M0 closure update]] — verified GitHub Actions run #1 success and condition clearance (2026-12-25)
- [[PHASE_1_BACKLOG|Phase 1 backlog]] — milestones M0–M7 and spikes
- [[OPEN_DECISIONS]] — unresolved decisions requiring owner/architect input
- [[RISK_REGISTER]] — engineering risks
- [[ASSUMPTIONS]] — unproven beliefs and verification paths

## Product foundation

- [[PROJECT_BRIEF]] — vision, users, principles, glossary
- [[PRODUCT_REQUIREMENTS]] — functional and non-functional requirements (FR/NFR IDs)
- [[PRODUCT_SCOPE]] — initial product (Phases 1–3) and reserved future surface
- [[NON_GOALS]] — what Veyra deliberately does not do
- [[ROADMAP]] — phases 0–6+ with entry/exit criteria

## Architecture

- [[ARCHITECTURE]] — system overview, processes, layering, async/events/errors, security and host–client summaries
- [[SYSTEM_COMPONENTS]] — component inventory, boundaries, phase matrix
- [[RUST_WORKSPACE_DESIGN]] — Cargo workspace, crate graph, features, dependencies, CI
- [[INTERFACE_CONTRACTS]] — domain types, ports, protocol v1, SSE, pairing, errors, contract tests
- [[DATA_FLOW]] — startup, model import/discovery, turns/tools/permissions, pairing, reconnect, memory, export/delete
- [[STORAGE_DESIGN]] — SQLite schema, migrations, encryption options, memory, backup/export/delete

## Research (dated 2026-12-24, sources cited)

- [[INFERENCE_RUNTIME_RESEARCH]] — llama.cpp, Ollama, vLLM, mistral.rs, Candle, Burn, ONNX, MLX; recommendation
- [[MODEL_INTELLIGENCE_RESEARCH]] — Hugging Face API facts, formats, identity vs display name, recommendation engine, benchmark validation
- [[MODEL_SELECTION_AND_ONBOARDING]] — addendum: General/Coding profiles, independent optional voice (STT/LLM/TTS), selection modes, model cards & uncertainty, resource estimation, install/verification, interfaces, accessibility
- [[HARDWARE_PROFILING_RESEARCH]] — CPU/GPU/RAM/unified memory/NPU/disk detection, backend probing, fit estimation
- [[CROSS_PLATFORM_RESEARCH]] — Windows, Linux, macOS, Android, iOS/iPadOS; platform abstraction; Tauri v2
- [[SECURITY_RESEARCH]] — OWASP LLM/Agentic risks, pairing/transport, model supply chain, tools, privacy claims
- [[LICENSING_RESEARCH]] — MIT vs Apache-2.0 vs GPL-3.0; dependencies; models; Pro/plugins; recommendation

## Governance

- [[THREAT_MODEL]] — assets, actors, trust boundaries, threats, residual risk
- [[SECURITY_ASSESSMENT_PLAN]] — cross-phase security assessment program (Layers A/B/C, assessment environment/authorization, HexStrike candidate desk evaluation only, vulnerability management, Phase 1–11 matrix, Phase 1 M6/M7 placement, proposed release gates); documentation-only WP-R9A planning artifact — no formal assessment completed, HexStrike not installed/configured/executed, proposed gates await owner approval
- [[RISK_REGISTER]] — likelihood/impact, mitigations, triggers
- [[ASSUMPTIONS]] — assumptions with verification paths
- [[OPEN_DECISIONS]] — D-01…D-24 with owners and deadlines
- [[ADR_INDEX]] — canonical ADR index

## Decisions

- [[ADR_INDEX]] — index with statuses
- Accepted:
  - [[adr/ADR-0001-modular-monolith-workspace|0001 — Modular monolith workspace]]
  - [[adr/ADR-0002-runtime-agnostic-inference-port|0002 — Runtime-agnostic inference port]]
  - [[adr/ADR-0003-centralized-host-client-architecture|0003 — Centralized host–client architecture]]
  - [[adr/ADR-0004-local-first-no-cloud-core|0004 — Local-first, no cloud core]]
  - [[adr/ADR-0005-model-identity-alias-profile-separation|0005 — Identity, display name, profile separation]]
  - [[adr/ADR-0005-amendment-1-model-role-in-identity|0005a — Model role in canonical identity]]
  - [[adr/ADR-0006-sqlite-system-of-record|0006 — SQLite system of record]]
  - [[adr/ADR-0007-deny-by-default-permissions|0007 — Deny-by-default permissions]]
  - [[adr/ADR-0008-documentation-and-knowledge-governance|0008 — Documentation and knowledge governance]]
  - [[adr/ADR-0013-apache-2-core-license|0013 — Apache-2.0 core license (owner-approved 2026-12-24)]]
  - [[adr/ADR-0014-platform-priorities-and-minimum-targets|0014 — Platform priorities (owner-approved 2026-12-24)]]
  - [[adr/ADR-0015-model-intelligence-responsibility-separation|0015 — Separated model-intelligence responsibilities & target-scoped selection]]
  - [[adr/ADR-0018-phase1-model-selection-contract-subset|0018 — Phase 1 model-selection/voice-profile contract subset]]
  - [[adr/ADR-0019-phase1-scope-and-execution-waves|0019 — Phase 1 scope and execution waves (owner-approved 2026-12-24)]]
- Proposed (require approval/spikes):
  - [[adr/ADR-0009-initial-inference-runtime-llamacpp-sidecar|0009 — llama.cpp sidecar strategy (S-1, D-05)]]
  - [[adr/ADR-0010-host-client-transport-discovery-pairing|0010 — Transport, discovery, pairing (S-2, D-06)]]
  - [[adr/ADR-0011-encryption-at-rest|0011 — Encryption at rest (S-3, D-07)]]
  - [[adr/ADR-0012-desktop-ui-stack-tauri-v2|0012 — Desktop UI: Tauri v2 (D-08)]]
  - [[adr/ADR-0016-model-selection-onboarding-workflow|0016 — Model selection modes & onboarding workflow (D-17/D-18/D-20)]]
  - [[adr/ADR-0017-independent-optional-voice-components|0017 — Independent optional voice components (D-16/D-19)]]

## Phase records and reviews

- [[reviews/PHASE_0_CLOSURE_REVIEW|Phase 0 closure review]] — independent architecture review, reconciliation and Phase 1 readiness
- [[reviews/PHASE_0_OWNER_DECISION_BRIEF|Phase 0 owner decision brief]] — D-01, D-02, D-03, D-23 approval preparation
- [[reviews/PHASE_0_FINALIZATION_REPORT|Phase 0 finalization report]] — owner approvals recorded 2026-12-24; Phase 0 finalized; Phase 1 partially authorized
- [[reviews/PHASE_1_M0_COMPLETION_REPORT|Phase 1 M0 completion report]] — **M0 COMPLETE** (2026-12-24; external CI closure 2026-12-25); workspace, toolchain, quality gates, CI/SBOM, verification evidence
- [[reviews/PHASE_1_M0_CLOSURE_UPDATE|Phase 1 M0 closure update]] — remote CI run #1 verified success; M0 verdict changed to COMPLETE; Windows 2025 vs Windows 11 and M7 native evidence distinctions preserved
- [[reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT|Phase 1 Wave 1A recovery report]] — historical recovery snapshot 2026-12-25: at that time M1 was partial (M1-04/M1-05 had not landed), M2 partial (M2-01 0 tests, fmt/clippy failing), S-1/S-3 complete, S-2 partial; superseded by WP-R1/WP-R2/M1-06/WP-R3A/WP-R3B/WP-R3C/WP-R4/WP-R5 (M1/M2 still PARTIAL/NOT COMPLETE per WP-R4; storage baseline and M2-01 now implemented)
- [[reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT|Phase 1 WP-R1 M2 recovery report]] — **WP-R1 COMPLETE** (2026-12-25): P1-M2-01 inference foundation finished (fmt/clippy clean, 19 inference tests, contract suite passes on mock, RuntimeManager delegation verified, independent review no blockers); M2 still partial
- [[reviews/PHASE_1_WP_R2_STORAGE_REPORT|Phase 1 WP-R2 storage report]] — **WP-R2 COMPLETE** (2026-12-25): P1-M1-04/P1-M1-05 provisional, unfrozen, plaintext-at-rest storage baseline (SQLite schema v1/migrations/repositories, ExportBundle in core, passphrase-encrypted backup/export archive, delete cascades; 57 storage / 193 workspace tests; independent code+security reviews, findings addressed); schema v1 NOT frozen, no StorageCipher/SQLCipher, M1 not complete (M1-06/D-15); docs drift reconciled; WP-R3 (S-2 evidence) recommended next
- [[reviews/SECURITY_OWNER_DECISION_BRIEF|Security architecture owner decision brief]] — 2026-12-25: pre-approval evidence base for D-07 (database encryption), D-15 (secret-storage fallback) and D-22 (key recovery); owner decisions recorded separately in the approval record; includes interaction matrix, gates and proposed owner approval wording
- [[reviews/SECURITY_DECISIONS_APPROVAL_RECORD|Security decisions approval record]] — 2026-12-25: **D-15 approved, D-22 approved, D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; schema v1 unfrozen)**; SQLCipher candidate licensing audit (SQLCipher/SQLite/LibTomCrypt/wrapper/OpenSSL), verbatim notice structure (`THIRD_PARTY_NOTICES.md`, `licenses/`), narrow `deny.toml` exception, remaining technical/licensing gates, risks and readiness assessment
- [[reviews/CI_CLIPPY_REMEDIATION|CI Clippy remediation report]] — 2026-12-25: Rust 1.100.1 Clippy failures remediated (`testing.rs` redundant borrow + `assert_is_empty` test assertions across 13 files); fmt/Clippy/193 tests/docs/cargo-deny passed on Rust 1.100.1 and 1.95.0; remediation commit `4c5bd3d` pushed by owner and remote CI run #3 (`51891443224`) succeeded on `4c5bd3d`; current HEAD ahead 3 has no remote CI evidence
- [[reviews/WP_R3A_CARGO_DENY_VERIFICATION|WP-R3A cargo-deny verification]] — 2026-12-25: local cargo-deny 0.22.2 restored; invalid exception syntax fixed to exact `sqlcipher-src@421.0.0`; `cargo deny check` passed with expected unmatched-exception/allowance warnings; isolated fixtures proved exact-version/non-global exception; SQLCipher inactive; D-07 not closed
- [[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT|Phase 1 M1-06 platform secret storage report]] — 2026-12-25: **M1-06 complete with conditions** — OS keychain adapters (Windows Credential Manager/macOS Keychain/Linux Secret Service), explicit `VYRSMET1`/`VYRKEY01` Argon2id + XChaCha20-Poly1305 wrapped fallback, fail-closed selection, capability reporting, tests (including real Linux Secret Service round-trip); dependencies/notices updated; Windows file fallback ACL hardening, macOS ACL check, native Windows/macOS evidence and M6-02 UX remain conditions; D-07 unchanged/not closed
- [[reviews/S-2_DEVICE_PAIRING_TLS_SPIKE|S-2 device pairing/TLS spike report]] — 2026-12-25 original findings + 2026-12-26 WP-R3B errata (host-first confirmation retained; offline-enumeration hypothesis retracted; shared_ctx excludes pairing_id; confirm binds host_nonce; auth/contract proposals; ADR-0010 Proposed; D-06/D-21 Open) + 2026-12-27 WP-R3C addendum (NO-GO for M6/production on current evidence; conditional RFC 9382 P-256 research direction; memory-only schema reconciliation target; DTO/contract gaps; no production code/deps)
- [[reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT|WP-R3B S-2 pairing/TLS completion report]] — 2026-12-26: **S-2 investigation complete — CONDITIONAL GO**; 55/55 isolated protocol/TLS harness tests + 38/38 independent Python reference checks; fixture JSON + manifest; independent A1/A2/A3 reviews; host-first SPAKE2 confirmation; host_nonce claim binding; canonical/credential/auth/client checks; TLS1.3/SPKI Linux ring evidence; conditions: spake2 RUSTSEC-2026-0620/PAKE audit, aws-lc-rs/provider validation, memory-only pairing schema reconciliation, secret DTO/zeroization, local-admin host pinning/reset bootstrap, client one-shot/no-retry, native platform evidence; D-06/D-21 OPEN; ADR-0010 Proposed; no production pairing code
- [[reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT|WP-R3C cryptographic dependency & protocol remediation report]] — 2026-12-27: research COMPLETE — **NO-GO for M6/production on current evidence; CONDITIONAL GO for RFC 9382 P-256 research direction only**; RUSTSEC-2026-0620 verified (spake2 0.4.0/conflux fail cargo-deny); legacy spake2/conflux/cpace/opaque rejected; only `pakery-spake2 0.6.2` P-256 conditional candidate (4/4 RFC 9382 P-256 Appendix B vectors, 9/9 harness checks; new/unaudited; wrapper + audit/risk acceptance required); pairing secrets memory-only / schema v1 conflicts (future additive migration `0002`, not implemented); DTO/contract strictness/additive-field/secret-hygiene gaps confirmed; independent A1/A2/A3/A4 reviews; no production code/deps/schema changes; D-06/D-21 open, ADR-0010 Proposed, D-07 not closed; WP-R5 corrected §15.4 test count (222 passed/1 ignored on current HEAD; original 156 was stale) and recorded deny/toolchain detail
- [[reviews/WP_R4_M1_M2_INTEGRATION_REVIEW|WP-R4 independent M1/M2 integration review]] — 2026-12-27: review COMPLETE — **M1 PARTIAL/NOT COMPLETE; M2 PARTIAL/NOT COMPLETE; M1/M2 integration PASS WITH CONDITIONS for implemented foundations; Wave 1A NOT READY for exit; no new authorization**; M1-07 PARTIAL (missing selection/estimate/model-card protocol golden fixtures/`ModelCardData` tests); schema v1 conflicts (memory-only pairing, host identity upsert), M1-06 conditions, pairing DTO/schema/local-admin gaps, M2 mock-only/no real backend; fresh Linux Rust 1.95.0 and 1.100.1 verification (222 passed/1 ignored default and no-default; platform-only 59 passed; cargo-deny warnings: unmatched SQLCipher exception, five allowances, duplicate syn/windows-link/windows-sys); current HEAD ahead 3, no remote CI
- [[reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT|WP-R5 governance/status reconciliation report]] — 2026-12-27: docs-only reconciliation COMPLETE — WP-R3C/WP-R4 findings propagated to OPEN_DECISIONS, ADR_INDEX, AGENTS, agent-context, CURRENT_STATUS, PHASE_0_READINESS, ROADMAP, Home, PHASE_1_BACKLOG, ARCHITECTURE, DATA_FLOW, INTERFACE_CONTRACTS, SYSTEM_COMPONENTS and WP-R3C verification record; decision states unchanged (D-06/D-21 OPEN; D-07 conditionally approved NOT closed; D-22 approved/implementation pending; D-15 approved with conditions; ADR-0010/0011 Proposed; schema v1 unfrozen); proposed M2 exit wording added for owner confirmation; no code/tests/schema/CI/decision changes
- [[reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT|WP-R6 M1-07 acceptance closure report]] — 2026-12-27: M1-07 acceptance closure + D-06-independent contract hardening COMPLETE — 5 protocol selection/estimate/model-card golden fixtures + 4 golden tests, dedicated `ModelCardData`/subset tests, voice-profile/installation-state storage tests with M5-09 runtime boundary, `ModelRepoInfo`/`RepositoryInfo` Phase 1 subset clarification, stale source-comment corrections; Rust 1.95.0 and 1.100.1 verification 231 passed/1 ignored default and no-default, platform-only 59 passed, fmt/clippy/docs clean; at WP-R6 time `cargo deny check` advisories failed on pre-existing `zbus 5.19.0` RUSTSEC-2026-0724 (resolved by WP-R6A 2026-12-28); decision states unchanged; M1/M2 still NOT complete
- [[reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT|WP-R6A zbus security remediation report]] — 2026-12-28: **REMEDIATION COMPLETE** — `zbus-secret-service-keyring-store 2.0.0` / `secret-service 6.0.0` / `zbus 6.9.0`; `RUSTSEC-2026-0724` removed from all active paths; lockfile 158 packages (was 190); `cargo deny check` passes (`advisories ok, bans ok, licenses ok, sources ok`) without exception/suppression; real Linux Secret Service round-trip passed on new stack (1 passed); Rust 1.95.0/1.100.1 fmt/clippy/tests/docs pass (232 passed/1 ignored default and no-default; platform-only 59 passed); Windows/macOS compile checks pass; 3 read-only reviewers PASS with limitations/no blockers; decision states unchanged
- [[reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT|WP-R7 M2 contract and integration hardening report]] — 2026-12-28: **COMPLETE** — 22-case inference contract suite (descriptor/R3 assembly/R5 all-target+stream-error exact code+retryable mapping/buffered cancellation/cooperative event cap) with negative detector tests; default-on testing-only `mock` feature and mock-free `--no-default-features` verification; core `ScriptedInferenceRuntime` behind `test-util` with engine-only-core test proof; `veyra-host` storage→inference integration test and typed platform→protocol capability reconciliation; CI no-default proposal only (no workflow edit); Rust 1.95.0/1.100.1 fmt/clippy/tests/docs pass (252 passed/1 ignored default and no-default; platform-only 59; inference-only no-default 3); `cargo deny check` passes; 3 read-only reviewers completed; decision states unchanged; M1/M2 still NOT complete and no later authorization
- [[reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT|WP-R8 M1-06 platform secret-storage closure report]] — 2026-12-28: **COMPLETE WITH CONDITIONS** — macOS extended-ACL verification (`acl_get_fd_np`, fail-closed) and Windows feature-gated owner-only protected-DACL/reparse/path/safe-file hardening (`windows-file-fallback`, default fail-closed); pure Windows path tests + macOS/Windows negative tests (native runs unavailable locally); Linux Rust 1.95.0/1.100.1 fmt/clippy/tests/docs pass (256 passed/1 ignored default and no-default; platform-only no-default 63; platform default 64 passed/1 ignored; real Linux Secret Service round-trip 1 passed); cross-target compile/clippy Windows default + feature and macOS pass; `cargo deny check` passes; `licenses/windows-sys` added; post-implementation security/code reviews closed 2026-12-29 (A2 PASS WITH REQUIRED FIXES; A3 PASS WITH FIXES, 4 Low findings fixed); native Windows 11/macOS 14+ runtime evidence remains an open M1-06/M7 condition; decision states unchanged; M1/M2 still NOT complete
- [[reviews/WP_R9A_SECURITY_ASSESSMENT_PROGRAM_REPORT|WP-R9A security assessment program report]] — 2026-12-30: **documentation-only planning complete** — created `SECURITY_ASSESSMENT_PLAN.md`, reconciled ROADMAP/PRODUCT_SCOPE/navigation/status, documented Layers A/B/C, environment/authorization, vulnerability management, Phase 1–11 matrix, Phase 1 M6/M7 placement and proposed release gates; HexStrike MCP evaluated by read-only public-source desk review only (**unevaluated candidate; not installed/configured/launched/executed; not approved**); **no security assessment completed**; decision states/authorization unchanged; proposed gates await owner approval

- [[phases/PHASE_0_FOUNDATION|Phase 0 — Foundation, Research & Architectural Blueprint]] — complete 2026-12-24

## Knowledge graph

Graphify is local development tooling (CLI 0.9.115 in the Phase 0 environment). Generated
output lives in `graphify-out/` (gitignored, regenerable) and is never hand-edited or copied
into `docs/`. Indexing exclusions live in `.graphifyignore`.

The repository `Will22102s/Veyra-the-local-AI-assistant` is connected to the Graphify MCP
workspace (repository ID `02d91c47-635a-456a-8b63-a5f2cdc963dd`; Free plan indexes only
`README.md` from documents). Durable project notes are saved with the Graphify `remember`
tool at milestones and mirrored in this Obsidian vault (`docs/`). Graphify memory may need
review before normal recall; verify recalled notes against the repository.

When code exists, query before significant cross-module changes:

```bash
graphify query "how does the engine call the inference port?"
graphify path "TurnPipeline" "InferenceRuntime"
graphify explain "RuntimeManager"
graphify update .        # after structural changes; AST-only
```

No paid API, Graphify Cloud or external upload is enabled.

## Current status

- **Phase 1 M0 COMPLETE (2026-12-24; external CI closure 2026-12-25).** The Cargo workspace
  (10 skeleton crates + 2 skeleton binaries), toolchain/lint config, architecture guard
  tests, CI/release workflows, `LICENSE`/`NOTICE`, M0 completion report and M0 closure
  update exist. Local Linux verification passed on Rust 1.95.0 and 1.100.1; `cargo deny
  check` passed. **Remote CI passed:** GitHub Actions `CI` run #1 on commit `8ffe06c`
  concluded `success` (attempt 4; six executed jobs succeeded, two skipped by design).
  `windows-2025` is a Windows Server 2025 proxy, not Windows 11 verification; `macos-15` CI
  is not M7 native evidence. See [[reviews/PHASE_1_M0_COMPLETION_REPORT]],
  [[reviews/PHASE_1_M0_CLOSURE_UPDATE]] and [[status/CURRENT_STATUS]].
- **WP-R9A (2026-12-30, documentation-only) added the security assessment program planning
  artifact** (`SECURITY_ASSESSMENT_PLAN.md`) and reconciled roadmap/product-scope/navigation/
  status references. **No security assessment has been performed**, HexStrike is an
  unevaluated candidate only (not installed/configured/launched/executed), and proposed
  release gates await owner approval. Decision states, WP-R8/M1-06 conditions, M1/M2
  incomplete status, CI/native-evidence state and authorization boundaries are unchanged.
- **Phase 0 finalized (2026-12-24), including the Model Intelligence & Selection addendum,
  closure review and owner approvals.** All required documents, research notes, ADRs (20 files:
  14 accepted, 6 proposed) and governance registers exist; verification performed (see
  [[status/CURRENT_STATUS]]).
- **Wave 1A in progress (2026-12-28): M0 complete; WP-R1/WP-R2/M1-06/WP-R3A/WP-R3B/WP-R3C/
  WP-R4/WP-R5/WP-R6/WP-R6A/WP-R7/WP-R8 recorded; M1 and M2 PARTIAL and NOT complete per WP-R4; Wave 1A NOT READY
  for exit.** WP-R6 closed the M1-07 contract/storage acceptance evidence gaps (selection/
  estimate/model-card golden fixtures/tests, `ModelCardData` tests, voice-profile storage
  tests; runtime voice-blocked-only behavior remains M5-09). **WP-R6A (2026-12-28) resolved
  RUSTSEC-2026-0724** by upgrading `zbus-secret-service-keyring-store` to 2.0.0 (`secret-service
  6.0.0`, `zbus 6.9.0`); `cargo deny check` passes and the real Linux Secret Service round-trip
  passes on the new stack. M1-04/M1-05 provisional storage baseline is unfrozen and plaintext at rest; M1-06
  D-15 secret-storage implementation is complete with conditions (OS adapters, explicit
  wrapped fallback, fail-closed selection, tests; WP-R8 implemented macOS extended-ACL
  verification and Windows feature-gated ACL/DACL/reparse/safe-file hardening; Windows
  file fallback remains fail-closed by default pending native Windows 11 runtime verification;
  native Windows/macOS runtime evidence and M6-02 UX remain). **Owner decisions
  recorded 2026-12-25: D-15 approved, D-22 approved, D-07 conditionally approved (Option A
  SQLCipher direction; NOT closed; ADR-0011 remains Proposed; schema v1 unfrozen).**
  **WP-R3B (2026-12-26):** S-2 investigation complete (CONDITIONAL GO; 55/55 harness tests,
  38/38 independent Python reference; host-first confirmation; PAKE advisory
  `RUSTSEC-2026-0620`, provider/schema/contract/UX/native conditions; **D-06/D-21 remain
  OPEN; ADR-0010 Proposed; no pairing implementation**). **WP-R3C (2026-12-27):** research
  complete — **NO-GO for M6/production pairing on current evidence; CONDITIONAL GO only for
  RFC 9382 P-256 research direction** (legacy PAKE candidates rejected; `pakery-spake2 0.6.2`
  P-256 unaudited candidate only; no approved PAKE/TLS provider; DTO/schema/local-admin gaps
  remain). **WP-R4 (2026-12-27):** integration review complete — M1 PARTIAL/NOT COMPLETE,
  M2 PARTIAL/NOT COMPLETE, integration PASS WITH CONDITIONS for implemented foundations,
  Wave 1A NOT READY for exit; no new authorization. **WP-R5 (2026-12-27):** governance/status
  docs reconciled (docs-only). **WP-R6 (2026-12-27):** M1-07 acceptance closure and
  D-06-independent contract hardening complete (golden fixtures/tests, `ModelCardData` tests,
  voice-profile storage tests, Phase 1 repository-subset clarification, stale source-comment
  corrections; no decision/schema/pairing/milestone changes; at WP-R6 time `cargo deny check`
  advisories failed on pre-existing `zbus 5.19.0` RUSTSEC-2026-0724, resolved by WP-R6A
  2026-12-28). **WP-R7 (2026-12-28):** M2 contract-suite/integration hardening complete —
  22-case contract suite, default-on testing-only `mock` feature, core `ScriptedInferenceRuntime`
  behind `test-util`, storage→inference and platform→protocol integration tests, CI
  no-default proposal only (no workflow edit); no real adapter/M3–M7/schema/SQLCipher/
  ADR/owner-decision changes; M2 still NOT complete. **WP-R8 (2026-12-28):** M1-06 platform
  secret-storage closure complete with conditions — macOS extended-ACL verification and
  Windows feature-gated owner-only DACL/reparse/path/safe-file hardening implemented; native
  Windows 11/macOS 14+ runtime evidence remains open; Windows file fallback remains disabled
  by default pending native verification; M6-02 UX remains. Wave 1B (M3) starts after M2 and the M1 schema freeze
  (S-3 complete; D-07 mandatory conditions resolved and ADR-0011 accepted) and D-18
  provisional constants; M4/M5/M6/M7 and Phase 1 completion remain gated by S-1/D-05 (M4),
  S-2/WP-R3B/WP-R3C/D-06/D-21 (M6), D-07 conditions + ADR-0011 acceptance (schema freeze/M7),
  and M1-06 native-evidence conditions/D-22 M6/M7 work. HEAD `219e414` equals `origin/main`;
  remote CI run `52205441715` succeeded on `41f201de`; no remote CI evidence for `219e414`
  or WP-R8 uncommitted changes is recorded here. See [[reviews/SECURITY_DECISIONS_APPROVAL_RECORD]],
  [[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT]],
  [[reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT]],
  [[reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT]],
  [[reviews/WP_R4_M1_M2_INTEGRATION_REVIEW]],
  [[reviews/WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT]],
  [[reviews/WP_R6_M1_07_ACCEPTANCE_CLOSURE_REPORT]],
  [[reviews/WP_R6A_ZBUS_SECURITY_REMEDIATION_REPORT]],
  [[reviews/WP_R7_M2_CONTRACT_INTEGRATION_HARDENING_REPORT]] and
  [[reviews/WP_R8_M1_06_PLATFORM_SECRET_STORAGE_CLOSURE_REPORT]].
- **Verdict: PHASE 0 FINALIZED — PHASE 1 PARTIALLY AUTHORIZED** (M0 now complete with
  conditions). See [[PHASE_0_READINESS]] §5, [[reviews/PHASE_0_FINALIZATION_REPORT]] and
  [[reviews/PHASE_1_M0_COMPLETION_REPORT]].
