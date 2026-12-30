# Veyra — Phase 0 Readiness Assessment

- **Status:** Phase 0 finalized (2026-12-24); Phase 1 partially authorized; implementation snapshot reconciled by WP-R5 (2026-12-27): M1/M2 PARTIAL and Wave 1A NOT READY for exit per WP-R4; WP-R3C NO-GO for M6/production pairing on current evidence; no new authorization
- **Related:** [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md), [ADR_INDEX.md](ADR_INDEX.md), [RISK_REGISTER.md](RISK_REGISTER.md), [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md), [reviews/PHASE_0_CLOSURE_REVIEW.md](reviews/PHASE_0_CLOSURE_REVIEW.md), [reviews/PHASE_0_FINALIZATION_REPORT.md](reviews/PHASE_0_FINALIZATION_REPORT.md)

## 1. Verdict

# PHASE 0 FINALIZED — PHASE 1 PARTIALLY AUTHORIZED

**Owner approvals recorded 2026-12-24:** D-01 (Apache-2.0 core license), D-02 (platform
priorities), D-03 (Phase 1 scope, approved with conditions) and D-23 (Phase 1 execution
waves). The approvals are recorded in [OPEN_DECISIONS.md](OPEN_DECISIONS.md), ADR-0013,
ADR-0014, ADR-0018 and ADR-0019, and in the
[finalization report](reviews/PHASE_0_FINALIZATION_REPORT.md).

**What is authorized now:**

- **Phase 1 M0** — authorized to begin.
- **Wave 1A (Core Host and CLI Foundation)** — authorized to begin: M0, M1 core, M2 runtime
  abstraction, and spikes S-1/S-2/S-3 may start; M4/M5/M6/M7 remain gated as shown in §5.
- **Wave 1B (Model Intelligence and Selection Foundations)** — **not yet authorized to
  begin**; it starts after M2 and the M1 schema freeze (which requires S-3/D-07) and after
  D-18 provisional constants are recorded for the estimator.
- **Phase 1 completion** — **not authorized**; all gated milestones, spikes, security review,
  real Windows/macOS evidence and exit criteria must pass.

The closure review (2026-12-24) identified and corrected contract/gating defects (ADR-0005
Amendment 1, ADR-0018, canonical selection/install pipeline, host events, local-admin auth
decision, backlog corrections). Phase 0 is now formally finalized; Phase 1 is **partially
authorized** because technical spikes, security prerequisites and later-phase decisions
remain explicit gates.

## 2. Area-by-area classification

Legend: **ACCEPTED** = decision recorded and in force; **PROPOSED** = designed/recommended
but awaiting approval or spike evidence; **UNRESOLVED** = no recommendation accepted yet;
**BLOCKED** = cannot proceed without an external action.

