# Veyra — Risk Register

- **Status:** Phase 0 register (2026-12-24); owner decision update 2026-12-25 — D-15 and D-22 approved, D-07 conditionally approved (Option A SQLCipher direction; NOT closed; ADR-0011 remains Proposed); residual risks updated below and in [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)
- **Related:** [THREAT_MODEL.md](THREAT_MODEL.md), [ASSUMPTIONS.md](ASSUMPTIONS.md), [OPEN_DECISIONS.md](OPEN_DECISIONS.md), [PHASE_0_READINESS.md](PHASE_0_READINESS.md), [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)

Scores: Likelihood (L) and Impact (I) each 1–5; Score = L × I. This is an engineering risk
register, not a security threat list (security threats live in
[THREAT_MODEL.md](THREAT_MODEL.md)). Review at every phase boundary.

| ID | Risk | L | I | Score | Mitigation / response | Owner | Trigger / review |
|---|---|---|---|---|---|---|---|
| R-01 | Inference runtime fragmentation and churn (llama.cpp/mistral.rs/Candle APIs and behavior change quickly) | 4 | 3 | 12 | Runtime adapter port; managed sidecar isolation; contract tests; pin runtime version per release; capability negotiation | Architect | Every adapter change / Phase 1 spike S-1 |
| R-02 | llama.cpp sidecar approach fails a key criterion (tool calling, streaming, GPU probing, packaging) | 2 | 4 | 8 | Spike S-1 before ADR-0009 acceptance; fallback evaluation of mistral.rs or in-process Candle | Architect | Spike S-1 |
| R-03 | Hardware detection is inaccurate (VRAM rounding, hybrid GPUs, unified memory, VMs) leading to bad recommendations/OOM | 4 | 3 | 12 | Confidence/source per field; backend probing; conservative headroom; OOM recovery; benchmark calibration; user override | Architect | Phase 1 hardware tests; Phase 2 benchmarks |
| R-04 | Memory-fit estimates are wrong until benchmark calibration exists | 4 | 3 | 12 | Label estimates; calibrate with Phase 2 benchmarks; conservative defaults; clear fit classes | Architect | Phase 2 |
| R-05 | Cross-platform build/packaging complexity (CUDA/Vulkan/ROCm matrix, SQLCipher/OpenSSL, WebView, signing/notarization, mobile) | 4 | 4 | 16 | Sidecar avoids C++ linkage; CPU/Metal baseline first; feature-gated SQLCipher; CI matrix from M0; package per platform in dedicated milestones; **D-07 conditional direction (2026-12-25) requires Windows/macOS builds and M7-06 native evidence; Linux S-3 used system OpenSSL 3.5.5 while Windows needs OPENSSL_DIR or vendored OpenSSL and Apple uses CommonCrypto/OpenSSL** | Architect + owner | Phase 1 M1/M7 / Phase 2 packaging |
| R-06 | Model supply-chain compromise (malicious GGUF/template/dependency/runtime binary) | 3 | 5 | 15 | Format allowlist; pinned revision + SHA-256; sidecar isolation; cargo-deny/advisories; runtime binary verification (D-04); no pickle | Security reviewer | Phase 1 ingestion + every dependency/runtime update |
| R-07 | Prompt injection leads to harmful tool action or data exfiltration | 4 | 4 | 16 | Deny-by-default tools; schema validation; explicit approval for high-risk actions; no network/shell tools by default; audit; clear prompts | Architect + security | Every tool addition |
| R-08 | Host LAN exposure or pairing flaw lets an attacker in | 2 | 5 | 10 | Loopback default; LAN opt-in; TLS + pinning + PAKE/QR; short-lived pairing; rate limits; scope checks; security tests; **WP-R3B S-2 completion (2026-12-26):** host-first SPAKE2 confirmation retained; offline-enumeration hypothesis retracted; ≤5 atomic claims; code-mode shared_ctx excludes pairing_id; host_nonce pending-claim binding; strict canonical/client verification; **open conditions:** `spake2 0.4.0` RUSTSEC-2026-0620/curve25519-dalek 4.1.3 and unaudited/non-constant-time; provider `aws-lc-rs`/CMake/PQ unvalidated; D-06 OPEN; no native Windows/macOS evidence; client one-shot/no-retry and host confirmation UX pending | Security reviewer | Phase 1 pairing implementation / D-06 |
| R-09 | Mobile platform restrictions make promised invocation features impossible or inconsistent (background mic, assistant role, Action Button) | 4 | 3 | 12 | Treat all invocation as optional capabilities; no background wake-word promises; test on real devices; feature detection + fallbacks | Owner + architect | Phase 3–4 |
| R-10 | App Store / Play Store policy rejects or restricts features (local network, model downloads, assistant role, GPL if chosen) | 3 | 4 | 12 | Permissive license (Apache-2.0); policy review before Phase 3; capability fallbacks; no dynamic executable code | Owner | Phase 3 design |
| R-11 | Model licensing conflicts or missing license metadata mislead users | 3 | 3 | 9 | Surface declared license; require acceptance for gated/non-permissive; user license policy; legal review of UX copy | Owner | Phase 2 model manager |
| R-12 | Scope creep (Companions, Quick Invoke, distributed inference, Pro) delays the core | 4 | 4 | 16 | Phase gates; NON_GOALS; Phase 1 backlog is explicit; owner sign-off for scope changes | Owner | Every phase boundary |
| R-13 | Over-modularization or over-engineering slows delivery | 3 | 3 | 9 | Crate list justified by dependency weight; no per-feature crates; no event bus/microservices; review against ADR-0001 | Architect | Phase 1 M0/M1 review |
| R-14 | Dependency supply-chain or license surprise (transitive GPL, unmaintained crate, advisory) | 3 | 4 | 12 | Lockfile; cargo-deny (licenses, advisories, bans, sources); minimal dependency set; review updates; SBOM; **SQLCipher candidate licensing audit recorded (candidate `sqlcipher-src 421.0.0`; `blessing`/`WTFPL` scoped exception for that crate/version only), verbatim notices in `THIRD_PARTY_NOTICES.md`/`licenses/`; cargo-deny unavailable locally must be verified in CI; re-audit third-party `sqlcipher-src` repackaging and OpenSSL provider on every update** | Architect | Every dependency change / release |
| R-15 | Encryption-at-rest approach (SQLCipher vs AEAD) proves costly or breaks cross-platform builds | 3 | 3 | 9 | S-3 complete (Linux x64); owner conditionally approved Option A SQLCipher direction 2026-12-25 (NOT closed); candidate `rusqlite 0.44.0`/`libsqlite3-sys 0.41.0`/`sqlcipher-src 421.0.0` (pinned `=421.0.0`), notices/verbatim texts prepared, narrow `deny.toml` exception for `sqlcipher-src =421.0.0` only; key-check/hardening design, cargo-deny verification, activation/lockfile pin and cross-platform evidence remain; Option B would require owner review/schema implications and must not be silently substituted | Architect + security reviewer | M1-04 schema freeze / M7-01 (blocked while D-07 conditions remain) |
| R-16 | Performance overhead or memory blowups in host/streaming layer | 3 | 3 | 9 | Bounded channels; coalesced SSE; spawn_blocking; single-writer SQLite; baseline measurements in Phase 1 | Architect | Phase 1 load tests |
| R-17 | Documentation/knowledge drift (docs disagree with code or ADRs) | 3 | 3 | 9 | AGENTS.md completion checklist; doc map; ADR-first governance; Obsidian sync; status page with evidence | All contributors | Every change |
| R-18 | No representative benchmark hardware available in Phase 2, leaving recommendations unvalidated | 3 | 4 | 12 | Early hardware plan; user-local benchmarks; conservative confidence labels; community benchmark option | Owner | Phase 2 planning |
| R-19 | Security review capacity is insufficient for trust-boundary changes | 3 | 4 | 12 | Security checklist per phase; security tests; dedicated reviewer subagent; external review before stable release | Owner | Every trust-boundary change |
| R-20 | Owner decisions (license, platform, runtime, encryption, UI) remain unresolved and block Phase 1/2 | 3 | 4 | 12 | Readiness gate lists decisions and deadlines; recommended options recorded; work that does not depend on them starts first; **2026-12-25: D-15 approved, D-22 approved, D-07 conditionally approved (not closed); 2026-12-26 WP-R3B records CONDITIONAL GO for S-2 but D-06/D-21 stay OPEN; ADR-0010 Proposed**; remain open: D-04, D-05, D-06, D-09, D-18, D-21, D-08 and Phase 2/3 decisions | Owner | Phase 1 start / milestone gates |
| R-21 | Local inference quality/speed on modest hardware disappoints users (e.g. 2 GiB VRAM laptops) | 4 | 3 | 12 | Honest hardware profile; recommendations by fit; explain quantization trade-offs; no performance promises; CPU/small-model path | Architect | Phase 1–2 |
| R-22 | Obsidian/Graphify tooling or local vault state interferes with product repository | 2 | 2 | 4 | Tooling gitignored; generated output isolated; canonical docs in `docs/`; no product dependency | Architect | Phase 0/1 |
| R-23 | "Private by design" positioning is overclaimed in marketing/UI | 3 | 4 | 12 | Privacy wording guidance in SECURITY_RESEARCH §7.1; review public copy; state limits clearly | Owner | Every public-facing document/UI |
| R-24 | Platform OS changes break integrations (Wayland portals, Android background rules, Apple privacy prompts) | 4 | 3 | 12 | Capability detection + graceful degradation; real-device tests; version-range claims; periodic re-verification | Architect | Phase 3–4 |
| R-25 | Voice engine fragmentation/licensing: no single Rust engine covers STT+TTS; Piper active successor is GPL-3.0 and old MIT repo archived; Coqui MPL/heavy | 4 | 3 | 12 | D-16 spike; separate STT/TTS adapters; prefer MIT/Apache engines (whisper.cpp, sherpa-onnx, Kokoro); no GPL in-process linking; license recording | Architect + owner | Phase 2 voice work |
| R-26 | Voice resource contention/latency: LLM + STT + TTS loaded concurrently exhaust memory or degrade responsiveness | 3 | 3 | 9 | Profile resource plan includes optional STT/TTS; load-on-demand; memory reservations; estimates labelled | Architect | Phase 2 |
| R-27 | Estimate/uncertainty presentation misleads users or auto-selection picks a poor/incompatible model | 3 | 4 | 12 | Ranges + confidence + EstimateSource labels; explainable ratings; hard filters; explicit confirmation; calibration; D-17/D-18 | Architect + owner | Phase 2 |
| R-28 | Download interruption/corruption or resume tampering; partial model registered | 3 | 3 | 9 | Resumable staging, pinned revision + SHA-256/size check after resume, atomic verification before registration, retry rules | Architect | Phase 2 |
| R-29 | Manual HF search exposes unsupported/unsafe models or users expect validation to be bypassed | 3 | 4 | 12 | Same validation pipeline for both modes; explicit unsupported reasons; no "install anyway" that skips security/integrity; warnings for preference overrides | Architect + security | Phase 1–2 |
| R-30 | Voice privacy incident: raw audio retained/logged or background listening | 3 | 4 | 12 | Default discard after transcription; opt-in retention; mic permission only when used; no background listening in Phase 2; visible indicator where OS provides; redaction | Security reviewer | Phase 2–3 |
| R-31 | Model-card/selection UI inaccessible (swipe-only mobile, keyboard traps) or fails WCAG 2.2 AA | 3 | 2 | 6 | First-class accessible list view; arrow/keyboard navigation; SC 2.5.7 alternative; status messages; accessibility tests | Architect | Phase 2–3 |
| R-32 | Coding Assistant recommendation overpromises: no strong coding model fits modest hardware, or one model cannot serve both profiles well | 3 | 3 | 9 | Honest fit/rating labels; allow one LLM for both profiles; show trade-offs and "no strong match" state; user override | Owner + architect | Phase 2 |
| R-33 | Local-admin authentication gap (loopback treated as OS-user auth) lets local processes open pairing or call admin endpoints | 3 | 5 | 15 | D-21 explicit OS-user-bound local-admin credential or OS peer-credential channel; correct loopback claim; threat T-59; negative tests M6-04; **WP-R3B (2026-12-26):** D-21 remains OPEN; Option A token must be sent only after client pins host SPKI/host_id (loopback port-squatting); token lifecycle/rotation/recovery and UDS/named-pipe squatting/ACL protections required; reset bootstrap when key/local-admin credential unavailable is undecided; same-user malware residual | Security reviewer | Phase 1 M6 / D-21 |
| R-34 | Permission decision/cancel hijack across paired devices | 2 | 4 | 8 | Bind permission/cancel endpoints to originating device or local admin; `origin_device_mismatch` tests | Security reviewer | Phase 1 M5/M6 |
| R-35 | Model download/selection contract drift causes implementation of unsafe flow (stale `/v1/models/install`, local import bypass, missing host events, estimator contradictions) | 4 | 4 | 16 | Closure review corrections applied: canonical selection order, persisted InstallPlan, host `/v1/events`, single ResourceEstimate/ModelSource, local import via selection session; contract tests | Architect | Phase 1 M1/M3 |
| R-36 | Phase 1 scope too large / schedule slips | 4 | 4 | 16 | Execution waves (D-23), M2 runtime abstraction/spikes, separable addendum items; owner may split 1A/1B | Owner + architect | Phase 1 start |
| R-37 | Voice pipeline licensing (espeak-ng/GPL phonemizer) or engine fragmentation discovered late | 3 | 4 | 12 | D-16 spike S-4 inventory of engine+frontend+phonemizer+model licenses; prefer MIT/Apache; no GPL in-process | Architect + owner | Phase 2 voice work |
| R-38 | Mobile platform boundary/notifications/packaging unresolved (Keychain/Keystore, NSD/Bonjour, no cloud push, signing/notarization) | 4 | 3 | 12 | D-24 platform boundary; native PlatformServices/discovery adapters; local/foreground notifications only; Phase 3 signing/packaging; real-device tests | Architect + owner | Phase 2/3 |
| R-39 | Multi-file/split GGUF and missing publisher hashes weaken verification/dedup | 3 | 4 | 12 | Artifact manifest + manifest hash in identity; `hash_source` provenance; explicit acknowledgment for locally computed hashes; fixture tests | Architect | Phase 1 M3 / Phase 2 |

