# Veyra — Model Selection, Onboarding & Model Intelligence

- **Status:** Phase 0 addendum; **Proposed** — workflow, interfaces and policies require owner
  approval and Phase 1/2 validation. Nothing here is implemented.
- **Date:** 2026-12-24
- **Related:** [PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md), [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](ARCHITECTURE.md), [SYSTEM_COMPONENTS.md](SYSTEM_COMPONENTS.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md), [HARDWARE_PROFILING_RESEARCH.md](HARDWARE_PROFILING_RESEARCH.md), [INFERENCE_RUNTIME_RESEARCH.md](INFERENCE_RUNTIME_RESEARCH.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md), [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md), [THREAT_MODEL.md](THREAT_MODEL.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md)

This document extends Phase 0 with the model-selection and onboarding design. It is a
specification and research note: no UI, downloader, STT/TTS adapter or recommendation engine
is implemented in Phase 0. Unresolved choices (voice engines, automatic-selection policy,
calibration thresholds, curated catalog) remain **proposals** and are tracked in
[OPEN_DECISIONS.md](OPEN_DECISIONS.md) (D-16…D-20) and ADR-0016/ADR-0017.

## 1. Scope and core decisions

### 1.1 What this adds

1. **Assistant profiles:** initial profiles **General Assistant** and **Coding Assistant**.
2. **Independent optional voice input/output:** speech-to-text (STT), language generation
   (LLM) and text-to-speech (TTS) are **separate functional components**; voice input and
   voice output are configured independently.
3. **Two selection modes:**
   - **A. Hardware-based recommendations** — automatic selection or manual pick from
     Veyra's recommended candidates, always with an explicit confirmation before download.
   - **B. Manual model selection** — advanced search/filter on Hugging Face with the same
     compatibility, license and security validation; no silent bypass.
4. **Model-card presentation contract** (data only in Phase 0) covering name, repository,
   purpose, rating, capabilities, sizes, memory estimates, context, runtime compatibility,
   quantization, license, uncertainty.
5. **Resource estimation** for download, installed disk, RAM, VRAM and expected performance,
   with ranges, provenance and confidence, separating estimates from measured benchmarks.
6. **Installation and verification workflow:** preflight → confirmation → resumable
   download → integrity verification → registration → storage management → removal.
7. **Component separation** between discovery, hardware profiling, recommendation,
   selection, resource estimation, downloading, verification, model management and the
   inference runtime — with interfaces designed for the centralized host first and
   device-specific recommendations later.

### 1.2 Principles carried from Phase 0

- Local-first; no cloud fallback for model choice, inference or voice.
- Model identity is immutable; display names are user labels; assistant profiles are separate.
- Never fabricate exact memory requirements or benchmark results. Estimates carry ranges,
  provenance and confidence; measurements are labelled as measured.
- No model repository code is executed by default. Only allowlisted data formats are loaded.
- Download requires explicit user confirmation after showing the selected model and its
  estimated resource requirements — including when auto-selection chose it.
- License, provenance and revision are recorded for every installation.
- Accessibility and uncertainty presentation are part of the contract, not a later polish.

### 1.3 Terminology

| Term | Meaning |
|---|---|
| **Model role** (`ModelRole`) | Functional component a model serves: `llm` (language generation), `stt` (speech-to-text), `tts` (text-to-speech), `embedding` (memory retrieval), later `vision_projector` or `reranker`. |
| **Assistant profile** | A named configuration (General Assistant, Coding Assistant, custom) binding a model role to an installation and setting persona/tool/memory/voice options. |
| **Voice input** | Optional STT component that turns microphone speech into text for the engine. |
| **Voice output** | Optional TTS component that turns assistant text into speech. |
| **Candidate** | A model artifact (repo + revision + file) under consideration, not yet installed. |
| **Selection session** | A user-facing workflow state: profile/role, mode, target host, candidates, estimates, chosen candidate and confirmation state. |
| **Install plan** | The concrete, confirmed set of artifacts, target installation metadata, license acceptance and storage destination for a download/import. |
| **Resource estimate** | Versioned estimate (ranges + confidence + provenance) of download, disk, RAM, VRAM and performance for a candidate on a target hardware profile. |
| **Fit class** | `comfortable`, `tight`, `will_not_fit`, `unknown` — derived from an estimate and a safety margin. |
| **Calibration record** | Measured benchmark result for a hardware fingerprint + runtime + model identity that improves future estimates. |

## 2. Assistant profiles

### 2.1 Initial profiles (proposed)

| Profile | Intended use | Default task emphasis | Voice default |
|---|---|---|---|
| **General Assistant** | Everyday chat, questions, summarization, tool use, multilingual | Chat, tool calling, multilingual, context; balanced quality/speed | Input off, output off |
| **Coding Assistant** | Code explanation, generation, review, debugging, repository-aware tasks | Coding, reasoning, tool calling, longer context | Input off, output off |

Both profiles are ordinary `AssistantProfile` records (not hard-coded UI modes). Users can
create custom profiles later. One installed LLM may serve both profiles; the onboarding flow
does not require two LLMs. A coding-specialized model is recommended only when the hardware
and candidate pool justify it (see §4.4 and D-17).

### 2.2 Profile structure (proposed)

```rust
pub struct AssistantProfile {
    pub id: ProfileId,
    pub name: String,
    pub kind: ProfileKind,                    // General | Coding | Custom
    pub system_instructions: Option<String>,
    pub bindings: RoleBindings,
    pub voice_input: VoiceInputSettings,
    pub voice_output: VoiceOutputSettings,
    pub tool_policy: ToolPolicy,
    pub memory_enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct RoleBindings {
    pub llm: Option<InstallationId>,
    pub embedding: Option<InstallationId>,    // Phase 2 memory
    // Voice bindings live in VoiceInputSettings / VoiceOutputSettings.
}

pub struct VoiceInputSettings {
    pub enabled: bool,                        // default false
    pub stt_installation_id: Option<InstallationId>,
    pub language: Option<String>,             // BCP-47 hint; "auto" when supported
    pub retain_audio: bool,                   // default false; raw audio discarded after transcription
}

pub struct VoiceOutputSettings {
    pub enabled: bool,                        // default false
    pub tts_installation_id: Option<InstallationId>,
    pub voice_id: Option<String>,             // model-specific voice/speaker
    pub speed: Option<f32>,
}
```

Rules:

- **Voice input and voice output are independent.** Either can be enabled without the other;
  both default to off. Enabling voice input requires a verified STT installation; enabling
  voice output requires a verified TTS installation. If the bound installation is removed or
  corrupt, the profile shows a blocking state and asks the user to select another; it never
  falls back to a cloud service.
- A profile with voice disabled must work with text-only clients and a text-only LLM.
- Voice settings are per profile, so a Coding Assistant can have voice off while General has
  voice on (or vice versa).
- The engine only sees text (from typing or STT) and optional speech output events; it does
  not depend on STT/TTS implementations.

### 2.3 Why STT, LLM and TTS stay separate (proposed)

