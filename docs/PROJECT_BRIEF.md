# Veyra — Project Brief

- **Status:** Phase 0 baseline (2026-12-24)
- **Related:** [PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md), [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [ARCHITECTURE.md](ARCHITECTURE.md), [ROADMAP.md](ROADMAP.md)

## 1. One-paragraph summary

Veyra is a cross-platform personal AI assistant inspired by Siri and Bixby, built around
local AI inference, user-controlled data, hardware-aware model recommendations and
interoperability across operating systems. It is written primarily in Rust, is free and
open-source at its core, and starts as a centralized system: one device (the **host**) runs
the AI infrastructure and stores the user's data, while other devices (the **clients**)
connect to it over the local network. The user chooses which local models to install, can
give each installed model any display name they like, and keeps their conversations and
memory under their own control.

Provisional slogan: **"Private by design. Local by default."**

## 2. Why Veyra exists

Existing consumer assistants are cloud-first: conversations, memory and often voice data
leave the user's devices; model choice is made by the provider; behavior changes without
consent; and the assistant is tied to one vendor's hardware and operating system. Local
inference tooling exists (llama.cpp, Ollama, mistral.rs, Candle, vLLM) but is fragmented,
developer-oriented and not integrated into a coherent, permissioned personal assistant.

Veyra aims to close that gap:

- **User-owned inference.** Models run on hardware the user controls.
- **Hardware-aware model choice.** The app detects what the device can actually run and
  recommends models per task, explaining trade-offs instead of ranking by popularity.
- **One assistant across operating systems.** A host on a desktop or home server serves
  phones, tablets and other computers on the local network.
- **Explicit permissions.** The assistant never receives unrestricted system access.
- **Interoperable invocation.** Keyboard shortcuts, platform assistant integrations, and
  optional wake-word activation — all optional, none assumed universal.
- **Extensible without coupling.** Inference runtimes, model sources, invocation methods and
  future companion characters are replaceable components around a stable assistant core.

## 3. Product components

| Component | Purpose | Timing |
|---|---|---|
| **Veyra Assistant** | The AI engine: conversation orchestration, local inference, hardware profiling, Hugging Face model discovery, recommendation, model management, persistent memory, task orchestration, tool execution and user permissions. | Core; first implementation target |
| **Veyra Quick Invoke** | Optional invocation: desktop global shortcuts, Android assistant integration where supported, Apple App Intents/Shortcuts/Action Button where supported, optional wake-word detection, custom activation phrases, compact Quick Panel, user-configurable invocation methods. | After the core assistant and host–client path exist |
| **Veyra Companions** | Optional presentation and productivity system: selectable virtual characters, customizable names and appearance, idle/interactive animations, emotional states (happy, bored, curious, thinking, working), text processing, grammar correction, clipboard assistance, cross-device content transfers and other permission-controlled productivity actions. | Future; explicitly independent of the assistant engine |

Quick Invoke and Companions are **product requirements, not Phase 1 targets**. The
architecture reserves boundaries for them only where justified (see [ARCHITECTURE.md](ARCHITECTURE.md) §Future compatibility).

## 4. Target users

1. **Privacy-conscious individuals** who want a capable assistant without handing their
   conversations to a cloud provider.
2. **Owners of capable local hardware** (gaming PCs, Apple Silicon Macs, home servers, NAS)
   who want to run open-weight models and share them with devices on their LAN.
3. **Tinkerers and developers** who already use llama.cpp, Ollama or Hugging Face and want a
   coherent assistant layer with permissions and model management.
4. **Multi-device households** where one machine hosts the model and phones/laptops/tablets
   connect as clients.

Veyra is **not** initially targeting enterprises, managed fleets, multi-tenant hosting, or
users who expect a hosted cloud assistant with no local setup.

## 5. Design principles

1. **Rust-first architecture** — core logic, host and clients share Rust code.
2. **Modular and replaceable components** — ports and adapters around real responsibilities.
3. **Local-first inference** — the essential assistant runs without cloud services.
4. **Centralized architecture for the initial release** — one host, many clients.
5. **Future compatibility with distributed inference** — interfaces and identifiers chosen
   so additional hosts/workers can be added later without a rewrite.
6. **Explicit security boundaries** — deny by default; least privilege; auditable actions.
7. **User-controlled permissions** — sensitive operations require explicit approval.
8. **Model-runtime independence** — the engine never hard-codes a runtime.
9. **Cross-platform compatibility** — shared Rust core plus native platform integration.
10. **Testability and maintainability** — contract tests, deterministic fakes, small surfaces.
11. **Documented architectural decisions** — ADRs, assumptions and open decisions are explicit.
12. **No unnecessary complexity** — a modular monolith; no premature microservices.

## 6. Constraints and known limits

- **No cloud dependency** in essential assistant functionality. Hugging Face is contacted
  only when the user searches for or downloads models, and that source is replaceable.
- **No absolute privacy guarantees.** Veyra cannot control the operating system, network
  observers, third-party model behavior, or user-installed extensions. Privacy claims must
  match what the architecture can enforce (see [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md) §Privacy claims).
- **Local network exposure is opt-in.** The host binds loopback by default; remote internet
  exposure is never enabled by default.
- **Platform invocation capabilities vary and are not guaranteed.** No hardware button,
  assistant role, or wake-word background mode is assumed to work on every platform.
- **Models carry their own licenses.** Veyra's license does not grant rights to model weights.
- **The free core retains privacy, security and local inference.** Optional commercial Pro
  capabilities must never paywall those.
- **Rust does not replace native integration.** iOS App Intents, Android
  `VoiceInteractionService`, OS permissions, secure hardware and WebView shells require
  native code and platform shells.
- **Single-user host assumption for the first release.** Multi-user hosts, tenancy and
  organization management are out of scope initially.

## 7. Glossary (canonical vocabulary)

These terms are normative for contracts, code and documentation.

| Term | Meaning |
|---|---|
| **Host** | The device running `veyra-hostd` that owns conversations, memory, model installations and inference. Initially one host per user. |
| **Client** | A device or application that connects to a host (CLI, desktop app, mobile app, future Quick Invoke/Companion shells). |
| **Model identity** | The immutable technical identity of model weights: source, repository ID, revision commit, artifact path, artifact SHA-256, format, **role** (`llm`/`stt`/`tts`/`embedding`; future `vision_projector`) and architecture. Never user-editable. |
| **Installation** | A model identity installed on a specific host, with local storage state, runtime compatibility and an optional user-editable **display name**. |
| **Display name** | A user-assigned label for an installation (e.g. "My Coding Model"). Not an identity and never used for lookup, deduplication or protocol addressing. |
| **Assistant profile** | User-configurable assistant behavior: persona/system prompt, role bindings (`llm`, optional `embedding`, independent optional voice input `stt` / voice output `tts`), tool policy and memory settings. Independent of any model identity or display name. Initial profiles: General Assistant and Coding Assistant. |
| **Runtime adapter** | An implementation of the `InferenceRuntime` port that can run or connect to a specific inference backend and translate requests/events. |
| **Capability** | A feature detected at runtime (hardware, runtime, platform or protocol), such as `tool_calling`, `metal`, `global_shortcut`, `app_intents`. Capabilities are negotiated, never assumed. |
| **Task profile** | A recommendation target with its own weights, e.g. general chat, tool calling, reasoning, coding, multilingual, summarization, embeddings, and (when voice recommendation is scheduled) STT/TTS. Assistant profiles compose task profiles; speech is a `ModelRole`, not a task profile. |
| **Quick Panel** | A compact, text-first invocation surface for a quick prompt or command; part of Quick Invoke (Phase 4), not Phase 2. |
| **Custom activation phrases** | User-defined phrases that trigger Quick Invoke where the platform supports it; optional and feature-detected, never assumed universal. |
| **Conversation** | An ordered collection of turns owned by the host. |
| **Turn** | One user request plus the assistant's response, including any reasoning, tool calls and permission decisions. |
| **Session** | An authenticated client connection to a host. Distinct from a conversation. |
| **Pairing** | The one-time out-of-band process that establishes trust between a client device and a host and exchanges long-term device credentials. |
| **Companion** | A future optional presentation/persona layer that consumes assistant events; it has no privileged access to the engine. |

## 8. Current phase

Phase 0 established this brief and the architecture blueprint. No application code exists.
Phase 1 begins only after the conditions in [PHASE_0_READINESS.md](PHASE_0_READINESS.md)
are met.
