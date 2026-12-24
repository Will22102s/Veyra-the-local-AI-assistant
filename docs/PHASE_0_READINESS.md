# Veyra — Phase 0 Readiness Assessment

- **Status:** Phase 0 gate (2026-12-24)
- **Related:** [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md), [ADR_INDEX.md](ADR_INDEX.md), [RISK_REGISTER.md](RISK_REGISTER.md), [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md), [reviews/PHASE_0_CLOSURE_REVIEW.md](reviews/PHASE_0_CLOSURE_REVIEW.md)

## 1. Verdict

# READY WITH CONDITIONS

**Closure review (2026-12-24):** the independent Phase 0 closure review confirmed this
verdict and identified contract/gating corrections that have been applied (ADR-0005
Amendment 1, ADR-0018 Phase 1 contract subset, canonical selection/install pipeline, host
events, local-admin auth decision, and backlog corrections). The conditions below are the
current gate.

Phase 0 produced an implementation-ready blueprint: requirements, scope, architecture, crate
boundaries, interface contracts, data flows, storage design, dated research with sources,
threat model, risks, assumptions, open decisions and ADRs. Phase 1 can begin on the parts
that do not depend on unresolved choices (workspace/CI, domain, protocol, storage skeleton,
hardware probes).

It is **not unconditionally ready**. Several decisions are deliberately still open
(license, platform priority, runtime strategy after spike, transport cryptography,
encryption at rest, desktop UI stack). The project owner must approve or delegate them, and
three time-boxed spikes must produce evidence before their dependent milestones start.
Claiming "ready" without those conditions would violate the project's own rule against
turning assumptions into accepted decisions.

## 2. Area-by-area classification

Legend: **ACCEPTED** = decision recorded and in force; **PROPOSED** = designed/recommended
but awaiting approval or spike evidence; **UNRESOLVED** = no recommendation accepted yet;
**BLOCKED** = cannot proceed without an external action.

