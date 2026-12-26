# Agent Context — Veyra

> Persistent brief for AI agents working in this repository. Loaded via `opencode.json`.
> Keep this file current at the end of every phase and after major decisions.
> Instructions are model-independent; do not assume a particular coding model.

## 0. Resume snapshot (2026-12-26)

- **Phase 1 Wave 1A in progress — M0 COMPLETE (2026-12-24; external CI closure
  2026-12-25); WP-R1 (P1-M2-01) COMPLETE (2026-12-25); WP-R2 (P1-M1-04/P1-M1-05 storage
  baseline + docs reconciliation) COMPLETE (2026-12-25); S-2/WP-R3B pairing/TLS/local-admin
  investigation COMPLETE (2026-12-26) — CONDITIONAL GO (55/55 isolated harness tests +
  38/38 independent Python reference checks; host-first confirmation retained/offline-
  enumeration hypothesis retracted; ADR-0010 remains Proposed; D-06 and D-21 remain OPEN;
  spake2 RUSTSEC-2026-0620/provider/schema/contract/native conditions; no production
  pairing/TLS/auth code); owner decisions recorded 2026-12-25 — D-15 approved, D-22
  approved, D-07 conditionally approved (Option A SQLCipher direction; NOT closed;
  ADR-0011 remains Proposed).** The Cargo workspace exists: ten library crates +
  two binaries (ADR-0001), `Cargo.lock`, `rust-toolchain.toml` (MSRV 1.95.0), `deny.toml`,
  `clippy.toml`, `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md`, `licenses/` verbatim upstream
  texts, architecture guard tests, CI/release workflows, the M0 report
  [reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md) plus
  [reviews/PHASE_1_M0_CLOSURE_UPDATE.md](reviews/PHASE_1_M0_CLOSURE_UPDATE.md). Wave 1A
  state (see [reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md)):
  **M1-01/02/03/07/08 implemented** in `veyra-core`/`veyra-protocol` (domain, ports, wire
  contracts); **M1-04/M1-05 complete (WP-R2)** — `veyra-storage` provisional, unfrozen
  SQLite schema v1, migrations, repositories, `ExportBundle` in `veyra-core::export`,
  passphrase-encrypted backup/export archive (isolated from database at-rest encryption) and
  delete cascades; **schema v1 is NOT frozen and the live database is plaintext at rest**
  (no `StorageCipher` implementation, no SQLCipher feature/dependency; D-07 is conditionally
  approved but NOT closed, so schema v1 freeze and real user data remain blocked; 57 storage
  tests [reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](reviews/PHASE_1_WP_R2_STORAGE_REPORT.md));
  **M1-06 complete with conditions (2026-12-25)** — `veyra-platform` implements OS
  secure-storage adapters (Windows Credential Manager local persistence, macOS login
  Keychain, Linux Secret Service), explicit `VYRSMET1`/`VYRKEY01` Argon2id + XChaCha20-Poly1305
  wrapped file fallback (Linux/macOS; Windows fail-closed pending owner-only ACL hardening),
  fail-closed selection, capability reporting, fake/mock and real Linux Secret Service tests
  (see [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md));
  **M2-01 complete (WP-R1)** — `veyra-inference`: internal
  `RuntimeBackend`, pass-through `RuntimeManager` implementing `InferenceRuntime`,
  testing-only `MockBackend` and shared contract suite passing on mock (19 inference tests
  [reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md)).
  **S-1/S-3 spike reports complete** (conditional GO/recommendation; ADR-0009/0011 remain
  Proposed; D-05 open; D-07 conditionally approved but not closed); **S-2/WP-R3B
  investigation complete (2026-12-26) — CONDITIONAL GO** ([reviews/WP_R3B report](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md);
  isolated harness 55/55 + independent Python reference 38/38; fixtures under
  `docs/reviews/fixtures/`; host-first confirmation retained; `spake2 0.4.0` fails cargo-deny
  advisories `RUSTSEC-2026-0620`/curve25519-dalek 4.1.3; provider `aws-lc-rs` unvalidated;
  D-06/D-21 OPEN; ADR-0010 Proposed; D-22 approved 2026-12-25 implementation pending; no
  production pairing/TLS/auth code). **M1 and M2 are not complete**; no production
  llama.cpp adapter, pairing implementation, `StorageCipher`/database encryption, engine, host
  service, CLI commands or UI exist. Remote M0 CI run #1 (`51626324679`) on commit `8ffe06c`
  concluded `success` (attempt 4; six executed jobs succeeded, two skipped by design);
  `windows-2025` is a Windows Server 2025 proxy, not Windows 11 verification, and
  `macos-15` CI is not M7 native evidence. **CI run #2 (`51824249881`) on `d3385aa` failed
  four Rust 1.100.1 quality jobs on Clippy while Rust 1.95.0 and cargo-deny passed; the
  remediation commit (`4c5bd3d`) was pushed by the owner and remote CI was verified
  successful (owner-confirmed) — see
  [reviews/CI_CLIPPY_REMEDIATION.md](reviews/CI_CLIPPY_REMEDIATION.md).** M1-06 local
  implementation/verification is complete with conditions; its commit is not yet pushed and
  remote CI for M1-06 is not yet verified. WP-R3B report/fixture commit is local, not pushed;
  remote CI pending. See the owner decision record
  [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)
  and pre-approval brief
  [reviews/SECURITY_OWNER_DECISION_BRIEF.md](reviews/SECURITY_OWNER_DECISION_BRIEF.md).