| Reason | Explanation |
|---|---|
| Independent model choice | STT, LLM and TTS ecosystems, sizes and licenses differ; users may want a small STT, a large LLM and a specific voice. |
| Hardware fit | STT and TTS are small relative to LLMs and can run on CPU; LLM may use GPU. Loading and offloading can be managed independently. |
| Independent optionality | Voice input and output must be separately enableable; separate components make that natural. |
| Runtime compatibility | STT/TTS runtimes (e.g. whisper.cpp, sherpa-onnx, ONNX Runtime, Candle) differ from LLM runtimes (llama.cpp). |
| Streaming and latency | STT streams audio→partial text; TTS streams text→audio; LLM streams text. Separate pipelines can pipeline and cancel independently. |
| Licensing | Separate components keep GPL-licensed speech tooling out of the permissive core (see §5.4). |

**Technically justified alternative:** end-to-end speech-to-speech models (audio in → audio
out) or multimodal LLMs with audio input/output could later be modelled as an additional
`ModelRole` (e.g. `speech`) behind the same selection/install pipeline. They are not the
initial design because of model/runtime availability, hardware cost, streaming complexity
and independent-capability requirements. Revisit via ADR if a local runtime and clear user
benefit emerge.

## 3. User journeys

### 3.1 First-run onboarding (host, Phase 1 CLI / Phase 2 desktop)

```mermaid
flowchart TD
    A[Start host onboarding] --> B[Hardware profile summary\nCPU, RAM, GPU/VRAM, disk, backends]
    B --> C[Choose assistant profile(s)\nGeneral Assistant / Coding Assistant]
    C --> D[Optional: enable voice input? / voice output?\nboth default OFF, independent]
    D --> E[Hardware-based recommendation\nhardware + capabilities + resources + runtime + license]
    E --> F{Selection mode}
    F -->|Automatic| G[Top candidate auto-selected\nfor profile/role]
    F -->|Browse recommended| H[Recommended candidates list/cards\nmanual pick from recommended]
    F -->|Manual HF search| I[Search/filter HF\nvalidation still applied]
    G --> J[Model card + estimates\nname, repo, license, sizes, RAM/VRAM, rating, confidence]
    H --> J
    I --> J
    J --> K{User confirms download?}
    K -->|No / change| F
    K -->|Yes| L[Preflight: disk, memory, runtime, license acceptance]
    L --> M[Download with progress, pause/cancel/resume]
    M --> N[Verify size, SHA-256, format/metadata, provenance]
    N --> O[Register identity + installation + display name\nrecord license acceptance]
    O --> P[Optional: load smoke test / benchmark\nprofile bound to installation]
    P --> Q[Ready]
```

Details:

- **Hardware summary** is shown before any model suggestion, including limits (e.g. unified
  memory, CPU-only, unavailable backend) and provenance/confidence.
- **Profiles:** the user may pick one or both; both can share one LLM.
- **Voice:** separate toggles. Turning one on adds an STT or TTS model selection step using
  the same selection workflow and resource preflight. Turning both off is a valid finish.
- **Automatic selection** picks a candidate but **never starts a download**; the user sees
  the selected model and estimates and confirms.
- **Manual search** is available from the start as "Advanced: search Hugging Face" and never
  bypasses validation (§4.3).

### 3.2 Adding or changing a model later

Models page → *Recommended for me* (per profile/role) or *Search Hugging Face* → model card
→ detail / compare → choose → confirm → preflight → download → verify → install → bind to
profile (optionally replacing the previous default). Renaming a display name is always
available and never changes identity.

### 3.3 Voice setup (independent capabilities)

- **Enable voice input only:** toggle on → choose/recommend STT model → confirm/install →
  select language (optional) → microphone permission requested when first used → raw audio
  discarded after transcription by default (`retain_audio = false`).
- **Enable voice output only:** toggle on → choose/recommend TTS model → confirm/install →
  choose voice/speaker → speed optional.
- **Enable both:** two independent model steps; STT and TTS can be changed or disabled
  without affecting each other or the LLM.
- Disabling a voice capability stops loading its model and removes its resource reservation;
  installations remain unless the user removes them.

### 3.4 Onboarding in Phase 1 (CLI)

Phase 1 exposes the same state model through the CLI: `veyra hardware`, `veyra models
recommend` (heuristic candidate list once Phase 1 recommendation v0 exists), `veyra models
estimate`, `veyra models import` (local file), `veyra models rename/remove`, and profile
commands. Interactive downloader UX and card presentation are Phase 2.

## 4. Selection modes

### 4.1 Mode A — Hardware-based recommendations

**Inputs:** target host `HardwareProfile` (CPU, RAM, GPU/VRAM or unified memory, disk,
usable backends), runtime adapter capabilities, candidate pool, task/profile weights, local
benchmark calibration records, user license policy and constraints (max download size,
quantization preference, gated repos allowed).

**Automatic recommendation and selection:**

1. Generate candidate pool for the requested role (LLM for General/Coding; STT/TTS when
   voice is enabled; embedding when memory is enabled) from the configured catalog/source.
2. Apply **hard filters** (format/architecture/runtime support, required capabilities such as
   tool calling for the profile, disk/memory feasibility, license policy, gating/token).
3. Compute `ResourceEstimate` per survivor (§7).
4. Score per task profile (§4.4) and compute rating, confidence, reasons and warnings.
5. Auto-select the highest-ranked candidate **only if** it passes the policy threshold
   (rating tier ≥ "Good match", confidence ≥ medium or measured, fit = comfortable/tight,
   license acceptable, verification metadata available). Otherwise present the ranked list
   and explain why no automatic pick was made (D-17 defines thresholds).
6. Show the selected model, its card summary and estimated resource requirements; require
   **explicit confirmation** before download. If the user declines, they can pick another
   recommended candidate or switch to manual search.

**Manual selection from recommended candidates:** the user browses the ranked candidates
(cards/list), compares, opens details, and chooses any compatible candidate. Choosing a
lower-ranked candidate is allowed; the UI shows the trade-offs (e.g. "slower, tighter fit").

### 4.2 Mode B — Manual model selection (advanced users)

Advanced users can search and select supported models from Hugging Face. The flow:

1. **Search:** query by name/keyword; filters for role/pipeline tag (`text-generation`,
   `automatic-speech-recognition`, `text-to-speech`), format (`gguf`, `safetensors`, …),
   architecture, quantization, license, size, gated/private, language, publisher/org.
   Search results are discovery only, never ranked as recommendations.
2. **Inspect:** repository metadata, files/tree, pinned revision, model card summary,
   license, provenance (publisher, base model, commit date, verified/signed commit if
   available), artifacts and sizes.
3. **Validation (mandatory, same pipeline as recommendations):** format allowlist, bounded
   metadata parse, architecture/runtime compatibility, capability check, resource estimate,
   license policy and acceptance, repository provenance checks. Unsupported models are
   clearly marked with the exact reason(s) and cannot be installed through the normal flow.
4. **Select and confirm:** if compatible, the same model card, estimate and explicit
   confirmation/preflight/verification flow applies.

**No silent bypass:** manual mode may let the user choose among *compatible* models and
override *preference* filters (e.g. accept a non-preferred license after explicit acceptance,
accept a "tight" fit warning), but it must not skip hash verification, format allowlisting,
metadata validation, license recording or the confirmation step. There is no "install
anyway" path that disables integrity or security checks; an unsupported model is a clear
error with explanation, not a hidden risk.