| Area | Status | Evidence / what exists | Condition to clear |
|---|---|---|---|
| **Product requirements** | **PROPOSED** | PRODUCT_BRIEF, PRODUCT_REQUIREMENTS (FR/NFR IDs), PRODUCT_SCOPE, NON_GOALS, ROADMAP | Owner sign-off on scope and requirements (D-03) |
| **Initial platform priorities** | **PROPOSED** | ADR-0014: Windows 11 x64, Linux x64, macOS 14+ (Apple Silicon primary) for Phase 1–2; Android/iOS clients Phase 3 | Owner approval (D-02) |
| **Rust workspace boundaries** | **ACCEPTED** | ADR-0001, RUST_WORKSPACE_DESIGN (10 crates + 2 binaries, dependency rules, why-not-more-crates) | MSRV/dependency versions finalized in M0 |
| **Core interfaces** | **PROPOSED** | INTERFACE_CONTRACTS: domain types, ports, protocol v1, SSE, errors, pairing shapes, contract-test obligations | Validate via contract tests in M1 and spikes S-1/S-2 |
| **Inference strategy** | **PROPOSED** | INFERENCE_RUNTIME_RESEARCH; ADR-0009: managed llama.cpp sidecar + OpenAI-compatible adapter + mock; alternatives assessed | Spike S-1 evidence + owner approval (D-05); D-04 binary distribution |
| **Hardware profiling strategy** | **PROPOSED** | HARDWARE_PROFILING_RESEARCH; profile contract, detection vs performance, backend probing, memory-fit estimation, fixtures | Phase 1 implementation + fixture tests (M3); D-07 not required |
| **Model discovery architecture** | **PROPOSED** | MODEL_INTELLIGENCE_RESEARCH; HF endpoints verified, format allowlist, identity/display-name separation, recommendation design, benchmark validation plan | Phase 1 metadata/import (M3); Phase 2 recommendation approval (D-10) |
| **Host–client communication** | **PROPOSED** | ARCHITECTURE §12, INTERFACE_CONTRACTS §5, DATA_FLOW §5–6; ADR-0010 (TLS 1.3, pinning, QR/SPAKE2, scopes, SSE resume) | Spike S-2 crypto evidence; owner informed (D-06) |
| **Storage and memory architecture** | **ACCEPTED / UNRESOLVED** | ADR-0006 (SQLite system of record, migrations, backup/export/delete) **accepted**; storage schema + memory model designed; **encryption at rest unresolved** (ADR-0011, D-07) | Spike S-3 + owner decision on encryption before storing real user data; D-09 memory scope |
| **Security boundaries** | **ACCEPTED / PROPOSED** | ADR-0007 accepted (deny-by-default permissions, sidecar isolation, model verification, scoped devices); THREAT_MODEL + SECURITY_RESEARCH complete | Security tests and review per phase; S-2 mechanisms proposed |
| **Dependency and licensing strategy** | **UNRESOLVED** | LICENSING_RESEARCH compares MIT/Apache-2.0/GPL-3.0; ADR-0013 proposes Apache-2.0; dependency allowlist policy drafted | Owner approval (D-01); DCO/CLA (D-13) |
| **Testing strategy** | **ACCEPTED** | ENGINEERING_CONVENTIONS §3; contract suites per port, fixtures, no default network/GPU/model, cross-platform CI, migration/security tests | Implemented in M0–M1; commands added to AGENTS.md |
| **Initial implementation milestones** | **PROPOSED** | PHASE_1_BACKLOG: M0–M7 with M2 runtime abstraction + spikes, execution waves (D-23), corrected entry/exit gates | Owner approves Phase 1 scope (D-03) and D-23; D-21/D-15 before M6/M1-06 |
| **Assistant profiles & voice components (addendum)** | **PROPOSED** | MODEL_SELECTION_AND_ONBOARDING §2/§5; ADR-0017 (proposed); General/Coding profiles and independent voice toggles default off are required by the addendum; engines/phase open (D-16/D-19) | Phase 1 schema only; Phase 2 UI/voice per D-16 |
| **Model selection & onboarding (addendum)** | **PROPOSED** | MODEL_SELECTION_AND_ONBOARDING §3/§4/§6; ADR-0016 (proposed); hardware-based auto/manual candidates + manual HF search with mandatory validation; explicit confirmation; model-card contract; accessible list view | Owner approves D-17/D-18/D-20 before Phase 2; Phase 1 builds interfaces/estimator v0 |
| **Resource estimation (addendum)** | **PROPOSED** | MODEL_SELECTION_AND_ONBOARDING §7; ranges + provenance + confidence + `EstimateSource`; no fabricated exact values; calibration via Phase 2 benchmarks | Estimator v0 in Phase 1; D-18 thresholds before Phase 2 |
| **Installation & verification workflow (addendum)** | **PROPOSED** | MODEL_SELECTION_AND_ONBOARDING §8; preflight → confirmation → resumable download → verification → registration → storage/removal; Phase 1 covers local import + verification; Phase 2 adds downloader | Phase 1 implementation + D-04; Phase 2 downloader |
| **Environment readiness** | **READY (minor note)** | Linux x86_64, 8 CPUs, 18 GiB RAM, NVIDIA MX250 2 GiB, Rust 1.100.1 at `~/.cargo/bin` (not on non-interactive PATH), Graphify 0.9.115, Obsidian config; no global config modified | Phase 1 M0 confirms CI runners and PATH; no blocker |

## 3. Decisions requiring project owner approval

| Decision | Recommended option | Needed by |
|---|---|---|
| D-01 Core license | Apache-2.0 (ADR-0013) | Before M0 dependency/license lock and public release |
| D-02 Platform priority/targets | ADR-0014 (Win11 x64, Linux x64, macOS 14+; mobile clients Phase 3) | Before M0 CI matrix |
| D-03 Phase 1 scope | Headless host + CLI + core libraries; addendum Phase 1 contract subset (ADR-0018); no GUI/downloader/recommendation engine/model-card UI/voice pipeline/embeddings/Quick Invoke/Companions | Before Phase 1 start |
| D-04 Runtime binary distribution | Decide after spike S-1 (bundle vs user-supplied vs verified download) | Before M4 packaging / Phase 2 |
| D-05 Initial runtime strategy | Accept ADR-0009 after spike S-1 | Before M4 |
| D-07 Encryption at rest | Accept ADR-0011 after spike S-3 | **Before M1-04 schema v1 freeze** / M7 |
| D-08 Desktop UI stack | Tauri v2 (ADR-0012) | Before Phase 2 |
| D-13 Contribution policy/trademark | DCO + trademark policy | Before public contributions |
| D-09 Memory scope | Explicit facts only P1 (if confirmed) | Before M5 |
| D-15 Headless secret-storage fallback | Passphrase-wrapped key primary fallback | Before M1-06 / M6-02 key storage |
| D-21 Local-admin authentication | OS-user-bound credential / peer cred / named-pipe ACL | Before M6-02/M6-04 |
| D-23 Phase 1 execution split | One phase or 1A core host/CLI + 1B model intelligence/selection | Before Phase 1 start |