- **Phase 0 finalized; owner approvals recorded 2026-12-24:** D-01 Apache-2.0 core license
  (ADR-0013); D-02 platform priorities — Windows 11 x64, Linux x64 Ubuntu 24.04
  primary/22.04 where practical, macOS 14+ Apple Silicon primary/Intel best-effort; future
  clients Android then iOS/iPadOS (ADR-0014); D-03 Phase 1 scope with conditions (ADR-0019);
  D-23 execution waves 1A/1B (ADR-0019). See
  [reviews/PHASE_0_FINALIZATION_REPORT.md](reviews/PHASE_0_FINALIZATION_REPORT.md).
- **Owner decisions recorded 2026-12-25 (governance/compliance only; no implementation):**
  **D-15 approved** — OS secure storage primary (Windows appropriate native secure storage,
  macOS Keychain, Linux Secret Service); fallback = versioned Argon2id +
  XChaCha20-Poly1305 passphrase-wrapped key in owner-only file outside DB; pairing secrets
  memory-only; production storage fails closed with no approved key source; plaintext is not
  an ordinary production fallback; no development-only unencrypted mode is implemented.
  **M1-06 storage implementation complete with conditions 2026-12-25** (Windows file
  fallback fail-closed pending ACL hardening; macOS extended ACL check and native
  Windows/macOS keychain evidence remain; M6-02 owns unlock UX/passphrase strength).
  **D-22 approved** — no central escrow/undocumented
  backdoor; host key mismatch fails closed; explicit local-admin reset creates new key,
  HostId and SPKI; previously paired devices revoked and must re-pair; optional
  user-controlled encrypted identity backup future; keep database encryption, host identity,
  device identity and backup keys separate; distinguish data restoration from host identity
  restoration. **D-07 conditionally approved (NOT closed; ADR-0011 remains Proposed)** —
  Option A SQLCipher Community Edition via `rusqlite` `bundled-sqlcipher`; XChaCha20-Poly1305
  for future retained audio/attachments; existing `VYRARCH1` archive separate. Mandatory
  conditions: verify exact SQLCipher/`sqlcipher-src` licensing; inventory bundled components
  and licenses; include required copyright notices/complete license text/conditions/
  disclaimers; record additional dependency notices; narrowly scoped `cargo-deny` policy;
  pin selected dependency version; complete key-check and cryptographic hardening design;
  resolve D-15/D-22 before real user data; preserve Windows/macOS build verification and
  M7 native evidence. **Verification 2026-12-25:** intended chain `rusqlite 0.44.0` →
  `libsqlite3-sys 0.41.0` → `sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`
  (pinned `=421.0.0`; SQLCipher 4.21.0, SQLite 3.54.1, LibTomCrypt 1.18.2); license
  expression `MIT AND BSD-3-Clause AND blessing AND WTFPL`; verbatim notices/texts in
  [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) and `licenses/`; narrow `deny.toml`
  exception for `sqlcipher-src =421.0.0` only. **Outstanding:** key-check/hardening design,
  actual activation/lockfile pin, local `cargo-deny` run (tool unavailable locally),
  Windows/macOS builds and M7-06 native evidence. Do not silently switch to Option B.
  See [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md).