| Area | Status | Evidence / what exists | Condition to clear |
|---|---|---|---|
| **Product requirements** | **ACCEPTED** | PRODUCT_BRIEF, PRODUCT_REQUIREMENTS (FR/NFR IDs), PRODUCT_SCOPE, NON_GOALS, ROADMAP; Phase 1 scope approved with conditions (D-03, ADR-0019) | Changes require owner/ADR; no Phase 2 features |
| **Initial platform priorities** | **ACCEPTED** | ADR-0014 (owner-approved 2026-12-24): Windows 11 x64; Linux x64 (Ubuntu 24.04 primary validation, 22.04 where practical); macOS 14+ (Apple Silicon primary, Intel best-effort); future clients Android then iOS/iPadOS; all five retained | Implemented in M0 CI matrix / M3 probes / M7 real-OS evidence |
| **Rust workspace boundaries** | **ACCEPTED** | ADR-0001, RUST_WORKSPACE_DESIGN (10 crates + 2 binaries, dependency rules, why-not-more-crates) | MSRV/dependency versions finalized in M0 |
| **Core interfaces** | **PROPOSED** | INTERFACE_CONTRACTS: domain types, ports, protocol v1, SSE, errors, pairing shapes, contract-test obligations | Validate via contract tests in M1 and spikes S-1/S-2 |
| **Inference strategy** | **PROPOSED** | INFERENCE_RUNTIME_RESEARCH; ADR-0009 (proposed): managed llama.cpp sidecar + OpenAI-compatible adapter + mock; alternatives assessed | Spike S-1 evidence + D-05/ADR-0009 acceptance; D-04 binary distribution before packaging |
| **Hardware profiling strategy** | **PROPOSED** | HARDWARE_PROFILING_RESEARCH; profile contract, detection vs performance, backend probing, memory-fit estimation, fixtures | Phase 1 implementation + fixture tests (M3, Wave 1B); D-07 not required for profiling |
| **Model discovery architecture** | **PROPOSED** | MODEL_INTELLIGENCE_RESEARCH; HF endpoints verified, format allowlist, identity/display-name separation, recommendation design, benchmark validation plan | Phase 1 metadata/import (M3, Wave 1B); Phase 2 recommendation approval (D-10) |
| **Host–client communication** | **PROPOSED** | ARCHITECTURE §12, INTERFACE_CONTRACTS §5 (incl. §5.5.2/§5.5.3 WP-R3B proposals), DATA_FLOW §5–6; ADR-0010 (TLS 1.3, pinning, QR/SPAKE2, scopes, SSE resume); **WP-R3B S-2 completion 2026-12-26: CONDITIONAL GO** (55/55 isolated harness tests + 38/38 independent Python reference; host-first confirmation; contract conditions); **WP-R3C research 2026-12-27: NO-GO for M6/production pairing on current evidence; CONDITIONAL GO only for RFC 9382 P-256 research direction** (legacy PAKE candidates rejected; `pakery-spake2 0.6.2` P-256 unaudited candidate only; no approved PAKE/TLS provider; DTO/schema/local-admin gaps remain) | D-06/ADR-0010 owner acceptance before M6; D-21 local-admin auth; WP-R3C conditions (audit/risk acceptance, provider validation, memory-only schema reconciliation, contract/DTO/secret-hygiene, local-admin pinning/reset bootstrap, client one-shot/no-retry, native evidence) |
| **Storage and memory architecture** | **ACCEPTED / CONDITIONAL** | ADR-0006 (SQLite system of record, migrations, backup/export/delete) **accepted**; storage schema + memory model designed; **D-07 conditionally approved 2026-12-25 (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed; mandatory conditions outstanding)**; M1-04/M1-05 provisional unfrozen plaintext baseline implemented (WP-R2); schema v1 conflicts with D-15 memory-only pairing and D-22 host-identity upsert; future additive migration `0002` design-only/blocked | D-07 mandatory conditions + ADR-0011 acceptance before M1-04 schema v1 freeze / real user data / M7 (S-3 complete); D-09 memory scope before M5-07; WP-R3C schema reconciliation before freeze |
| **Security boundaries** | **ACCEPTED / PROPOSED** | ADR-0007 accepted (deny-by-default permissions, sidecar isolation, model verification, scoped devices); THREAT_MODEL + SECURITY_RESEARCH updated WP-R3B; **D-15 approved 2026-12-25 — M1-06 secret-storage implementation complete with conditions; WP-R8 (2026-12-28) implemented macOS extended-ACL verification and Windows feature-gated ACL/DACL/reparse/path/safe-file hardening; native Windows/macOS runtime evidence and M6-02 UX remain; D-22 approved 2026-12-25 (implementation pending M6/M7); WP-R3B S-2 completion 2026-12-26 — CONDITIONAL GO; WP-R3C research 2026-12-27 — NO-GO for M6/production pairing; D-06/D-21 OPEN; no approved PAKE/TLS provider; DTO/schema/local-admin gaps remain** | Security tests and review per phase; D-21 before M6-02/M6-04; M1-06 native-evidence conditions/D-22 implementation; D-06/WP-R3C conditions before M6 |
| **Dependency and licensing strategy** | **ACCEPTED** | D-01 approved 2026-12-24: **Apache-2.0** core (ADR-0013); dependency license allowlist policy in M0; model weights retain publisher licenses; free core commitment | DCO/CLA + trademark (D-13) before public contributions; legal review before public release |
| **Testing strategy** | **ACCEPTED** | ENGINEERING_CONVENTIONS §3; contract suites per port, fixtures, no default network/GPU/model, cross-platform CI, migration/security tests | Implemented in M0–M1; commands added to AGENTS.md |
| **Initial implementation milestones** | **ACCEPTED** | D-03 (with conditions) and D-23 approved 2026-12-24 (ADR-0019); PHASE_1_BACKLOG M0–M7 with M2 runtime abstraction + spikes, execution waves 1A/1B, gates preserved | M0/Wave 1A start authorized; gated milestones per §5 |
| **Assistant profiles & voice components (addendum)** | **ACCEPTED (schema/contract) / PROPOSED (engines)** | ADR-0018 accepted Phase 1 schema: General/Coding profiles, independent voice toggles default off; ADR-0017 remains Proposed for engines/packaging/phase (D-16/D-19) | Phase 1 schema only; Phase 2 voice per D-16/D-19 |
| **Model selection & onboarding (addendum)** | **ACCEPTED (contract) / PROPOSED (policy)** | ADR-0018 accepted Phase 1 contract subset; ADR-0016 remains Proposed for selection policy/UI/thresholds; manual validation parity and explicit confirmation are Phase 1 contracts | Phase 1 interfaces/estimator v0; Phase 2 UI/policy per D-17/D-18/D-20 |
| **Resource estimation (addendum)** | **PROPOSED** | MODEL_SELECTION_AND_ONBOARDING §7; ranges + provenance + confidence + `EstimateSource`; no fabricated exact values; Phase 1 v0 uses D-18 provisional constants; performance may be `Unknown` | M3-08 in Wave 1B after D-18 provisional constants; D-18 calibration Phase 2 |
| **Installation & verification workflow (addendum)** | **ACCEPTED (Phase 1 local import) / PROPOSED (downloader)** | ADR-0018 + MODEL_SELECTION §8; Phase 1 local import via selection session/preflight/confirmation/InstallPlan/verification/license; Phase 2 adds online downloader (excluded from Phase 1 by D-03) | M1/M3 Wave 1B; D-04 before M4 packaging |
| **Environment readiness** | **READY (minor note)** | Linux x86_64, 8 CPUs, 18 GiB RAM, NVIDIA MX250 2 GiB, Rust 1.100.1 at `~/.cargo/bin` (not on non-interactive PATH), Graphify 0.9.115, Obsidian config; no global config modified | Phase 1 M0 confirms CI runners and PATH; no blocker |

