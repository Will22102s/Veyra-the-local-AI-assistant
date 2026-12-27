# Veyra — Vault Home

Private by design. Local by default. Cross-platform personal AI assistant built around local
inference, user-controlled data, hardware-aware model recommendations and interoperability.

## Start here

- [[AGENTS|Agent contract]] — mandatory workflow, non-negotiables, doc map, completion checklist
- [[agent-context]] — persistent brief for agents (loaded by `opencode.json`)
- [[ENGINEERING_CONVENTIONS]] — documentation, testing, architecture governance, knowledge management
- [[status/CURRENT_STATUS|Current status]] — verified state (Phase 1 M0 COMPLETE; Wave 1A in progress: WP-R1/WP-R2 complete, M1-06 complete with conditions, provisional plaintext storage baseline, M1/M2 not complete; D-15/D-22 approved and D-07 conditionally approved 2026-12-25; schema v1 unfrozen)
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
- [[reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT|Phase 1 Wave 1A recovery report]] — interrupted OpenCode session recovered 2026-12-25: M1 partial (M1-04/M1-05 not started), M2 partial (M2-01 0 tests, fmt/clippy failing), S-1/S-3 complete, S-2 partial; documentation drift and next work package identified
- [[reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT|Phase 1 WP-R1 M2 recovery report]] — **WP-R1 COMPLETE** (2026-12-25): P1-M2-01 inference foundation finished (fmt/clippy clean, 19 inference tests, contract suite passes on mock, RuntimeManager delegation verified, independent review no blockers); M2 still partial
- [[reviews/PHASE_1_WP_R2_STORAGE_REPORT|Phase 1 WP-R2 storage report]] — **WP-R2 COMPLETE** (2026-12-25): P1-M1-04/P1-M1-05 provisional, unfrozen, plaintext-at-rest storage baseline (SQLite schema v1/migrations/repositories, ExportBundle in core, passphrase-encrypted backup/export archive, delete cascades; 57 storage / 193 workspace tests; independent code+security reviews, findings addressed); schema v1 NOT frozen, no StorageCipher/SQLCipher, M1 not complete (M1-06/D-15); docs drift reconciled; WP-R3 (S-2 evidence) recommended next
- [[reviews/SECURITY_OWNER_DECISION_BRIEF|Security architecture owner decision brief]] — 2026-12-25: pre-approval evidence base for D-07 (database encryption), D-15 (secret-storage fallback) and D-22 (key recovery); owner decisions recorded separately in the approval record; includes interaction matrix, gates and proposed owner approval wording
- [[reviews/SECURITY_DECISIONS_APPROVAL_RECORD|Security decisions approval record]] — 2026-12-25: **D-15 approved, D-22 approved, D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; schema v1 unfrozen)**; SQLCipher candidate licensing audit (SQLCipher/SQLite/LibTomCrypt/wrapper/OpenSSL), verbatim notice structure (`THIRD_PARTY_NOTICES.md`, `licenses/`), narrow `deny.toml` exception, remaining technical/licensing gates, risks and readiness assessment
- [[reviews/CI_CLIPPY_REMEDIATION|CI Clippy remediation report]] — 2026-12-25: Rust 1.100.1 Clippy failures remediated (`testing.rs` redundant borrow + `assert_is_empty` test assertions across 13 files); fmt/Clippy/193 tests/docs/cargo-deny passed on Rust 1.100.1 and 1.95.0; remediation commit `4c5bd3d` pushed by owner and remote CI verified successful (owner-confirmed)
- [[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT|Phase 1 M1-06 platform secret storage report]] — 2026-12-25: **M1-06 complete with conditions** — OS keychain adapters (Windows Credential Manager/macOS Keychain/Linux Secret Service), explicit `VYRSMET1`/`VYRKEY01` Argon2id + XChaCha20-Poly1305 wrapped fallback, fail-closed selection, capability reporting, tests (including real Linux Secret Service round-trip); dependencies/notices updated; Windows file fallback ACL hardening, macOS ACL check, native Windows/macOS evidence and M6-02 UX remain conditions; D-07 unchanged/not closed
- [[reviews/S-2_DEVICE_PAIRING_TLS_SPIKE|S-2 device pairing/TLS spike report]] — 2026-12-25 original findings + 2026-12-26 WP-R3B errata (host-first confirmation retained; offline-enumeration hypothesis retracted; shared_ctx excludes pairing_id; confirm binds host_nonce; auth/contract proposals; ADR-0010 Proposed; D-06/D-21 Open) + 2026-12-27 WP-R3C addendum (NO-GO for M6/production on current evidence; conditional RFC 9382 P-256 research direction; memory-only schema reconciliation target; DTO/contract gaps; no production code/deps)
- [[reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT|WP-R3B S-2 pairing/TLS completion report]] — 2026-12-26: **S-2 investigation complete — CONDITIONAL GO**; 55/55 isolated protocol/TLS harness tests + 38/38 independent Python reference checks; fixture JSON + manifest; independent A1/A2/A3 reviews; host-first SPAKE2 confirmation; host_nonce claim binding; canonical/credential/auth/client checks; TLS1.3/SPKI Linux ring evidence; conditions: spake2 RUSTSEC-2026-0620/PAKE audit, aws-lc-rs/provider validation, memory-only pairing schema reconciliation, secret DTO/zeroization, local-admin host pinning/reset bootstrap, client one-shot/no-retry, native platform evidence; D-06/D-21 OPEN; ADR-0010 Proposed; no production pairing code
- [[reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT|WP-R3C cryptographic dependency & protocol remediation report]] — 2026-12-27: research COMPLETE — **NO-GO for M6/production on current evidence; CONDITIONAL GO for RFC 9382 P-256 research direction only**; RUSTSEC-2026-0620 verified (spake2 0.4.0/conflux fail cargo-deny); legacy spake2/conflux/cpace/opaque rejected; only `pakery-spake2 0.6.2` P-256 conditional candidate (4/4 RFC 9382 P-256 Appendix B vectors, 9/9 harness checks; new/unaudited; wrapper + audit/risk acceptance required); pairing secrets memory-only / schema v1 conflicts (future additive migration `0002`, not implemented); DTO/contract strictness/additive-field/secret-hygiene gaps confirmed; independent A1/A2/A3/A4 reviews; no production code/deps/schema changes; D-06/D-21 open, ADR-0010 Proposed, D-07 not closed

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
- **Phase 0 finalized (2026-12-24), including the Model Intelligence & Selection addendum,
  closure review and owner approvals.** All required documents, research notes, ADRs (20 files:
  14 accepted, 6 proposed) and governance registers exist; verification performed (see
  [[status/CURRENT_STATUS]]).
