# Veyra — Phase 0 Owner Decision Brief

- **Status:** Decision preparation only — **not approved**; no decision status has been changed.
- **Date:** 2026-12-24
- **Prepared by:** Primary agent (Phase 0 architect), from the canonical documentation.
- **Purpose:** Give the project owner everything needed to approve or reject **D-01, D-02, D-03 and D-23** without reconstructing the original research.
- **Canonical sources:** [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [PHASE_0_READINESS.md](../PHASE_0_READINESS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [ROADMAP.md](../ROADMAP.md), [PRODUCT_SCOPE.md](../PRODUCT_SCOPE.md), [LICENSING_RESEARCH.md](../LICENSING_RESEARCH.md), [CROSS_PLATFORM_RESEARCH.md](../CROSS_PLATFORM_RESEARCH.md), [ADR-0013](../adr/ADR-0013-apache-2-core-license.md), [ADR-0014](../adr/ADR-0014-platform-priorities-and-minimum-targets.md), [ADR-0018](../adr/ADR-0018-phase1-model-selection-contract-subset.md), [PHASE_0_CLOSURE_REVIEW.md](PHASE_0_CLOSURE_REVIEW.md).

## Decision summary

| ID | Decision | Recommended option | Needed by |
|---|---|---|---|
| **D-01** | Core license | **Apache-2.0** for the core application/libraries | Before M0 dependency/license lock |
| **D-02** | Initial platform priorities and minimum targets | **Windows 11 x64 + Linux x64 + macOS 14+ (Apple Silicon primary)** for Phase 1–2; **Android then iOS/iPadOS clients in Phase 3**; no mobile hosting commitment | Before M0 CI matrix |
| **D-03** | Phase 1 scope | **Headless host + CLI + core libraries + ADR-0018 Phase 1 contract subset**; no GUI/downloader/recommendation engine/model-card UI/voice pipeline/embeddings/Quick Invoke/Companions | Before Phase 1 start |
| **D-23** | Phase 1 execution waves | **Split execution into Wave 1A (core host/CLI foundation) and Wave 1B (model intelligence/selection pipeline)**; both remain required for Phase 1 exit | Before Phase 1 start |

**Important:** approving D-03 does **not** approve D-05 (llama.cpp strategy), D-06 (transport/pairing crypto), D-07 (encryption at rest), D-16…D-20 (Phase 2 voice/selection policy) or D-24. Those remain separate gates and spikes.

---

# D-01 — Core License

## 1. Current documented status

- `OPEN_DECISIONS.md`: **Open — recommended**; owner: Project owner; needed by: Phase 1 dependency lock / before public release.
- `ADR-0013`: **Proposed** (requires owner approval).
- Recommendation in `LICENSING_RESEARCH.md` and ADR-0013: **Apache-2.0** for the Veyra core application and libraries.

## 2. Exact available alternatives

| Option | What it means for Veyra |
|---|---|
| **Apache-2.0** (recommended) | Permissive open-source license with an explicit patent grant and patent-litigation termination; requires preserving license/NOTICE and stating changes; allows proprietary Pro components and closed plugins. |
| **MIT** | Short permissive license; allows proprietary/closed use; no explicit patent grant; simplest to communicate. |
| **GPL-3.0** | Strong copyleft: distributed derivative works of the core must be GPL-3.0; generally prevents proprietary Pro components linked to the core; App Store distribution historically problematic/ambiguous; linked plugins may be affected. |
| **Dual MIT/Apache-2.0** | Common Rust library convention; users choose either license; no material benefit for an end-user application and more complex to communicate (considered and rejected in ADR-0013). |

## 3. Advantages and disadvantages

| Option | Advantages | Disadvantages |
|---|---|---|
| **Apache-2.0** | Explicit patent grant and termination; permissive for Pro/plugins/commercial use; compatible with MIT/Apache-2.0/BSD/ISC dependencies (llama.cpp MIT, Tauri, Rust ecosystem); familiar in Rust/Tauri; avoids GPL App Store friction. | Does not prevent a proprietary fork; requires NOTICE/attribution/change-notice hygiene; SQLCipher (if chosen) still needs its own attribution; not itself a guarantee that the core stays open. |
| **MIT** | Very simple; maximum familiarity; permissive for Pro/plugins. | No explicit patent grant; same lack of fork protection as Apache-2.0; requires separate patent-risk discussion. |
| **GPL-3.0** | Guarantees recipients of distributed modified core get source; prevents proprietary derivatives of the core; strong user freedom. | Pro components linked to the core generally cannot be proprietary; App Store distribution needs legal review/risk; some corporate contributors avoid GPL; plugin boundaries and commercial ecosystem become harder; still requires legal/compliance work. |
| **Dual MIT/Apache-2.0** | Maximum compatibility for libraries. | Extra complexity for an application; no practical benefit over Apache-2.0 here. |

## 4. Technical consequences

- **Dependencies:** Apache-2.0 is compatible with the verified core dependencies (llama.cpp MIT, Tauri, Rust ecosystem crates; SQLCipher Community BSD-style if chosen; OpenSSL Apache-2.0). CI will enforce a `cargo deny` license allowlist from M0 (M0-06/M0-07).
- **Runtime binaries:** bundled `llama-server` (MIT) and any Tauri/JS frontend dependencies need notices/attribution; `llama-server` distribution is separately decided by D-04.
- **Model weights:** the core license does **not** cover downloaded models. Each model remains under its publisher's license (Apache-2.0, MIT, Llama Community License, Gemma Terms, etc.); Veyra must surface/record model licenses, require acceptance for gated/non-permissive models, and never claim its license covers weights.
- **Voice engines:** GPL-3.0 tools (active Piper successor, espeak-ng) must not be linked in-process without an approved isolation/licensing decision; this is independent of the core license but easier under a permissive core.
- **Attribution/UX:** root `LICENSE`, Cargo SPDX metadata, NOTICE, in-app About/Licenses screen, model license display, and SBOM are required.
- **Not irreversible yet:** before public release and external contributions the license can still change; after that, contributor consent is required.

## 5. Product and maintenance implications

- **Free open-source core:** Apache-2.0 keeps the core open while allowing a broad contributor and plugin ecosystem. The commitment that privacy, security and core local inference remain free is a **product/governance commitment**, not something Apache-2.0 enforces; it must be maintained by project policy (NFR-PRIV-03).
- **Future Pro:** Apache-2.0 permits separate proprietary Pro components and commercial services. The Pro boundary is still open (D-11) and must not paywall privacy/security/local inference.
- **External plugins/companions:** permissive core lets third parties choose their own licenses and avoids copyleft uncertainty.
- **Maintenance:** Apache-2.0 adds modest NOTICE/attribution and change-notice obligations, handled by CI and an About screen; GPL-3.0 would add ongoing compliance and App Store/Pro complexity.
- **Trademark/contribution:** the license does not grant the "Veyra" name/logo; trademark and DCO/CLA policy are separate (D-13).

## 6. Dependencies

- **D-11** (Pro boundary) and **D-13** (contribution policy/trademark) remain separate owner decisions.
- **D-04** (runtime binary distribution) and **D-07** (SQLCipher vs AEAD) affect attribution/notice requirements, not the core license choice.
- **D-16** (voice engines) has separate GPL-in-process constraints.
- No technical dependency blocks the license decision; M0-06/M0-07 need it to finalize `Cargo.toml` metadata and `cargo deny`.

## 7. Recommended option

**Apache-2.0 for the Veyra core application and libraries**, with the free-core commitment recorded in governance and model weights excluded from the license.

## 8. Explanation of the recommendation

Apache-2.0 gives the strongest practical balance for Veyra: it protects users and contributors with an explicit patent grant, remains compatible with the verified dependency ecosystem, permits optional Pro components and third-party plugins, and avoids GPL-3.0's App Store and Pro-integration friction. MIT is viable but weaker on patents; GPL-3.0 would constrain the intended Pro/plugin model and adds legal/distribution risk. The free-core promise is preserved by explicit product governance rather than copyleft.

## 9. Exact decision requiring owner approval

> **Approve D-01:** Adopt **Apache-2.0** as the license for the Veyra core application and libraries (root `LICENSE`, Cargo metadata, NOTICE and in-app license display), while keeping privacy, security and core local inference in the free core and keeping downloaded model weights under their publishers' licenses. Contribution policy (DCO/CLA) and trademark policy remain separate (D-13); legal review is recommended before public release.

---

# D-02 — Platform Priorities and Minimum Targets

## 1. Current documented status

- `OPEN_DECISIONS.md`: **Open — recommended**; owner: Project owner; needed by: before Phase 1 CI matrix is fixed.
- `ADR-0014`: **Proposed** (requires owner approval).
- Recommendation: Phase 1 host + CLI on **Windows 11 x64, Linux x64 (Ubuntu 22.04+/24.04 baseline), macOS 14+ (Apple Silicon primary, Intel best-effort)**; Phase 2 desktop client on the same three; Phase 3 Android then iOS/iPadOS **clients**; mobile hosting future/best-effort; Quick Invoke optional/capability-detected later.

## 2. Exact available alternatives

| Option | Scope |
|---|---|
| **A. Recommended three-desktop-first (ADR-0014)** | Phase 1 host+CLI and Phase 2 desktop client on Windows 11 x64, Linux x64, macOS 14+ (Apple Silicon primary); Phase 3 Android + iOS/iPadOS clients; mobile hosting not in the initial product; all five eventual targets retained. |
| **B. Windows-only first** | Fastest single-platform start; delays Linux/macOS; conflicts with the cross-platform core requirement and leaves Apple Silicon (a strong local-inference platform) out of early validation. |
| **C. Mobile-first** | Android/iOS clients first; poor hosting story (background execution, memory/thermal limits, store policy), leaves the centralized host unvalidated on strong inference hardware. |
| **D. Linux-only first** | Easiest development environment; smaller consumer reach, Wayland/sandbox/packaging friction, and misses Windows/macOS native integration early. |

## 3. Advantages and disadvantages

| Option | Advantages | Disadvantages |
|---|---|---|
| **A. Three desktop host platforms first** | Validates host on the strongest inference platforms (Windows CUDA/Vulkan, Linux CUDA/ROCm/Vulkan, Apple Silicon Metal/unified memory); CI matrix manageable; matches centralized host architecture; mobile clients can follow once host/CLI and protocol are stable. | Three OSes require platform-specific probes, permissions, packaging and CI runners from M0; Android/iOS wait until Phase 3; real Windows/macOS hardware evidence is required in M7. |
| **B. Windows-only** | Lowest initial CI/native effort; one packaging path. | Contradicts cross-platform requirement; misses Apple Silicon and Linux inference users; later porting may expose architecture/FFI assumptions late. |
| **C. Mobile-first** | Large mobile reach; tests pairing/permissions early. | No good host story; background/thermal/RAM limits; store policy risk; local inference hosting would be delayed. |
| **D. Linux-only** | Simple dev/CI; native local-inference ecosystem. | Small consumer reach; Wayland/Flatpak/Snap constraints; misses Windows/macOS native integration; Apple Silicon left out. |

## 4. Technical consequences

**Host platforms vs client platforms (important distinction):**

- **Host platforms** run `veyra-hostd` + local inference + storage: Phase 1–2 Windows 11 x64, Linux x64, macOS 14+ (Apple Silicon primary; Intel best-effort). Mobile hosting is **not** part of the initial product (future best-effort; background/memory/thermal limits).
- **Client platforms** connect to the host: Phase 1 CLI on the three desktop OSes; Phase 2 desktop client (Tauri v2 proposed) on the same three; Phase 3 Android and iOS/iPadOS native clients (Swift/Kotlin + Rust via UniFFI; D-24 boundary). No eventual target is removed: all five remain in the roadmap.

**Effects on:**

- **Testing/CI:** M0 CI matrix must run on pinned runners matching the baseline (e.g. `ubuntu-22.04`, Windows 11-compatible runner, `macos-14` arm64); Linux is not Windows/macOS evidence; M7 requires recorded real Windows 11 + macOS 14+ Apple Silicon runs for host, hardware profile, backend probe and llama.cpp sidecar smoke. MSRV ≥ 1.95.
- **Rust implementation:** `cfg(target_os)`/platform modules in `veyra-platform` and `veyra-hardware`; Windows DXGI/NVML, Linux sysfs/NVML/ROCm, macOS Metal/IOKit; Tauri v2 desktop later; mobile `veyra-ffi` later; `unsafe_code = "deny"` with audited FFI module `allow`.
- **Hardware profiling:** must implement three distinct probe stacks (Windows DXGI/NVML/wgpu, Linux sysfs/NVML/ROCm/wgpu, macOS Metal/wgpu + `recommended_max_working_set_bytes`/unified memory) and recorded fixture tests per OS class; Windows/macOS real hardware validation in M7.
- **Native integrations:** Phase 1 needs OS secure storage/keychain, paths, single-instance, power/network hints, local-admin auth (D-21); Phase 2 adds Tauri WebView/notifications/global shortcuts/autostart/tray and OS permission manifests; Phase 3 adds Android Keystore/NSD/notifications/camera QR and iOS Keychain/NSD/App Intents/notifications.
- **Packaging/signing:** Phase 2 desktop is developer builds; Phase 3 adds MSI/MSIX, DMG/pkg notarization, deb/rpm/AppImage/Flatpak evaluation and mobile store packaging.
- **Scope of native code:** Rust does not replace native integration; Swift/Kotlin shells and platform services are expected (D-24 for mobile boundary).

## 5. Product and maintenance implications

- Three desktop OSes from Phase 1 set a higher but honest bar for “cross-platform” and prevent a Windows-only architecture from being discovered late.
- Mobile users get clients in Phase 3; they should not expect mobile hosting or background wake-word behavior.
- Maintenance includes three CI runners, three hardware-probe fixture suites, real-device evidence, and platform-specific packaging/signing later.
- Changing platform order later is possible but requires updating CI, scope, ADR-0014 and this brief.

## 6. Dependencies

- **D-03** (Phase 1 scope) and **D-23** (waves) assume this platform set for M0/M7.
- **D-08** (desktop UI stack) applies to Phase 2 on these three platforms.
- **D-14** (mobile minimum OS/API levels and store strategy) is a Phase 3 decision.
- **D-24** (mobile platform boundary/`veyra-ffi`) is a Phase 3 design decision.
- **D-04** (runtime binaries per platform/backend) depends on the platform/backend matrix.
- **D-21** (local-admin auth) and **D-15** (headless secret fallback) are required for Phase 1 host security on these platforms.

## 7. Recommended option

**Option A — ADR-0014:** Windows 11 x64, Linux x64 (Ubuntu 22.04+/24.04 baseline) and macOS 14+ (Apple Silicon primary, Intel best-effort) for Phase 1 host + CLI and Phase 2 desktop client; Android then iOS/iPadOS clients in Phase 3; mobile hosting future/best-effort; all five platforms retained.

## 8. Explanation of the recommendation

Local inference hosting is strongest on desktops and Apple Silicon, while mobile background execution, thermal and memory limits make mobile hosting a poor first target. Validating the host on Windows, Linux and macOS first matches the centralized architecture, exercises the real hardware/profiling diversity Veyra depends on, and keeps the CI matrix manageable. Android/iOS clients remain planned and are not removed; they follow once the host protocol and CLI are stable.

## 9. Exact decision requiring owner approval

> **Approve D-02:** Adopt ADR-0014's platform priorities — Phase 1 host + CLI and Phase 2 desktop client on **Windows 11 x64, Linux x64 (Ubuntu 22.04+/24.04 baseline), macOS 14+ (Apple Silicon primary; Intel best-effort)**; Phase 3 Android and iOS/iPadOS **clients**; mobile hosting future/best-effort; all five eventual target platforms remain on the roadmap; platform claims require real-device/OS-version evidence.

---

# D-03 — Phase 1 Scope

## 1. Current documented status

- `OPEN_DECISIONS.md`: **Open — recommended**; owner: Project owner; needed by: Phase 1 start.
- `PHASE_0_READINESS.md`: condition #6 is resolved by **ADR-0018** (accepted Phase 1 contract subset); D-03 remains the owner's approval of the scope.
- Recommendation: headless host + CLI + core libraries; local GGUF import through selection-session/`InstallPlan`/preflight/verification/license recording; basic HF metadata lookup; model roles + General/Coding profile schema (voice default off); resource estimator v0; selection interfaces (ADR-0018); no GUI, downloader, recommendation engine v1, embeddings, model-card UI, voice pipeline, Quick Invoke or Companions.

## 2. Exact available alternatives

| Option | Scope |
|---|---|
| **A. Minimal core only** | Workspace, domain/protocol/storage, host/CLI, basic inference, hardware profile, local import, pairing, engine/tools/permissions; omit addendum Phase 1 contract subset (roles/profiles/estimator/selection interfaces). Smaller Phase 1, but would leave the addendum's Phase 1 contracts and M1/M3/M5 backlog items unbuilt and require revisiting storage/protocol later. |
| **B. Recommended: headless core + ADR-0018 subset** | Everything in A plus model roles, General/Coding profile schema with independent voice settings default off, resource estimator v0, selection-session/preflight/persisted `InstallPlan`/verification/license recording for local import, `ModelCardData` data assembly (rating may be `Unrated`), basic HF metadata lookup (search/inspect only), and host-level `/v1/events`. |
| **C. Include Phase 2 features now** | Add the full downloader, recommendation engine v1, model-card UI, embeddings/memory retrieval and/or voice pipeline to Phase 1. Not recommended: mixes policy/UI/voice decisions (D-16…D-20) and increases schedule/architecture risk substantially. |

## 3. Advantages and disadvantages

| Option | Advantages | Disadvantages |
|---|---|---|
| **A. Minimal core only** | Smallest Phase 1; fewer interfaces. | Drops already-accepted ADR-0018 contract subset; would need schema/protocol migration later; M1/M3/M5 tasks and model-selection contract work would be deferred or inconsistent. |
| **B. Recommended** | Delivers a runnable headless host + CLI and the core model-selection/install contracts without UI/downloader/policy decisions; keeps Phase 2 clean; validates architecture end-to-end (local import → verify → chat → tools/permissions → host/CLI). | Still large (~60 tasks, three spikes, cross-OS verification); requires D-23 wave discipline; estimator performance must be `Unknown` until benchmarks. |
| **C. Phase 2 features included** | Earlier user-facing model selection/download. | Requires D-16…D-20 policy/voice decisions before Phase 1; UI/downloader complexity; high risk of stalled phase; violates phase boundaries. |

## 4. Technical consequences — precise Phase 1 implementation scope

**Foundations/interfaces vs actual feature implementations:**

| Area | Implemented in Phase 1 | Interface/contract only or deferred |
|---|---|---|
| Workspace/CI | Cargo workspace (10 crates + 2 binaries), lints, `cargo deny`, pinned CI runners/actions, SBOM plan, MSRV ≥ 1.95, architecture guard tests | `veyra-desktop` (Phase 2), `veyra-ffi`/mobile (Phase 3) |
| Core domain | IDs, `ModelIdentity` (role + artifact manifest + `hash_source`), `Installation`, `AssistantProfile` (General/Coding; role bindings; independent voice settings default off), `Conversation`, `Turn`, `Message` (`input_modality`), permissions, capabilities, error taxonomy | Attachments/`ImageRef`/`AudioRef` deferred (not schema v1); future `vision_projector` role reserved |
| Ports/protocol | Canonical core ports; v1 DTOs, SSE `event_seq`, host `/v1/events`, error codes, pairing shapes, platform capabilities | `SpeechRuntime`/voice transport (D-16/D-19); full audio protocol Phase 2/3 |
| Storage | SQLite schema v1 (models/manifest/hash_source, conversations/turns/messages, profiles, devices/pairing/grants, audit, settings, migrations, `idempotency_key`, `selection_session`, `license_acceptance`, `installation_estimate_snapshot`, `metadata_cache`, `hardware_profile_cache`), encrypted backup/export baseline, delete cascades; schema v1 freeze after S-3 or neutral ciphertext columns | `download_job` (Phase 2 migration); attachments; embeddings tables (Phase 2); real at-rest encryption per D-07/S-3 |
| Platform | Paths, OS info, secure random, `SecretStore` + capability reporting, single-instance, power/network hints; D-15 fallback; local-admin auth (D-21) | Notifications/tray/global shortcuts/autostart (Phase 2); mobile native services (Phase 3) |
| Hardware | Profile v1 (OS, CPU, RAM, disks, GPU, unified memory/working set, backend usability), fingerprint/snapshot, fixtures; real Windows/macOS evidence in M7 | NPU inference (detection only); calibration data (Phase 2) |
| Inference | Normalized request/events, capability descriptor, mock runtime + contract suite, `RuntimeManager` implementing `InferenceRuntime`, managed `llama.cpp` adapter (loopback, token via env/stdin/fd, no UI/tools/MCP), OpenAI-compatible adapter, token counting, tool-call normalization; S-1 evidence | Additional runtime adapters (Candle/mistral.rs) deferred; voice adapters Phase 2 |
| Model import/selection | GGUF allowlist, bounded metadata parser, SHA-256/manifest/hash-source provenance, local import restricted to local admin/configured dir, selection session state machine, `InstallPreflight`, explicit confirmation → persisted `InstallPlan`, `VerificationService`, atomic registration + finalized license; `ModelCardData` data (rating `Unrated` allowed); HF metadata lookup (search/inspect/tree/README + bounded config/GGUF header, no download); estimator v0 (download/installed disk/staging/RAM/VRAM, fit, performance `Unknown` unless versioned heuristic; D-18 provisional constants; profile resource plan); recommendation/recommendation engine interfaces with fakes only | Downloader (`DownloadManager` real jobs), recommendation engine v1, manual HF search UI, model-card UI, benchmark harness/calibration, storage management UI/removal UX (Phase 2) |
| Engine/tools | Turn pipeline (Queued→Running), streaming/cancel/persist/idempotency, General/Coding profiles, bounded tool loop, permission gate (request id/origin device/timeout/revoke; host prompt plumbing in M6), safe tools (`time.now`, `calculator`), optional read-only file tool only with tests; minimal explicit memory only if D-09 confirms | Shell/write tools not shipped; clipboard/network tools deferred; full memory/embeddings Phase 2 |
| Host/CLI | Host API, TLS/pinned cert, pairing (QR/SPAKE2 + SPKI binding), device registry/scopes/sessions/revocation, local-admin auth, SSE turn stream + `/v1/events`, conversation sync/recovery, mDNS + manual fallback, `hostd`, CLI (host/hardware/models/profiles/devices/pair/chat/export/delete/doctor/secrets set-hf-token) | GUI/desktop client; Quick Panel/Quick Invoke; mobile apps |
| Security/quality | Threat model/security tests, encrypted backups, redaction/diagnostics, independent security review, real Windows/macOS evidence, performance baseline, Graphify/Obsidian sync | External audit/legal review; mobile permission tests (Phase 3) |

**Not in Phase 1:** GUI, animations, Quick Invoke, wake word, Companions, model downloader UX,
recommendation engine v1, model-card UI, voice capture/playback and STT/TTS pipelines,
embeddings/memory retrieval, attachments, distributed inference, mobile apps, payments.

**Achievability assessment:** Option B is **achievable but large**. It is coherent because
it builds one vertical slice (local import → verify → chat → tools/permissions → host/CLI)
plus the contract-level model-selection foundations. Complexity is controlled by: no UI,
no downloader, no recommendation policy, no voice pipeline; mock runtime + contract tests;
M2 runtime abstraction before M3/M4; estimator performance may be `Unknown`; D-23 execution
waves; S-3 before schema freeze; explicit gates for D-05/D-06/D-07/D-21. The main residual
risk is schedule breadth, addressed by D-23.

## 5. Product and maintenance implications

- Phase 1 produces a real, usable headless product: a host service and CLI that can pair,
  chat with an imported GGUF model, manage profiles/voice toggles, run safe permissioned
  tools, and estimate/verify models with honest provenance.
- It keeps Phase 2 focused on desktop UI, downloader, recommendation engine, benchmarks,
  memory and optional voice; Phase 3 remains mobile clients.
- It validates the security boundaries (local-admin auth, pairing, origin-device binding,
  encryption design) before any GUI broadens the attack surface.
- Maintenance benefits from the accepted contracts and contract tests; the cost is a
  larger Phase 1 than a minimal core and the need for wave discipline (D-23).

## 6. Dependencies

- **D-01** (license) and **D-02** (platforms) must be approved for M0.
- **D-23** (waves) determines whether Phase 1 is executed as one phase or 1A/1B.
- **S-3 + D-07** before M1-04 schema v1 freeze / M7; **S-1 + D-05** before M4; **S-2 + D-06 + D-21** before M6; **D-15** before M1-06/M6-02; **D-09** before M5; **D-04** before M4 packaging.
- **D-16…D-20** are Phase 2 decisions and are **not** approved by D-03.
- **ADR-0018** already accepts the Phase 1 contract subset; ADR-0016/0017 remain Proposed.

## 7. Recommended option

**Option B — headless host + CLI + core libraries + ADR-0018 Phase 1 contract subset**, exactly as listed in the scope table above; exclude GUI, downloader, recommendation engine v1, model-card UI, voice pipeline, embeddings, Quick Invoke and Companions.

## 8. Explanation of the recommendation

This is the smallest scope that proves Veyra's architecture end to end while honoring the
addendum's contract requirements already accepted in ADR-0018. It avoids building Phase 2
policy/UI/voice features before their decisions (D-16…D-20) and before the security and
schema foundations are validated. It also keeps the Phase 1 exit criteria testable with
deterministic fakes and a real llama.cpp model, without requiring a GUI or downloader.

## 9. Exact decision requiring owner approval

> **Approve D-03:** Approve Phase 1 as the **headless host + CLI + core libraries plus the ADR-0018 Phase 1 contract subset** — workspace/CI, domain/ports/protocol, SQLite schema v1, hardware profile v1, inference abstraction + managed llama.cpp/OpenAI-compatible adapters, local GGUF import with selection-session/preflight/confirmation/verification/license recording, resource estimator v0 (performance may be `Unknown`), General/Coding profiles with independent voice settings default off, basic HF metadata lookup, engine streaming/tools/permissions, host service (pairing/TLS/scopes/SSE/host events), CLI, and required security/verification work — while **excluding** GUI, downloader, recommendation engine v1, model-card UI, voice pipeline, embeddings/memory retrieval, Quick Invoke, Companions and mobile apps. Approval of D-03 does **not** approve D-05, D-06, D-07, D-16…D-20 or D-24.

---

# D-23 — Phase 1 Execution Waves

## 1. Current documented status

- `OPEN_DECISIONS.md`: **Open**; owner: Project owner; needed by: Phase 1 start.
- Recommended in the closure review: owner decides one phase vs split **1A (M0–M2, M4–M7 core host/CLI)** and **1B (M3 hardware/model import/estimator/selection/profile)**; both remain required for Phase 1 exit.
- `PHASE_1_BACKLOG.md`: "Phase 1 may be executed as one phase or split into 1A … and 1B … The owner decides D-23 before Phase 1 start; either way the dependency order below applies."

## 2. Exact available alternatives

| Option | Meaning |
|---|---|
| **A. One phase** | Execute M0–M7 as a single Phase 1 gate; all milestones and exit criteria are reviewed together. |
| **B. Split into 1A + 1B** (recommended) | **Wave 1A — Core host/CLI foundation:** M0, M1 core, M2 runtime abstraction + spikes, M4 adapters, M5 engine/permissions/tools, M6 host/pairing/CLI, M7 core hardening/encryption/security/cross-platform evidence. **Wave 1B — Model intelligence & selection pipeline:** M3 hardware profile, model import, estimator v0, selection session/preflight/InstallPlan/verification/license, General/Coding profile CLI and `ModelCardData` data, HF metadata lookup. Both waves are required for Phase 1 exit; 1B may run in parallel after M2 where dependencies allow. |

## 3. Advantages and disadvantages

| Option | Advantages | Disadvantages |
|---|---|---|
| **A. One phase** | Single review/exit gate; no wave bookkeeping; simplest governance. | Large integration surface (~60 tasks + 3 spikes + cross-OS verification) reviewed only at the end; higher risk of a long-lived branch/stalled phase; failures in one area block all feedback. |
| **B. 1A + 1B split** | Smaller reviewable milestones; 1A proves host/CLI/pairing/engine earlier; 1B can focus on model intelligence/selection contracts; enables feedback and risk reduction; both still required for Phase 1 exit. | Requires explicit wave exit criteria and coordination; 1A needs a fixture model path for adapter/engine tests until 1B local import is complete; slightly more planning overhead. |

## 4. Technical consequences — milestone dependencies and order

**Milestone dependency order (both options):**

```
M0 Workspace/CI
  └─► M1 Domain/Protocol/Storage skeleton (M1-04 schema freeze after S-3 or neutral ciphertext columns)
        └─► M2 Runtime abstraction (mock + contract suite) + spikes S-1 / S-2 / S-3
              ├─► M3 Hardware + model import + estimator v0 + selection/preflight/verification/profile
              │     └─► M4 Inference adapters (llama.cpp after S-1; OpenAI-compatible stub)
              │           └─► M5 Engine / permissions / safe tools / minimal memory (if D-09)
              │                 └─► M6 Host service / pairing (after S-2/D-06/D-21) / SSE + host events / CLI
              │                       └─► M7 Hardening / encryption (D-07) / security review / real Windows+macOS evidence
              └─► M1 core/M2/M4 can proceed while M3 runs; M4 needs M2 and S-1; M3 consumes M2 fixtures/mock
```

**Spikes and gates:**

| Spike | Purpose | Must complete before | Decision gate |
|---|---|---|---|
| **S-3** | Encryption at rest: SQLCipher vs app-level AEAD vs hybrid on Windows/Linux/macOS (+ mobile cross-compile feasibility), key fallback D-15, file encryption scope | **M1-04 schema v1 freeze** and M7 | D-07 / ADR-0011 accepted |
| **S-1** | llama.cpp sidecar: loopback, token (env/stdin/fd, never argv), `--no-ui`, streaming, tool JSON, cancellation, shutdown/orphan, measurements on Linux CPU + MX250 | M4 adapters | D-05 / ADR-0009 accepted (or fallback mistral.rs/Candle) |
| **S-2** | Pairing/TLS: TLS 1.3 pinned cert, Ed25519, QR secret, SPAKE2 with SPKI in transcript, single-use challenge/TTL/clock skew, local-admin auth prototype (D-21), cert rotation/repair (D-22), negative tests | M6 pairing/local-admin endpoints | D-06 / ADR-0010 accepted |

Additional gates: D-15 before M1-06/M6-02; D-09 before M5-07; D-21 before M6-02/M6-04; D-04 before M4 packaging; D-07 before real user data/M7; S-3 before schema v1 freeze. **D-16…D-20** are Phase 2 gates, not Phase 1.

**Recommended execution sequence minimizing architectural rework:**

1. **Owner approvals:** D-01, D-02, D-03, D-23 (this brief).
2. **Start M0** (workspace, CI, lints, pinned runners/actions, architecture guard tests, `cargo deny` allowlist, verification commands).
3. **Start S-3 immediately** in parallel with M0/M1 core; **do not freeze M1-04 schema v1 until S-3/D-07 is decided** (or include neutral ciphertext envelope/key-version columns and declared FTS strategy).
4. **M1 core + M2** (domain/protocol/storage skeleton; canonical ports; mock runtime + contract suite). Start **S-1** and **S-2** in parallel.
5. **M3** (hardware profile, model import, estimator v0, selection/preflight/verification/license, profiles, `ModelCardData`, HF metadata) after M2 fixtures/mock; local import path verified.
6. **M4** adapters after S-1 + M2/M3 (managed llama.cpp + OpenAI-compatible stub).
7. **M5** engine/permissions/safe tools after M2/M4 (M5 tests use fake permission gate; host prompt plumbing in M6).
8. **M6** host/pairing/SSE/host events/CLI after S-2/D-06/D-21 and D-15; local-admin auth and origin-device binding.
9. **M7** hardening: D-07 encryption implementation, encrypted backups, security tests/review, real Windows 11 + macOS 14+ Apple Silicon evidence, performance baseline, docs/Obsidian/Graphify.
10. **Phase 1 exit review** against ROADMAP §Phase 1 and PHASE_1_BACKLOG exit checklist.

**Wave mapping (if D-23 = B):**

- **Wave 1A (core host/CLI foundation):** M0, M1 core, M2, M4, M5, M6, M7 core (with a fixture model path for adapter/engine tests until 1B import is ready). Exit: host+CLI pair, chat with a real llama.cpp model, permissions, local-admin auth, SSE/host events, encryption design implemented, security review/real-OS evidence, CLI core commands.
- **Wave 1B (model intelligence/selection):** M3 (hardware profile, local import, estimator v0, selection/preflight/verification/license, profile CLI, `ModelCardData`, HF metadata lookup). Exit: local import through selection session/`InstallPlan`/verification/license, estimator v0 with ranges/`Unknown`, General/Coding profile CLI, contract tests. Both wave exits are required for Phase 1 exit; 1B may start in parallel after M2 where dependencies allow.

## 5. Product and maintenance implications

- A split gives earlier feedback on the host/CLI and security boundaries, reducing the chance of expensive rework discovered only at the end of a large phase.
- It does not reduce Phase 1 scope or change exit criteria; both waves are required.
- It makes progress reporting and review checkpoints clearer (1A and 1B completion records).
- It requires discipline to keep the shared contracts (protocol, storage, selection) consistent; the canonical docs and contract tests own that.

## 6. Dependencies

- Depends on **D-01, D-02, D-03** being approved (this brief).
- **S-3/D-07** is on the critical path for schema v1 freeze; **S-1/D-05** for M4; **S-2/D-06/D-21** for M6; **D-15** for M1-06/M6-02; **D-09** for M5; **D-04** for M4 packaging.
- **D-16…D-20** are Phase 2; D-08/D-10/D-12/D-14/D-24 are later gates.

## 7. Recommended option

**Option B — split execution into Wave 1A (core host/CLI foundation) and Wave 1B (model intelligence/selection pipeline), both required for Phase 1 exit, with S-3 first before schema v1 freeze.**

## 8. Explanation of the recommendation

Phase 1 is intentionally broad (~60 tasks, three spikes, three desktop OSes, security and
cross-platform evidence). A single end-of-phase gate maximizes the risk that a late-found
contract or schema issue forces rework across the whole phase. Splitting execution into 1A
and 1B gives an earlier, testable host/CLI vertical slice while keeping the model-selection
work (M3) a first-class deliverable. Starting S-3 before the schema freeze and running S-1/S-2
in parallel with M1/M2 resolves the highest-impact unknowns before the milestones that depend
on them.

## 9. Exact decision requiring owner approval

> **Approve D-23:** Execute Phase 1 as **two required execution waves** — **1A** (core host/CLI foundation: M0, M1 core, M2 + spikes, M4, M5, M6, M7 core) and **1B** (model intelligence/selection pipeline: M3 hardware profile, local import, estimator v0, selection/preflight/verification/license, profile CLI, `ModelCardData`, HF metadata) — with both waves required for Phase 1 exit, S-3 completed before the M1-04 schema v1 freeze, and S-1/S-2 gating M4/M6 respectively. *(Alternative: execute M0–M7 as one phase; the dependency gates remain the same.)*

---

## Approval record (to be completed by the owner)

| Decision | Owner choice | Date | Notes |
|---|---|---|---|
| D-01 Core license | ☐ Approve Apache-2.0 ☐ MIT ☐ GPL-3.0 ☐ Dual MIT/Apache-2.0 ☐ Defer | | |
| D-02 Platform priorities | ☐ Approve ADR-0014 ☐ Other (specify) ☐ Defer | | |
| D-03 Phase 1 scope | ☐ Approve recommended scope (incl. ADR-0018 subset) ☐ Minimal core only ☐ Other (specify) ☐ Defer | | |
| D-23 Execution waves | ☐ Split 1A + 1B (recommended) ☐ One phase ☐ Defer | | |

**After owner approval:** update `OPEN_DECISIONS.md`, flip the corresponding ADR statuses
(ADR-0013, ADR-0014) and readiness/roadmap/backlog status, then begin Phase 1 M0/M1 and
schedule S-3/S-1/S-2. Until then, the four decisions remain **Open** and no status is changed
by this brief.