Decisions D-06 (transport crypto), D-10 (benchmark sources), D-16…D-20 (Phase 2 voice/selection policy/catalog), D-22 (host key recovery) and D-24 (mobile boundary) are technical/owner-technical and can be decided at their milestone gates.

**Addendum decisions (D-16…D-20 needed before Phase 2; D-18 provisional constants needed for Phase 1 v0):**

| Decision | Recommended / notes | Needed by |
|---|---|---|
| D-16 Voice engines and phase | STT whisper.cpp/sherpa-onnx; TTS Kokoro/sherpa-onnx; verify phonemizer/espeak-ng GPL; avoid GPL Piper1/espeak-ng in-process; run spike S-4 | Phase 2 voice work |
| D-17 Automatic selection policy | Rating/confidence/fit thresholds; coding-specific model in addition to one shared LLM; no-candidate fallback; versioned SelectionPolicy | Phase 2 onboarding |
| D-18 Estimator calibration/uncertainty thresholds | **Phase 1 v0 provisional constants** (headroom, fit boundaries, min-vs-recommended, unified working-set cap); later measured-similar threshold, versioning | Phase 1 estimator v0 / Phase 2 |
| D-19 Voice runtime packaging/audio retention | In-process vs sidecar; duplex audio transport; retained-audio storage/TTL/encryption/export exclusion; mic indicator; raw-audio discard fixed by FR-VOICE-05 | Phase 2/3 |
| D-20 Candidate catalog | Live HF search vs curated seed catalog vs both; "Best match" evidence bar | Phase 2 |
| D-22 Host key recovery/rotation/cert repair | Backup/escrow vs re-pair; data-key recovery | Phase 1 S-2/M6/M7 |
| D-24 Mobile platform boundary and `veyra-ffi` | Native PlatformServices over UniFFI vs cfg modules; discovery adapters | Phase 3 design |

## 4. Conditions for Phase 1 start (must be true)

1. **Owner approval** of D-01, D-02, D-03 (or explicit delegation with recommended defaults).
2. **Spikes scheduled and time-boxed** before their dependent milestones:
   - S-1 (llama.cpp sidecar) before M4;
   - S-2 (pairing/TLS + local-admin auth prototype) before M6 pairing;
   - S-3 (encryption at rest) **before M1-04 schema v1 freeze** and M7 / real user data.
3. **M0/M1 may start immediately** once D-01/D-02/D-03 are approved: workspace, CI,
   domain, protocol and storage skeleton do not depend on S-1/S-2; M1-04 schema v1 waits for
   S-3 or includes neutral ciphertext columns.
4. **Verification commands** for Rust added to AGENTS.md in M0; toolchain confirmed on CI
   for all three desktop OSes with pinned runners; MSRV ≥ 1.95.
5. **Security review** planned for M7 (and at every trust-boundary change); D-21 local-admin
   auth and D-15 secret fallback resolved before M6-02/M1-06.
6. **Addendum scope in Phase 1 — RESOLVED by ADR-0018:** the Phase 1 contract subset (roles,
   General/Coding profile schema with independent voice settings default off, selection/
   InstallPlan/preflight/verification-before-registration invariants, CandidateRef vs
   ModelIdentity, TargetDeviceRef, host-level events) is accepted in ADR-0018 and included in
   D-03. Downloader, recommendation engine v1, model-card UI, benchmark calibration and voice
   pipeline remain Phase 2+ and require D-16…D-20 before dependent work.

## 5. What Phase 0 verified vs did not verify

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

## 6. What would make the verdict NOT READY

- If the owner rejects ADR-0001/0002/0003/0004/0007 (the architectural foundation), the
  blueprint must be revised before Phase 1.
- If spike S-1 shows the sidecar approach cannot meet streaming/tool-calling/loopback
  criteria, ADR-0009 must be revised (fallback: mistral.rs or in-process Candle).
- If no decision on license/platform/scope is made, M0 cannot finalize CI and metadata, and
  Phase 1 remains blocked at M0.
- If no secure-storage/encryption path is chosen, Phase 1 cannot store real user data.