- **Authorization now:** M1 core, M2 runtime abstraction + spikes S-1/S-2/S-3 remain
  authorized according to their existing dependencies; WP-R1 completed P1-M2-01 and WP-R2
  completed P1-M1-04/P1-M1-05 (provisional baseline); **M1-06 secret-storage implementation
  complete with conditions 2026-12-25**; M1 remains incomplete — schema freeze (D-07
  conditionally approved but NOT closed) and M1-06 conditions (Windows ACL hardening, macOS
  ACL check, native Windows/macOS keychain evidence, M6-02 unlock UX) are outstanding.
  **Wave 1B (M3) is NOT YET
  authorized** — starts after M2 and M1 schema freeze (S-3 complete; D-07 conditions closed
  and ADR-0011 accepted), with D-18 provisional constants before M3-08. **Milestones M4–M7
  remain gated** by their listed spikes/decisions (S-1 + D-05 before M4; **S-2/WP-R3B
  evidence complete with CONDITIONAL GO (2026-12-26), D-06 + D-21 still OPEN and ADR-0010
  Proposed before M6**, plus WP-R3B conditions; M1-06 conditions and D-22 implementation at
  M6/M7; D-09 before M5-07). **Phase 1 completion is NOT YET authorized.** See [PHASE_0_READINESS.md](PHASE_0_READINESS.md) §5
  and [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md) for gates.
- **Remaining gates:** **D-07 conditionally approved 2026-12-25 but NOT closed — mandatory
  conditions (exact licensing/notice/deny verification, activation/lockfile pin, key-check/
  hardening design, Windows/macOS builds/M7-06 native evidence) and ADR-0011 acceptance
  remain before M1-04 schema v1 freeze, real user data and M7; schema v1 NOT frozen**;
  D-15 approved and D-22 approved 2026-12-25; M1-06 D-15 storage implementation complete
  with conditions (Windows ACL-hardened fallback, macOS ACL check, native Windows/macOS
  keychain evidence, M6-02 unlock UX outstanding); D-22 implementation remains M6/M7;
  S-1 + D-05 before M4 (+ D-04 packaging); **S-2/WP-R3B complete CONDITIONAL GO (2026-12-26),
  D-06 + D-21 still OPEN; WP-R3B conditions (spake2 RUSTSEC-2026-0620/PAKE audit, aws-lc-rs/
  provider validation, memory-only pairing schema, contract/DTO alignment, secret DTO/
  zeroization, local-admin host pinning/reset bootstrap, client one-shot/no-retry, native
  evidence) before M6**; D-09 before M5-07; D-18 before M3-08. Phase 2 decisions D-08, D-10,
  D-12, D-16…D-20, D-24 remain open. See
  [OPEN_DECISIONS.md](OPEN_DECISIONS.md) (D-01…D-24). P1-DEC-04 resolved in M0 (edition
  2024, MSRV 1.95, toolchain 1.95.0, stable 1.100.1 CI).
