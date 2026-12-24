# Veyra — Non-Goals

- **Status:** Phase 0 baseline (2026-12-24)
- **Related:** [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md), [ARCHITECTURE.md](ARCHITECTURE.md)

Non-goals are things Veyra deliberately does **not** aim to do in the initial product or
its architecture. They exist to prevent scope creep and to make trade-offs explicit. Each
non-goal names what would have to change for it to be revisited.

## Product non-goals

| ID | Non-goal | Rationale | Revisit condition |
|---|---|---|---|
| NG-01 | **A cloud-hosted assistant or mandatory account.** | Contradicts local-first and user-controlled data. | Only as a strictly optional, separate integration that never becomes required for core function. |
| NG-02 | **A hosted model API reseller or general multi-provider chat client.** | Veyra is a local assistant; cloud model routing is not core. | An explicit owner decision and separate feature design. |
| NG-03 | **Enterprise fleet management, multi-tenant hosting, SSO/RBAC.** | Single-user host is the initial assumption; enterprise features distort the threat model and UX. | Post-initial product, likely separate edition. |
| NG-04 | **Training or fine-tuning models.** | Inference and orchestration are the product; training needs different hardware and UX. | Never in the initial product; possibly a separate tool. |
| NG-05 | **A general-purpose model hub/marketplace competing with Hugging Face.** | Veyra consumes model sources; it does not host weights. | A later curated discovery layer over existing sources at most. |
| NG-06 | **An operating-system assistant replacement on every platform.** | Platform assistant roles and buttons are optional, inconsistent and permission-gated. | Where supported, via Quick Invoke integrations — never as a guarantee. |
| NG-07 | **Always-on wake-word listening on iOS or background-restricted Android.** | OS policy forbids or heavily restricts persistent background microphone use; promising it would be dishonest. | Only if platform APIs change and a compliant design exists. |
| NG-08 | **Companions in the initial product.** | Explicitly a future optional presentation layer; must not delay or couple to the assistant core. | Phase 5+ after the core and clients are stable. |
| NG-09 | **A plugin marketplace that executes untrusted third-party code in-process.** | Supply-chain and permission risk; core stays explicit and auditable. | Only with a signed, capability-scoped, out-of-process extension model and security review. |
| NG-10 | **Guaranteed "100% private", "anonymous", or "untraceable" operation.** | The architecture cannot control the OS, network observers, third-party models or user-installed software. | Never as a claim; improve technical guarantees instead. |
| NG-11 | **Proprietary lock-in of privacy, security or core local inference.** | Violates the free-core principle. | Never. |
| NG-12 | **Payments, subscriptions or license enforcement in the initial product.** | No Pro product exists yet; adding billing now would be premature complexity. | When a Pro offering is actually defined. |
| NG-13 | **Perfect model-quality ranking or a single "best model" verdict.** | Quality depends on task, hardware, quantization and changing model releases. | Continuous improvement through measured benchmarks; always show trade-offs. |
| NG-14 | **Reimplementing inference kernels from scratch.** | Mature runtimes exist; Veyra's value is orchestration, safety and integration. | Never as a goal; adapters only. |
| NG-15 | **Supporting every model architecture on day one.** | Each runtime/format has different support; pretending otherwise misleads users. | Compatibility is declared per adapter and model, with honest "unsupported" states. |
| NG-16 | **Multi-user shared host with per-user isolation.** | Initial storage and permission model assumes one owner per host. | A future design with separate data partitions and OS-level accounts. |
| NG-17 | **Distributed inference in Phases 1–3.** | Premature; centralized host–client must work first. | Phase 6+ with its own design and ADRs. |
| NG-18 | **Windows-only, macOS-only or Linux-only design.** | Cross-platform is a core requirement, even though build effort is staged. | Never; platform order can change, platform exclusion cannot. |

## Engineering non-goals

| ID | Non-goal | Rationale |
|---|---|---|
| NG-E1 | **Microservices or a service mesh for the core.** | One modular monolith plus an inference sidecar is simpler, testable and local-first. |
| NG-E2 | **A separate crate for every feature or platform.** | Crate boundaries follow dependency weight and responsibility, not feature count. |
| NG-E3 | **Event sourcing or a distributed message bus.** | Conversation persistence plus an ephemeral event stream is sufficient and simpler. |
| NG-E4 | **Dynamic plugin discovery via filesystem/entry points in the core.** | Loads untrusted code; violates the permission model. |
| NG-E5 | **A JSON/YAML DSL for orchestration logic.** | Logic belongs in typed Rust code; data formats only for configuration and contracts. |
| NG-E6 | **Supporting every inference runtime.** | Two well-tested adapters (managed llama.cpp + OpenAI-compatible HTTP) cover the initial product; others are added only on demand. |
| NG-E7 | **Guaranteeing exact memory-fit predictions without measurement.** | Estimates are labelled; benchmarks calibrate them. |
| NG-E8 | **Native GUIs for every platform from the same codebase with no platform shells.** | Rust + Tauri covers desktop; mobile requires Swift/Kotlin shells for system integrations. |
| NG-E9 | **Building UI, animations, voice activation or model downloaders in Phase 0.** | Phase 0 is research and architecture only. |
| NG-E10 | **Unbounded autonomy for the assistant.** | Tools are permissioned and bounded; no self-modifying or self-installing behavior. |
| NG-E11 | **A custom database engine or encryption scheme.** | Use SQLite and vetted cryptography; evaluate SQLCipher vs app-level AEAD before committing. |
| NG-E12 | **Telemetry-based product analytics by default.** | Conflicts with privacy positioning; any diagnostics are opt-in and redacted. |