## Decision update (2026-12-25)

- **D-07 conditionally approved — remains a residual risk:** SQLCipher licensing/notice
  obligations, third-party `sqlcipher-src` repackaging supply chain, key-check/hardening
  design (`cipher_memory_security`, extension-loading disablement, SQLCipher stderr
  handling), actual feature activation/lockfile pin, `cargo-deny` verification, Windows/macOS
  builds and M7-06 native evidence are outstanding. Do not silently switch to Option B and
  do not store real user data while conditions remain.
- **D-15 approved — M1-06 implementation complete with conditions; key-loss/operational
  risk remains:** OS secure storage adapters (Windows Credential Manager, macOS Keychain,
  Linux Secret Service) and the explicit `VYRSMET1`/`VYRKEY01` Argon2id + XChaCha20-Poly1305
  owner-only directory fallback are implemented; production fails closed with no approved
  key source and no plaintext/development unencrypted mode exists. WP-R8 (2026-12-28)
  implemented Windows feature-gated owner-only DACL/reparse/path/safe-file hardening and
  macOS extended-ACL verification; Windows fallback remains disabled/fail-closed by default
  pending native Windows 11 runtime verification; native Windows/macOS keychain/fallback
  runtime evidence remains; M6-02 owns passphrase/unlock strength UX. Loss of OS keys/passphrase remains unrecoverable without a user-controlled
  encrypted identity backup (D-22); same-user malware, swap/core dumps and `VYRKEY01`
  rollback remain residual risks.