## 3. Decisions requiring project owner approval

| Decision | Owner-approved option (2026-12-24) | Status |
|---|---|---|
| D-01 Core license | **Apache-2.0** core (ADR-0013); free core/privacy/security/local inference conditions; model weights retain publisher licenses; dependency compatibility checks | **Approved** |
| D-02 Platform priority/targets | **Windows 11 x64; Linux x64 (Ubuntu 24.04 primary validation, 22.04 where practical); macOS 14+ (Apple Silicon primary, Intel best-effort); future clients Android then iOS/iPadOS** (ADR-0014); all five retained; mobile postponed not abandoned; no mobile hosting commitment | **Approved** |
| D-03 Phase 1 scope | Headless host + CLI + core libraries + ADR-0018 subset; exclusions: GUI, complete recommendation engine v1, online model downloader, voice pipeline, Quick Invoke, Companions, distributed inference; gates: S-1 before production llama.cpp sidecar, schema v1 not frozen before S-3/D-07, preserve ADR-0018, backlog authoritative | **Approved with conditions** |
| D-23 Phase 1 execution split | Split into **Wave 1A (Core Host and CLI Foundation)** and **Wave 1B (Model Intelligence and Selection Foundations)**; both required; M0 before dependent implementation; S-3 before M1-04 freeze; S-1 before M4; S-2 before M6; S-1/S-2 may run alongside M1/M2; gates preserved | **Approved** |
| D-04 Runtime binary distribution | Decide after spike S-1 (bundle vs user-supplied vs verified download) | Open — before M4 packaging / Phase 2 |
| D-05 Initial runtime strategy | Accept ADR-0009 after spike S-1 | Open — before M4 |
| D-07 Encryption at rest | **Option A SQLCipher direction via `rusqlite` `bundled-sqlcipher`** | **Conditionally approved (owner, 2026-12-25) — NOT closed; ADR-0011 remains Proposed; mandatory licensing/hardening/cross-platform conditions outstanding; blocks M1-04 schema v1 freeze / M7** |
| D-08 Desktop UI stack | Tauri v2 (ADR-0012) | Open — before Phase 2 |
| D-13 Contribution policy/trademark | DCO + trademark policy | Open — before public contributions |
| D-09 Memory scope | Explicit facts only P1 (if confirmed) | Open — before M5-07 |
| D-15 Headless secret-storage fallback | **OS secure storage primary (Windows Credential Manager/macOS Keychain/Linux Secret Service); versioned `VYRSMET1`/`VYRKEY01` Argon2id + XChaCha20-Poly1305 passphrase-wrapped owner-only directory fallback; production fails closed; no plaintext/development unencrypted mode; pairing secrets memory-only** | **Approved (owner, 2026-12-25) — M1-06 storage implementation complete with conditions 2026-12-25; WP-R8 (2026-12-28) implemented Windows feature-gated ACL/DACL/reparse hardening and macOS extended-ACL check; native Windows/macOS runtime evidence and M6-02 UX remain** |
| D-21 Local-admin authentication | OS-user-bound credential / peer cred / named-pipe ACL | Open — before M6-02/M6-04 |
| D-18 Estimator provisional constants | Phase 1 v0 constants (single headroom, fit thresholds, unified working-set cap) | Open — before M3-08 (Wave 1B) |