- **Addendum + closure review + owner approvals complete (2026-12-24):** [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md)
  specifies General/Coding Assistant profiles, independent optional voice input (STT) and
  voice output (TTS) as separate components, hardware-based and manual HF selection modes,
  model-card contract, resource estimation with ranges/confidence, installation/verification
  workflow, separated model-intelligence responsibilities and target-device scoping.
  Accepted ADRs: 0001–0008, 0005 Amendment 1, 0013 (Apache-2.0), 0014 (platforms), 0015,
  0018, 0019 (Phase 1 scope/waves); remaining Proposed: 0009–0012, 0016, 0017.
- **Spikes required before dependent milestones:** S-1 llama.cpp sidecar (before M4), S-2
  pairing/TLS crypto + local-admin auth prototype (before M6), S-3 SQLCipher vs AEAD
  (**before M1-04 schema v1 freeze** / M7 / real user data). S-1 and S-3 spike reports are
  complete (2026-12-25; ADR-0009/0011 remain Proposed — D-05 open; D-07 conditionally
  approved Option A direction but NOT closed; mandatory conditions outstanding); **S-2/WP-R3B
  investigation complete (2026-12-26) — CONDITIONAL GO** (55/55 isolated harness + 38/38
  independent Python reference; conditions listed; D-06/D-21 OPEN; ADR-0010 Proposed; D-22
  approved 2026-12-25, implementation pending).
- **Phase 1 task list:** [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md) (M0–M7).
- **Environment observed at M0:** Linux x86_64 (Ubuntu 26.04.1 local; CI baseline Ubuntu
  24.04), 8 logical CPUs, 18 GiB RAM, NVIDIA GeForce MX250 (2 GiB VRAM), Rust 1.95.0 pinned
  + stable 1.100.1 at `~/.cargo/bin` (not on non-interactive `PATH`), `cargo-deny` 0.22.3
  and `cargo-cyclonedx` 0.5.10 used from `/tmp/opencode`, `graphify` 0.9.115, Obsidian vault
  config present. Global OpenCode config and the Python Desktop Release Auditor project were
  not modified.

## 1. What Veyra is

Cross-platform personal AI assistant: local inference, user-controlled data,
hardware-aware model recommendations, cross-OS interoperability. Rust-first. Free/open-source
core with optional future Pro. Initial architecture: centralized **host** (owns data and
inference) + **clients** (CLI, desktop, mobile). Slogan: "Private by design. Local by
default."

Three product components: **Veyra Assistant** (core), **Veyra Quick Invoke** (optional
invocation; Phase 4), **Veyra Companions** (optional characters/productivity; Phase 5).
Quick Invoke and Companions are not Phase 1 targets.

## 2. Architecture at a glance

- **Workspace:** modular monolith in one Cargo workspace (M0 skeleton created). Crates:
  `veyra-core`, `veyra-protocol`, `veyra-engine`, `veyra-inference`, `veyra-hardware`,
  `veyra-models`, `veyra-storage`, `veyra-platform`, `veyra-host`, `veyra-client`; binaries
  `apps/veyra-hostd`, `apps/veyra-cli`; Phase 2 `apps/veyra-desktop` (Tauri v2 proposed).
  M0 scaffolding: `VeyraError` skeleton + `FakeClock`/`FakeIdGenerator` in `veyra-core`;
  `logging::init_logging` in `veyra-platform`. **Wave 1A update (2026-12-25):** `veyra-core`
  now holds the M1 domain types, ports and in-memory fakes; `veyra-protocol` holds the v1
  DTO/event/SSE/error/pairing contracts; `veyra-platform` holds path/OS-info/secure-random/
  capability reporting plus OS secure-storage secret storage and explicit D-15 wrapped
  fallback (M1-06 complete with conditions); `veyra-inference` holds the internal
  `RuntimeBackend`, pass-through `RuntimeManager`, testing-only `MockBackend` and shared
  contract suite; `veyra-storage` holds the provisional unfrozen SQLite schema v1, migrations,
  repositories, export/passphrase archive baseline (plaintext at rest; no `StorageCipher`).
  `veyra-engine`, `veyra-hardware`, `veyra-models`, `veyra-host`, `veyra-client` and both
  binaries remain M0 skeletons. Architecture guard tests live in
  `crates/veyra-core/tests/architecture.rs`.
