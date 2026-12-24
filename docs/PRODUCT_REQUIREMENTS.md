# Veyra — Product Requirements

- **Status:** Phase 0 baseline; **Proposed** for owner sign-off
- **Research / authoring date:** 2026-12-24
- **Related:** [PROJECT_BRIEF.md](PROJECT_BRIEF.md), [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [NON_GOALS.md](NON_GOALS.md), [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](ARCHITECTURE.md)

Requirement IDs are stable. `MUST` = required for the initial product; `SHOULD` = expected
unless a recorded decision defers it; `MAY` = optional/future. Phase labels refer to
[ROADMAP.md](ROADMAP.md). Nothing in this document is implemented yet.

## 1. Functional requirements

### 1.1 Assistant core and conversation

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-CORE-01 | The host MUST support multi-turn conversations with a selected installed model and an assistant profile, streaming text incrementally to the client. | MUST | 1 |
| FR-CORE-02 | A user MUST be able to cancel an in-flight turn; partial output MUST be preserved and clearly marked as cancelled. | MUST | 1 |
| FR-CORE-03 | Conversations MUST persist across host restarts and client reconnects. | MUST | 1 |
| FR-CORE-04 | The assistant MUST expose reasoning/thinking content separately from final text when the model/runtime provides it, and allow hiding it in clients. | SHOULD | 1–2 |
| FR-CORE-05 | The assistant MUST support assistant profiles (system instructions, default model bindings per task profile, tool policy) independent of model identities and display names. | MUST | 1 |
| FR-CORE-06 | The assistant MUST support an explicit tool-calling loop with a bounded number of iterations per turn and deterministic termination conditions. | MUST | 1 |
| FR-CORE-07 | Essential conversation functionality MUST work without any Veyra cloud account or service. | MUST | 1 |
| FR-CORE-08 | When no installed model can serve a request, the assistant MUST explain why and offer hardware-aware recommendations rather than failing silently. | MUST | 1–2 |

### 1.2 Model management and display names

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-MODEL-01 | The host MUST maintain an immutable **model identity** for every installed model: source, repository ID, pinned revision, artifact path, SHA-256, format, **role** and architecture (see ADR-0005 Amendment 1). | MUST | 1 |
| FR-MODEL-02 | Users MUST be able to assign a custom **display name** to each installation; renaming MUST NOT change identity, deduplication, storage paths or protocol addressing. | MUST | 1 |
| FR-MODEL-03 | Multiple installations of the same model identity (e.g. different quantizations) MUST be distinguishable and independently nameable. | MUST | 1 |
| FR-MODEL-04 | Users MUST be able to import an already-downloaded local model file (with verification) and remove an installation without deleting the model file unless explicitly requested. | MUST | 1 |
| FR-MODEL-05 | The host MUST support model discovery from Hugging Face through a replaceable model-source interface and show license, format, architecture, context length, size and compatibility. | MUST | 1–2 |
| FR-MODEL-06 | The host MUST reject unsupported or unsafe artifact formats (e.g. Python pickle weights) by default and MUST verify artifact hashes for downloaded/imported models. | MUST | 1 |
| FR-MODEL-07 | Users MUST be able to select a model explicitly for a conversation, overriding the recommendation. | MUST | 1 |
| FR-MODEL-08 | The system SHOULD support per-task model recommendations (chat, tool calling, reasoning, coding, multilingual, summarization, embeddings, and optional STT/TTS roles as defined in MODEL_SELECTION_AND_ONBOARDING §4.4). | SHOULD | 2 |
| FR-MODEL-09 | Phase 1 MAY require local GGUF import; a verified model downloader MUST be provided by Phase 2 (FR-INST-01/02). | MAY (Phase 1) / MUST (Phase 2) | 1–2 |

### 1.3 Hardware intelligence

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-HW-01 | The host MUST produce a versioned hardware profile covering CPU architecture/features, physical/available RAM, GPUs, dedicated vs unified memory, storage capacity, OS and available acceleration backends, with the source and confidence of each field. | MUST | 1 |
| FR-HW-02 | Hardware detection MUST distinguish *hardware present* from *acceleration backend usable by the configured runtime*. | MUST | 1 |
| FR-HW-03 | The host MUST estimate model memory requirements (weights + KV cache + runtime overhead) and classify each candidate as comfortable / tight / will not fit, clearly marking estimates vs measured values. | MUST | 1–2 |
| FR-HW-04 | NPU presence SHOULD be detected where the OS exposes it, but NPU inference MUST NOT be promised unless a runtime adapter explicitly supports it. | SHOULD | 2+ |
| FR-HW-05 | The host MUST be able to run a local benchmark against an installed model and record the hardware profile, runtime version and model identity with the result. | SHOULD | 2 |

### 1.4 Hugging Face model intelligence and recommendation

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-REC-01 | Recommendations MUST consider hardware compatibility, model quality evidence, reasoning, tool calling, language support, context window, memory requirements, measured/estimated performance, license compatibility and quantization availability. | MUST | 2 |
| FR-REC-02 | Recommendations MUST NOT rank solely by popularity, download counts or parameter count. | MUST | 2 |
| FR-REC-03 | Each recommendation MUST include a human-readable explanation, score breakdown, confidence and warnings (e.g. non-commercial license, gated repository, estimated speed). | MUST | 2 |
| FR-REC-04 | Recommendations MUST use measured local benchmark results when available for the same hardware/runtime/model/quantization/context and MUST label them as measured; unbenchmarked recommendations MUST be labelled as estimates and may be validated after install. | MUST | 2 |
| FR-REC-05 | Model cards and repository metadata MUST be treated as untrusted data (bounded parsing, no execution, sanitized rendering). | MUST | 1 |

### 1.5 Memory

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-MEM-01 | Users MUST be able to view, edit and delete stored long-term memory items; memory MUST be off or explicit-save by default. | MUST | 1 (explicit facts, if D-09 confirms) / 2 (full) |
| FR-MEM-02 | Every memory item MUST record provenance (conversation/turn or manual entry), timestamps and scope; retrieved memory MUST be injected as untrusted context, not instructions. | MUST | 1–2 |
| FR-MEM-03 | Memory retrieval MUST work without a cloud service, using local embeddings and/or keyword search. | MUST | 1 (keyword facts) / 2 (embeddings) |
| FR-MEM-04 | Deleting a conversation MUST NOT silently keep derived memory; deletion must state what is removed and offer removal of derived memory. | MUST | 2 |

### 1.6 Tools, task orchestration and permissions

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-TOOL-01 | Tools MUST be registered explicitly with a schema, required permissions and risk classification; there is no dynamic loading of untrusted tool code in the core. | MUST | 1 |
| FR-TOOL-02 | The assistant MUST NOT receive unrestricted system access. Every sensitive tool call MUST be authorized by a scoped, revocable permission grant or an explicit per-call approval. | MUST | 1 |
| FR-TOOL-03 | Tool execution MUST be auditable (who/what/when/result summary) without logging secrets. | MUST | 1 |
| FR-TOOL-04 | Model output MUST NEVER be executed directly; tool arguments MUST be validated against schema and policy before execution. | MUST | 1 |
| FR-TOOL-05 | Initial safe tools SHOULD include non-destructive utilities (e.g. time, calculations) and at most read-only file access within user-approved scopes; write/shell/clipboard tools require explicit permission design and review. | SHOULD | 1–2 |
| FR-TOOL-06 | Permission prompts MUST be answerable by the user on the originating client; denial MUST be returned to the engine as a tool error, not a crash. | MUST | 1–2 |

### 1.7 Host service, clients and synchronization

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-HOST-01 | One host device MUST host the AI infrastructure and data; multiple authorized clients MUST be able to connect concurrently. | MUST | 1 |
| FR-HOST-02 | The host MUST bind loopback by default. LAN exposure MUST be an explicit opt-in; remote internet exposure MUST NOT be enabled by default. | MUST | 1 |
| FR-HOST-03 | Clients MUST discover hosts on the local network via mDNS/DNS-SD with a manual address fallback. | MUST | 1–2 |
| FR-HOST-04 | Pairing MUST be explicit, short-lived, single-use and resistant to passive eavesdropping and offline guessing; paired devices MUST be individually revocable. | MUST | 1 |
| FR-HOST-05 | Host–client traffic MUST be encrypted and authenticated; every request MUST be authorized against the device's granted scopes. | MUST | 1 |
| FR-HOST-06 | Streaming responses MUST be resumable after transient disconnects; completed and partial turns MUST survive reconnects and host restarts with explicit status. | MUST | 1–2 |
| FR-HOST-07 | The host is the source of truth for conversations. Clients MAY cache conversations for offline reading; offline sending MUST be queued only with explicit user action. | MUST | 2 |
| FR-HOST-08 | Clients MUST display host unavailability clearly and MUST NOT silently fall back to a cloud service. | MUST | 1–2 |
| FR-HOST-09 | Clients MUST be able to list, rename and delete devices and revoke access from the host. | MUST | 1–2 |
| FR-HOST-10 | Host discovery, protocol and identifiers MUST permit later distributed/hybrid inference without breaking the client contract. | MUST | 1 |

### 1.8 Data ownership

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-DATA-01 | All user data (conversations, memory, settings, device registrations, model metadata) MUST be stored on the host in a documented, backed-up-capable local store. | MUST | 1 |
| FR-DATA-02 | Users MUST be able to export their conversations and memory in a documented open format (JSON/JSONL and Markdown) without secrets. | MUST | 2 |
| FR-DATA-03 | Users MUST be able to delete a conversation, memory item, model installation or all local data, with a clear statement of what is deleted and what cannot be guaranteed (e.g. SSD wear-levelling, backups). | MUST | 1–2 |
| FR-DATA-04 | Database migrations MUST be forward-only, versioned, transactional and tested from every supported prior schema. | MUST | 1 |
| FR-DATA-05 | Sensitive data at rest MUST be encrypted before storing real user data; the mechanism is an open decision (see [OPEN_DECISIONS.md](OPEN_DECISIONS.md) D-07 / ADR-0011), decided before the M1-04 schema freeze / M7. Backups/exports of sensitive data MUST also be encrypted or explicitly protected per STORAGE_DESIGN §8. | MUST | 1 (M7 gate) |

### 1.9 Cross-platform and invocation

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-PLAT-01 | The host MUST run on Windows, Linux and macOS first; clients follow on those platforms, then Android and iOS/iPadOS. | MUST | 1–3 |
| FR-PLAT-02 | All platform-specific capabilities MUST be feature-detected and optional; no shortcut, assistant role or wake-word background mode may be assumed universal. | MUST | 1+ |
| FR-PLAT-03 | The product MUST degrade gracefully when a platform capability is absent (e.g. no global shortcuts on a Wayland compositor). | MUST | 2+ |
| FR-PLAT-04 | Veyra Quick Invoke capabilities (desktop shortcuts, Android assistant role, Apple App Intents/Shortcuts/Action Button, optional wake word on desktop/eligible hosts only, custom phrases, compact Quick Panel) MUST be user-configurable and individually disableable; no background wake word on iOS or background-restricted Android. | SHOULD (future) | 4+ |
| FR-PLAT-05 | Veyra Companions MUST be optional, disableable without affecting core functionality, and independent of the assistant engine. | SHOULD (future) | 5+ |
| FR-PLAT-06 | Companions MUST support multiple selectable characters, custom names and appearance, idle/interactive animations and at least the states happy, bored, curious, thinking and working; productivity actions (text processing, grammar correction, clipboard assistance, cross-device transfers) MUST be permission-controlled. | SHOULD (future) | 5+ |

### 1.10 Assistant profiles and voice capabilities

Full design: [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md) §2, §5.

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-PROF-01 | Veyra MUST provide at least two initial assistant profiles: **General Assistant** and **Coding Assistant**. Profiles MUST be data records (not hard-coded UI modes) and MUST support custom profiles later. | MUST | 1 (schema/CLI), 2 (UI) |
| FR-PROF-02 | An assistant profile MUST bind model roles independently: language model (`llm`), optional speech-to-text (`stt`), optional text-to-speech (`tts`) and optional `embedding` model; voice input and voice output MUST be independent optional settings. | MUST | 1 (schema), 2 (UI) |
| FR-PROF-03 | One installed LLM MAY serve both General and Coding profiles; Veyra MUST NOT require separate LLMs for the two profiles. | MUST | 2 |
| FR-VOICE-01 | Speech-to-text (STT), language generation (LLM) and text-to-speech (TTS) MUST be treated as separate functional components (separate models, roles and runtime adapters) unless a future ADR justifies an alternative. | MUST | 1 (model roles), 2+ |
| FR-VOICE-02 | Voice input and voice output MUST be independently enableable/disableable per profile and MUST default to off. Enabling one MUST NOT require the other. | MUST | 2 |
| FR-VOICE-03 | Enabling voice input MUST require a verified STT installation; enabling voice output MUST require a verified TTS installation. Missing/corrupt voice models MUST block only that voice capability with a clear prompt — never the text assistant, and never a silent cloud fallback. | MUST | 2 |
| FR-VOICE-04 | Voice input/output MUST NOT be required for text-only clients, text-only profiles or core assistant functionality. | MUST | 1–2 |
| FR-VOICE-05 | Raw microphone audio MUST be discarded after transcription by default; retaining audio MUST be explicit opt-in (retention storage/TTL/encryption/export exclusion defined per D-19). Microphone permission MUST be requested only when voice input is used; there MUST be no background listening in the initial product and a visible recording indicator where the OS provides one. | MUST | 2–3 |
| FR-VOICE-06 | Voice model licenses (including engine/tool licenses such as GPL-licensed speech tools) MUST be surfaced and MUST NOT force GPL obligations onto the permissive core; GPL tools are not linked in-process without an approved ADR. | MUST | 2+ |

### 1.11 Model selection, onboarding and installation

Full design: [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md). This
extends FR-MODEL, FR-HW and FR-REC.

| ID | Requirement | Priority | Phase |
|---|---|---|---|
| FR-SEL-01 | Veyra MUST support two selection modes for the centralized host: **hardware-based recommendations** (automatic selection or manual pick from Veyra's recommended candidates) and **manual model selection** (search/filter supported models from Hugging Face). | MUST | 2 (Phase 1 provides CLI estimate/import and selection interfaces) |
| FR-SEL-02 | Automatic selection MUST consider hardware compatibility, model capabilities, resource consumption, performance, runtime support and licensing, and MUST select only candidates that pass hard filters and policy thresholds. | MUST | 2 |
| FR-SEL-03 | Before any download, Veyra MUST display the selected model and its estimated resource requirements and MUST require explicit user confirmation. Automatic selection MUST NOT auto-download. | MUST | 2 |
| FR-SEL-04 | Manual selection MUST run the same compatibility, license and security validation as recommendations. It MUST NOT silently bypass validation, integrity verification or license recording; overrides are limited to explicit user preferences with warnings. | MUST | 1–2 |
| FR-SEL-05 | Manual search MUST support search and filtering (role/pipeline, format, architecture, quantization, license, size, gated/private, language, publisher) to the extent supported server-side by the model source, with documented client-side post-filtering over the fetched result set and visible coverage/pagination limits; it MUST clearly detect and explain unsupported models (format, architecture, runtime, capabilities, license). | MUST | 2 |
| FR-SEL-06 | Recommendation candidates MUST expose model-card data: model name, repository identifier (with pinned revision), intended purpose, recommendation rating (or explicit `Unrated` for discovery-only/manual candidates), capabilities, download size, installed storage footprint, estimated RAM, estimated VRAM/shared memory, context window, runtime compatibility, quantization format, license information, provenance and uncertainty labels. | MUST | 2 |
| FR-SEL-07 | Recommendation ratings MUST be relative to the selected profile/role and target hardware, MUST include reasons/confidence/warnings, and MUST NOT rank solely by downloads, likes or parameter count. | MUST | 2 |
| FR-SEL-08 | The future selection UI MUST provide card/list presentation with arrow and keyboard navigation on desktop, swipeable cards on mobile as an enhancement, model detail views, model comparison, and a first-class accessible list-view alternative; no action may be reachable only by gesture (WCAG 2.2 SC 2.5.7). | MUST | 2–3 |
| FR-EST-01 | Veyra MUST estimate download size, installed disk footprint, inference RAM, GPU VRAM (or shared/unified memory) and expected performance (or explicitly `Unknown` where no measured/heuristic basis exists), considering quantization, context length, runtime overhead, GPU offloading, OS memory reserve and concurrent components (LLM + optional STT/TTS). | MUST | 1 (v0 LLM/GGUF), 2 (calibrated) |
| FR-EST-02 | Estimates MUST be shown as ranges with provenance and confidence levels, and MUST be clearly distinguished from experimentally verified measurements (measured on this device vs similar hardware vs estimated vs unknown). Veyra MUST NOT fabricate exact memory requirements or benchmark results. | MUST | 1–2 |
| FR-EST-03 | Every estimate MUST record its assumptions (context length, quantization, offload, headroom, estimator version) and MUST be recomputed if the hardware profile, runtime or revision changes before confirmation. | MUST | 1–2 |
| FR-INST-01 | Installation MUST follow: resource preflight → explicit user confirmation (`InstallPlan`) → download with progress, pause/cancel/resume → integrity verification → registration (identity, installation, display name, license acceptance) → optional load/benchmark. | MUST | 1 (import/preflight/verification), 2 (download) |
| FR-INST-02 | Downloads/imports MUST pin a commit revision (remote), support cancellation and resumable recovery, verify size and SHA-256 against publisher-provided metadata when available, and where no publisher hash exists MUST compute and record the hash with `hash_source = locally_computed`, surface the provenance limitation and require explicit acknowledgment before download/import; MUST NOT register a partially verified model. | MUST | 1–2 |
| FR-INST-03 | Veyra MUST use safe model formats (GGUF/safetensors allowlist; ONNX only when a runtime adapter supports it), reject pickle weights by default, parse metadata with bounds, and MUST NOT execute arbitrary downloaded repository code (no `trust_remote_code`, scripts or executables). | MUST | 1–2 |
| FR-INST-04 | Veyra MUST record repository/revision provenance and license acceptance per installation, surface license information, and support storage management and removal with explicit keep/delete-file behavior. | MUST | 1–2 |
| FR-INST-05 | If an installation bound to a profile is removed or corrupt, the profile MUST show a blocking state and ask for a replacement; Veyra MUST NOT silently switch to a different model. | MUST | 2 |
| FR-INST-06 | Model discovery, hardware profiling, recommendation, selection, resource estimation, downloading, verification, model management and inference runtime MUST remain logically separate responsibilities with explicit interfaces (see MODEL_SELECTION_AND_ONBOARDING §11); verified by architecture guard tests and the contract-test table in INTERFACE_CONTRACTS §8. | MUST | 1–2 |
| FR-INST-07 | Recommendation and estimation requests MUST carry a target device reference so future distributed deployments can request device-specific recommendations without redesigning the engine or protocol. | MUST (interface), future (use) | 1 (interface), 6+ (distributed) |

## 2. Non-functional requirements

### 2.1 Security and privacy

| ID | Requirement |
|---|---|
| NFR-SEC-01 | Deny-by-default permissions; least privilege; explicit scoped grants; per-device revocation. |
| NFR-SEC-02 | Model artifacts are verified (pinned revision + SHA-256 where publisher hash is available, or locally computed hash with provenance limitation surfaced + allowlisted format); untrusted model metadata is parsed defensively. |
| NFR-SEC-03 | The inference server is loopback-only, authenticated per launch, and has its built-in tools/UI/MCP disabled. |
| NFR-SEC-04 | Threat model and security review are updated for every phase that adds a trust boundary; security tests cover auth, pairing, permissions and path handling. |
| NFR-PRIV-01 | No telemetry, analytics or crash upload by default. Diagnostics are user-initiated local bundles; no automatic upload exists in the initial product (any future upload would require explicit opt-in, redaction and an ADR). |
| NFR-PRIV-02 | Logs redact secrets and message content by default; diagnostics bundles require user action. |
| NFR-PRIV-03 | Privacy and security capabilities remain in the free core edition. |

### 2.2 Compatibility, performance and quality

| ID | Requirement |
|---|---|
| NFR-COMPAT-01 | Shared Rust core targets Windows, Linux, macOS, Android and iOS/iPadOS, with native shells where required. |
| NFR-COMPAT-02 | The host–client protocol is versioned and capability-negotiated; breaking changes require a new major version. |
| NFR-COMPAT-03 | Model-runtime independence: engine code compiles and tests without any concrete runtime adapter. |
| NFR-PERF-01 | First token and decode throughput are bounded by the model/runtime/hardware; Veyra's orchestration overhead MUST be measured and kept small (target to be baselined in Phase 1). |
| NFR-PERF-02 | The host MUST admit inference work through a queue with bounded memory and fair cancellation; a slow turn MUST NOT block status, device management or other sessions. |
| NFR-MAINT-01 | Modular monolith; crate boundaries reflect responsibilities; no per-feature crates; dependency additions require justification and license check. |
| NFR-MAINT-02 | All public interfaces are documented; architecture decisions are recorded in ADRs; unresolved decisions are tracked. |
| NFR-TEST-01 | Contract tests for every port; deterministic fakes; no default test requires network, GPU or a real model. |
| NFR-TEST-02 | CI runs formatting, linting, unit/contract/integration tests and license/dependency checks on Windows, Linux and macOS. |
| NFR-LIC-01 | Core is free and open-source; essential privacy, security and local inference are never paid-only. |
| NFR-LIC-02 | Third-party dependency licenses are inventoried and enforced in CI; model licenses are surfaced to users. |
| NFR-ACCESS-01 | Clients MUST meet WCAG 2.2 AA for UI surfaces once UI exists; core actions MUST be keyboard-operable and screen-reader labelled. |

## 3. Acceptance criteria for the initial product (Phase 1–3)

The initial product is acceptable when a user can, on a supported desktop:

1. Install and start the host with no cloud account, on loopback only.
2. See an accurate hardware profile and understand which acceleration backends are usable.
3. Import or discover a GGUF model, verify its hash, assign a display name, and see its
   immutable identity separately.
4. Hold a streaming, cancellable multi-turn conversation with that model from a CLI client
   on the same device and, after opt-in LAN exposure and pairing, from a second device.
5. Trigger a tool that requires permission and see the request, approve or deny it, and
   review the audit entry.
6. Restart host and client, reconnect, and find conversations intact and in-flight turns
   clearly marked.
7. Export and delete data with an honest statement of what was removed.
8. Obtain an explained, hardware-aware recommendation for a task, with estimates labelled and
   a benchmark path available.
9. Set up a General Assistant and/or Coding Assistant profile, review a model card showing
   name, repository, license, capabilities, sizes, RAM/VRAM ranges, fit and confidence, and
   confirm download only after seeing estimates and license terms.
10. Use manual Hugging Face search to choose a supported model, see unsupported models
    rejected with clear reasons, and never bypass integrity, format or license validation.
11. Independently enable voice input (STT) and/or voice output (TTS) with separate models
    and resource estimates, while text-only profiles continue to work with both disabled.

## 4. Open requirement questions

Requirements marked SHOULD/MAY and the following remain subject to owner decisions tracked in
[OPEN_DECISIONS.md](OPEN_DECISIONS.md): initial platform priority order, default host form
factor, whether a built-in downloader ships in Phase 1, memory scope for Phase 1, licensing
strategy, voice engines/phase (D-16), automatic-selection policy (D-17), estimator
calibration thresholds (D-18), voice runtime packaging/audio retention (D-19) and candidate
catalog policy (D-20). No requirement here authorizes implementation beyond the current
phase.