### 4.3 Selection state and guardrails

- `SelectionSession { id, target: TargetDeviceRef, profile_id, role, mode, candidates,
  estimates, chosen: Option<CandidateRef>, state }`.
- States: `Draft → CandidatesReady → CandidateChosen → Confirmed → Downloading → Verifying
  → Installed | Cancelled | Failed`.
- A `chosen` candidate is invalidated if its estimate is stale (hardware profile changed,
  runtime changed, disk/memory changed) or the revision metadata changed; the user must
  reconfirm.
- The downloader accepts only a confirmed `InstallPlan` with a server-side confirmation
  record; the UI cannot trigger a download by calling the download API directly without it.

### 4.4 Recommendation logic (summary)

The full scoring model and task profiles are in
[MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md) §7. For this addendum:

| Profile | Task profile weights (starting point) | Required capabilities |
|---|---|---|
| General Assistant | Chat + tool calling + multilingual + context | Streaming; tool calling strongly preferred; multilingual useful |
| Coding Assistant | Coding + reasoning + tool calling + longer context | Streaming; tool calling; larger context preferred |
| Voice input (STT) | Transcription accuracy (language coverage), latency, size, license | Language support; streaming/partial results if available |
| Voice output (TTS) | Naturalness/quality evidence, voice selection, latency, size, license | Voice/speaker options; streaming if available |

Hard filters always apply first (hardware compatibility, runtime support, disk/memory
feasibility, license policy, gating). Scoring then considers quality evidence, task
capability, performance (measured or estimated), memory headroom, context, language coverage
and freshness — **not** downloads, likes or raw parameter count. Each recommendation returns
rating tier, optional numeric score, confidence, fit class, reasons, warnings and a breakdown.

**Rating scale (proposed):**

| Tier | Meaning |
|---|---|
| **Best match** | Strong quality evidence for the task, comfortable fit, verified/known compatibility, acceptable license. |
| **Good match** | Meets thresholds with minor trade-offs (e.g. tight fit or lower confidence). |
| **Acceptable** | Works but has a clear limitation (e.g. slower, smaller context, unmeasured performance). |
| **Not recommended** | Incompatible, fails a hard filter, or clearly poor fit; shown with reasons and not auto-selected. |

Ratings are **relative to the selected profile/role and target hardware**, not absolute model
quality rankings.

## 5. Voice model dependencies

### 5.1 Component separation

```
Microphone → [STT component] → text → [Engine + LLM] → text → [TTS component] → speaker
                  │                                            │
             optional, independent                      optional, independent
```

- **STT** converts audio to text; produces transcript (and optional confidence/timestamps if
  the engine supports it). Input to the engine is text; the LLM does not need audio support.
- **LLM** handles understanding/reasoning/tool calls. A text-only LLM is sufficient for
  voice input and output.
- **TTS** converts assistant text to audio. The LLM does not need speech output support.
- Voice capabilities are **profile settings**, and STT/TTS are **installations** with
  `ModelRole::Stt` / `ModelRole::Tts`, selected and installed through the same workflow
  (discovery, estimation, preflight, download, verification, license recording, removal).
- Resource planning accounts for concurrent components: STT/TTS are small and may be loaded
  on demand or kept resident; the estimator reports a **profile resource plan** (peak RAM/VRAM
  with LLM + optional STT + optional TTS) so enabling voice does not silently overcommit the
  host.

### 5.2 Verified research snapshot (2026-12-24)

| Component | Candidate | License (verified) | Activity (2026-12-24) | Notes |
|---|---|---|---|---|
| STT | **whisper.cpp** | MIT | 56,420 stars; pushed 2026-12-11 | C/C++ Whisper inference, CPU/GPU backends, widely used |
| STT | **sherpa-onnx** | Apache-2.0 | 16,854 stars; pushed 2026-12-24 | ONNX-based ASR/TTS/diarization toolkit; also has TTS models |
| STT | **Vosk** | Apache-2.0 | 15,339 stars; pushed 2026-12-15 | Lightweight offline ASR, many languages |
| STT | OpenAI Whisper (models/tooling) | MIT (repo); model cards vary (e.g. `openai/whisper-small` declared Apache-2.0) | 115,451 stars; pushed 2026-08-31 | Reference models; runtime usually whisper.cpp/Candle/sherpa-onnx |
| STT | Candle Whisper (Rust) | Apache-2.0 OR MIT (Candle) | Candle repo active | In-process Rust option; needs integration work |
| TTS | **Kokoro** (`hexgrad/kokoro`, `hexgrad/Kokoro-82M`) | Apache-2.0 (repo and model card) | 11,006 stars; pushed 2025-08-06 | Small, popular TTS; model card declares Apache-2.0 |
| TTS | **sherpa-onnx TTS** | Apache-2.0 | Active (same repo as above) | ONNX-based, multiple voices/languages |
| TTS | **Piper** | **Caution:** `rhasspy/piper` is MIT but archived (pushed 2025-08-26); `OHF-Voice/piper1-gpl` is **GPL-3.0** (pushed 2026-12-21) | — | License changed in the active successor; GPL-3.0 is unsuitable for linking into the Apache-2.0 core — would require an isolated process and legal review |
| TTS | Coqui TTS (`idiap/coqui-ai-TTS` maintained fork) | MPL-2.0 | 2,363 stars; pushed 2026-12-23 (original `coqui-ai/TTS` stale since 2024-08-16) | File-level copyleft; heavier Python stack; less suited to embedded Rust |
| TTS | espeak-ng | GPL-3.0 | 7,139 stars; pushed 2026-12-23 | Avoid linking into core; fallback only with isolation/legal review |

Observations:

- **No single engine covers both STT and TTS cleanly in Rust.** `sherpa-onnx` covers both
  via ONNX (Apache-2.0); whisper.cpp covers STT with MIT; Kokoro is a model whose runtime
  integration is open.
- **Piper's licensing must be checked before use.** The archived MIT repository is not a
  maintained dependency; the active successor is GPL-3.0. This is a concrete example of why
  voice engines are an open decision (D-16) and why model/tooling licenses are recorded.
- **Voice input/output are independent optional capabilities**, so no voice dependency may
  become required by the core or by text-only profiles.

### 5.3 Proposed voice architecture (pending D-16)

- Introduce a **`SpeechRuntime` port** (or extend the runtime adapter model with STT/TTS
  capabilities) separate from the LLM `InferenceRuntime`; adapters are selected by
  capability/role, not hard-coded in the engine.
- Candidate adapters (to be chosen by spike): `whisper.cpp` sidecar/CLI or library for STT;
  `sherpa-onnx` for STT/TTS; Candle Whisper for in-process STT; Kokoro via ONNX/sherpa-onnx
  for TTS. Avoid GPL-licensed engines in-process.
- Audio handling: microphone capture happens in the client/native shell; audio is streamed
  to the host STT component only while voice input is active; raw audio is discarded after
  transcription by default (`retain_audio=false`); TTS audio is streamed back to the client
  for playback and not stored by default.