- **Engine depends only on `veyra-core` ports.** Runtime adapters live in `veyra-inference`.
- **Initial inference (proposed, ADR-0009):** managed `llama-server` (llama.cpp) sidecar over
  loopback HTTP with per-launch token and built-in tools/UI/MCP disabled; generic
  OpenAI-compatible adapter for external local servers (Ollama/LM Studio/mistral.rs/vLLM);
  mock runtime for tests. No FFI linkage to llama.cpp.
- **Host–client (proposed, ADR-0010):** TLS 1.3 (rustls) + pinned host cert, Ed25519 device
  keys, QR high-entropy secret or SPAKE2 short code, per-device scopes, SSE streaming with
  `Last-Event-ID` resume, mDNS discovery + manual fallback, loopback default / LAN opt-in,
  no remote exposure by default.
- **Storage (accepted, ADR-0006):** SQLite via `rusqlite`, WAL, forward-only migrations;
  model identity (`mid_<sha256>`, immutable) vs installation/display name vs assistant
  profile; secrets in OS secure storage; encryption at rest — D-07 conditionally approved
  Option A SQLCipher direction 2026-12-25 but NOT closed (ADR-0011 remains Proposed;
  mandatory licensing/hardening/cross-platform conditions outstanding; schema v1 unfrozen;
  provisional baseline plaintext at rest, no `StorageCipher` implementation); D-15/D-22
  approved 2026-12-25; M1-06 D-15 secret-storage implementation complete with conditions,
  D-22 reset/recovery remains M6/M7.
- **Security (accepted, ADR-0007):** deny-by-default tools/permissions, model output and
  model files untrusted, format allowlist (no pickle), pinned revisions + SHA-256/hash-source
  provenance, redacted logs, no telemetry by default. Closure review added: local-admin
  authentication (D-21, loopback is not auth), origin-device binding for permission/cancel,
  host-level `/v1/events`, idempotency storage, encrypted backups, HF token redirect strip,
  local-path import restricted to local admin/configured dir, sidecar token never in argv.
- **Key contract corrections (closure review):** canonical selection order choose → estimate
  → preflight → confirm → persisted `InstallPlan` (by `ConfirmationId`) → download/import →
  verify → register; `CandidateRef` vs `ModelIdentity` (manifest + `hash_source`); tagged
  `TargetDeviceRef` (Host/Device + profile snapshot); single `ModelSource`; `RuntimeManager`
  implements engine-facing `InferenceRuntime`; `veyra-models` depends only on `veyra-core`.
- **Model selection/onboarding (addendum, proposed):** `ModelRole` (`llm`, `stt`, `tts`,
  `embedding`); General/Coding assistant profiles with independent voice toggles default off;
  hardware-based auto/manual candidates + manual HF search with the same mandatory
  validation; model-card contract with ranges/confidence/EstimateSource labels; explicit
  confirmation before download; resumable download → verification → registration; pure
  versioned `ResourceEstimator` and `RecommendationEngine` taking a `TargetDeviceRef`;
  discovery/estimation/recommendation/selection/download/verification/management/runtime
  kept logically separate (ADR-0015). No UI/downloader/voice pipeline implemented in Phase 0.

## 3. Canonical documents (quick map)

- Product: [PROJECT_BRIEF.md](PROJECT_BRIEF.md), [PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md),
  [PRODUCT_SCOPE.md](PRODUCT_SCOPE.md), [NON_GOALS.md](NON_GOALS.md), [ROADMAP.md](ROADMAP.md)
