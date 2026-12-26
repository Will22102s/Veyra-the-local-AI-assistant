# Veyra — Licensing and Distribution Research

- **Research date:** 2026-12-24 (licenses verified from repositories and official license
  pages on this date; this document is engineering research, not legal advice — final
  licensing should be reviewed by qualified counsel before public release)
- **Status:** Research complete; recommendation **Proposed** (ADR-0013, owner approval D-01)
- **Related:** [INFERENCE_RUNTIME_RESEARCH.md](INFERENCE_RUNTIME_RESEARCH.md), [CROSS_PLATFORM_RESEARCH.md](CROSS_PLATFORM_RESEARCH.md), [PRODUCT_REQUIREMENTS.md](PRODUCT_REQUIREMENTS.md), [RISK_REGISTER.md](RISK_REGISTER.md)

## 1. Question

Which license should Veyra use for its main application, and how do dependencies, optional
Pro components, external plugins and downloaded models interact with it? The decision must
protect the free core (privacy, security, local inference) while leaving room for optional
commercial Pro capabilities and a healthy plugin/companion ecosystem.

## 2. Comparison of candidate licenses

| Aspect | MIT | Apache-2.0 | GPL-3.0 |
|---|---|---|---|
| Type | Permissive | Permissive | Strong copyleft |
| Patent grant | None (implicit license only) | Explicit patent grant + termination on patent litigation | Explicit patent grant (with some termination terms) |
| Source disclosure for derivatives | Not required | Not required (license/NOTICE must be preserved) | Required when distributing derivative works |
| Proprietary/closed derivative (e.g. Pro) | Allowed | Allowed | Generally not allowed for linked/derivative works; separate programs may be aggregated |
| Compatibility with MIT/Apache-2.0 dependencies | Yes | Yes (MIT is compatible; Apache-2.0 works with Apache-2.0) | Yes for MIT/Apache-2.0 (one-way compatible into GPLv3) |
| App Store distribution | Compatible | Compatible | Historically problematic/ambiguous with Apple's terms (e.g. VLC removed from the App Store); legal review required |
| Corporate/enterprise adoption | High | High (explicit patent protection is valued) | Often restricted by company policy |
| Plugin/ecosystem effect | Plugins can choose any license; no reciprocity | Same as MIT; patent grant benefits users | Copyleft may reach linked plugins; can deter commercial plugin authors |
| Complexity | Very low | Moderate (NOTICE, attribution, change notices) | High (derivative-work boundaries, source offers) |
| User freedom | High | High | Highest (guarantees user access to source) |
| Prevents proprietary forks of core | No | No | Yes |
| Alignment with Rust ecosystem | Very common | Very common (dual MIT/Apache-2.0) | Rare in Rust ecosystem |

Notes:

- MIT and Apache-2.0 both permit proprietary Pro components, commercial use and closed
  plugins. The difference is Apache-2.0's explicit patent grant, patent-litigation
  termination, NOTICE/attribution mechanics and state-change notices.
- Dual licensing MIT OR Apache-2.0 is the Rust ecosystem convention and maximizes
  compatibility for libraries. For an end-user application, a single license is simpler to
  communicate; dual licensing adds no material benefit to users of the application.
- GPL-3.0 guarantees that distributed modified versions of the core remain free, which
  aligns with keeping the core open, but it creates friction for App Store distribution,
  commercial Pro integration and corporate contributors. The same goal (keeping the core
  open) can be pursued by governance and by not relicensing the core, without copyleft.
- A "free core + proprietary Pro" model does not require copyleft, but it does require
  trust: the project owner must commit that privacy, security and core local inference stay
  in the free core (a product/governance commitment, not a license term).

## 3. Recommendation (proposed)

**Use Apache-2.0 for the Veyra core application and libraries** (with a root `LICENSE`,
`NOTICE` where required, and SPDX identifiers in Cargo metadata).

Rationale:

1. Permissive enough for optional proprietary Pro components and third-party plugins.
2. Explicit patent grant and termination protect users and contributors better than MIT.
3. Compatible with the verified dependency licenses (MIT, Apache-2.0, BSD, ISC, Unicode,
   Zlib, MPL-2.0 with policy review).