Decisions D-06 (transport crypto), D-10 (benchmark sources), D-16…D-20 (Phase 2 voice/selection policy/catalog) and D-24 (mobile boundary) are technical/owner-technical and can be decided at their milestone gates. **D-15 and D-22 were approved by the owner 2026-12-25; M1-06 D-15 secret-storage implementation is complete with conditions (WP-R8 2026-12-28 implemented the Windows feature-gated ACL/DACL/reparse hardening and macOS extended-ACL check), while native Windows/macOS runtime evidence, D-15 M6-02 UX and D-22 reset/recovery remain pending; D-07 is conditionally approved but NOT closed (mandatory conditions outstanding; ADR-0011 remains Proposed; schema v1 freeze still blocked).**

**Addendum decisions (D-16…D-20 needed before Phase 2; D-18 provisional constants needed for Phase 1 v0):**

| Decision | Recommended / notes | Needed by |
|---|---|---|
| D-16 Voice engines and phase | STT whisper.cpp/sherpa-onnx; TTS Kokoro/sherpa-onnx; verify phonemizer/espeak-ng GPL; avoid GPL Piper1/espeak-ng in-process; run spike S-4 | Phase 2 voice work |
| D-17 Automatic selection policy | Rating/confidence/fit thresholds; coding-specific model in addition to one shared LLM; no-candidate fallback; versioned SelectionPolicy | Phase 2 onboarding |
| D-18 Estimator calibration/uncertainty thresholds | **Phase 1 v0 provisional constants** (headroom, fit boundaries, min-vs-recommended, unified working-set cap); later measured-similar threshold, versioning | Phase 1 estimator v0 / Phase 2 |
| D-19 Voice runtime packaging/audio retention | In-process vs sidecar; duplex audio transport; retained-audio storage/TTL/encryption/export exclusion; mic indicator; raw-audio discard fixed by FR-VOICE-05 | Phase 2/3 |
| D-20 Candidate catalog | Live HF search vs curated seed catalog vs both; "Best match" evidence bar | Phase 2 |
| D-22 Host key recovery/rotation/cert repair | **Approved owner 2026-12-25:** no central escrow/undocumented backdoor; host key mismatch fails closed; explicit local-admin reset creates new key/HostId/SPKI, revokes paired devices and requires re-pairing; optional user-controlled encrypted identity backup future; separate data/host/device/backup keys; data restoration distinct from host identity restoration | **Approved — implementation pending (M6/M7)** |
| D-24 Mobile platform boundary and `veyra-ffi` | Native PlatformServices over UniFFI vs cfg modules; discovery adapters | Phase 3 design |