- Architecture: [ARCHITECTURE.md](ARCHITECTURE.md), [SYSTEM_COMPONENTS.md](SYSTEM_COMPONENTS.md),
  [RUST_WORKSPACE_DESIGN.md](RUST_WORKSPACE_DESIGN.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md),
  [DATA_FLOW.md](DATA_FLOW.md), [STORAGE_DESIGN.md](STORAGE_DESIGN.md)
- Research: [INFERENCE_RUNTIME_RESEARCH.md](INFERENCE_RUNTIME_RESEARCH.md),
  [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md),
  [MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md),
  [HARDWARE_PROFILING_RESEARCH.md](HARDWARE_PROFILING_RESEARCH.md),
  [CROSS_PLATFORM_RESEARCH.md](CROSS_PLATFORM_RESEARCH.md),
  [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md), [LICENSING_RESEARCH.md](LICENSING_RESEARCH.md)
- Governance: [THREAT_MODEL.md](THREAT_MODEL.md), [RISK_REGISTER.md](RISK_REGISTER.md),
  [ASSUMPTIONS.md](ASSUMPTIONS.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md),
  [ADR_INDEX.md](ADR_INDEX.md) + `adr/`
- Planning/review: [PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md), [PHASE_0_READINESS.md](PHASE_0_READINESS.md),
  [reviews/PHASE_0_CLOSURE_REVIEW.md](reviews/PHASE_0_CLOSURE_REVIEW.md),
  [reviews/PHASE_0_OWNER_DECISION_BRIEF.md](reviews/PHASE_0_OWNER_DECISION_BRIEF.md),
  [reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md),
  [reviews/PHASE_1_M0_CLOSURE_UPDATE.md](reviews/PHASE_1_M0_CLOSURE_UPDATE.md),
  [reviews/SECURITY_OWNER_DECISION_BRIEF.md](reviews/SECURITY_OWNER_DECISION_BRIEF.md),
  [reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md),
  [reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md),
  [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md), [licenses/README.md](../licenses/README.md),
  [status/CURRENT_STATUS.md](status/CURRENT_STATUS.md), [phases/PHASE_0_FOUNDATION.md](phases/PHASE_0_FOUNDATION.md)
- Process: [ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md), [Home.md](Home.md)

## 4. Non-negotiables for any agent session

1. Do not implement beyond the authorized phase. Phase 1 owner approvals D-01, D-02, D-03,
   D-23 (2026-12-24) and D-15/D-22 (2026-12-25) are recorded; D-07 is conditionally approved
   (2026-12-25) but NOT closed — ADR-0011 remains Proposed, schema v1 remains unfrozen and
   no encryption/real user data is authorized until mandatory conditions are resolved. M0 is
   complete; M1 core/M2/spikes are authorized; Wave 1B/M3 and gated milestones M4–M7 require
   their gates.
2. Do not claim privacy/security guarantees the architecture cannot enforce; follow
   SECURITY_RESEARCH §7.1 wording guidance.
3. Never silently turn an assumption or open decision into a decision. Use ADRs and the
   registers.
4. No cloud dependency in essential functionality; no telemetry by default; loopback default.
5. Deny-by-default tools/permissions; no shell/destructive tools in Phase 1 without design
   and security review.
6. Keep model identity immutable and separate from display names and assistant profiles;
   STT, LLM and TTS are separate optional components; voice input/output are independent and
   default off; never auto-download or bypass validation in manual selection.
7. Update authoritative docs, ADRs, status, Obsidian links in the same change; refresh
   Graphify when code exists.
8. Do not modify global OpenCode configuration or the Python Desktop Release Auditor project.

## 5. Next action

M0 is complete; WP-R1 completed P1-M2-01 and WP-R2 completed P1-M1-04/P1-M1-05 as a
provisional, unfrozen, plaintext-at-rest baseline (2026-12-25); **M1-06 D-15 secret-storage
implementation is complete with conditions (2026-12-25)** — see
[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md).
**M1 and M2 are not complete** (M1 remains blocked on the D-07/schema-freeze gate and M1-06
conditions; **S-2/WP-R3B investigation is complete (2026-12-26) with CONDITIONAL GO —
see [reviews/WP_R3B report](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md)**; ADR-0009/
0010/0011 remain Proposed; D-06 and D-21 remain OPEN; D-07 conditionally approved but NOT
closed). Owner decisions were recorded 2026-12-25: **D-15 approved, D-22 approved, D-07
conditionally approved** — see
[reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md);
no database encryption/recovery implementation is authorized by that record.

