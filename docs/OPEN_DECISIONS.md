# Veyra — Open Decisions

- **Status:** Phase 0 register (2026-12-24)
- **Related:** [ADR_INDEX.md](ADR_INDEX.md), [ASSUMPTIONS.md](ASSUMPTIONS.md), [PHASE_0_READINESS.md](PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md)

Unresolved decisions are tracked here. An item leaves this register only when it becomes an
ADR (accepted) or is explicitly rejected with a recorded rationale. Nothing in this list may
be silently assumed during implementation.

Legend: **Owner** = who must decide; **Needed by** = latest phase/milestone before the
decision blocks work; **Status** = Open / In research / Recommended (awaiting approval).

| ID | Decision | Options / recommendation | Owner | Needed by | Status |
|---|---|---|---|---|---|
| **D-01** | **Core license** | MIT vs Apache-2.0 vs GPL-3.0. Research recommends **Apache-2.0** (ADR-0013). | Project owner | Phase 1 dependency lock / before public release | Open — recommended |
| **D-02** | **Initial platform priorities & minimum OS versions** | Recommended: Phase 1 host+CLI on Windows 11 x64, Linux x64 (Ubuntu 22.04+/24.04), macOS 14+ (Apple Silicon primary); Android then iOS clients in Phase 3 (ADR-0014). | Project owner | Before Phase 1 CI matrix is fixed | Open — recommended |
| **D-03** | **Phase 1 scope approval** | Recommended: headless host + CLI + core libraries; manual GGUF import through selection-session/`InstallPlan`/preflight/verification; basic HF metadata lookup; model roles + General/Coding profile schema (voice default off); resource estimator v0; selection interfaces (ADR-0018 contract subset); no GUI, no downloader, no recommendation engine v1, no embeddings, no model-card UI, no voice pipeline, no Quick Invoke/Companions (PRODUCT_SCOPE §2.1). | Project owner | Phase 1 start | Open — recommended |
| **D-04** | **Inference runtime binary distribution** | Bundle `llama-server` binaries per platform/backend vs require user-installed binary vs download on demand with hash verification. Affects size, signing, update cadence, licensing notices. | Project owner + architect | Phase 1 packaging / spike S-1 | Open |
| **D-05** | **Initial inference strategy (ADR-0009)** | Recommended: managed llama.cpp (`llama-server`) sidecar over loopback + generic OpenAI-compatible adapter; defer Candle/mistral.rs adapters. Accept only after spike S-1. | Project owner (after spike) | End of Phase 1 spike S-1 | Open — proposed |
| **D-06** | **Host–client transport & pairing cryptography (ADR-0010)** | Proposed: TLS 1.3 (rustls) with pinned host cert; Ed25519 host/device keys; QR high-entropy secret or SPAKE2 short code (SPKI/cert fingerprint bound into transcript for code flow); session token bound to device identity; local-admin auth separate. Finalize in spike S-2 (nonce/TTL/clock skew/rotation/revocation). | Architect (owner informed) | Phase 1 pairing implementation | Open — spike S-2 required |
| **D-07** | **Encryption at rest (ADR-0011)** | SQLCipher (full DB, BSD-style attribution, OpenSSL build) vs application-level XChaCha20-Poly1305 for sensitive fields vs hybrid. Decide via spike S-3 before M1-04 schema v1 freeze / before storing real user data. | Project owner + architect | Before M1-04 schema freeze / M7 | Open — spike S-3 required |
| **D-08** | **Desktop UI stack (ADR-0012)** | Proposed: Tauri v2 (system WebView, Rust backend, capability-scoped IPC). Alternatives: native toolkit (egui/Slint/iced/Qt), other web shells. | Project owner | Phase 2 start | Open — proposed |
| **D-09** | **Memory scope per phase** | Phase 1 (if D-09 confirms): explicit facts only (save/list/delete, keyword retrieval, off by default). Phase 2: local embeddings + retrieval, provenance, edit/delete. Alternative: defer all memory to Phase 2. | Project owner | M5 minimal memory (Phase 1) | Open — recommended |
| **D-10** | **Benchmark quality-evidence sources and calibration policy** | Which independent evaluation sources to ingest; whether to ship seed calibration data; minimum suite and thresholds for "validated" recommendations. | Project owner + architect | Phase 2 recommendation work | Open |
| **D-11** | **Pro boundary and commercial model** | What (if anything) is Pro; must exclude privacy/security/local inference. No Pro work before Phase 2/3 stability. | Project owner | Before any Pro work | Open (not blocking Phase 1) |
| **D-12** | **Host lifecycle and packaging on desktop** | Background tray app vs OS service vs both; whether desktop app embeds the host for single-device users; Windows service mode; systemd unit. | Project owner + architect | Phase 2 | Open |
| **D-13** | **Contribution policy and trademark** | DCO sign-off vs CLA; trademark policy for "Veyra" name/logo. | Project owner | Before accepting external contributions | Open |
| **D-14** | **Mobile minimum OS/API levels and store strategy** | Android minSdk/targetSdk; iOS min version; Play Store/App Store vs direct distribution; handling of local-network and background-service review. | Project owner | Phase 3 design | Open (not blocking Phase 1) |
| **D-15** | **Headless secure-storage fallback UX** | When no OS keychain/Secret Service exists: passphrase-wrapped key (Argon2id) vs unencrypted mode with visible warning vs refuse to run encrypted. | Architect + owner | M1-06 / M6-02 key storage (Phase 1) | Open |
| **D-16** | **Voice engine selection and phase** | STT: whisper.cpp (MIT), sherpa-onnx (Apache-2.0), Candle Whisper, Vosk; TTS: Kokoro (model Apache-2.0; verify phonemizer/espeak-ng GPL dependency), sherpa-onnx, Coqui fork (MPL-2.0); avoid linking GPL-3.0 Piper1/espeak-ng in-process. Runtime adapter vs sidecar; Phase 2 vs Phase 3 voice pipeline; run spike S-4. | Architect + owner | Phase 2 voice work | Open |
| **D-17** | **Automatic selection policy** | Rating/confidence/fit thresholds for auto-pick; whether a coding-specific model is recommended in addition to one shared LLM (one LLM may serve both profiles); fallback when no candidate qualifies; per-role behavior; versioned SelectionPolicy. | Owner + architect | Phase 2 onboarding | Open |
| **D-18** | **Estimator calibration and uncertainty thresholds** | **Phase 1 v0 provisional constants** (headroom, comfortable/tight/will-not-fit boundaries, min-vs-recommended rule, unified-memory working-set cap); later: measured-similar thresholds, estimator versioning, calibration data policy (ties D-10). | Architect + owner | Phase 1 estimator v0 (provisional) / Phase 2 | Open |
| **D-19** | **Voice runtime packaging and audio retention UX** | In-process vs sidecar STT/TTS; authenticated duplex audio transport; retained-audio storage/TTL/encryption/export exclusion; microphone indicator requirements. Raw audio discarded by default is fixed by FR-VOICE-05; retention is explicit opt-in. | Architect + owner | Phase 2/3 | Open |
| **D-20** | **Candidate catalog / pool** | Pure live Hugging Face search vs curated seed catalog vs both; provenance/verification badges; minimum quality evidence for "Best match". | Owner + architect | Phase 2 | Open |
| **D-21** | **Local-admin authentication mechanism** | Required for pairing start, delete-all, host.admin endpoints and security-sensitive settings. Options: OS-user-bound credential in `SecretStore`, Unix-domain socket with peer credential check, Windows named-pipe ACL; loopback alone is not authentication. | Architect + owner | Phase 1 M6-02/M6-04 | Open |
| **D-22** | **Host key recovery / rotation / certificate repair** | Whether host identity key is backed up/escrowed; rotation and device re-pairing flow; data-key recovery vs explicit irrecoverability; lost OS keychain behavior. | Owner + architect | Phase 1 S-2/M6/M7 | Open |
| **D-23** | **Phase 1 execution split (waves)** | Execute Phase 1 as one phase or split into 1A (M0–M2, M4–M7 core host/CLI) and 1B (M3 hardware/model import/estimator/selection/profile). Owner may approve a split if schedule risk is high. | Project owner | Phase 1 start | Open |
| **D-24** | **Mobile platform boundary and `veyra-ffi`** | Decide whether native Keychain/Keystore, NSD/Bonjour and permission prompts are implemented as Swift/Kotlin `PlatformServices` passed over UniFFI or as `cfg(target_os)` modules in `veyra-platform`; add `veyra-ffi` boundary. | Architect + owner | Phase 3 design | Open |

## Decision process

1. Research the options, record trade-offs and a recommendation in the relevant document.
2. For architectural decisions, write an ADR in `docs/adr/` with status `Proposed`.
3. Owner approval flips the ADR to `Accepted` (or records rejection/supersession) and updates
   this register.
4. Update the affected authoritative documents and `docs/status/CURRENT_STATUS.md`.
5. Never start dependent implementation while the decision is Open, unless the work is
   explicitly isolated behind an interface/spike that does not commit to the outcome.