## 4. Conditions for Phase 1 start (status after owner approvals)

1. **Owner approvals — DONE 2026-12-24:** D-01 (Apache-2.0), D-02 (platforms), D-03 (Phase 1
   scope with conditions), D-23 (waves 1A/1B).
2. **Spikes scheduled and time-boxed** before dependent milestones:
   - S-1 (llama.cpp sidecar) before M4;
   - S-2 (pairing/TLS + local-admin auth prototype) before M6 pairing — **WP-R3B completed
  investigation 2026-12-26 with CONDITIONAL GO; WP-R3C research 2026-12-27 records NO-GO
  for M6/production pairing on current evidence and CONDITIONAL GO only for RFC 9382 P-256
  research; D-06/D-21 remain open; no approved PAKE/TLS provider; see
  [WP_R3B report](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md) and
  [WP_R3C report](reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md)**;
   - S-3 (encryption at rest) **before M1-04 schema v1 freeze** and M7 / real user data.
3. **M0/M1 core/M2 may start now:** workspace, CI, domain, protocol and storage skeleton do
   not depend on S-1/S-2; **M1-04 schema v1 is not frozen before S-3 and D-07 are resolved**.
4. **Verification commands** for Rust added to AGENTS.md in M0; toolchain confirmed on CI
   for all three desktop OSes with pinned runners; MSRV ≥ 1.95.
5. **Security review** planned for M7 (and at every trust-boundary change); D-21 local-admin
   auth must resolve before M6-02/M6-04; D-15 was approved 2026-12-25 and the M1-06
   secure-storage implementation is complete with conditions (WP-R8 implemented the platform
   hardening; native Windows/macOS runtime evidence and M6-02 UX remain; D-22 approved
   2026-12-25 with implementation at M6/M7).
6. **Addendum scope — RESOLVED by ADR-0018:** the Phase 1 contract subset is accepted and
   included in D-03. Online downloader, complete recommendation engine v1, model-card UI,
   benchmark calibration and voice pipeline remain Phase 2+ (and are excluded from Phase 1).

## 5. Phase 1 authorization and milestone dependency matrix

**Authorization levels (2026-12-24):**

| Authorization | Status | Basis |
|---|---|---|
| Begin Phase 1 **M0** | **AUTHORIZED** | D-01/D-02/D-03/D-23 approved; M0 has no remaining gate |
| Begin **Wave 1A** (Core Host and CLI Foundation) | **AUTHORIZED TO BEGIN** | M0/M1 core/M2 + spikes S-1/S-2/S-3 may start; M4/M5/M6/M7 remain gated below |
| Begin **Wave 1B** (Model Intelligence and Selection Foundations) | **NOT YET AUTHORIZED** | Starts after M2 mock/contract suite and M1 schema freeze (requires S-3/D-07); M3-08 also requires D-18 provisional constants |
| Begin individual gated milestones | **PARTIAL** | See matrix; only M0, M1 core, M2 and S-1/S-2/S-3 are authorized to begin now |
| Complete **Phase 1** | **NOT YET AUTHORIZED** | All milestones, spikes, security review, real Windows/macOS evidence and exit criteria required |

**Milestone matrix:**