M1-06 remaining conditions/verification: owner push + remote CI verification of the M1-06
commit (owner handles all pushes); Windows owner-only ACL/reparse-point hardening before
enabling Windows file fallback (currently fail-closed) and native Windows 11 macOS 14+
keychain/fallback evidence (M7-06); macOS extended-ACL checking; M6-02 passphrase-strength
and unlock UX; D-22 host-key reset/revocation/re-pair/recovery implementation remains M6/M7;
resolve the schema-visible `host_identity.key_storage` label/key-metadata question before
schema v1 freeze. **S-2/WP-R3B is now complete (2026-12-26) with CONDITIONAL GO** — next
owner actions: push M1-06 and WP-R3B commits + verify remote CI (owner handles all pushes);
review report/conditions and decide D-06/D-21; resolve the `spake2` RUSTSEC-2026-0620 advisory
and TLS `aws-lc-rs` provider/build validation; reconcile memory-only pairing schema and
contract/DTO additions; close WP-R3B and M1-06 conditions before M6. **No M6/Wave 1B/M4–M7
work is authorized.** Before any SQLCipher/M7-01
activation, complete D-07 condition 7 (key-check and cryptographic hardening design),
activate/pin the dependency, run `cargo-deny` (WP-R3A local 0.22.2 check passed; remote CI
must verify), verify `sqlcipher-src 422.0.0` is not graphed by default-feature CI, and
complete Windows/macOS builds plus M7-06 native evidence; schema v1 must remain unfrozen
until D-07 is closed and ADR-0011 accepted. D-06/D-21 remain open.

Gates: D-07 conditionally approved but NOT closed — mandatory conditions + ADR-0011
acceptance before schema v1 freeze / real user data / M7 (current live database is plaintext
at rest and stores no real user data; no `StorageCipher` exists); S-1 + D-05 before M4;
**S-2/WP-R3B complete CONDITIONAL GO (2026-12-26), but D-06 + D-21 remain OPEN and WP-R3B
conditions (PAKE advisory/provider/schema/contract/UX/native evidence) must close before
M6**; D-15/D-22 approved 2026-12-25 — M1-06 storage implementation
complete with conditions, D-22 and M6-02/M6/M7 remain; D-09 before M5-07; D-18 before M3-08.
Read
[PHASE_1_BACKLOG.md](PHASE_1_BACKLOG.md),
[reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md),
[reviews/PHASE_1_WP_R2_STORAGE_REPORT.md](reviews/PHASE_1_WP_R2_STORAGE_REPORT.md),
[reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md](reviews/PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md),
[reviews/CI_CLIPPY_REMEDIATION.md](reviews/CI_CLIPPY_REMEDIATION.md),
[reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](reviews/PHASE_1_WP_R1_M2_RECOVERY_REPORT.md),
[reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md](reviews/PHASE_1_WAVE_1A_RECOVERY_REPORT.md),
[reviews/PHASE_1_M0_COMPLETION_REPORT.md](reviews/PHASE_1_M0_COMPLETION_REPORT.md),
[PHASE_0_READINESS.md](PHASE_0_READINESS.md) §5,
[MODEL_SELECTION_AND_ONBOARDING.md](MODEL_SELECTION_AND_ONBOARDING.md),
[OPEN_DECISIONS.md](OPEN_DECISIONS.md) and
[ENGINEERING_CONVENTIONS.md](ENGINEERING_CONVENTIONS.md) before writing code. Never start
dependent implementation on an unresolved decision or before its spike evidence.