- The engine receives a text transcript with an optional `input_modality = voice` marker;
  TTS is triggered by the client/profile on assistant text completion or streaming chunks.

### 5.4 Voice-specific security and privacy

- Microphone permission requested only when the user enables/uses voice input; visible
  indicator while recording where the OS provides one; no background listening in Phase 2.
- Voice models are untrusted artifacts like any other model: allowlisted formats, hash
  verification, bounded metadata parsing, license recording.
- Audio and transcripts are sensitive: transcripts follow conversation storage rules; raw
  audio is not retained by default and is excluded from logs/diagnostics; any retention is
  explicit and opt-in.
- Voice capability never silently falls back to a cloud STT/TTS service.

## 6. Model-card information contract

The card is a **data contract** rendered by clients; visual implementation is out of Phase 0
scope. The same data drives cards, detail views, comparison and the accessible list view.

### 6.1 Required fields

| Field | Source / semantics | Uncertainty handling |
|---|---|---|
| **Model name** | Display label from repo/model metadata; user can rename after install (display name separate from identity) | — |
| **Repository identifier** | `repo_id` + pinned revision (short SHA shown; full SHA in details) + artifact path | Provenance badge; "pinned" indicator |
| **Intended purpose** | Role + task/profile fit (General, Coding, STT, TTS, embeddings) from pipeline tag, model card, capabilities | "Declared" vs "inferred" marker |
| **Recommendation rating** | Tier + reasons for the selected profile/hardware (§4.4) | Relative to profile/hardware; show confidence and "why" |
| **Model capabilities** | Streaming, tool calling, reasoning, vision/audio, languages, context, voice/speaker support, quantization | Supported / unsupported / unknown; unknown is shown as unknown |
| **Download size** | Exact sum of artifact sizes from pinned tree (when available) | Exact for known files; otherwise estimate with source |
| **Installed storage footprint** | Artifact sizes + metadata + staging overhead + filesystem reserve | Range (min–typical); staging shown separately |
| **Estimated RAM** | Range (min–recommended) for the target hardware and context | Range + confidence + basis (weights/KV/overhead/OS reserve) |
| **Estimated VRAM** | Range (min–recommended) for discrete GPU; "Shared/unified memory" for Apple Silicon/iGPU with shared budget | Range + confidence; never show a fake dedicated VRAM number on unified memory |
| **Context window** | Declared/max context from model metadata; recommended working context for the estimate | Show "max" vs "used for estimate" |
| **Runtime compatibility** | Compatible runtime adapters + backends (CPU/CUDA/Metal/Vulkan/…) and required runtime version | Compatible / incompatible with reason; "untested" distinct from "unsupported" |
| **Quantization format** | e.g. `GGUF Q4_K_M`, `safetensors BF16`, ONNX precision | Show format and size trade-off |
| **License information** | Declared license id/name/link, gated flag, acceptance requirement | Unknown/missing license warning; not legal advice |
| **Provenance** | Publisher/org, commit date, base model, signed commit if available, hash present (LFS OID), source (HF/local), verification status | Verified / unverified / missing hash |
| **Resource fit** | Fit class (`comfortable` / `tight` / `will_not_fit` / `unknown`) with margin | Explain what drives the class |

### 6.2 Detail view additions

- Full model card excerpt (sanitized Markdown), README link, license link, repository link.
- Artifact list with sizes and hashes; chat template presence (treated as untrusted).
- Benchmark status: "Not measured on this device", "Measured on this device" (with date,
  runtime version, context, quantization, tok/s and TTFT range), or "Measured on similar
  hardware" (with hardware fingerprint and source).
- Explainability: score breakdown, hard-filter outcomes, warnings (gated repo, non-commercial
  license, tight fit, unmeasured speed, missing license, unsupported features).
- Estimate assumptions: context length used, quantization, offload mode, OS reserve, other
  components loaded (e.g. STT/TTS), estimator version.

### 6.3 Presenting estimates and uncertainty

Rules (design proposals):

1. **Ranges, not false precision.** Show memory as ranges (e.g. "≈ 5.1–6.4 GiB RAM",
   "≈ 4.2–5.0 GiB VRAM") rounded to meaningful units (0.1 GiB/GB), not exact byte counts.
2. **Label the source.** Every value carries one of: `Measured on this device`,
   `Measured on similar hardware`, `Estimated`, or `Unknown`. Measured values show date,
   runtime, quantization and context; estimates show the estimator version.