| Milestone / gate | Wave | Authorization now | Required before start / completion |
|---|---|---|---|
| **M0** Workspace/CI/quality gates | 1A | **AUTHORIZED** | D-01/D-02/D-03/D-23 approved; M0-06/M0-07 license allowlist/CI |
| **M1 core** domain/protocol/storage skeleton | 1A | **AUTHORIZED to begin** | M0 complete; WP-R1/R2/M1-06/WP-R3A/WP-R3B/WP-R3C/WP-R4/WP-R5/WP-R6/WP-R6A/WP-R7/WP-R8 recorded; **M1 PARTIAL/NOT COMPLETE per WP-R4** (WP-R6 closed M1-07 contract/storage acceptance evidence; WP-R6A resolved zbus RUSTSEC-2026-0724 and cargo-deny passes; WP-R8 implemented M1-06 platform hardening with native Windows/macOS runtime evidence still open; runtime voice-blocked-only behavior remains M5-09; schema v1 conflicts and M1-06 native-evidence/M6-02 conditions remain); **M1-04 schema v1 freeze NOT authorized until S-3 + D-07 resolved** — D-07 conditionally approved Option A direction on 2026-12-25 but **NOT closed** (mandatory conditions outstanding; ADR-0011 remains Proposed); schema v1 remains unfrozen |
| **M2** runtime abstraction/mock/contract suite + **S-1/S-2/S-3** | 1A | **AUTHORIZED to begin** | WP-R1 P1-M2-01 complete; WP-R7 (2026-12-28) hardened M2 contract-suite/mock/engine-fake/integration evidence; **M2 PARTIAL/NOT COMPLETE per WP-R4** (S-1 conditional GO Linux; S-2/WP-R3B CONDITIONAL GO + WP-R3C NO-GO for M6/production; S-3 conditional recommendation/ADR-0011 Proposed); M2 exit wording proposed in `PHASE_1_BACKLOG.md` for owner confirmation; M4 real adapters remain separate gated work; S-3 result required before M1-04 freeze |
| **M3** hardware/model import/estimator/selection/profile (Wave 1B) | 1B | **NOT YET** | M2 contract suite/mock; M1 schema freeze required (S-3 complete; D-07 conditionally approved 2026-12-25 but **not closed** — mandatory conditions and ADR-0011 acceptance remain); D-18 provisional constants before M3-08; local-import pipeline |
| **M4** inference adapters/runtime manager | 1A | **NOT YET** | M2/M3 prerequisites; **S-1 successful + D-05/ADR-0009 accepted**; D-04 before packaging |
| **M5** engine/permissions/tools/minimal memory | 1A | **NOT YET** | M2/M4 prerequisites; **D-09** before M5-07; host prompt plumbing in M6 |
| **M6** host service/pairing/SSE/CLI | 1A | **NOT YET** | M5; **S-2/WP-R3B completed with CONDITIONAL GO (2026-12-26) + WP-R3C research NO-GO for M6/production (2026-12-27) + D-06/ADR-0010 owner acceptance required**; no approved PAKE/TLS provider; WP-R3C conditions (audit/risk acceptance, provider validation, memory-only schema reconciliation/migration `0002`, pairing DTO/secret-hygiene/additive-field gaps, local-admin host pinning/reset bootstrap, client one-shot/no-retry, native evidence); **D-21 local-admin auth OPEN**; **D-15 approved 2026-12-25 — M1-06 OS secure storage/wrapped-key fallback implementation complete with conditions (WP-R8 implemented Windows feature-gated ACL/DACL/reparse hardening and macOS extended-ACL check; M6-02 unlock UX and native Windows/macOS runtime evidence remain)**; **D-22 approved 2026-12-25 — reset/re-pair and key recovery implementation pending (M6/M7)** |
| **M7** hardening/encryption/security/cross-platform close | 1A | **NOT YET** | M6; **D-07 conditionally approved 2026-12-25 — encryption implementation only after all mandatory conditions (licensing/notices/deny verification, activation/lockfile pin, key-check/hardening design, Windows/macOS builds/M7-06 native evidence) are resolved and ADR-0011 is accepted**; M1-06 conditions/D-22 implementation; D-21 local-admin; security review; **real Windows 11 + macOS 14+ Apple Silicon evidence**; docs/Graphify |
| **Wave 1B completion** | 1B | **NOT YET** | M3 exit + M1/M2 prerequisites; both waves required for Phase 1 completion |
| **Phase 1 completion / exit** | — | **NOT YET** | All Phase 1 exit criteria in ROADMAP, backlog exit checklist, security review, real-OS evidence, approved encryption design |