- **D-22 approved — recovery/operational risk remains:** no escrow or undocumented backdoor;
  host key mismatch fails closed; local-admin reset creates new key/HostId/SPKI and requires
  re-pairing; optional user-controlled encrypted identity backup is future work; data/host/
  device/backup keys remain separate (M1-06 stores distinct key names/store IDs with AAD key
  binding; secret-store directory excluded from exports/backups); reset/re-pair/recovery
  implementation/tests remain pending (M6/M7).
- See [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md)
  §8 for the complete residual-risk list.

## WP-R3B S-2 completion update (2026-12-26)

- **Verdict:** S-2 investigation complete, **CONDITIONAL GO**; [WP-R3B completion report](reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md); ADR-0010 remains **Proposed**; **D-06/D-21 OPEN**; D-22 approved policy/implementation pending; D-15/M1-06 conditions unchanged; D-07 not closed; M6 not authorized.
- **Residual risks/conditions:**
  - **PAKE/dependency:** `spake2 0.4.0` unaudited/non-constant-time/no zeroization/accepts degenerate compressed points; transitive `curve25519-dalek 4.1.3` fails `cargo deny` with **RUSTSEC-2026-0620** (AVX-512 backend; affected 1.1.0–5.0.0). `spake2 0.5.0-pre.0` (curve25519-dalek 5.1.0) is prerelease and needs RNG API adaptation; resolve before M6; no silent waiver.
  - **TLS/provider:** executed evidence is Linux loopback rustls 0.23.49 with `ring`; `aws-lc-rs`/CMake/PQ hybrid unvalidated; production must compile out TLS1.2, verify feature graph, strict SPKI verifier, no tickets/0-RTT/keylog; native Windows/macOS/mobile evidence outstanding.
  - **Protocol/contracts:** host-first confirmation retained; offline-enumeration hypothesis retracted; `shared_ctx` excludes pairing_id; confirm adds `host_nonce` binding; claim adds `protocol_version`; canonical strict validation, credential field binding, client verification checklist, one-shot code entry/no auto-retry, host-side confirmation UX, local-admin host pinning, OS-local reset bootstrap, fresh device key re-pair, secret DTO redaction/zeroization and memory-only schema reconciliation remain conditions/owner decisions.
  - **Test limits:** 55 harness tests + 38 Python reference checks are model/loopback evidence; no HTTP/body/header equality, timing/constant-time measurement, full 10^6 sweep in main harness (independent A1/A2 did sweeps), real DB/WAL/log scan, OS keychain, UDS/named-pipe, real LAN/MITM, fuzzing or formal crypto audit.