- **Wave 1A in progress (2026-12-26): M0 complete; WP-R1 and WP-R2 complete; M1-06 complete
  with conditions; S-2/WP-R3B investigation complete with CONDITIONAL GO; M1 and M2 not
  complete.** M1-04/M1-05 provisional storage baseline is
  unfrozen and plaintext at rest; M1-06 D-15 secret-storage implementation is complete with
  conditions (OS adapters, explicit wrapped fallback, fail-closed selection, tests; Windows
  file fallback ACL hardening, macOS ACL check, native Windows/macOS evidence and M6-02 UX
  remain). **Owner decisions recorded 2026-12-25: D-15 approved, D-22 approved, D-07
  conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains
  Proposed; schema v1 unfrozen).** **WP-R3B (2026-12-26):** S-2 investigation complete
  (CONDITIONAL GO; 55/55 harness tests, 38/38 independent Python reference; host-first
  confirmation; PAKE advisory `RUSTSEC-2026-0620`, provider/schema/contract/UX/native
  conditions; **D-06/D-21 remain OPEN; ADR-0010 Proposed; no pairing implementation**).
  Wave 1B (M3) starts after M2 and the M1 schema freeze
  (S-3 complete; D-07 mandatory conditions resolved and ADR-0011 accepted) and D-18
  provisional constants; M4/M5/M6/M7 and Phase 1 completion remain gated by S-1/D-05 (M4),
  S-2/WP-R3B/D-06/D-21 (M6), D-07 conditions + ADR-0011 acceptance (schema freeze/M7), and M1-06
  conditions/D-22 M6/M7 work. See [[reviews/SECURITY_DECISIONS_APPROVAL_RECORD]],
  [[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT]] and
  [[reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT]].
- **Verdict: PHASE 0 FINALIZED — PHASE 1 PARTIALLY AUTHORIZED** (M0 now complete with
  conditions). See [[PHASE_0_READINESS]] §5, [[reviews/PHASE_0_FINALIZATION_REPORT]] and
  [[reviews/PHASE_1_M0_COMPLETION_REPORT]].
