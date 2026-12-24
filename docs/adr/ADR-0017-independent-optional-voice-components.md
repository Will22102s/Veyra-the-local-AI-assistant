# ADR-0017 — Independent Optional Voice Components (STT / LLM / TTS)

- **Status:** Proposed — requires owner approval (D-16, D-19) and Phase 2 validation
- **Date:** 2026-12-24
- **Deciders:** Project owner + Phase 0 architect
- **Related:** [MODEL_SELECTION_AND_ONBOARDING.md](../MODEL_SELECTION_AND_ONBOARDING.md), [PRODUCT_REQUIREMENTS.md](../PRODUCT_REQUIREMENTS.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [ADR-0015](ADR-0015-model-intelligence-responsibility-separation.md), [ADR-0018](ADR-0018-phase1-model-selection-contract-subset.md), [LICENSING_RESEARCH.md](../LICENSING_RESEARCH.md)
- **Note:** The Phase 1 contract subset (roles, profile voice settings default off, blocked-voice behavior) is accepted separately in ADR-0018; this ADR remains Proposed for engine selection, packaging, audio retention details and phase.

## Context

Voice input and voice output are optional capabilities that users must be able to configure
independently. Speech recognition (STT), language generation (LLM) and speech synthesis
(TTS) have different model ecosystems, runtimes, hardware needs and licenses. The addendum
requires treating them as separate functional components unless a technically justified
alternative is identified. Research (2026-12-24) shows candidate STT engines (whisper.cpp
MIT, sherpa-onnx Apache-2.0, Vosk Apache-2.0, Candle Whisper) and TTS options (Kokoro
Apache-2.0, sherpa-onnx Apache-2.0, Coqui MPL-2.0, Piper with a GPL-3.0 successor and an
archived MIT predecessor, espeak-ng GPL-3.0). No single Rust engine cleanly covers both.

## Proposed decision

1. **STT, LLM and TTS are separate functional components:** separate `ModelRole` values
   (`stt`, `tts`, `llm`), separate installations, separate runtime adapters/capability
   descriptors, separate selection/installation through the same model pipeline.
2. **Voice input and voice output are independent optional profile settings** (`enabled`,
   `stt_installation_id` / `tts_installation_id`, language, voice, etc.), both default off.
   Either can be enabled without the other. A text-only LLM suffices for both.
3. **The engine depends on text**, not on speech engines: STT produces text for the engine;
   TTS consumes assistant text. Voice capture/playback lives in clients/native shells.
4. **Missing or corrupt voice models block only that voice capability** with a clear prompt
   to select/install a model; they never block text chat and never trigger a cloud STT/TTS
   fallback.
5. **Voice models are untrusted artifacts:** same allowlist, pinned revision, SHA-256,
   bounded metadata and license recording as LLM models. Engine/tool licenses are surfaced;
   GPL-3.0 speech tooling (e.g. active Piper successor, espeak-ng) is not linked into the
   permissive core without an approved isolation/licensing decision.
6. **Privacy defaults:** microphone permission requested only when voice input is used;
   raw audio discarded after transcription by default (`retain_audio=false`); TTS audio not
   stored by default; no background listening in Phase 2.
7. **Engines, packaging and phase remain open** (D-16, D-19): candidate STT/TTS engines,
   in-process vs sidecar adapters, streaming protocol, whether the voice pipeline ships in
   Phase 2 or Phase 3.

**Technically justified alternative:** end-to-end speech-to-speech or audio-capable LLMs
could later be added as another `ModelRole` behind the same pipeline; not the initial
design due to runtime/model availability, hardware cost and independent-capability
requirements.

## Alternatives considered

- Single end-to-end speech model for input and output — rejected for now: couples
  capabilities, limits model choice, less mature local runtime/tooling.
- Voice as part of Quick Invoke — rejected: voice input/output is an assistant capability
  usable from any client; Quick Invoke is only one invocation method.
- Cloud STT/TTS fallback — rejected: violates local-first/no-cloud core.
- Linking a GPL speech engine into the core — rejected without legal/isolation approval.

## Consequences

- Positive: independent optional voice capabilities, model choice per component, text-only
  paths unaffected, clear licensing boundary, privacy defaults.
- Negative: two additional model roles, adapters and resource-plan components; engine
  selection and packaging need spikes; voice UX spans clients and host.
- No voice code is implemented in Phase 0; Phase 1 only adds roles/profile schema.

## Compliance

Acceptance requires owner approval of D-16/D-19 and tests proving: voice toggles
independent and default off; missing STT/TTS blocks only that capability; no cloud fallback;
raw audio discarded by default; license recording for voice models/engines; no GPL engine
linked in-process without ADR.