- **No status change:** M1 and M2 remain incomplete; Wave 1B/M3 and gated milestones M4–M7 remain gated; no pairing/auth/TLS production implementation exists.

## Top risks requiring attention before/at Phase 1 start

1. **R-05** cross-platform build complexity — mitigate by keeping the workspace buildable on
   all three OSes from the first milestone and avoiding native C++ linkage.
2. **R-07** prompt injection/tool misuse — mitigate by not shipping risky tools in Phase 1
   until the permission gate and tests exist.
3. **R-12** scope creep — Phase 1 backlog and NON_GOALS are the contract.
4. **R-20** unresolved owner decisions — D-01, D-02, D-03, D-23 (2026-12-24), D-15 and D-22
   (2026-12-25) are approved; D-07 is conditionally approved but NOT closed (2026-12-25);
   resolve D-05, D-06, D-04, D-09, D-18, D-21 before dependent milestones; resolve
   D-16…D-20 before Phase 2 selection/voice work.
5. **R-06 / R-14** supply chain — establish `cargo deny`, lockfile and verification from M0.
6. **R-27 / R-29 / R-30** model-selection trust — honest uncertainty labels, no validation
   bypass in manual mode, explicit confirmation, voice privacy defaults; design and test
   these in Phase 1 contracts before Phase 2 UI/downloader.
7. **R-25 / R-37** voice licensing/engine fragmentation — run D-16 spike before committing to
   STT/TTS engines; inventory phonemizer/espeak-ng GPL dependencies; keep GPL tools out of
   the permissive core.
8. **R-33 / R-34** security boundaries — local-admin authentication (D-21) and origin-device
   binding must be designed/tested before M6 pairing/local-admin endpoints.
9. **R-35 / R-36** contract drift and Phase 1 size — apply closure-review corrections and
   consider execution waves (D-23).