**Implementation snapshot (WP-R4/WP-R5/WP-R6/WP-R6A/WP-R7/WP-R8, 2026-12-28):** M0 complete; M1
and M2 are **PARTIAL — NOT COMPLETE**; M1/M2 integration is PASS WITH CONDITIONS for
implemented foundations; Wave 1A is **NOT READY for exit**. WP-R1 (M2-01), WP-R2
(M1-04/M1-05 provisional storage), M1-06 (with conditions; WP-R8 platform hardening), WP-R3A,
WP-R3B, WP-R3C research, WP-R4 review, WP-R5 docs reconciliation, WP-R6 M1-07 evidence
closure, WP-R6A zbus remediation, WP-R7 M2 contract/integration hardening and WP-R8 M1-06
platform secret-storage closure (with native-evidence conditions) are recorded; M4–M7 and
Wave 1B/M3 remain gated; no new authorization.
See [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md) and
[reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md](reviews/WP_R4_M1_M2_INTEGRATION_REVIEW.md).

Unchanged later gates: **D-04** before M4 packaging; **D-08** before Phase 2; **D-10/D-12**
Phase 2; **D-11** future Pro; **D-13** before public contributions; **D-14** Phase 3;
**D-16…D-20** Phase 2 voice/selection policy; **D-24** Phase 3 design. **Decision update
2026-12-25:** **D-15 approved** and **D-22 approved** (D-15 M1-06 storage implementation
complete with conditions; D-15 M6-02/conditions and D-22 implementation remain at M6/M7);
**D-07 conditionally approved** (Option A direction; **not closed** —
mandatory licensing/technical conditions remain; schema v1 freeze still blocked; ADR-0011
remains Proposed; see [approval record](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)).

## 6. What Phase 0 verified vs did not verify

Verified:

- Repository/document set exists and is internally linked.
- Live Hugging Face API behavior and fields (2026-12-24) verified for specific endpoints/fields; the full search filter matrix, multi-repo GGUF metadata coverage, redirect/range behavior and config/GGUF header metadata paths remain Phase 1/2 fixture-test tasks (see MODEL_INTELLIGENCE_RESEARCH §2.2).
- Repository licenses and activity for candidate runtimes/projects (GitHub API, 2026-12-24).
- Android foreground-service rules and Apple App Intents/background constraints from official
  docs (2026-12-24).
- Tauri v2 capabilities and plugin surface from official docs (2026-12-24).
- OWASP LLM 2025/2026 and Agentic 2026 risk lists from the OWASP project site.
- Voice STT/TTS candidate repository licenses/activity and Hugging Face ASR/TTS search
  filters, plus WCAG 2.2 criteria relevant to card/selection accessibility (2026-12-24).
- Rust 1.100.1, Graphify 0.9.115, and current hardware are present in the dev environment.

Not verified (deliberately out of scope or deferred):

- No inference benchmarks were run; no performance numbers are claimed.
- No llama.cpp sidecar prototype, pairing crypto prototype, SQLCipher build, Tauri app,
  model-card UI, downloader, recommendation engine or STT/TTS prototype was created.
- No cross-platform CI run occurred (no code yet).
- No legal review of licensing; no external security audit.
- No real-device permission/background tests for macOS/Android/iOS.

## 7. What would make the verdict NOT READY

- If the owner rejects ADR-0001/0002/0003/0004/0007 (the architectural foundation), the
  blueprint must be revised before Phase 1.
- If spike S-1 shows the sidecar approach cannot meet streaming/tool-calling/loopback
  criteria, ADR-0009 must be revised (fallback: mistral.rs or in-process Candle).
- If an owner-approved decision (D-01/D-02/D-03/D-23) is revoked or contradicted, the affected
  work stops and the decision/ADR must be revised.
- If no secure-storage/encryption path (D-07/S-3, D-15) is chosen, schema v1 cannot freeze and
  Phase 1 cannot store real user data.
- If S-1/S-2 fail their acceptance criteria, their dependent milestones (M4/M6) remain blocked
  until an ADR-approved fallback is chosen.