3. **Confidence is explicit.** `High` / `Medium` / `Low` / `Unknown` with a short reason
   (e.g. "High: exact artifact size and known GPU", "Low: VRAM reported by driver is
   rounded; no benchmark for this GPU class").
4. **Required vs recommended.** Show minimum and recommended memory separately; "tight fit"
   means it may run but with little headroom.
5. **Explain the levers.** Context length, quantization, GPU offload and concurrent voice
   components change memory/speed; let users adjust context/quantization in the detail view
   and see the estimate update (Phase 2+).
6. **Never fabricate performance.** Expected performance is shown only as a range with a
   source; if unmeasured, say "Not yet benchmarked — estimate based on model class and
   hardware" rather than inventing tok/s.
7. **Uncertainty language.** Use "estimated", "may", "depending on" for projections;
   "will not fit" only when the minimum estimate exceeds budget with margin; otherwise
   "may not fit".
8. **Comparison view** shows the same fields side by side and highlights where values are
   estimates vs measured; it must not imply a single winner without task context.

### 6.4 Interaction and accessibility requirements (future UI)

- **Desktop:** arrow-key navigation between cards, keyboard focus visible, Enter opens
  detail, Space selects; mouse/trackpad equivalent.
- **Mobile:** swipeable model cards are an enhancement; every action is also available via
  buttons/list; WCAG 2.2 **SC 2.5.7 Dragging Movements** (AA) requires a single-pointer
  alternative to swiping — the accessible list view and explicit buttons provide it.
- **Accessible list-view alternative:** a semantic table/list with all card fields (sortable
  and filterable), usable by screen readers and keyboard-only users; it is a first-class
  view, not a hidden fallback.
- **Model detail view:** focus-managed, dismissible, text alternatives for icons/ratings
  (rating exposed as text, not color/icon only), headings and landmarks.
- **Model comparison:** select 2–4 candidates; table with row/column headers; responsive
  reflow (SC 1.4.10); no horizontal-only scrolling requirement.
- **Status and progress:** download progress, verification, install success/failure are
  announced as status messages (WCAG 4.1.3) with progress bar semantics; cancel/pause
  controls keyboard-accessible.
- **Confirmation:** explicit review/confirm step (WCAG 3.3.4) showing model, license, size
  and estimates before download; destructive removal asks for confirmation.
- **Motion/animation:** honor reduced-motion; no essential information conveyed by animation
  (WCAG 2.2.2/2.3.3).
- **Text:** readable labels, no jargon without explanation; explainer link "How we estimate".
- Target: WCAG 2.2 AA for all onboarding/selection surfaces (Phase 2+).

## 7. Resource estimation

### 7.1 What is estimated

```rust
pub struct ResourceEstimate {
    pub estimator_version: String,
    pub model_identity: ModelIdentity,
    pub target: TargetDeviceRef,               // host now; device-specific later
    pub download: SizeValue,                   // exact when artifact list is known
    pub installed_disk: SizeRange,             // includes staging + filesystem reserve
    pub ram: MemoryRange,                      // min..recommended, for CPU/offload
    pub vram: MemoryRange,                     // min..recommended; unified_memory flag
    pub unified_memory: bool,
    pub performance: PerformanceEstimate,      // TTFT + decode tok/s ranges + source
    pub fit: FitClass,
    pub confidence: Confidence,                // per field in details
    pub assumptions: Vec<EstimateAssumption>,  // context, quant, offload, OS reserve, concurrent components
    pub warnings: Vec<EstimateWarning>,
    pub computed_at: Timestamp,
}
```

Every numeric field is `Option`/range with a `source` and `confidence`; missing data is
`unknown`, never guessed silently.

### 7.2 Download requirements

- **Exact** when the pinned revision tree lists artifact sizes (HF tree endpoint gives
  `size` for each file, verified 2026-12-24): sum of required artifacts (weights + tokenizer/
  config files + optional multimodal projector + chat template files if separate).
- Include **staging overhead** during download: resumable downloads use a staging area on the
  same filesystem; if hashing while streaming, no second copy is needed; otherwise account
  for temp + final. Show staging separately so users understand peak disk usage.
- Check **free disk space** before download: `download + staging + reserve` (reserve default
  max(2 GiB, 10% of volume), configurable). If the volume is too small, show the blocker and
  suggest another storage location or a smaller quantization.

### 7.3 Installed disk requirements

- **Artifact size** (exact once known) + small metadata/DB records + optional benchmark data.
- Add a filesystem block/rounding allowance as a small range (e.g. +0–5%) rather than a
  single exact number.
- Installed footprint is shown per installation and aggregated per host; removing an
  installation shows reclaimable space (only if no other installation references the artifact).
- Models are content-addressed in the model store; duplicate artifacts are stored once.

### 7.4 Inference RAM requirements

Inputs: weights (file size or parameter count × bytes/parameter), KV cache formula
(2 × layers × kv_heads × head_dim × context × kv bytes), runtime/compute overhead
(heuristic until calibrated), OS/desktop reserve, and other concurrent components.

- **CPU-resident / partial offload:** RAM range = weights not on GPU + KV cache (for CPU
  layers/context) + runtime overhead + OS reserve.
- **Unified memory (Apple Silicon, iGPU, mobile):** one shared budget = total RAM − OS
  reserve − configured headroom (default 15–20%); report RAM and "shared memory" rather than
  a fake VRAM figure.
- **Concurrent components:** profile resource plan sums LLM + optional STT + optional TTS
  (if loaded concurrently) + OS reserve. STT/TTS may be load-on-demand; the plan shows both
  "LLM only" and "with voice" totals.
- **Range:** min (weights + KV + minimal overhead) to recommended (with headroom and
  recommended context); fit class derived from the recommended value vs budget.

### 7.5 GPU VRAM requirements

- Discrete GPU: VRAM range = GPU-resident weights + KV cache on GPU + compute buffers +
  driver/runtime overhead; fit vs dedicated VRAM budget with headroom.
- Partial offload: show layers/offload estimate if supported by the runtime; mark
  performance as estimate; VRAM range covers only GPU-resident part, RAM range covers the rest.
- **No usable GPU backend** (runtime lacks CUDA/Metal/Vulkan, driver missing): VRAM = 0 and
  CPU/RAM path is shown with a warning.
- **Unified memory:** show "Shared with system RAM" and the shared budget, never a separate
  VRAM number.
- Multi-GPU: Phase 2+; initially choose one GPU (user-selectable) and mark multi-GPU as
  unsupported/unknown.

### 7.6 Expected performance

- **Source hierarchy:** (1) benchmark record for the exact hardware fingerprint + runtime
  version/build + model identity + quantization + context (`measured_this_device`);
  (2) calibrated class estimate from measured records on similar hardware
  (`measured_similar_hardware`); (3) heuristic class estimate from model size, quantization
  and backend (`estimated_class`); (4) `unknown`.
- Output: TTFT range and decode tokens/second range, not a single number; include the
  conditions (prompt length, output length, context, batch = 1) and the source.
- When no measurement exists, the UI says "Not yet benchmarked on this device" and offers
  "Benchmark after install" (Phase 2). No fabricated tok/s.
- Confidence: high for exact measured; medium for similar hardware; low for heuristic;
  unknown when the model/runtime combination is untested.
- Benchmarks from Phase 2 (`BenchmarkService`) feed a local calibration store keyed by
  hardware fingerprint, runtime build, model identity, quantization and context.

### 7.7 Confidence levels

| Level | Meaning |
|---|---|
| **High** | Exact inputs (artifact sizes, known hardware, measured benchmark on this device/runtime/model) and formula validated. |
| **Medium** | Exact sizes and known hardware, but overhead/throughput estimated from similar hardware or calibrated heuristics. |
| **Low** | Missing or unreliable inputs (unknown GPU VRAM, unified memory accounting, no benchmark, inferred architecture metadata). |
| **Unknown** | Insufficient metadata; shown as unknown with a reason and a recommendation to verify. |

### 7.8 What is explicitly not claimed

- No exact memory requirement is promised before measurement; values are estimates with
  ranges and assumptions.
- No benchmark result is invented or imported from unrelated hardware.
- Runtime load can still fail (OOM, unsupported kernel, driver issue); the install flow
  handles that as a typed error and suggests a smaller quantization or lower context.

## 8. Installation and verification workflow

### 8.1 Preflight

Before any download/import starts, the host computes `InstallPreflight`:

| Check | Blocking? | Notes |
|---|---|---|
| Disk free space ≥ download + staging + reserve | Yes | Offer alternate storage location / smaller quantization |
| Memory/VRAM estimate vs current budget | Warning (or block if "will not fit") | Re-checked at load time |
| Runtime adapter available and compatible | Yes | Explain which backend/build is missing |
| Format/architecture allowlist and metadata parse | Yes | Unsupported models blocked with reason |
| Revision pinned and artifact hash available | Yes for download | If no hash in metadata, compute and record, require pinned commit |
| License declared / accepted / policy | Yes if policy requires | Gated repos need a token and acceptance |
| Network reachable / source available | Yes for download | Local import path alternative |
| Host identity/keys and storage ready | Yes | |

### 8.2 Explicit user confirmation

- The confirmation screen/dialog shows: model name + repo id + pinned revision, license
  (with link) and acceptance checkbox if needed, download size, installed footprint,
  estimated RAM/VRAM range + fit class + confidence, expected performance source, runtime
  compatibility, and what will change (profile binding, display name default).
- Auto-selection does not skip confirmation.
- The confirmation produces an `InstallPlan` (artifacts, revision, destination, display
  name, license acceptance record, estimate snapshot) that the downloader requires.

### 8.3 Download progress, cancellation and recovery

- `DownloadJob` states: `Queued → Downloading → Paused → Verifying → Completed | Cancelled
  | Failed`.
- Progress events: artifact, bytes downloaded/total, percent, speed, optional ETA
  (labelled estimate), current file; emitted over the protocol event stream so clients
  (desktop/mobile/CLI) can show progress.
- **Resume:** HTTP Range requests where supported; verify ETag/LFS OID/size before resuming;
  partial files stored as `*.part` in a staging directory on the same filesystem; resume
  after app restart; if server does not support ranges, restart the artifact cleanly.
- **Cancel:** stops network activity promptly; user chooses delete partial or keep for
  resume (default keep until expiry, configurable TTL, cleaned on startup/housekeeping).
- **Recovery:** retry only transient failures (timeouts, 5xx, interrupted connection) with
  backoff + jitter; hash mismatch is never auto-retried silently (re-download once, then
  fail with `integrity_mismatch`); resumable job records persisted in SQLite.
- No download starts without confirmation; no background auto-download of models.

### 8.4 Integrity verification and safe formats

1. **Format allowlist:** GGUF (LLM), safetensors (where a runtime adapter supports it),
   ONNX (STT/TTS/embeddings where supported), plus tokenizer/config JSON and model card.
   **Pickle/PyTorch `.bin`/`.pt`/`.pkl` rejected by default** (arbitrary code execution risk;
   see MODEL_INTELLIGENCE_RESEARCH §3).
2. **Revision identification:** resolve a 40-char commit SHA; record `repo_id`, `revision`,
   `artifact_path`, `artifact_sha256`, `size_bytes` in `ModelIdentity`. Never download from
   `main` without pinning the resolved commit.
3. **Hash verification:** compare computed SHA-256 with the LFS OID from the pinned tree;
   verify exact size. If the source provides no hash, compute and record the hash of the
   pinned revision artifact and show "hash computed locally; publisher hash unavailable".
4. **Bounded metadata parsing:** GGUF/safetensors/ONNX headers parsed with size/offset
   limits, no unsafe code in Veyra parsers, fuzzed; malformed metadata rejected.
5. **No repository code execution:** never run repository Python code, `trust_remote_code`,
   setup scripts, tokenizer code, or downloaded executables; only data files are loaded.
   Chat templates are treated as untrusted data (vetted templates preferred; never allow
   template-driven tool execution).
6. **Provenance:** record publisher/org, commit date, base model, whether commit is signed
   (if the API exposes it), source (HF/local), and license metadata; show warnings for
   missing/conflicting license.
7. **License recording:** store `license_id`, `name`, `link`, `gated`, `accepted_at`,
   `accepted_by_device`, `revision`; license acceptance is per model/revision and surfaced in
   exports. Unknown licenses are flagged.
8. **Runtime smoke test (optional):** after registration, a lightweight load/capability
   probe (or user-triggered benchmark) can confirm the runtime accepts the model; failures
   are recorded and surfaced, not hidden.

### 8.5 Storage management and model removal

- **Model store layout:** content-addressed artifacts under the host data directory
  (`models/sha256/<prefix>/<sha256>` or `<role>/<sha256>/<filename>`), with a staging area
  and metadata in SQLite. Display names never affect storage paths.
- **Deduplication:** multiple installations may reference one artifact (e.g. same file bound
  to two profiles); the file is stored once.
- **Quota/space view:** per-installation and total footprint, reclaimable space, staging
  usage, free disk; warn before low disk.
- **Removal:** remove installation (default keeps file if another installation references it;
  offers "also delete model file" only when unreferenced); cancel/cleanup any download job
  for it; audit event; update profiles bound to it to a blocking state (or ask user to pick
  replacement) rather than silently switching models.
- **Import of local files:** same preflight/verification/identity/registration flow; user
  supplies path (or upload reference); hash computed; license recorded (user may supply
  license if metadata missing, marked as user-provided).

## 9. Security requirements

1. **Untrusted repository data:** metadata, model cards, README, chat templates, tokenizer
   configs and model files are untrusted; bounded parsing, sanitized rendering, no code
   execution.
2. **Supply-chain:** pinned revisions + SHA-256 verification + format allowlist; reject
   pickle; verify runtime binaries (D-04); record provenance; optional signed-commit display.
3. **No silent bypass:** manual mode cannot disable compatibility/security validation;
   overrides are limited to user preferences with explicit warnings and are recorded.
4. **Explicit confirmation:** no download without a confirmed `InstallPlan`; auto-selection
   never auto-downloads.
5. **License & gating:** show license; require acceptance for gated/non-permissive models;
   HF token only sent to `huggingface.co`, stored in SecretStore, never logged.
6. **Resource exhaustion:** size limits, disk reserve, streaming hash, bounded concurrent
   downloads, memory reservation before load, queueing.
7. **Voice privacy:** microphone permission only when used; visible recording indicator where
   available; raw audio discarded by default; no background listening; no cloud fallback.
8. **Prompt injection:** model output, model cards, memory and tool outputs untrusted; tools
   permission-gated (ADR-0007); downloaded models never execute code on install.
9. **Auditability:** record selection/confirmation/download/verification/install/removal
   events with actor (device/local admin), timestamps and hashes, without secrets/content.
10. **Storage safety:** staging and model paths canonicalized and contained; no symlink
    escape; atomic registration after verification.

## 10. Error handling

Stable error codes (additive; mapped to `veyra-protocol` errors):

| Code | When | Recovery |
|---|---|---|
| `no_compatible_candidates` | No candidate passes hard filters | Show which constraints failed; suggest smaller quant/lower context/manual search |
| `recommendation_unavailable` | Hardware profile or runtime probe missing | Offer retry probe, manual search, or local import |
| `unsupported_format` | Pickle/unknown format | Explain why; suggest GGUF/safetensors alternative |
| `unsupported_architecture` | Runtime lacks model architecture support | Suggest compatible model or runtime |
| `runtime_incompatible` | No usable runtime/backend | Explain backend missing (e.g. CUDA build absent) |
| `license_not_accepted` | Gated/non-permissive license not accepted | Show license and acceptance step |
| `license_policy_blocked` | User policy disallows license | Allow policy change explicitly; no silent override |
| `gated_repo_requires_token` | Gated repo without HF token | Guide token setup in SecretStore; token never logged |
| `revision_not_found` | Pinned revision missing | Re-inspect repository; choose current revision |
| `metadata_invalid` | Malformed/bounded parse failure | Reject artifact; suggest another repo/quant |
| `insufficient_disk` | Disk below download + staging + reserve | Suggest smaller quant / another location / cleanup |
| `insufficient_memory` | Estimate says will not fit | Suggest smaller quant/lower context/close apps; allow manual override only as explicit warning where safe |
| `network_unavailable` | Source unreachable | Retry, check proxy/network, or local import |
| `download_cancelled` | User cancelled | Partial kept for resume or deleted per choice |
| `download_failed_retryable` | Transient network/server error | Retry with backoff; resume |
| `resume_not_supported` | Server/artifact cannot resume | Restart artifact from zero with user notice |
| `integrity_mismatch` | SHA-256/size mismatch | Do not register; re-download once; report failure with hashes |
| `runtime_load_failed` | Model fails to load after install | Keep installation marked failed; suggest smaller quant/context; record diagnostics |
| `voice_model_missing` | Profile voice enabled without valid STT/TTS installation | Block voice capability with link to select/install model; text still works |
| `selection_stale` | Estimate/hardware/revision changed after choosing | Recompute and ask user to confirm again |
| `storage_path_invalid` | Unsafe/outside path for model store/import | Reject; require contained path |

Error presentation: plain-language message, specific next action, no secrets, no silent
fallback; errors are shown in the originating client and logged redacted.

## 11. Architecture: separated responsibilities and interfaces

Responsibilities are **logically separate** (they may live in the same crate, `veyra-models`,
where cohesion is high, but they do not call each other's internals and are independently
testable):

| Responsibility | Component / port | Inputs | Outputs | Depends on |
|---|---|---|---|---|
| **Model discovery** | `ModelSource` (e.g. `HuggingFaceSource`, `LocalFileSource`) | query, filters, repo id, revision | `ModelRepoInfo`, artifact list, metadata | network/filesystem (read-only) |
| **Hardware profiling** | `HardwareProbe` (`veyra-hardware`) | OS probes, runtime probes | `HardwareProfile` + provenance | OS/runtime probes |
| **Resource estimation** | `ResourceEstimator` (pure) | `ModelCandidate`/artifact metadata, `HardwareProfile`, `RuntimeCapabilities`, `CalibrationStore`, policy | `ResourceEstimate`, `FitClass`, profile `ResourcePlan` | hardware profile, calibration, metadata |
| **Recommendation** | `RecommendationEngine` (pure policy + data) | profile/task, `HardwareProfile`, candidates, estimates, benchmark/calibration records, license policy | `RecommendationSet` (ranked, explained) | estimator, discovery data, calibration |
| **Selection** | `SelectionService` (state machine) | target device, profile/role, mode, user actions | `SelectionSession`, confirmed `InstallPlan` | recommendation, discovery, estimator |
| **Downloading** | `DownloadManager` | confirmed `InstallPlan`, source client | `DownloadJob` progress/events, staged files | network, storage, source |
| **Verification** | `VerificationService` | staged artifact, expected identity/provenance | `VerifiedArtifact` or typed error | hashing, format parsers, source metadata |
| **Model management** | `ModelManager` / registry (`veyra-models` + `veyra-storage`) | verified artifact, display name, profile bindings | `ModelIdentity`, `Installation`, events | storage, verification |
| **Inference runtime** | `InferenceRuntime` + `RuntimeManager` (`veyra-inference`) | installation/model handle, requests | capability descriptors, stream events, benchmark metrics | model store, sidecar/external runtime |
| **Benchmarking** (Phase 2) | `BenchmarkService` | installation, runtime, hardware profile | `BenchmarkRecord` → `CalibrationStore` | runtime manager, storage |

Interface rules:

- **Discovery never ranks.** It returns normalized metadata + artifacts + provenance.
- **Hardware profiling never decides models.** It returns facts + provenance.
- **Estimator is deterministic and side-effect free** given inputs + `estimator_version`;
  it never downloads or loads models.
- **Recommender is deterministic and explainable** given inputs + policy version; it never
  downloads or installs. It takes a `target: TargetDeviceRef` (host now; other registered
  devices later) rather than reading "this machine" implicitly.
- **Selection owns user intent and confirmation**, and is the only producer of an
  `InstallPlan`.
- **Downloader only executes a confirmed plan**, never chooses models.
- **Verification is mandatory** before `ModelManager` registers anything; no registration
  path bypasses it.
- **Model management owns identity/installation/license/profile bindings**, not downloads or
  runtime.
- **Runtime owns execution and capability probing**, not selection or storage policy.

### 11.1 Target-device scoping (future distributed)

- Every recommendation/estimate/selection request carries `TargetDeviceRef { device_id,
  hardware_profile_id, hardware_fingerprint }`.
- Phase 1–2 target is always the centralized host (`device_id = host_id`), computed locally.
- Future distributed/hybrid: a client or host may request recommendations for another
  registered device by passing that device's hardware profile; the same pure
  `ResourceEstimator`/`RecommendationEngine` run against the target profile; the protocol
  carries the target reference; model placement/installation on that device is a future
  concern. No engine or UI rewrite is required.

### 11.2 Where the code lives (Phase 1–2 plan)

- `veyra-hardware`: `HardwareProfile` probes + backend usability.
- `veyra-inference`: `InferenceRuntime`, runtime manager, capability probing; later
  `SpeechRuntime` adapters (D-16).
- `veyra-models`: model source clients, metadata normalization, `ResourceEstimator`,
  `RecommendationEngine`, `SelectionService`, `DownloadManager`, `VerificationService`,
  `ModelManager` registry logic, benchmark harness/calibration store (Phase 2).
- `veyra-storage`: identities, installations, profile bindings, download jobs, license
  acceptances, benchmark/calibration records, onboarding state.
- `veyra-host`: orchestrates these behind the API; `veyra-protocol`: selection/estimate/
  download DTOs and events.

## 12. Data model additions (summary)

Extends [STORAGE_DESIGN.md](STORAGE_DESIGN.md):

- `model_identity.role` (`llm`, `stt`, `tts`, `embedding`, `vision_projector`) included in
  the canonical identity tuple.
- `installation`: add `role` (denormalized from identity for queries), `profile_bindings`
  via profiles (not on installation), `verification_state`, `source_license_accepted_at`.
- `assistant_profile`: add `kind`, `bindings_json` (llm/embedding), `voice_input_json`,
  `voice_output_json`.
- `license_acceptance`: `id`, `identity_id`, `revision`, `license_id`, `accepted_at`,
  `accepted_by_device_id`, `accepted_via` (`onboarding`, `manual`, `import`).
- `download_job`: `id`, `install_plan_json`, `state`, `artifacts_json`, `bytes_total`,
  `bytes_done`, `staging_rel_path`, `created_at`, `updated_at`, `error_code`.
- `selection_session` / onboarding state: `id`, `profile_id`, `role`, `mode`, `target_json`,
  `chosen_json`, `state`, `created_at`, `updated_at` (can be ephemeral + persisted for
  resume).
- `benchmark_result` / calibration: keyed by hardware fingerprint + runtime build + model
  identity + quantization + context (Phase 2).
- `resource_estimate_snapshot` (optional): stored with an `InstallPlan`/installation for
  auditability of what the user was shown at confirmation time (estimator version, values,
  assumptions).

## 13. Future extensibility

| Future capability | How this design accommodates it | Not built now |
|---|---|---|
| Distributed / hybrid inference | `TargetDeviceRef` in estimates/recommendations/selection; host/device IDs; pure estimator/recommender; runtime port can be remote | Device registry UI for remote recommendations, placement scheduler |
| More assistant profiles | `AssistantProfile.kind = Custom`, profile CRUD, per-role bindings | Profile templates/marketplace |
| More model roles | `ModelRole` enum + capability descriptors + role-specific scoring profiles (e.g. `speech` end-to-end, `reranker`, `vision_projector`) | New roles/adapters |
| More model sources / curated catalog | `ModelSource` trait; provenance fields; catalog is just another source with curation metadata | Marketplace, curated seed catalog (D-20) |
| More runtimes (STT/TTS/LLM) | Runtime capability negotiation; `SpeechRuntime`/`InferenceRuntime` adapters; engine depends on text/events only | mistral.rs/Candle/whisper.cpp/sherpa-onnx adapters |
| Mobile swipeable cards | Card data contract is presentation-agnostic; accessible list view + keyboard/arrow navigation defined | UI implementation (Phase 2/3) |
| Model comparison | Same `ModelCardData` + `ResourceEstimate` schema for N candidates | Comparison UI |
| Marketplace/discovery extensions | Discovery and recommendation remain separate; sources pluggable | Marketplace UX/curation |
| Optional Pro | Selection/estimation/recommendation APIs are core and free; Pro can build on public APIs | Billing/licensing |

## 14. Phasing

| Phase | Scope from this addendum |
|---|---|
| **Phase 0 (done)** | This design, research, contracts, ADRs (proposed), open decisions; no code/UI |
| **Phase 1** | Domain `ModelRole` + profile schema (General/Coding; voice slots default off/disabled); `ResourceEstimator` v0 (download/disk/RAM/VRAM/performance ranges + confidence, GGUF LLM first); `SelectionService` state machine + `InstallPlan`; import preflight/verification/license recording; CLI surfaces for hardware/estimate/import/profile; no downloader, no card UI, no voice pipeline |
| **Phase 2** | Recommendation engine v1 (hardware-based automatic + manual candidates, explainable ratings); manual HF search/filter with mandatory validation; model-card data + desktop onboarding/selection UI (cards, detail, compare, accessible list, arrow/keyboard navigation); verified resumable downloader with preflight/confirmation/cancel/recovery; storage management/removal; benchmark harness feeding calibration; optional STT/TTS model selection + independent voice toggles (voice runtime pipeline per D-16) |
| **Phase 3** | Mobile clients: swipeable cards + accessible list alternative, onboarding/selection, download progress/resume, voice input/output where permitted (microphone permissions, local network); mobile voice components via host |
| **Phase 4** | Quick Invoke invocation methods; voice activation (wake word optional) uses the voice input capability already configured |
| **Phase 5** | Companions can use existing voice output/settings and permissioned productivity tools; no engine changes |
| **Phase 6+** | Device-specific recommendations for distributed hosts/workers using `TargetDeviceRef`; additional roles/sources/runtimes |

## 15. Open decisions (proposals, not accepted architecture)

| ID | Question | Options | Owner | Needed by |
|---|---|---|---|---|
| **D-16** | Voice engine selection and phase | STT: whisper.cpp (MIT) vs sherpa-onnx (Apache-2.0) vs Candle Whisper vs Vosk; TTS: Kokoro (Apache-2.0) vs sherpa-onnx vs Coqui MPL-2.0; avoid GPL Piper1/espeak-ng in-process; runtime adapter vs sidecar; Phase 2 vs 3 | Architect + owner | Phase 2 voice work |
| **D-17** | Automatic selection policy | Rating/confidence thresholds for auto-pick; one LLM for both profiles vs separate coding model; fallback behavior when no candidate qualifies; whether automatic selection is per role | Owner + architect | Phase 2 onboarding |
| **D-18** | Estimator calibration and uncertainty thresholds | When to label comfortable/tight/will_not_fit; headroom defaults; how many measured records before "measured similar hardware"; estimator versioning | Architect | Phase 2 |
| **D-19** | Voice runtime packaging and audio retention | In-process vs sidecar STT/TTS; streaming protocol; default discard of raw audio (proposed); retention opt-in policy; microphone indicator | Architect + owner | Phase 2/3 |
| **D-20** | Candidate pool / catalog | Pure live Hugging Face search vs curated seed catalog vs both; provenance/verification badges; minimum quality evidence for "Best match" | Owner + architect | Phase 2 |

Related existing decisions: D-04 (runtime binaries), D-05 (llama.cpp sidecar), D-08 (desktop
UI), D-09 (memory/embedding models), D-10 (benchmark sources), D-14 (mobile targets).

## 16. Research notes and sources (accessed 2026-12-24)

Verified on 2026-12-24:

- GitHub REST API metadata for whisper.cpp (MIT, 56,420 stars, pushed 2026-12-11),
  openai/whisper (MIT, 115,451 stars, pushed 2026-08-31), sherpa-onnx (Apache-2.0, 16,854
  stars, pushed 2026-12-24), vosk-api (Apache-2.0, 15,339 stars, pushed 2026-12-15),
  rhasspy/piper (MIT, archived, pushed 2025-08-26), OHF-Voice/piper1-gpl (GPL-3.0, 6,737
  stars, pushed 2026-12-21), hexgrad/kokoro (Apache-2.0, 11,006 stars, pushed 2025-08-06),
  coqui-ai/TTS (MPL-2.0, stale since 2024-08-16), idiap/coqui-ai-TTS (MPL-2.0, pushed
  2026-12-23), espeak-ng (GPL-3.0, pushed 2026-12-23).
- Hugging Face API: `pipeline_tag=automatic-speech-recognition` and `text-to-speech` filters;
  `filter=gguf&search=…`; `hexgrad/Kokoro-82M` (license apache-2.0, text-to-speech);
  `openai/whisper-small` (card license apache-2.0, automatic-speech-recognition).
- Hugging Face Hub tree endpoint sizes/LFS OIDs (see MODEL_INTELLIGENCE_RESEARCH §2).
- WCAG 2.2 Quick Reference (W3C, updated 2025-09-22): SC 2.5.7 Dragging Movements,
  4.1.3 Status Messages, 3.3.4 Error Prevention, 1.4.10 Reflow, 2.1.1 Keyboard, 2.4.7
  Focus Visible, 1.4.1 Use of Color, 2.2.2 Pause, Stop, Hide.

Sources:

- whisper.cpp: https://github.com/ggml-org/whisper.cpp
- OpenAI Whisper: https://github.com/openai/whisper
- sherpa-onnx: https://github.com/k2-fsa/sherpa-onnx
- Vosk: https://github.com/alphacep/vosk-api
- Piper (archived MIT): https://github.com/rhasspy/piper
- piper1-gpl (GPL-3.0): https://github.com/OHF-Voice/piper1-gpl
- Kokoro: https://github.com/hexgrad/kokoro and https://huggingface.co/hexgrad/Kokoro-82M
- Coqui TTS / maintained fork: https://github.com/coqui-ai/TTS , https://github.com/idiap/coqui-ai-TTS
- espeak-ng: https://github.com/espeak-ng/espeak-ng
- Hugging Face Hub API: https://huggingface.co/docs/huggingface_hub/en/package_reference/hf_api
- Hugging Face pickle/malware scanning: https://huggingface.co/docs/hub/en/security-pickle , https://huggingface.co/docs/hub/en/security-malware
- WCAG 2.2 Quick Reference: https://www.w3.org/WAI/WCAG22/quickref/
- Existing Veyra research: [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md), [HARDWARE_PROFILING_RESEARCH.md](HARDWARE_PROFILING_RESEARCH.md), [INFERENCE_RUNTIME_RESEARCH.md](INFERENCE_RUNTIME_RESEARCH.md), [LICENSING_RESEARCH.md](LICENSING_RESEARCH.md), [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md)