4. Avoids GPL-3.0's App Store and Pro-integration friction while still keeping the core
   permanently open under a permissive license.
5. Common in the Rust/Tauri ecosystem, reducing contribution friction.

Conditions and safeguards:

- Keep the core source public and do not relicense existing contributions without consent.
- Essential privacy, security and core local inference remain in the free core — recorded as
  a product requirement (NFR-PRIV-03) and owner commitment, not enforced by the license.
- Use a Developer Certificate of Origin (DCO) sign-off rather than a broad CLA, or a minimal
  CLA only if a future relicensing need is anticipated (decision for owner).
- Reserve the Veyra name and logo as trademarks (license does not grant trademark rights,
  but a trademark policy should be explicit before public release).
- Add a `cargo-deny` license allowlist and CI check from Phase 1.
- Revisit the license only before public contributions/release; after that, changes require
  contributor consent and are effectively irreversible.

Alternatives if priorities differ:

- **MIT:** choose if maximum simplicity and ecosystem familiarity outweigh the patent grant.
- **GPL-3.0:** choose only if preventing proprietary forks is more important than App Store
  distribution, Pro integration and corporate contribution; requires legal review for mobile
  distribution and plugin boundaries.

## 4. Verified dependency licenses (2026-12-24)

| Component | License (verified) | Distribution notes |
|---|---|---|
| llama.cpp | MIT | Binary distribution requires copyright + license notice |
| Ollama | MIT | Only if bundled (not planned); external service otherwise |
| vLLM | Apache-2.0 | Not bundled; optional external server |
| mistral.rs | MIT | If used as library/binary |
| Candle | Apache-2.0 OR MIT | Choose Apache-2.0 or MIT terms |
| Burn | Apache-2.0 | |
| `ort` (ONNX Runtime Rust bindings) | Apache-2.0 | ONNX Runtime itself MIT |
| MLX | MIT | Apple only |
| Tauri | Apache-2.0 / MIT (repo reported Apache-2.0) | Attribution in about/license screen |
| Tauri plugins workspace | Apache-2.0 | Same |
| `sysinfo` | MIT | |
| `wgpu` | MIT/Apache-2.0 (Rust ecosystem; verify per crate) | |
| `nvml-wrapper` | MIT/Apache-2.0 (verify) | |
| `rusqlite` / `libsqlite3-sys` | MIT (Copyright (c) 2014 The rusqlite developers) | Current workspace uses `rusqlite 0.44.0` + `libsqlite3-sys 0.41.0`; bundled SQLite itself public domain/blessing; notices in `THIRD_PARTY_NOTICES.md`/`licenses/` |
| SQLCipher Community Edition | BSD-3-Clause-style (Zetetic LLC, Copyright (c) 2025) | **D-07 conditionally approved (2026-12-25), not closed.** Candidate via `rusqlite 0.44.0` `bundled-sqlcipher` → `libsqlite3-sys 0.41.0` pins `sqlcipher-src =421.0.0` (SQLCipher 4.21.0 / SQLite 3.54.1 / LibTomCrypt 1.18.2). Crate expression `MIT AND BSD-3-Clause AND blessing AND WTFPL`; wrapper MIT; SQLite public domain/blessing; LibTomCrypt dual public domain/WTFPL. Requires full notices (prepared in `THIRD_PARTY_NOTICES.md`/`licenses/`), narrowly scoped `deny.toml` exception for `sqlcipher-src =421.0.0` only, and provider-specific OpenSSL (Apache-2.0) / CommonCrypto notice handling |
| `sqlx` | MIT/Apache-2.0 | |
| `axum`, `tokio`, `serde`, `tracing`, `quinn`, `mdns-sd`, `clap` | MIT/Apache-2.0 (Rust ecosystem) | Verify per crate in `cargo deny` |
| `rustls` | Apache-2.0/MIT/ISC (per repo metadata "NOASSERTION" needs per-crate check) | Verify |
| RustCrypto crates (AEAD, hashes, password hashes, SPAKE2) | Apache-2.0 OR MIT | Verify per crate |
| Hugging Face `huggingface_hub`, `tokenizers`, `safetensors`, TEI | Apache-2.0 | Reference only (Veyra writes its own Rust client) |
| OpenWakeWord / sherpa-onnx (future wake word/STT) | Apache-2.0 (verify) | Future; Porcupine is proprietary and would need a commercial license |
| whisper.cpp (STT) | MIT | Candidate STT engine; verified 2026-12-24 |
| Vosk (STT) | Apache-2.0 | Candidate STT engine; verified 2026-12-24 |
| Kokoro (TTS) | Apache-2.0 (repo and `hexgrad/Kokoro-82M` model card) | Candidate TTS model; verified 2026-12-24. **Caution:** TTS pipelines may use espeak-ng/misaki phonemizers; model license ≠ full pipeline license — verify in D-16 spike |
| Piper | `rhasspy/piper` MIT but archived (2025-08-26); `OHF-Voice/piper1-gpl` **GPL-3.0** (active) | Do not link GPL-3.0 successor into Apache-2.0 core in-process without an approved isolation/licensing decision |
| Coqui TTS / `idiap/coqui-ai-TTS` | MPL-2.0 | File-level copyleft; maintained fork active; original stale since 2024 |
| espeak-ng | GPL-3.0 | Avoid linking into core; isolation/legal review required; commonly used as TTS phonemizer backend |
| TLS providers (`ring`, `aws-lc-rs`) | Verify per crate (commonly ISC/Apache-2.0/OpenSSL-style for aws-lc) | Add to `cargo deny` allowlist after verification in M0; SQLCipher pulls OpenSSL (Apache-2.0) |
| Tauri frontend JS/TS dependencies | Varies (MIT/Apache-2.0 etc.) | Rust `cargo deny` does not cover JS; add lockfile + license/audit check for the desktop frontend in Phase 2 |

