# Veyra — Architecture Decision Record Index

- **Status:** Active index (Phase 0, 2026-12-24; ADR-0011 conditional-direction status update recorded 2026-12-25; ADR-0011 remains Proposed; WP-R3C research 2026-12-27 records NO-GO for M6/production pairing on current evidence and CONDITIONAL GO for RFC 9382 P-256 research only — ADR-0010 remains Proposed, D-06 open, no decision status changed; WP-R4 integration review 2026-12-27 records M1/M2 PARTIAL/NOT COMPLETE and Wave 1A NOT READY for exit, no ADR status change)
- **Related:** [AGENTS.md](../AGENTS.md) (architecture governance), [OPEN_DECISIONS.md](OPEN_DECISIONS.md), [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md), [PHASE_0_CLOSURE_REVIEW.md](reviews/PHASE_0_CLOSURE_REVIEW.md)

Architecture Decision Records (ADRs) capture decisions that are expensive to reverse or that
future phases must not silently contradict.

| ADR | Title | Status | Approval / condition |
|---|---|---|---|
| [0001](adr/ADR-0001-modular-monolith-workspace.md) | Modular monolith Cargo workspace | **Accepted** | Phase 0 architect |
| [0002](adr/ADR-0002-runtime-agnostic-inference-port.md) | Runtime-agnostic inference port | **Accepted** | Phase 0 architect |
| [0003](adr/ADR-0003-centralized-host-client-architecture.md) | Centralized host–client architecture (Architecture A) | **Accepted** | Phase 0 architect |
| [0004](adr/ADR-0004-local-first-no-cloud-core.md) | Local-first, no cloud dependency in essential core | **Accepted** | Phase 0 architect |
| [0005](adr/ADR-0005-model-identity-alias-profile-separation.md) | Separate model identity, installation display name and assistant profile | **Accepted** | Phase 0 architect |
| [0005a](adr/ADR-0005-amendment-1-model-role-in-identity.md) | Amendment 1 — model role in the canonical model identity tuple | **Accepted** | Phase 0 closure review (amends 0005) |
| [0006](adr/ADR-0006-sqlite-system-of-record.md) | SQLite as the host system of record | **Accepted** | Phase 0 architect |
| [0007](adr/ADR-0007-deny-by-default-permissions.md) | Deny-by-default permissions and explicit security boundaries | **Accepted** | Phase 0 architect |
| [0008](adr/ADR-0008-documentation-and-knowledge-governance.md) | Documentation and knowledge governance | **Accepted** | Phase 0 architect |
| [0009](adr/ADR-0009-initial-inference-runtime-llamacpp-sidecar.md) | Initial inference runtime strategy: managed llama.cpp sidecar | **Proposed** | Spike S-1 + owner (D-05) |
| [0010](adr/ADR-0010-host-client-transport-discovery-pairing.md) | Host–client transport, discovery and pairing | **Proposed** | Spike S-2/WP-R3B completion evidence 2026-12-26 (CONDITIONAL GO); WP-R3C research 2026-12-27: **NO-GO for M6/production on current evidence; CONDITIONAL GO for RFC 9382 P-256 research only** (only unaudited `pakery-spake2 0.6.2` P-256 candidate; no approved PAKE/TLS provider; DTO/schema/local-admin gaps remain); D-06 owner decision **OPEN** |
| [0011](adr/ADR-0011-encryption-at-rest.md) | Encryption at rest | **Proposed — owner conditionally approved SQLCipher direction (D-07, 2026-12-25); NOT accepted; mandatory conditions outstanding** | Owner conditional direction 2026-12-25 (D-07); see [approval record](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md) |
| [0012](adr/ADR-0012-desktop-ui-stack-tauri-v2.md) | Desktop UI stack: Tauri v2 | **Proposed** | Owner (D-08), Phase 2 |
| [0013](adr/ADR-0013-apache-2-core-license.md) | Core license: Apache-2.0 | **Accepted** | Owner-approved 2026-12-24 (D-01) |
| [0014](adr/ADR-0014-platform-priorities-and-minimum-targets.md) | Platform priorities and minimum targets | **Accepted** | Owner-approved 2026-12-24 (D-02) |
| [0015](adr/ADR-0015-model-intelligence-responsibility-separation.md) | Separated model intelligence responsibilities and target-scoped selection | **Accepted** | Phase 0 architect (implementation details Proposed) |
| [0016](adr/ADR-0016-model-selection-onboarding-workflow.md) | Model selection modes and onboarding workflow | **Proposed** | Owner (D-17, D-18, D-20) + Phase 2 |
| [0017](adr/ADR-0017-independent-optional-voice-components.md) | Independent optional voice components (STT / LLM / TTS) | **Proposed** | Owner (D-16, D-19) + Phase 2 (Phase 1 contract subset accepted by ADR-0018) |
| [0018](adr/ADR-0018-phase1-model-selection-contract-subset.md) | Phase 1 model-selection and voice-profile contract subset | **Accepted** | Phase 0 closure review (policy/engines remain Proposed in 0016/0017) |
| [0019](adr/ADR-0019-phase1-scope-and-execution-waves.md) | Phase 1 scope and execution waves (owner-approved) | **Accepted** | Owner-approved 2026-12-24 (D-03 with conditions, D-23) |

## Status meanings

- **Accepted** — decision is in force; changes require a superseding ADR or amendment.
- **Proposed** — recommended but not yet approved; dependent implementation must not start
  until accepted (work explicitly isolated behind an interface/spike is allowed).
- **Superseded** — replaced by a later ADR; retained for history.
- **Deprecated** — no longer relevant; retained for history.
- **Rejected** — considered and not adopted; retained for history.

## Conventions

- Filename: `ADR-NNNN-short-title.md` under `docs/adr/`.
- Each ADR contains: Status, Date, Deciders, Related, Context, Decision, Alternatives,
  Consequences, Compliance.
- ADRs record decisions, not tutorials.
- If a document and an ADR conflict, the ADR wins until the document is corrected.
- An amendment to an accepted ADR is a new file (`ADR-NNNN-amendment-1-*.md`) linked from
  the original and this index.

## Quick lookup by topic

| Topic | ADRs |
|---|---|
| Workspace / code structure | 0001, 0002 |
| Product architecture | 0003, 0004 |
| Data & model identity | 0005, 0006, 0011 |
| Security & permissions | 0003, 0004, 0007, 0010 |
| Process & governance | 0008 |
| Runtime & platform | 0009, 0012, 0014 |
| Licensing | 0013 |
| Model selection, onboarding, voice | 0015, 0016, 0017, 0018 |
| Phase 1 scope and execution waves | 0018, 0019 |