**Policy:** allowlist MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0,
MPL-2.0 (file-level copyleft; require review before adding), CC0/Public Domain for data.
Deny GPL/AGPL/LGPL in linked dependencies unless an ADR approves the specific crate and its
obligations; deny unknown licenses. Run `cargo deny check licenses advisories bans sources`
in CI.

## 5. Models are separately licensed

- Veyra does not redistribute model weights by default. Users download or import them under
  the model publisher's license.
- Model licenses vary widely: Apache-2.0 (e.g. Qwen3-8B observed on 2026-12-24), MIT,
  Llama Community License, Gemma Terms of Use, and others with use restrictions, gated
  access or attribution requirements.
- Veyra must:
  - display the declared license (id, name, link) from repository metadata and the model card;
  - mark missing/conflicting licenses as `unknown` and warn;
  - require explicit acceptance for gated and non-permissive licenses before download/use;
  - let users set a license policy (e.g. "Apache-2.0/MIT only");
  - never claim that the app's license covers model weights;
  - include model license/provenance in exports and benchmark records.
- Veyra cannot verify the legal accuracy of a model's declared license; it surfaces what the
  publisher declares and records the source.

## 6. Optional Pro components

- Separate components/binaries/services under their own license terms (proprietary or
  source-available), communicating through stable public APIs or separate processes.
- Apache-2.0 core allows this. The boundary must be real: no core code copied into Pro
  without complying with Apache-2.0 (which permits proprietary use as long as notices are
  kept — so the "boundary" is a product/governance choice, not a license restriction).
- Pro must not gate: local inference, privacy controls, security features, permission
  management, data export/delete, host–client encryption, core model management.
- Pro candidates are undefined in Phase 0; no billing/licensing enforcement is built.
- If Pro is distributed as a separate binary, license notices for Apache-2.0 core code it
  links against still apply.

## 7. Plugins, companions and extensions

- **Plugins (if ever):** separate workspaces/apps with their own licenses; communicate over
  documented APIs/out-of-process. Apache-2.0 core does not force plugin licenses.
- **Companions:** optional character/content packs. Art assets need explicit licenses
  (Creative Commons, commissioned work, etc.) tracked per asset; code is part of Veyra or a
  separately licensed optional module.
- **Model marketplace/discovery extensions:** metadata and links only; do not redistribute
  weights without license review.

## 8. Distribution obligations checklist

- Root `LICENSE` (Apache-2.0), `NOTICE` with third-party attributions where required.
- In-app "About / Open-source licenses" screen generated from `cargo-about`/`cargo-deny`
  data, including SQLCipher attribution if used, Tauri, llama.cpp, and all bundled binaries.
- Model licenses shown in the model manager and exports.
- Source distribution for the exact binary versions (Apache-2.0 does not require source
  offers, but publishing source and build instructions is expected for an open-source app).
- SBOM (CycloneDX or SPDX) for release artifacts (Phase 3 release engineering).
- CI checks: `cargo deny`, license diff on dependency updates, no unknown licenses.

## 8.1 Owner decision update (2026-12-25)

- **D-07 conditionally approved (NOT closed; ADR-0011 remains Proposed):** SQLCipher
  Community Edition direction via `rusqlite` `bundled-sqlcipher`. Exact crate/license
  inventory verified for the intended chain (`rusqlite 0.44.0` → `libsqlite3-sys 0.41.0` →
  `sqlcipher-src 421.0.0+sqlcipher-4.21.0-sqlite-3.54.1-libtomcrypt-1.18.2`, pinned
  `=421.0.0`) with verbatim upstream texts under `licenses/` and the notice index in
  [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md); `deny.toml` has a version-scoped
  exception for `sqlcipher-src =421.0.0` allowing only `blessing`/`WTFPL`. SQLCipher is not
  yet activated/linked; mandatory conditions (actual activation/lockfile pin, cargo-deny
  verification, key-check/hardening design, Windows/macOS builds and M7 native evidence)
  remain. Do not silently switch to Option B; any unresolved licensing conflict goes to owner
  review. See [SECURITY_DECISIONS_APPROVAL_RECORD.md](reviews/SECURITY_DECISIONS_APPROVAL_RECORD.md).
- **D-15 approved / D-22 approved:** see OPEN_DECISIONS and the approval record; M1-06 D-15
  secret-storage implementation is complete with conditions (2026-12-25) and adds the
  keyring-rs/rustix MIT/Apache-2.0 notices under `licenses/`/`THIRD_PARTY_NOTICES.md`;
  D-22 reset/recovery remains M6/M7; no database encryption/recovery implementation is
  authorized by the approval record (D-07 remains conditionally approved, not closed).
- This update does not rewrite the 2026-12-24 research baseline above; other dependency
  license entries remain dated as recorded and must be re-verified per crate on adoption.

## 9. Risks and open questions

- **D-01:** owner approval of Apache-2.0 (or choice of MIT / GPL-3.0).
- SQLCipher attribution obligation (D-07 conditionally approved 2026-12-25; exact license
  texts/notices prepared in `THIRD_PARTY_NOTICES.md`/`licenses/`; compliance not complete
  until activation/binary distribution and remaining D-07 conditions; do not treat a
  copyright line as sufficient).
- Bundling `llama-server` binaries (D-04) brings MIT notice obligations and binary
  provenance requirements.
- App Store distribution of GPL-3.0 would be a blocker; Apache-2.0 avoids this.
- Contribution policy (DCO vs CLA) to be decided before accepting external contributions.
- Trademark policy for "Veyra" name/logo.

## 10. Sources (accessed 2026-12-24)

- Apache License 2.0: https://www.apache.org/licenses/LICENSE-2.0
- MIT License: https://opensource.org/license/mit
- GNU GPLv3: https://www.gnu.org/licenses/gpl-3.0.html
- GNU GPL FAQ (plugins, aggregation, App Store): https://www.gnu.org/licenses/gpl-faq.html
- SQLCipher license information: https://www.zetetic.net/sqlcipher/license/
- Repository license metadata from the GitHub REST API and LICENSE files read on 2026-12-24
  for llama.cpp, Ollama, vLLM, mistral.rs, Candle, Tauri, Tauri plugins, sysinfo, rusqlite,
  and Hugging Face repositories.
- Hugging Face model card metadata and license docs: https://huggingface.co/docs/hub/models-gated
- crates.io metadata for crate-level license verification (to be automated via cargo-deny).
