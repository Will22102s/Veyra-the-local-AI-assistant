# Veyra — WP-R3C Cryptographic Dependency & Protocol Remediation Report

- **Status:** **WP-R3C research COMPLETE — verdict NO-GO for M6/production implementation
  on current evidence; CONDITIONAL GO for the RFC 9382 P-256 research direction only.**
  ADR-0010 remains **Proposed**; D-06 and D-21 remain **OPEN**; D-07 is conditionally
  approved but **NOT closed** (ADR-0011 Proposed, schema v1 unfrozen); D-15 and D-22
  remain approved at policy level with implementation/conditions pending (D-15/M1-06
  conditions unchanged).
- **Date:** 2026-12-27
- **Work package:** Phase 1 Wave 1A — WP-R3C (cryptographic dependency and protocol
  remediation: RUSTSEC-2026-0620 / `spake2` assessment, constant-time/point-validation
  review, alternate PAKE comparison, transcript/protocol review, pairing-secret storage
  reconciliation, and pairing/auth contract alignment).
- **Scope:** Research, isolated disposable test harnesses and minimal canonical-document
  reconciliation only. **No production pairing/TLS/auth endpoints, no production crypto
  dependency, no Cargo manifest/lock change, no schema migration/schema-freeze/SQLCipher
  work, no production DTO/error code change, and no schema v1 freeze occurred.**
- **Related:** [WP-R3B completion report](WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md),
  [S-2 spike report](S-2_DEVICE_PAIRING_TLS_SPIKE.md),
  [SECURITY_DECISIONS_APPROVAL_RECORD](SECURITY_DECISIONS_APPROVAL_RECORD.md),
  [OPEN_DECISIONS](../OPEN_DECISIONS.md),
  [ADR-0010](../adr/ADR-0010-host-client-transport-discovery-pairing.md),
  [ADR-0011](../adr/ADR-0011-encryption-at-rest.md),
  [INTERFACE_CONTRACTS](../INTERFACE_CONTRACTS.md),
  [STORAGE_DESIGN](../STORAGE_DESIGN.md), [DATA_FLOW](../DATA_FLOW.md),
  [THREAT_MODEL](../THREAT_MODEL.md), [RISK_REGISTER](../RISK_REGISTER.md),
  [PHASE_1_BACKLOG](../PHASE_1_BACKLOG.md),
  [M1-06 platform secret-storage report](PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md).
- **Independent child sessions (all read-only reviewers; no canonical file edited by
  reviewers):** A1 cryptographic research `ses_d4a82cfc1ffeRVkCa2YKn1VytZ`; A2 security
  review `ses_d4a82bb2cffeq04wb0wDEKoS3F`; A3 architecture alignment
  `ses_d4e5ed465ffe6hrWaw9u1s3Oot`; A4 final review
  `ses_d4a78265effeonBJjc6nq4Wrzu` — recorded in §13.4, with corrections integrated.
  See §13 for verdicts, findings, limitations and reconciliation.

> **Bottom line:** None of the evaluated PAKE crates is production-ready for Veyra M6
> pairing on current evidence. `spake2 0.4.0`, `spake2 0.5.0-pre.0`,
> `spake2-conflux 0.6.0` and `cpace 0.1.0` are unacceptable (legacy/draft or unrelated
> protocol, missing/partial point validation, constant-time/zeroization gaps, and/or
> RustSec/CVE failures); `opaque-ke 5.0.0-pre.0` is OPAQUE, not SPAKE2, and is not a
> drop-in. The only conditionally viable reviewed candidate is **`pakery-spake2 0.6.2`
> with the P-256/RFC 9382 suite only** — it is new and unaudited (self-reported
> CT/fuzz/zeroize testing only), needs an independent audit or explicit owner risk
> acceptance plus a strict Veyra wrapper, and must not be described as approved. The
> current `pairing.rs` contract and schema v1 are not safe to implement/freeze against
> (additive-field, strict-validation, secret-DTO and memory-only-schema gaps are listed
> in §10–§11). Executed vectors are regression evidence only; **a passing test suite is
> not sufficient evidence of cryptographic security.** No production pairing/TLS/auth
> code or production crypto dependency exists. This report does not close D-06/D-21, does
> not accept ADR-0010, does not close D-07, and does not authorize M6 or Wave 1B/M3.

---

## 1. Executive summary and verdict

WP-R3C completed a research, evidence and reconciliation package for the WP-R3B
pairing/TLS/auth proposal without adding production code or dependencies.

### 1.1 Key results

1. **RUSTSEC-2026-0620 verified (primary advisory).** `curve25519-dalek` versions
   `1.1.0–5.0.0` inclusive have an AVX-512-backend scalar-multiplication arithmetic bug
   affecting attacker-chosen Edwards/Ristretto points; patched `>=5.1.0`; only the
   AVX-512 build path is affected (serial/fiat/AVX2 `simd` are not; X25519 is not). In
   Veyra's candidate graphs, `spake2 0.4.0` and `spake2-conflux 0.6.0` resolve
   `curve25519-dalek 4.1.3` and **fail `cargo-deny advisories`**; `cpace 0.1.0` fails on
   `RUSTSEC-2024-0344` and `RUSTSEC-2026-0620`; `spake2 0.5.0-pre.0`,
   `pakery-p256`/`pakery-ristretto` and `opaque-ke 5.0.0-pre.0` resolve `>=5.1.0` or avoid
   the crate and pass `cargo-deny` in scratch graphs. The workspace production graph and
   `Cargo.lock` contain none of these dependencies; baseline `cargo deny check` passes
   (`advisories ok, bans ok, licenses ok, sources ok`; cargo-deny 0.22.2). Build-flag
   workarounds are not treated as a supply-chain fix and the advisory was not suppressed.
2. **Existing `spake2` crates are legacy draft-10, not RFC 9382.** `spake2 0.4.0` and
   `0.5.0-pre.0` use legacy constants/transcript, Ed25519 only, are documented as
   probably not constant-time/never independently audited, have no meaningful
   zeroization/state lifecycle, and accept all-zero, all-`0xff` and identity compressed
   points (and torsion/mixed points; `finish` with an identity peer succeeds). The
   0.5.0-pre.0 prerelease only fixes the dalek dependency/API; it keeps the protocol and
   validation defects. `spake2-conflux 0.6.0` is also not RFC 9382, fails its own point
   contract (accepts all-`0xff` and mixed base+torsion; Ristretto identity accepted at
   source level), does not reject an identity `K`, and fails the advisory gate.
3. **Only `pakery-spake2 0.6.2` P-256 matches final RFC 9382 in executed tests.** It
   reproduced all four RFC 9382 Appendix B P-256 vectors byte-for-byte (pA, pB, K,
   Hash(TT), Ke, MACs/confirmation keys), rejects invalid/identity/compact/off-curve/
   trailing P-256 encodings and identity shared secrets, and passes scratch `cargo-deny`.
   But it is a new (0.6.x, late 2026) **unaudited** crate; its CT/fuzz/Miri/mutation
   evidence is maintainer-reported; wiping is acknowledged best-effort; P-256 messages
   carry no role tag and the crate does not enforce Veyra context/identity/confirmation
   ordering/MHF/RNG failure policy; it accepts compressed SEC1 peer shares and feeds raw
   received bytes into `TT` (Veyra must enforce 65-byte uncompressed at its boundary); its
   Ristretto suite is explicitly non-RFC and must not be used.
4. **Pairing-secret storage must be memory-only; schema v1 conflicts.** Schema v1's
   `pairing_session.secret_hash NOT NULL` and `short_code_hash` structurally contradict
   D-15/WP-R3B; persistence is not required by the protocol. `open`/`claim`/`confirm`
   window state, short code, secret, SPAKE2 state/`K`, proofs and pending claim belong in
   host process memory; only device rows and audit events are durable. `0001_initial.sql`
   is SHA-256 checksum-enforced and must never be edited; a future additive migration
   `0002` (blocked behind D-07/schema-freeze authorization) should drop/neutralize
   `pairing_session`, possibly add device public-key uniqueness, decide the dead `session`
   table, and separately consider `turn.origin_device_id`. No schema or code changed.
5. **Contract/DTO drift is real and blocking for M6.** Confirmed executed flaws in
   `veyra-protocol::pairing`: noncanonical base64url accepted; loose `addresses` parsing
   (`http://...` and `user@host:443` accepted); `host_name` unvalidated in the claim
   response; SPAKE2 side tags/point encoding unchecked; missing `protocol_version`
   (claim response/credential), `host_nonce` (confirm) and `device_name` (credential)
   silently ignored because unknown fields are not denied; start/scope validation gaps;
   secret-bearing DTOs derive `Debug`/`Clone` over plain `String`s with no redaction or
   zeroization; no `/v1/auth/*` DTOs exist; and the only pairing golden fixture covers
   start. Architecture/storage gaps also include `put_host_identity` upsert vs D-22,
   missing device lookup/unique public key, unsupported audit kinds, dead `session`
   table without token hash, and no durable `turn.origin_device_id` (separate authz gap).
6. **Independent reviews agree.** A1 (cryptographic research), A2 (security review) and
   A3 (architecture alignment) independently confirm the above; A3's gap list G-1…G-20 and
   A2's DTO flaws were verified against source and executed checks. A4 final review is
   recorded in §13.4. No review found a protocol redesign is required; all findings are
   additive/reconcilable, but owner approvals and future implementation remain.

### 1.2 Verdict

- **NO-GO for M6/production implementation on current evidence.** No candidate is
  production-approved (the only viable candidate is new/unaudited and needs wrapper +
  audit/risk acceptance); the shipped pairing DTOs/schema are not safe to implement or
  freeze against; D-06/D-21 are open; TLS provider `aws-lc-rs` is unvalidated; D-07 is
  not closed and schema v1 is unfrozen; D-15/D-22 conditions/implementation remain.
- **CONDITIONAL GO for continuing the RFC 9382 P-256 direction** with `pakery-spake2
  0.6.2` as candidate only, under the conditions in §16–§17: exact version pin + P-256
  feature selection, Veyra wrapper duties (roles/identity/transcript/AAD/confirmation/
  MHF/fallible RNG/zeroization/canonical encoding), independent audit or explicit owner
  risk acceptance, contract/DTO alignment, memory-only schema reconciliation, TLS
  provider validation, native evidence, and D-06/D-21 owner decisions.
- **Not authorized:** M6, Wave 1B/M3, production pairing/auth/TLS implementation,
  production crypto dependency additions, schema freeze/migration 0002 execution,
  SQLCipher activation, or real user data. D-06/D-21/D-07/ADR-0010/ADR-0011 statuses are
  unchanged by WP-R3C.

### 1.3 Required disposition separation

| Category | Items |
|---|---|
| **Research completed** | Advisory verification; crate metadata/license/dependency/scope inspection; vendored source review; RFC 9382/point-validation/transcript review; executed P-256 RFC vectors, degenerate-point checks, conflux/dalek checks, DTO checks; A1/A2/A3 independent reviews; A4 final review; evidence paths recorded in this report. |
| **Technically resolved (research/design only)** | Exact advisory scope/workarounds; candidate rejection/selection direction; RFC 9382 P-256 transcript/key schedule confirmed against vectors; point-validation defects confirmed; DTO/contract defects confirmed; memory-only pairing-storage target and crash/restart matrix defined; future additive migration `0002` scope defined (not implemented); canonical doc corrections and S-2 errata reconciled. |
| **Owner-approval items** | D-06 (protocol/PAKE/audit acceptance/TLS provider/additive contract fields/scope/TTL/token model); D-21 (local-admin mechanism/token lifecycle/reset bootstrap/host pinning); D-22 implementation/bootstrap and fresh-device-key policy confirmation; D-07 closure + ADR-0011 acceptance + schema v1 freeze/migration authorization; D-15 remaining M1-06 conditions; WP-R3B condition closure; new flagged choices in §17. |
| **Future implementation items** | Veyra RFC 9382 P-256 wrapper and pairing state machine; contract/DTO additive fields, `/v1/auth/*` DTOs, strict canonical validation, secret wrappers/redaction/zeroization, golden pro/negative fixtures; storage API hardening (create-only host identity, device lookup/list/bulk revoke, audit kinds); additive migration `0002` and v1→v2 fixtures; TLS provider/CI; pairing/auth endpoints; full negative/oracle/zeroization/audit/TLS tests; native Windows/macOS evidence. |
| **Unacceptable as-is** | Any use of `spake2 0.4.0`, `spake2 0.5.0-pre.0`, `spake2-conflux 0.6.0` or `cpace 0.1.0` as the pairing PAKE; `opaque-ke` as a drop-in SPAKE2; using `pakery` Ristretto suite; treating the current `pairing.rs`/schema v1 as an M6/freeze target; storing `pairing_session.secret_hash`/`short_code_hash` or any pairing-secret verifier; loopback-only/unpinned local-admin authentication; suppressing RUSTSEC-2026-0620 or relying only on AVX-512 build workarounds; production code/dependency/schema changes before owner approvals. |

---

## 2. Scope, method, constraints and evidence provenance

### 2.1 Constraints observed

- Research/evidence-only work package: no production pairing/auth/TLS code, no
  production SPAKE2/TLS/crypto dependencies, no Cargo manifest/lock changes, no custom
  cryptography, no schema v1 freeze, no schema/migration code changes, no SQLCipher
  activation, no real user data.
- No suppression of RUSTSEC-2026-0620, no broad `cargo-deny` exception, no weakening of
  Clippy/security/test/doc gates. The baseline workspace `deny.toml` was only copied to
  isolated scratch candidate directories for candidate checks (warnings only for unmatched
  allowances in the copies).
- Existing Git state preserved: baseline branch `main`, HEAD `3e51dbb`; pre-existing
  untracked `.commandcode/` and `docs/reviews/GIT_COMMIT_PUSH_REPORT.md` were not touched;
  no push/reset/history rewrite.
- Isolated disposable experiments/harnesses live under gitignored `target/wp-r3c-*`
  and are not production crates or committed fixtures. No production file was modified
  by any independent reviewer; the primary agent integrated report/documentation edits.

### 2.2 Method and evidence labels

- **[Verified]:** executed or observed directly in this workspace on Linux x86_64 with
  Rust 1.95.0 (`cargo`/`rustc` 1.95.0 at `~/.cargo/bin`; cargo-deny 0.22.2) and local
  crate sources; no network/platform audit performed.
- **[Source]:** directly inspected in vendored upstream crate source or repository source.
- **[Doc]:** upstream README/CHANGELOG/advisory/RFC statement.
- **[Limitation]:** not verified by WP-R3C, or evidence scope is partial/local-only.

No timing measurements, dudect, Valgrind/crabgrind, fuzzing, formal verification,
independent cryptographic audit, native Windows/macOS testing, `aws-lc-rs` build/CMake/PQ
validation, or TLS re-execution were performed in WP-R3C. Prior WP-R3B harness evidence
(55/55 isolated Rust tests, 38/38 Python reference checks) is referenced, not re-run.
**A passing functional/vector test suite is regression evidence only and is not proof of
cryptographic security.**

### 2.3 Repository baseline observed

- Workspace `Cargo.toml`/`Cargo.lock` production dependency graph contains no `spake2`,
  `curve25519-dalek`, `rustls`, `ed25519-dalek`, `base64`, `subtle`, `x509-parser`,
  `axum`, `opaque-ke`, `cpace`, or `pakery` entries (only unrelated transitive
  `base64ct`); no production pairing/TLS/auth code exists.
- `crates/veyra-protocol/src/pairing.rs` contains shape/format-only DTOs; no pairing
  cryptography/endpoints; schema v1 is provisional, unfrozen and plaintext at rest.
- Baseline `cargo deny check` passed: `advisories ok, bans ok, licenses ok, sources ok`.
- Obsidian MCP bridge remained unavailable (`ENOENT .../dist/emscripten-module.wasm`);
  project-local `docs/` was edited directly as the canonical vault. Graphify refresh
  result is recorded in §15.3.

---

## 3. RUSTSEC-2026-0620 advisory assessment

Primary advisory text copied to `target/wp-r3c-a1/RUSTSEC-2026-0620.md` (upstream issue
`dalek-cryptography/curve25519-dalek#934`). **[Doc]**

### 3.1 Advisory facts

| Field | Value |
|---|---|
| Package | `curve25519-dalek` |
| Advisory ID | `RUSTSEC-2026-0620` |
| Date / category | 2026-11-29 / `crypto-failure` |
| Architecture scope | `arch = ["x86_64"]` |
| Affected versions | `1.1.0`–`5.0.0`, inclusive |
| Patched versions | `>= 5.1.0` |
| Unaffected versions | `< 1.1.0` |
| Summary | AVX-512-backend scalar multiplication can produce incorrect outputs on computations involving scalar multiplication on attacker-chosen Edwards/Ristretto points |
| Non-affected backends | `serial`, `fiat`, AVX2 `simd`; x-only multiplication used by `x25519-dalek` is unaffected |
| Possible indirect impact | `ed25519-dalek` *may* be affected (e.g. a valid signature under an attacker-chosen public key appears invalid) |

Backend enablement and advisory workarounds **[Doc]**:

| Affected range | How AVX-512 backend is enabled | Workaround from advisory |
|---|---|---|
| `5.0.0` | Compiled with `--cfg curve25519_dalek_backend="avx512"`, or `target_feature=+avx512ifma,+avx512vl` / `-C target-cpu=native` on an AVX-512 target with rustc ≥ 1.89 or nightly, plus runtime AVX-512 selection | Do not use `--cfg ...="avx512"`, do not build with those target features/`-C target-cpu=native`; may set `--cfg curve25519_dalek_backend="simd"` |
| `4.2.0`–`5.0.0-rc.1` | Compiled with `--cfg curve25519_dalek_backend="unstable_avx512"` on nightly | Do not set `unstable_avx512`, or compile on stable |
| `4.0.0`–`4.1.3` | Compiled with nightly on a CPU with `avx512ifma`/`avx512vl` (runtime backend selection) | Override to `--cfg curve25519_dalek_backend="serial"`, or compile on stable |
| `1.1.0`–`3.2.1` | Nightly-only `simd_backend` feature plus `target_feature=+avx512ifma` | Do not set `simd_backend`; avoid `+avx512ifma`/`-C target-cpu=native` on an AVX-512 target |

### 3.2 Candidate exposure **[Verified]**

| Scratch graph | Resolved `curve25519-dalek` | `cargo-deny check` result |
|---|---|---|
| `spake2 0.4.0` | `4.1.3` (`^4` precludes 5.x) | **FAIL** advisories (`RUSTSEC-2026-0620`); bans/licenses/sources OK |
| `spake2-conflux 0.6.0` | `4.1.3` (`^4.1.3`) | **FAIL** advisories (`RUSTSEC-2026-0620`); bans/licenses/sources OK |
| `cpace 0.1.0` | `2.1.3` (`^2.0.0`) | **FAIL** advisories: `RUSTSEC-2024-0344` (timing variability in `Scalar29::sub`/`Scalar52::sub`) **and** `RUSTSEC-2026-0620` |
| `spake2 0.5.0-pre.0` | `5.1.0` | OK (all four checks; only copied-config unmatched-license warnings) |
| `pakery-spake2 0.6.2` P-256 path | Not present (`p256 0.14.0`) | OK (all four checks; copy warnings only) |
| `pakery-spake2 0.6.2` Ristretto path | `5.1.0` | OK (all four checks; copy warnings only) |
| `opaque-ke 5.0.0-pre.0` | `5.1.0` | OK (all four checks; duplicate `syn` and copy warnings) |

### 3.3 Assessment

For `curve25519-dalek 4.1.3`, the advisory's affected path requires nightly plus AVX-512
runtime selection; stable builds are listed as a workaround. That is a
**build-configuration dependency, not a dependency fix**: the workspace `cargo-deny`
gate fails the graph, `^4` cannot reach patched `5.1.0`, future flags (`-C target-cpu=native`,
nightly toolchains, release-profile changes) could reintroduce exposure, and both
`spake2 0.4.0`/`spake2-conflux 0.6.0` are independently unacceptable on protocol/point-
validation/CT/audit grounds. Veyra must not suppress or ignore the advisory; a
RustSec-clean production selection requires the patched `5.1.0` or avoiding the crate (the
pakery P-256 path does not use `curve25519-dalek`).

---

## 4. Existing SPAKE2 implementation analysis

### 4.1 `spake2 0.4.0`

- **Protocol:** legacy draft-10/python-spake2 SPAKE2, Ed25519 only; 33-byte wire
  messages = role byte `'A'`/`'B'` (or `'S'` symmetric) + 32-byte compressed Edwards
  point. **[Source]/[Verified]**
- **Constants/transcript:** legacy edwards25519 M/N (`15cfd1…`/`f04f2e…`), not RFC 9382
  final constants (`d04803…`/`d3bfb5…`); fixed 6×32-byte transcript
  `SHA256(pw)||SHA256(idA)||SHA256(idB)||X||Y||K`, then `SHA256(transcript)` as the
  session key directly. No RFC 9382 `Hash(TT)=Ke||Ka`, no HKDF-derived `KcA`/`KcB`, no
  built-in key confirmation; `hash_to_scalar` is a fast HKDF-SHA256(`"SPAKE2 pw"`, 48
  bytes) reduction, not an MHF. **[Source]/[Doc]**
- **Point validation:** `bytes_to_element` only checks length 32 and calls
  `CompressedEdwardsY::decompress`; no identity/torsion_free/small-order check, no
  cofactor multiplication, no identity-`K` rejection. Executed acceptance of all-zero-32,
  all-`0xff`-32, identity `01||00..`, order-8 torsion and mixed base+torsion; `finish`
  with an identity peer returned `ok=true`. **[Verified]/[Source]**
- **Secrets/CT:** README explicitly warns "never received an independent third-party
  audit" / "USE AT YOUR OWN RISK"; docs say "probably not constant-time, and does not
  protect against timing attacks"; no direct `zeroize`/`subtle` dependency; `Password`/
  `Spake2` state do not derive zeroization; no state serialization. **[Doc]/[Source]**
- **Dependency/license:** MIT OR Apache-2.0; MSRV 1.60 (edition 2021); `curve25519-dalek
  ^4` → 4.1.3, `hkdf 0.12.4`, `rand_core 0.6.4`, `sha2 0.10.9`; **fails** `cargo-deny`
  advisories on RUSTSEC-2026-0620. **[Verified]**
- **Verdict: REJECT.**

### 4.2 `spake2 0.5.0-pre.0`

- **Prerelease status:** 0.5.0-pre.0 (MIT OR Apache-2.0; MSRV 1.85, edition 2024);
  manifest requests RC dependency ranges (`curve25519-dalek 5.0.0-pre.5`, `hkdf
  0.13.0-rc.4`, `sha2 0.11.0-rc.4`, `rand_core 0.10.0-rc-6`, optional `getrandom
  0.4.0-rc.1`) which resolved to `curve25519-dalek 5.1.0`, `hkdf 0.13.0`, `sha2 0.11.3`,
  `rand_core 0.10.1`, optional `getrandom 0.4.4` in the scratch graph. **[Verified]**
- **Changes vs 0.4.0:** source diff is API/RNG (`CryptoRng`/`Rng`), visibility, docs,
  tests, MSRV and dependencies; **constants, legacy transcript/key schedule and point
  validation are unchanged**. Still Ed25519 only, no P-256. **[Source]**
- **Executed results:** 2/3 harness tests passed; **S2 failed** — raw `finish` accepted
  all-zero-32, all-`0xff`-32 and identity compressed points; A2 also confirmed order-8
  torsion and mixed points accepted; S3 confirmed legacy M/N and 32-byte concatenated
  hash transcript, not RFC 9382 final. Functional agreement/wrong-password/role-tag/
  truncation checks passed (S1). **[Verified]**
- **Secrets/CT/audit:** same docs warning ("probably not constant-time", never audited),
  no zeroization of password/state buffers. **[Doc]/[Source]**
- **Dependency:** `cargo-deny` passes advisories/bans/licenses/sources because dalek
  5.1.0 is patched, but advisory-clean is not protocol/validation approval. **[Verified]**
- **Verdict: REJECT** (prerelease + legacy non-RFC protocol + degenerate point acceptance
  + zeroization/CT gaps).

### 4.3 `spake2-conflux 0.6.0`

- **Protocol:** fork of RustCrypto SPAKE2 with Ed25519 and Ristretto suites; own
  suite-labeled transcript/confirmation scheme, not RFC 9382. Ed25519 constants are the
  same legacy python-spake2 values (`15cfd1…`, `f04f2e…`, `6f00da…`); Ristretto constants
  derive via HKDF-SHA256(`suite_label||0x00||name`) → `RistrettoPoint::from_uniform_bytes`,
  not RFC 9382 tabulated/RFC 9380 hash-to-curve. 33-byte wire messages with side byte
  `0x41`/`0x42`/`0x53`. **[Source]/[Verified]**
- **Transcript/key schedule:** hashes components with SHA-256, then
  `SHA-256(suite_label || "/transcript/" || flow || "/v1"` plus length/value records;
  session key is that 32-byte hash directly, not RFC 9382 `Hash(TT)` → `Ke||Ka` →
  HKDF/HMAC confirmation schedule. Optional HMAC confirmation helper is **not invoked by
  `finish`**, its MAC lacks full transcript/AAD/version binding, and default convenience
  wrappers hardcode the Ed25519 suite label even for Ristretto sessions (mismatched
  suite-label risk). `finish` accepts identity `K` (A2 finding). **[Source]/[Verified]**
- **Point validation:** Ed25519 rejects all-zero, identity and order-8 torsion, but
  **accepts all-`0xff`-32 and mixed base+torsion** (all-`0xff` is non-identity,
  non-torsion-free, `cofactor_id=false`, so its `mul_by_cofactor().is_identity()` check
  misses it); `finish` accepted it. Ristretto `bytes_to_element` only decompresses, so
  all-zero identity is accepted at source level (A1/A2 source finding; not directly
  executed against conflux Ristretto in A1; A2 confirms source). **[Verified]/[Source]**
- **Secrets/CT:** README says never independently audited; docs say "probably not
  constant-time"; `constant-time` feature only changes 32-byte confirmation comparisons
  to `subtle::ct_eq`; `Password` zeroizes, but `Spake2` state (`xy_scalar`,
  `password_scalar`, cloned password vector, messages) is not zeroized. **[Doc]/[Source]**
- **Dependency/license:** MIT OR Apache-2.0; MSRV 1.89 (README stale 1.60); edition 2024;
  `curve25519-dalek ^4.1.3` → 4.1.3; others `hkdf 0.12.4`, `hmac 0.12.1`, `sha2 0.10.9`,
  `secret-utils 0.2.2`, `zeroize 1.9.2`, optional `subtle`/`rand`; **fails** `cargo-deny`
  advisories on RUSTSEC-2026-0620. **[Verified]**
- **Verdict: REJECT.**

---

## 5. Constant-time and secret-lifetime analysis

RFC 9382 §7 requires operations on elliptic-curve points independent of inputs, no
scalar-length leakage, hashing time dependent only on transcript length (not contents),
and uniform random scalars (rejection sampling recommended). **[Doc]**

| Candidate | Evidence and gaps |
|---|---|
| `spake2 0.4.0` / `0.5.0-pre.0` | Crate docs explicitly state "probably not constant-time, and does not protect against timing attacks"; no direct `subtle`/`zeroize` deps; `Password` and `Spake2` state do not derive zeroization; RNG path is infallible/panic-on-failure semantics; no CT evidence/tests. Underlying dalek scalar multiplication is typically constant-time on non-AVX-512 backends, but the crate offers no CT evidence. **[Source]/[Doc]** |
| `spake2-conflux 0.6.0` | Crate docs state "probably not constant-time"; `constant-time` feature only swaps 32-byte confirmation comparisons to `subtle::ct_eq` (not integrated into `finish`); fallback loop has no compiler/assembly guarantee; `Password` zeroizes but `Spake2` state has no `ZeroizeOnDrop`; no CT harness evidence. **[Source]/[Doc]** |
| `pakery-spake2 0.6.2` | `PartyAState`/`PartyBState`/`Spake2Output` derive `Zeroize`/`ZeroizeOnDrop`; `SharedSecret` zeroizes and compares with `subtle::ConstantTimeEq`; confirmation verification uses `ct_eq` + declassified outcome; `P256Group::is_identity` uses `ct_eq`; p256 scalar sampling is 32-byte rejection sampling; `#![forbid(unsafe_code)]`; upstream reports Valgrind/crabgrind, proptest, fuzz, mutants, Miri and advisory dudect CI. **Gaps:** all CI evidence is self-reported and not reproduced; CHANGELOG 0.6.2 admits wiping is best-effort (e.g. protocol group element `K`, `CtOption` temporaries, moved-from values/registers); `rand_core 0.10` has no `OsRng` and README uses `getrandom::SysRng` wrapped in `UnwrapErr` which panics on RNG failure — Veyra needs a fallible platform RNG adapter; wrapper must zeroize its own copies and never log secrets. **[Source]/[Doc]** |
| `cpace 0.1.0` / `opaque-ke 5.0.0-pre.0` | Not deeply audited for CT in this task (different protocols / out of SPAKE2 scope). `cpace` is explicitly experimental; `opaque-ke`'s 2021 audit (v0.5.0, fixes in v1.2.0) does not establish CT properties of `5.0.0-pre.0`. **[Limitation]** |

**Local limitation:** WP-R3C performed **no timing measurements, Valgrind/crabgrind,
dudect or fuzzing**; the conclusions above are source/document inspection only. No
candidate is independently verified constant-time by this work package. Production
approval must treat constant-time status as unverified pending independent evidence on
supported platforms/release builds, and zeroization as best-effort defense-in-depth, not
an absolute guarantee.

---

## 6. Point-validation analysis

RFC 9382 requirements **[Doc]**: `M`/`N` fixed in the prime-order subgroup; for composite
order `p*h`, both parties multiply by cofactor `h` (`K = h*x*(pB - w*N)` /
`h*y*(pA - w*M)`) to prevent small-subgroup confinement; §7 requires received elements to
be group-membership checked and the protocol aborted if any peer public value is not a
member of `G`; P-256 uses uncompressed SEC1, Ed25519 compressed Edwards encoding.

### 6.1 Executed point-property results **[Verified]**

- **`curve25519-dalek 4.1.3` baseline** (A2): identity, order-8 torsion and mixed
  base+torsion all compress/decompress round-trip; identity `is_identity=true`,
  `mul_by_cofactor_is_identity=true`; order-8 torsion `is_identity=false`,
  `is_torsion_free=false`, `mul_by_cofactor_is_identity=true`; mixed base+torsion
  `is_identity=false`, `is_torsion_free=false`, `mul_by_cofactor_is_identity=false`.
  Decoding by dalek is not validation.
- **`spake2 0.4.0`** (A2): `bytes_to_element` accepted zero32, ff32, identity, order-8
  torsion and mixed base+torsion; `finish(identity peer)` returned `ok=true`.
- **`spake2 0.5.0-pre.0`** (A1 harness + A2): accepted zero32, ff32, identity, order-8
  torsion and mixed; `finish(identity peer)` accepted too.
- **`spake2-conflux 0.6.0`** (A1/A2): Ed25519 rejected zero32, identity and order-8
  torsion, but **accepted ff32 and mixed base+torsion**; Ristretto accepted zero32
  (identity) at source level; `finish` does not reject identity `K`.
- **`pakery-spake2 0.6.2` P-256** (A1 harness 9/9): valid compressed (33) and
  uncompressed (65) SEC1 accepted; identity `0x00`, empty, compact `0x05`, bad tag
  `0x01`, compressed x=`0xff…`, zero32/64, off-curve uncompressed and trailing byte all
  rejected; identity pA/pB and identity shared secret K rejected on both sides (P6/P7).

### 6.2 Per-candidate findings

- **`spake2 0.4.0` / `0.5.0-pre.0`:** no subgroup/identity/cofactor check in
  `bytes_to_element`; no cofactor multiplication or identity-`K` rejection in `finish`.
  **[Verified]/[Source]**
- **`spake2-conflux 0.6.0`:** Ed25519 check catches identity/pure torsion but misses
  mixed-order/all-`0xff` points (`mul_by_cofactor().is_identity()` alone is insufficient
  when a point has a non-identity cofactor component); Ristretto check only decompresses
  (all-zero identity); `finish` accepts identity `K`; contradicts crate README/Group
  trait contract. **[Verified]/[Source]**
- **`pakery-spake2 0.6.2` P-256:** strict SEC1 tags (uncompressed/compressed only;
  rejects identity `0x00` and malleable compact `0x05`), on-curve check, non-identity
  checks in start/finish, identity-`K` rejection. P-256 has cofactor 1, so on-curve +
  non-identity is the relevant subgroup check. **Deviation:** RFC 9382 §6 specifies
  uncompressed SEC1 for P-256, but pakery also accepts compressed peer shares and builds
  the transcript from raw received bytes (`pA`/`pB`); mixed compressed/uncompressed peers
  could derive different transcripts. Veyra must enforce one canonical wire encoding
  (65-byte uncompressed) at its boundary. **[Verified]/[Source]**
- **`pakery-spake2` Ristretto:** canonical 32-byte decompress; zero decodes as identity
  and is rejected later in `finish` (P8); not RFC 9382 and not selected. **[Verified]**
- **`cpace 0.1.0`:** A2 source review found it only calls
  `CompressedRistretto::decompress` and accepts all-zero identity; no subgroup/identity
  rejection or built-in key confirmation. **[Source]**
- **`opaque-ke 5.0.0-pre.0`:** protocol internals/point validation not deeply reviewed
  (different protocol/out of SPAKE2 scope). **[Limitation]**

---

## 7. Alternative protocol and library comparison (12 criteria)

Candidate rows; criteria are the 12 columns. `P-256` = `pakery-spake2 0.6.2` P-256 suite;
`Ristretto` = same crate's Ristretto suite. All scratch crates compiled locally.

| Criterion | `spake2 0.4.0` | `spake2 0.5.0-pre.0` | `spake2-conflux 0.6.0` | `pakery-spake2 0.6.2` P-256 | `pakery-spake2 0.6.2` Ristretto | `cpace 0.1.0` | `opaque-ke 5.0.0-pre.0` |
|---|---|---|---|---|---|---|---|
| 1. Protocol identity / RFC 9382 conformance | Legacy draft-10 SPAKE2; **No** | Same legacy draft-10; **No** | Fork/custom SPAKE2; **No** | **Yes — RFC 9382 final P-256**; all 4 Appendix B vectors byte-exact | Pakery custom Ristretto suite; **No** (README says non-RFC) | Experimental CPace draft (`draft-haase-cpace-01`); **not SPAKE2** | OPAQUE RFC 9807 aPAKE; **not SPAKE2** |
| 2. Curves/suites | Ed25519 only | Ed25519 only | Ed25519 + Ristretto | P-256-SHA256-HKDF-SHA256-HMAC-SHA256 | Ristretto255 (custom constants) | Ristretto255 | OPAQUE suites (not reviewed deeply) |
| 3. Point validation | **Fails** (zero/ff/identity/torsion/mixed accepted; identity peer `finish` ok) | **Fails** (same; identity/torsion/mixed accepted) | **Partial/fails** (zero/identity/torsion rejected; ff/mixed accepted; Ristretto identity; identity K accepted) | **Passes** P-256 strict SEC1/on-curve/non-identity/identity-K rejection; accepts compressed too (wrapper must enforce 65-byte) | Canonical decode; identity rejected in `finish`; non-RFC | Source accepts zero/identity; no explicit subgroup/identity rejection | Not reviewed deeply [Limitation] |
| 4. Constant-time evidence | Crate says probably not CT; no tests | Same | Crate says probably not CT; optional `subtle` only for confirmation compare | Source hygiene + self-reported CI (Valgrind/crabgrind, dudect advisory); **not independently verified** | Same as P-256 | Experimental; no CT evidence reviewed | Old audit not current; not reviewed |
| 5. Zeroization / secret lifetimes | None in crate state/password; no state serialization | Same | `Password` only; `Spake2` state not zeroized | `Zeroize`/`ZeroizeOnDrop` states/output; `SharedSecret` zeroize+ct_eq; wiping best-effort admitted | Same as P-256 | Not compared; no confirmation MAC | Uses `Zeroizing` patterns; not audited for Veyra |
| 6. Transcript / key schedule / confirmation | Legacy concatenated SHA-256; no built-in confirmation | Same | Custom suite-labeled hash transcript; optional HMAC helper not wired into `finish`; fast HKDF password hash | Exact RFC 9382 LE64 TT, `Hash(TT)`→Ke/Ka, HKDF/HMAC confirmation; caller must bind identities/AAD/roles/confirmation | Non-RFC custom constants/transcript | HKDF-SHA512 transcript; no built-in confirmation | OPAQUE protocol transcript/keys (not SPAKE2) |
| 7. Audit / maturity | Never independently audited (README); 0.4.0 | Never audited; prerelease 0.5.0-pre.0 | Never audited; 0.6.0 | **New 0.6.x (late 2026), unaudited; self-reported CI/testing only** | Same crate hygiene; non-RFC | Experimental, "don't deploy until 1.0"; no audit | Pre-release; 2021 NCC audit of v0.5.0 only (fixes v1.2.0) |
| 8. License | MIT OR Apache-2.0 | MIT OR Apache-2.0 | MIT OR Apache-2.0 | MIT OR Apache-2.0 | MIT OR Apache-2.0 | BSD-3-Clause | Apache-2.0 OR MIT |
| 9. MSRV / edition | 1.60 / 2021 | 1.85 / 2024 | 1.89 / 2024 (README stale 1.60) | 1.88 / 2021 (workspace 1.95) | 1.88 / 2021 | 2018, no `rust-version` | 1.88 / 2024 |
| 10. Dependency / advisory / cargo-deny | dalek 4.1.3; **FAIL RUSTSEC-2026-0620** | dalek 5.1.0; **passes** (RC manifest ranges resolved stable) | dalek 4.1.3; **FAIL RUSTSEC-2026-0620** | **Passes**; P-256 path no dalek; p256 0.14/elliptic-curve 0.14/crypto-bigint 0.7/hkdf/hmac/sha2/rand_core/zeroize/subtle; `#![forbid(unsafe_code)]` | **Passes**; adds dalek 5.1.0 | dalek 2.1.3; **FAIL RUSTSEC-2024-0344 + RUSTSEC-2026-0620**; duplicate subtle | **Passes** advisories; duplicate syn warning; prerelease dependency churn |
| 11. Integration fit (RNG/MHF/roles/error) | Infallible panic-on-RNG; no MHF enforcement; no role binding beyond A/B byte | RNG API change (rand_core 0.10); no MHF; legacy | Optional `rand`; fast password KDF; default confirmation wrapper suite-label bug | Caller-supplied `w` (no MHF); caller `CryptoRng` (README `UnwrapErr` panic path); no role tag/empty-identity/confirmation-order enforcement; AAD only affects confirmation not Ke; needs Veyra wrapper | Not interoperable; non-RFC; don't use | Not a SPAKE2 drop-in; no confirmation | Different protocol flow/trust model; needs separate design/ADR; not drop-in |
| 12. WP-R3C verdict | **Reject** | **Reject** | **Reject** | **Only conditional candidate; NOT approved** (audit/risk acceptance + wrapper + pins required) | **Do not use** | **Reject** (not SPAKE2; advisory/experimental) | **Not a SPAKE2 candidate**; separate ADR/audit only |

**Protocol alternatives:** RFC 9382 defines P-256/P-384/P-521, edwards25519, edwards448
and optional CMAC-AES-128 suites; Appendix B vectors exist only for
P-256-SHA256-HKDF-SHA256-HMAC-SHA256. P-256 (cofactor 1) simplifies subgroup validation
and avoids the `curve25519-dalek` advisory path; Ed25519/Ristretto implementations
examined here failed validation/legacy tests and/or advisory gates. A switch to OPAQUE
(RFC 9807) or CPace is a different protocol class/trust model and would require a new
architecture decision and full review; neither is a drop-in SPAKE2 replacement. The
high-entropy QR path does not strictly need SPAKE2, but the unified pairing proposal uses
SPAKE2 for the 6-digit code path, so a sound PAKE remains required for code-mode pairing.

---

## 8. Dependency and licensing assessment

### 8.1 Candidate metadata **[Verified]/[Doc]**

| Crate/version | License | Edition/MSRV | Notable resolved dependencies | Release / audit status | `cargo-deny` |
|---|---|---|---|---|---|
| `spake2 0.4.0` | MIT OR Apache-2.0 | 2021 / 1.60 | dalek 4.1.3, hkdf 0.12.4, sha2 0.10.9, rand_core 0.6.4 | Older legacy crate; never audited (README) | FAIL advisories |
| `spake2 0.5.0-pre.0` | MIT OR Apache-2.0 | 2024 / 1.85 | dalek 5.1.0, hkdf 0.13.0, sha2 0.11.3, rand_core 0.10.1; optional getrandom 0.4.4 | Prerelease; never audited | OK |
| `spake2-conflux 0.6.0` | MIT OR Apache-2.0 | 2024 / 1.89 | dalek 4.1.3, hkdf 0.12.4, hmac 0.12.1, sha2 0.10.9, secret-utils 0.2.2, zeroize 1.9.2 | Newer fork; never audited | FAIL advisories |
| `pakery-spake2`/`pakery-core`/`pakery-crypto 0.6.2` | MIT OR Apache-2.0 | 2021 / 1.88 | P-256 path: p256 0.14.0, elliptic-curve 0.14.3, crypto-bigint 0.7.12, hkdf 0.13.0, hmac 0.13.0, sha2 0.11.3, rand_core 0.10.1, subtle 2.6.1, zeroize 1.9.2; Ristretto path adds dalek 5.1.0 | New lockstep release 0.6.2 (CHANGELOG 2026-10-26), repo `https://github.com/djx-y-z/pakery`, vcs `6abbf8235e40d7bce975a44aaf423d0e3c436df6`; **no independent third-party audit found**; CT/fuzz/Miri/mutation/dudect evidence self-reported | OK (both paths) |
| `cpace 0.1.0` | BSD-3-Clause | 2018 / none | dalek 2.1.3, hkdf 0.8.0, hmac 0.7.1, sha2 0.8.2, rand_core 0.5.1; duplicate subtle 1.0/2.6.1 | Experimental draft; no audit claim | FAIL advisories (two) |
| `opaque-ke 5.0.0-pre.0` | Apache-2.0 OR MIT | 2024 / 1.88 | dalek 5.1.0, elliptic-curve 0.14.3, crypto-bigint 0.7.12, voprf 0.6.0-pre.2, hkdf/hmac 0.13.0, sha2 0.11.3, zeroize 1.9.2 | Prerelease (CHANGELOG 2026-11-13); NCC audit covered v0.5.0 (fixes v1.2.0), not 5.0.0-pre.0 | OK advisories |

### 8.2 Dependency/supply-chain findings

- **No production dependency change in WP-R3C.** Workspace `Cargo.toml`, `Cargo.lock`
  and `THIRD_PARTY_NOTICES.md`/`licenses/` are unchanged; baseline `cargo deny check`
  passes.
- **Pakery feature trap:** `pakery-crypto` default features are `["std",
  "ristretto255"]`; production selection must use `default-features = false` with only
  `std` + `p256` + `spake2` (and exact pins `=0.6.2` for `pakery-spake2`, `pakery-core`,
  `pakery-crypto`). The P-256 dependency tree confirmed **no `curve25519-dalek`**; the
  Ristretto path pulls `curve25519-dalek 5.1.0`. `getrandom 0.4.4` appears only in the
  harness/scratch graph for RNG supply; `rand_core 0.10` does not provide an OS RNG
  itself.
- **New dependency surface if pakery is adopted:** `pakery-spake2/core/crypto`, `p256
  0.14`, `elliptic-curve 0.14`, `crypto-bigint 0.7`, `hkdf/hmac 0.13`, `sha2 0.11`,
  `rand_core 0.10`, `zeroize 1.9`, `subtle 2.6`, plus any `getrandom`/RNG adapter.
  Final lockfile pin, `cargo-deny` in workspace CI, `THIRD_PARTY_NOTICES.md` and
  `licenses/` verbatim notice/license additions, and cross-platform builds are required
  before production adoption; these were not added now.
- **Licensing:** all candidate license expressions are permissive and accepted by
  workspace policy in scratch checks; adopting pakery/p256 still requires recording
  additional dependency notices and complete license texts per D-07-adjacent notice
  practice (no new copy-left risk identified from the checked metadata). `cpace` is
  BSD-3-Clause, `opaque-ke` Apache-2.0 OR MIT. Exact transitive notice obligations must
  be generated/checked at integration, not hand-waved.
- **MSRV/toolchain:** pakery MSRV 1.88 is compatible with workspace MSRV 1.95.0/stable;
  all candidates compiled with Rust 1.95.0 in scratch workspaces. `spake2 0.5.0-pre.0`
  manifest RC dependency ranges resolving to stable versions is a prerelease risk, not
  an approval.
- **Audit/supply-chain:** `pakery-spake2` does not claim an independent audit; existing
  pakery CI/security testing is self-reported and was not reproduced (beyond the RFC
  vector harness). No evaluator should describe pakery as audited or production-safe.

---

## 9. Transcript, protocol and WP-R3B design review

### 9.1 RFC 9382 final requirements **[Doc]**

- Two-round SPAKE2: roles A/B agreed in advance; A uses `M`, B uses `N`; A sends pA, B
  sends pB; then cA/cB confirmation; each side MUST NOT consider the protocol complete
  until it verifies the peer's confirmation (A verifies cB; B verifies cA).
- `M`/`N` fixed in the prime-order subgroup; for non-tabulated curves RFC 9380 methods
  SHOULD be used, not ad-hoc seeds.
- `len(S)` is 8-byte little-endian; `TT = len(A)||A || len(B)||B || len(pA)||pA ||
  len(pB)||pB || len(K)||K || len(w)||w`; `w` big-endian padded to field/order length;
  empty identities only when implicit, else unknown-key-share risk.
- Key schedule: `Ke || Ka = Hash(TT)` (each at least 128 bits); `KcA || KcB =
  KDF(Ka, nil, "ConfirmationKeys" || AAD, L)`; `cA = MAC(KcA, TT)`, `cB = MAC(KcB, TT)`;
  output `Ke`; `K` itself MUST NOT be used/output as a shared secret.
- Ciphersuites table: P-256/P-384/P-521, edwards25519, edwards448, optional
  CMAC-AES-128. P-256 constants compressed:
  `M = 02886e2f97ace46e55ba9dd7242579f2993b64e16ef3dcab95afd497333d8fa12f`,
  `N = 03d8bbd6c639c62937b04d997f38c3770719c629d7014d49a24b4f98baa1292b49`;
  edwards25519 constants
  `M = d048032c6ea0b6d697ddc2e86bda85a33adac920f1bf18e1b0c6d166a5cecdaf`,
  `N = d3bfb518f44f3430f29d0c92af503865a1ed3281dc69b35dd868ba85f886c4ab`.
  Appendix B provides vectors only for P-256-SHA256-HKDF-SHA256-HMAC-SHA256 (four).
- Other requirements: uniform/rejection-sampled scalars, no scalar reuse, MHF SHOULD be
  used for `w` and the protocol MUST define `w` derivation, no augmentation in SPAKE2
  (use OPAQUE if needed).

### 9.2 Candidate transcript summary

- **`spake2 0.4.0`/`0.5.0-pre.0`:** legacy draft-10 constants and 6×32-byte concatenated
  hash transcript; no RFC 9382 key schedule/confirmation; fast HKDF password scalar; no
  P-256; 33-byte messages with role byte. **[Verified]/[Source]**
- **`spake2-conflux 0.6.0`:** custom transcript/confirmation; legacy Ed25519 constants;
  custom Ristretto constants; confirmation helper not wired into `finish`; default
  wrapper suite-label bug; identity `K` accepted. **[Source]/[Verified]**
- **`pakery-spake2 0.6.2` P-256:** exact RFC 9382 P-256 constants; 65-byte uncompressed
  SEC1 outputs; `build_transcript` implements the RFC LE64 length-prefixed `TT`;
  `Hash(TT)` → 16-byte `Ke`/`Ka`; HKDF-Extract/Expand `"ConfirmationKeys"||AAD` →
  `KcA`/`KcB`; HMAC-SHA256 over `TT`; `SharedSecret`/verification constant-time.
  P1–P4 reproduced RFC Appendix B values byte-exact. **[Verified]**

### 9.3 Veyra wrapper/protocol duties (even with pakery)

- **Roles/identities:** RFC 9382 P-256 messages carry no explicit role byte; pakery's
  raw `finish` with a reflected share succeeds and derives a different key, with
  confirmation rejection only if verified (P5). Veyra must fix roles (e.g. client A /
  host B or per WP-R3B), encode role + protocol context in non-empty identities, bind
  the full `T` (including `pairing_id`, host/device IDs/keys/SPKI/host name, nonces,
  scopes, both messages), and enforce confirmation order/verification before accepting
  pairing or releasing identity/credential state.
- **Context/AAD:** `pairing_id` is excluded from SPAKE2 `shared_ctx` (code-mode client
  cannot know it before claim; WP-R3B correction retained) but must be bound in `T`,
  signatures and confirmations. Note pakery's AAD affects only confirmation keys, not
  `Ke`; bind context in identities/transcript and derive paired-device keys from `Ke`
  only after confirmation with domain-separated HKDF for Veyra contexts.
- **Encoding strictness:** enforce 65-byte uncompressed SEC1 P-256 at Veyra boundary
  (reject compressed even though pakery accepts it and hashes raw received bytes);
  reject empty identities; strict canonical base64url/LP/UTF-8/hex/scope validation;
  reject malformed/truncated inputs before crypto.
- **`w` derivation:** pakery takes caller-supplied `w` and does not enforce an MHF. Veyra
  must define a versioned rule (e.g. Argon2id with explicit parameters/salt/domain
  separation per D-15 policy for low-entropy codes; documented versioned KDF for
  high-entropy QR secret; RFC 8265 normalization where applicable) producing 64 bytes
  for `scalar_from_wide_bytes` (big-endian mod n), with recorded parameters/test
  vectors.
- **RNG:** pass a fallible adapter over Veyra's platform secure RNG mapped to pairing
  failure; never use a panic-on-failure `UnwrapErr` path in production; fresh ephemeral
  scalars/nonces per claim; no reuse.
- **Errors/secrets:** normalize all peer-facing failures to generic `pairing_failed` (no
  oracle); zeroize wrapper copies; keep pairing secret/code/`K`/proofs/MACs memory-only;
  never log secrets; one-shot client code semantics/no auto-retry.
- **Host-first confirmation retained:** `host_confirm` remains in claim response; the
  earlier offline-enumeration hypothesis was disproved and retracted in WP-R3B; do not
  relocate it or weaken atomic attempt accounting (≤5 evaluated claims/window, 6th
  rejected; malformed syntax 422 without consuming an attempt).
- **TLS/SPKI:** TLS 1.3-only with pinned host SPKI/host_id; code-mode provisional cert
  checks strict; client hard-fails pin mismatch (no TOFU/auto-repin); local-admin client
  must pin host SPKI/host_id before sending `vla_`; `aws-lc-rs` provider/CMake/PQ
  remains unvalidated (only prior Linux loopback `ring` evidence). **[Limitation]**

---

## 10. Pairing-secret storage reconciliation

### 10.1 Current schema/code facts **[Source]/[Verified]**

- `crates/veyra-storage/src/migrations/0001_initial.sql` `pairing_session`: `id TEXT PK`,
  `secret_hash TEXT NOT NULL`, `short_code_hash TEXT NULL`, `state TEXT NOT NULL`,
  `attempts INTEGER NOT NULL`, `created_at`/`expires_at`/`consumed_at INTEGER`.
- No repository reads/writes `pairing_session` except `purge_expired_pairing_sessions`
  (`DELETE ... WHERE expires_at <= ?`, operations.rs:978–990). The only insert is a test
  providing placeholder `'hash'` (`operations.rs:1117–1124`), proving the `NOT NULL`
  column forces a value even for an "unused" table.
- `migrations.rs` embeds `0001_initial.sql` with `include_str!` and enforces its SHA-256
  checksum; editing `0001_initial.sql` in place would break existing DBs. Tests couple
  to the version-1 table inventory (`tests/migrations.rs:15–38`,
  `tests/export_backup.rs:297`).
- Backup copies the full DB including ephemeral tables (`backup.rs:9–12`); export
  excludes pairing/session data (`export.rs:3`). Any populated pairing row would enter
  backups.
- Requirement sources: D-15 approval ("pairing secrets remain memory-only";
  `SECURITY_DECISIONS_APPROVAL_RECORD.md`), `STORAGE_DESIGN.md` principle ("Secrets are
  not data... never enter SQLite"), WP-R3B report, THREAT_MODEL T-40/T-60/assumption 14,
  and `INTERFACE_CONTRACTS.md` §5.5.3 item 6.

### 10.2 Reconciliation result and target architecture

**Persistence is not required by the protocol.** `pairing/start` creates one in-memory
window; `claim` needs the live secret/proof or short code and host SPAKE2 ephemeral state
(a stored hash cannot drive SPAKE2 or verify the raw-secret HMAC proof); `confirm` needs
the pending claim snapshot to recompute `T`/verify signatures. Only the resulting
`device` row and `device_paired` audit event are durable. `/v1/auth/*` challenge/session
state is likewise proposed in-memory.

**Target invariant (for future M6; no code/schema change in WP-R3C):**

- **Durable (SQLite, schema v1 metadata as-is):** `host_identity` metadata, `device` rows
  (including revoked rows for audit/fresh-key policy), `audit_event` identifier-only
  kinds, permission grants/conversations/turns. No pairing secret/code/SPAKE2 state.
- **Ephemeral (host process memory only, `veyra-host` composition):** at most one
  `PairingService` window behind a mutex: `pairing_id`, mode eligibility, state
  (`Open | Claimed | Consumed | Locked | Expired | Closed`), attempts 0..=5, expiry, claim
  deadline (≤60 s), per-claim fresh `host_nonce` and host SPAKE2 ephemeral state, pending
  claim snapshot; secret (32 bytes) and short code in zeroizing/redacted secret wrappers,
  zeroized on close/expire/lock/consume/new-start. `AuthState` in-memory challenge table
  and session table keyed by `SHA-256(token)` only (bounded, monotonic TTLs, cleared on
  restart, live device/scope checks).
- **Never read/write `pairing_session` as authority; never populate
  `secret_hash`/`short_code_hash`.** Legacy rows must be ignored and purged (migration or
  startup `DELETE FROM pairing_session`; `purge_expired_pairing_sessions` is insufficient
  for unexpired legacy rows if a table remains).
- **Atomic confirm:** hold the window mutex across one `BEGIN IMMEDIATE` SQLite
  transaction inserting the device row + `device_paired` audit; transition in-memory
  window to `Consumed`/closed; no window secret row is written. A crash between memory
  consume and DB commit loses the window (restart closes all windows) and may leave a
  device row — recoverable by re-pair/re-auth; no durable window state needed.
- **Single active window / single instance:** enforce single-instance host process so
  two processes cannot each hold a window/port (stated M6 requirement).
- **Validation order:** strict body/header caps → DTO strict canonical validation (422
  `validation_failed`) → window lookup → generic `pairing_failed` 403 → rate limit 429 →
  evaluate one attempt; malformed syntax never touches the window.

**Restart/interrupted-session behavior matrix:**

| Moment | Durable state | Ephemeral state | Correct post-restart behavior |
|---|---|---|---|
| Before `start` | none | none | Fresh window possible; otherwise generic `pairing_failed`. |
| `start` done, no claim | `pairing_started` audit (identifier only) | Open window (secret/code/expiry) | Window gone; claim → generic `pairing_failed`; admin opens new window. |
| Claim pending | same | pending snapshot + claim deadline | Window gone; any confirm stale → generic `pairing_failed`; no device row. |
| Confirm evaluated, DB commit not committed (crash) | no device/audit | consumed/locked | Window gone; client rescans/re-enters; no duplicate-device path. |
| DB commit done, response lost | device row + `device_paired` | consumed/closed | Device active; QR-mode client (verified host pin) may re-auth via device key/`/v1/auth/*`; code-mode client must use fresh window (no auto-pin), admin can revoke orphan. |
| Host restart during any window/challenge/session | durable rows only | all lost | All windows/challenges/sessions invalid; generic failures/401; re-auth or new window. |
| Legacy `pairing_session` row present | row exists | none | Ignored and purged; never read as authority. |

### 10.3 Other storage gaps found by A3 (no changes made)

- **`put_host_identity` is an UPSERT** (`operations.rs:776–799`) contradicting D-22
  "no upsert overwrite"/fail-closed mismatch; no create-only host-identity API, no
  derived-key consistency helper, no reset/delete API or `spki_sha256` validation.
- **Device registry:** `insert_device` has no duplicate/public-key check; no
  `list_devices` or lookup-by-public-key; no `device.public_key` unique constraint/index;
  `validate_text` name limit 128 vs protocol 64; `paired_by` unconstrained; no scope-change
  API; no bulk revoke/reset; `revoke_device` updates device/session/grants in one
  transaction but appends no audit and cannot clear in-memory challenges/SSE.
- **Audit kinds:** `AUDIT_EVENT_KINDS` already allows `device_paired`/`device_revoked`
  (17 kinds total) but rejects 9 WP-R3B-proposed M6 additions: `pairing_started`,
  `pairing_failed`, `pairing_locked`, `device_scope_changed`, `device_authenticated`,
  `device_auth_failed`, `local_admin_auth_failed`, `host_identity_created`,
  `host_identity_changed`. Code needs update; no schema migration is needed because
  `kind` is TEXT.
- **Dead `session` table:** no `token_hash` column; `revoke_device` updates rows no one
  writes; M6 must choose in-memory sessions (recommended) or a future persisted token-hash
  schema.
- **`turn.origin_device_id`:** absent from schema v1 and core `Turn` (while
  `PermissionRequest` has it); origin-device binding cannot survive restart without a
  future migration or a documented in-memory limitation (separate authz gap, G-8).
- **Stale comments:** `operations.rs:163` and `veyra-core/src/ports.rs:349` still carry
  stale D-15 wording (code-comment cleanup for a future package; not edited in WP-R3C).

### 10.4 Future additive migration `0002` (design only; NOT implemented)

Because `0001_initial.sql` is checksum-enforced, any reconciliation must be an additive
migration in a future schema-freeze/D-07-authorized package (schema v1 remains unfrozen;
no real user data; D-07 not closed):

1. Drop `pairing_session` (preferred — protocol needs no durable window metadata) **or**
   recreate it metadata-only with no secret columns and CHECKs on state/attempts; document
   it is never authoritative and not written by M6.
2. Optionally add a `UNIQUE INDEX` on `device(public_key)` if the owner confirms the
   fresh-device-key re-pair policy (revoked rows stay; uniqueness across active+revoked).
3. Decide `session`: drop unused table (recommended for in-memory sessions) or migrate
   to token-hash model with restart-invalidation semantics.
4. Separately decide `turn.origin_device_id` persistence.
5. Include v1→v2 fixtures, updated table-inventory/schema-version tests, checksum-refusal
   tests, and negative tests proving no secret-like columns/writes.
6. Must work under a future SQLCipher provider; no plaintext secret columns regardless.

---

## 11. Authentication contract and DTO alignment

### 11.1 Confirmed defects in `crates/veyra-protocol/src/pairing.rs` **[Source]/[Verified]**

1. **Noncanonical base64url accepted:** `validate_base64url` only checks length/charset;
   no decode/re-encode equality, trailing-bit/padding check. Executed check accepted a
   43-char QR `pairing_secret` with noncanonical trailing bits; affects every base64url
   field (nonces, keys, proofs, `spake2_msg`, signatures, confirmations).
2. **`addresses` not host:port validated:** only checks non-empty ≤255, no control chars,
   contains `:`. Executed check accepted `http://...` and `user@host:443`; no IP/host/
   port grammar, IPv6 brackets or canonicalization.
3. **Claim-response `host_name` unvalidated:** empty/control-character values validate;
   mode consistency (`spake2_msg` presence/side) not enforced.
4. **SPAKE2 side tags/role bits unchecked:** only length/charset, no decode to 33 bytes,
   no `'A'`/`'B'` side tag or canonical point encoding check.
5. **Required additive fields absent, unknown fields ignored:** `PairingConfirmRequest`
   has no `host_nonce`; `PairingClaimResponse` has no `protocol_version`;
   `DeviceCredentialDto` lacks `device_name`/`protocol_version`. No
   `#[serde(deny_unknown_fields)]`, so confirm with `host_nonce` / claim response with
   `protocol_version` parses with fields silently ignored (executed both `true`), hiding
   contract drift and binding fields.
6. **Missing validators/default scopes:** `PairingStartRequest` has no `validate()`;
   `ttl_seconds` unbounded; `allowed_scopes` unvalidated; `PairingClaimRequest
   .requested_scopes` defaults to `[]` and validates (executed), conflicting with S-2
   omitted-→default-scopes policy; no `DEFAULT_PAIRED_SCOPES` constant or known-scope set
   exists.
7. **Secret DTO exposure:** all pairing DTOs derive `Debug`/`Clone` (and PartialEq/Eq/
   serde); `short_code` and `pairing_secret` are plain `String`s; `Debug` prints them,
   `Clone` duplicates them, no `Zeroize`/custom redacted `Debug`; proofs/confirmations/
   nonces/signatures are ordinary `String`s. Conflicts with memory-only/secret-DTO
   redaction/zeroization conditions.
8. **Shape-only tests:** only one valid QR/start/claim/confirm happy path plus a few
   length failures; golden fixture `tests/fixtures/pairing_start.json` covers start only;
   no negative tests for noncanonical base64url, address grammar, `host_name` controls,
   role tags, unknown fields, required additive fields, default scopes or secret
   redaction.

### 11.2 Architecture/contract gap list (A3 G-1…G-20)

- **G-1** schema `pairing_session.secret_hash NOT NULL`/`short_code_hash` vs D-15 (High).
- **G-2** missing `protocol_version` claim / `host_nonce` confirm in DTOs and contract
  JSON while DATA_FLOW/ARCHITECTURE already describe them (High).
- **G-3** credential DTO missing `device_name`/`protocol_version` bound by proposed
  signature; decide additive credential fields vs outer-response canonical input (High).
- **G-4** no `/v1/auth/challenge` or `/v1/auth/token` DTOs/module/fixtures (High).
- **G-5** default-empty requested scopes/no known-scope list/`DEFAULT_PAIRED_SCOPES` (High).
- **G-6** missing strict canonical decoding, Ed25519/weak-key check, SPAKE2 side-tag,
  sorted/known scopes, claim `host_name`, strict address validation (High).
- **G-7** `put_host_identity` upsert vs D-22; no create-only/delete/validation API (High).
- **G-8** no durable `turn.origin_device_id` (High, separate authz).
- **G-9** no HTTP local-admin auth context/header scheme; D-21 open; reset bootstrap
  when credential unavailable undecided (High).
- **G-10** secret DTO `Debug`/`Clone`/`String`, no zeroization; `SecretBytes` unused (High).
- **G-11** 9 proposed audit kinds rejected; `revoke_device` doesn't audit; SSE event list
  lacks new kinds (Medium).
- **G-12** no device public-key uniqueness/lookup/list/scope change; name bound mismatch
  (Medium).
- **G-13** dead `session` table without `token_hash`; ambiguous in-memory vs persisted
  (Medium).
- **G-14** start response missing `v`/`allowed_scopes` echo; start request no validate;
  TTL clamp host-only (Medium).
- **G-15** no serde-deserialization→422 mapping; `VeyraError` catch-all InternalError;
  ensure `pairing_unavailable` only host-level (Medium).
- **G-16** contract DELETE/PATCH devices only lists `devices.manage`, not LocalAdmin;
  decide (Medium).
- **G-17** `pair_`, `chl_`, `vst_`, `vla_` formats absent from INTERFACE_CONTRACTS §1
  (Low).
- **G-18** §5 blanket auth exception omits `/v1/auth/*`; DATA_FLOW startup misses D-22
  check; DATA_FLOW confirm wording implies DB window consume; stale D-15 comments (Low).
- **G-19** host_name policy/UX sanitization, `GET /v1/info` pre-auth question open (Low).
- **G-20** TLS provider/PAKE advisory/audit/zeroization unresolved; no crypto deps in
  workspace (Condition).

### 11.3 Existing error/contract alignment

- `veyra-protocol::error` has 43 error codes including `pairing_failed`/
  `pairing_unavailable` (both 403, non-retryable) and `unauthenticated` (401),
  `local_admin_required` (403), `origin_device_mismatch` (403), `validation_failed`
  (422), `rate_limited` (429). No new error code is required if the 43 existing codes
  are used as proposed; route layer must map malformed JSON/DTO validation to 422
  `validation_failed` explicitly and reserve `pairing_unavailable` for host-level
  disabled/unavailable only. Adding any code would require updating error constants,
  both 43-count tests and contract docs.
- Compatibility: additive v1 fields are allowed by §5.6; because no shipped client/
  server exists there is no runtime migration, but adding required `host_nonce` to
  confirm changes v1 semantics and must be documented in §5.5/§5.5.3 with updated
  golden fixtures and negative tests. `pairing_id` is excluded from SPAKE2 shared
  context but bound in `T`; host-first `host_confirm` retained; credential signature
  input must either add credential fields (`device_name`, `protocol_version`) or define
  the outer-response canonical input — owner decision (G-3).

### 11.4 Contract/documentation corrections applied by WP-R3C

Minimal, non-semantic/status clarifications (see §15.2): `/v1/auth/*` added to the
unauthenticated-bootstrap exception sentence in `INTERFACE_CONTRACTS.md` §5; §1 notes
proposed pending identifier formats `pair_`/`chl_`/`vst_` and only mentions `vla_` as an
unaccepted D-21 Option A proposal; §5.5 clarifies shipped DTOs do not yet contain the
proposed additive fields/credential binding (pending D-06); `STORAGE_DESIGN.md` §3.4/§10
records the memory-only target/legacy purge and schema v1 unfrozen status;
`DATA_FLOW.md` §1 adds the D-22 startup consistency/fail-closed step and §5 clarifies
in-memory window consume + one DB transaction for device/audit and memory-only pending
claim. No decision status or ADR was changed.

---

## 12. Executable test results and limitations

All executions are isolated/disposable under gitignored `target/wp-r3c-*`; **none are
production tests and none were added to the workspace.** **[Verified]** (local Linux
x86_64, Rust 1.95.0, cargo-deny 0.22.2).

| Evidence | Result | Artifact |
|---|---|---|
| Workspace baseline `cargo deny check` | **PASS** — advisories/bans/licenses/sources ok | `target/wp-r3c-baseline-deny.txt` (run/re-run 2026-12-27) |
| Workspace `Cargo.lock` grep | No `spake2`/`curve25519-dalek`/`rustls`/`ed25519-dalek`/`base64`/`subtle`/`x509-parser`/`axum`/`opaque-ke`/`cpace`/`pakery` | `Cargo.lock` |
| Seven candidate scratch `cargo check` builds (six candidate crates incl. two pakery suites) | All compiled | `target/wp-r3c-a1/logs/*-check.txt` (7 logs) |
| Candidate `cargo-deny` (copied `deny.toml`) | `spake2 0.4.0` FAIL RUSTSEC-2026-0620; `spake2-conflux 0.6.0` FAIL RUSTSEC-2026-0620; `cpace 0.1.0` FAIL RUSTSEC-2024-0344 + RUSTSEC-2026-0620; `spake2 0.5.0-pre.0`, `pakery-p256`, `pakery-ristretto`, `opaque-ke 5.0.0-pre.0` OK | `target/wp-r3c-a1/logs/*-deny.txt` |
| `pakery-spake2 0.6.2` P-256 harness | **9/9 passed** — P1–P4 all four RFC 9382 Appendix B P-256 vectors byte-exact; P5 wrong secret/identity/AAD/cross-share/reflection negatives; P6 strict P-256 SEC1 validation; P7 identity K rejected; P8 Ristretto non-RFC warning; P9 CSPRNG agreement | `target/wp-r3c-research/harness-pakery/out/wp_r3c_pakery_results.json`, `target/wp-r3c-a1/logs/pakery-p256-run.txt` |
| `spake2 0.5.0-pre.0` harness | **2/3 passed** — S1 functional agreement/role/truncation pass; **S2 FAIL** (zero32/ff32/identity accepted); S3 legacy constants/transcript confirmed | `target/wp-r3c-research/harness-spake2/out/wp_r3c_spake2_050_results.json`, `spake2-050-run.txt` |
| `spake2 0.4.0` degenerate acceptance (A2) | zero32/ff32/identity/order8/mixed accepted; `finish(identity peer)` ok=true | `target/wp-r3c-a2/output.txt` |
| `spake2-conflux 0.6.0` run/properties (A1/A2) | agreement true, 33-byte messages tags 0x41/0x42; zero32/identity rejected; **ff32 accepted**; point props: ff32 non-identity/non-torsion-free/cofactor_id=false; Ristretto zero32 accepted source-level | `spake2-conflux-run.txt`, `spake2-conflux-point-props.txt`, `target/wp-r3c-a2/output.txt` |
| `curve25519-dalek 4.1.3` point properties (A2) | identity/torsion/mixed round-trip; identity `is_identity`/cofactor-id true; order8 non-identity/non-torsion-free/cofactor-id true; mixed all false | `target/wp-r3c-a2/output.txt` |
| DTO validation checks (A2) | noncanonical QR base64url accepted; URL/userinfo addresses accepted; empty/control `host_name` validates; `host_nonce` confirm and `protocol_version` claim silently ignored; default empty scopes parses | `target/wp-r3c-a2/output.txt` |
| RFC 9382 text/constants/Appendix B | P-256 constants/M/N and four vectors verified; no edwards25519 Appendix B vectors exist | `target/wp-r3c-research/evidence/rfc9382.txt` |
| A3 architecture review | Read-only alignment; verdict CONDITIONAL PASS memory-only / NO-GO M6; G-1…G-20 detailed | `target/wp-r3c-a3/WP_R3C_A3_ARCHITECTURE_ALIGNMENT_REVIEW.md` |
| A4 independent final review | PASS WITH CORRECTIONS; material M1–M3 + minor m1–m4 resolved; see §13.4 | `target/wp-r3c-a4/A4_FINAL.md` |
| Prior WP-R3B harness/reference (not re-run) | 55/55 isolated tests + 38/38 Python checks retained as prior evidence | `docs/reviews/fixtures/WP_R3B_S2_*` |

**What these tests do and do not prove:** they prove protocol vector agreement,
functional negative behavior and specific point/DTO acceptance on the tested builds;
they do **not** prove constant-time execution, absence of side channels, memory
zeroization under all paths, freedom from logic/protocol integration flaws, independent
audit assurance, cross-platform behavior, or production TLS/provider correctness. Local
Linux x86_64 evidence only; no Windows/macOS/ARM, no timing/dudect/Valgrind/fuzz, no
production pairing/TLS/DTO/schema integration, no `aws-lc-rs` build/CMake/PQ test.

---

## 13. Independent review findings and reconciliation

All reviews were real read-only child sessions (general accessible reviewers; no
canonical/code/manifest/Git changes by reviewers; scratch outputs only in gitignored
`target/`). The primary agent verified key claims against source/artifacts before
integrating them. Specialized-reviewer tool-access limitations from prior WP practice
are noted; no reviewer was a formal cryptographer or third-party auditor.

### 13.1 A1 — Cryptographic research (child `ses_d4a82cfc1ffeRVkCa2YKn1VytZ`)

- **Artifact:** `target/wp-r3c-a1/A1_FINAL.md`; **verdict:** no evaluated crate
  production-ready; RFC 9382 P-256 pakery only conditional candidate; reject legacy
  spake2/conflux/cpace/opaque.
- **Key verified findings adopted:** advisory scope/backend table and candidate graph
  results; legacy constants/transcript/validation defects; conflux mixed/ff/Ristretto
  issues and `finish`/confirmation gaps; pakery P1–P9 results, exact RFC transcript/key
  schedule, compressed-P256 acceptance/raw-byte transcript deviation, empty identities,
  no role tag/reflection, AAD only affects confirmation not `Ke`, no MHF, RNG panic
  path, default feature trap, best-effort wiping, no independent audit; owner decisions
  and wrap conditions. All aligned with artifacts inspected and A2/A3 findings.

### 13.2 A2 — Security review (child `ses_d4a82bb2cffeq04wb0wDEKoS3F`)

- **Artifact:** `target/wp-r3c-a2/A2_FINAL.md`; **verdict:** **NO-GO** for production
  candidate stack/contract/schema; WP-R3B CONDITIONAL GO research only; M6 not
  authorized.
- **Key verified findings adopted:** executed dalek/spake2/conflux point acceptance
  (including conflux identity `K`, confirmation helper not wired, Ristretto zero32);
  DTO flaws in §11.1 all reproduced via executed checks; storage/auth blocking
  conditions (pairing_session conflict, dead session/token hash, D-21 open, D-22 reset
  bootstrap, D-15 conditions); comprehensive blocking conditions list; explicit
  statement that functional vectors are not cryptographic proof. No material
  contradiction with A1/A3; A2's `opaque-ke` review is metadata-level (recorded as
  limitation).

### 13.3 A3 — Architecture alignment (child `ses_d4e5ed465ffe6hrWaw9u1s3Oot`)

- **Artifact:** `target/wp-r3c-a3/WP_R3C_A3_ARCHITECTURE_ALIGNMENT_REVIEW.md`;
  **verdict:** **CONDITIONAL PASS** for memory-only architecture direction; **NO-GO**
  for M6 implementation; no protocol redesign required.
- **Key verified findings adopted:** exact `pairing_session` DDL/code/test/checksum
  facts; memory-only requirement sources and restart/crash matrix; target `0002`
  additive migration scope; G-1…G-20 gaps (including `put_host_identity` upsert, device
  lookup/uniqueness, audit kinds, dead session, turn origin, DTO/contract/tests, doc
  defects); host identity startup/reset/fresh-key policy analysis; minimal doc change
  recommendations and future implementation boundaries; remaining owner decisions.
  All cited lines/source facts shared with the primary review were verified.

### 13.4 A4 — Independent final review (child `ses_d4a78265effeonBJjc6nq4Wrzu`)

- **Artifact:** `target/wp-r3c-a4/A4_FINAL.md`; **verdict:** **PASS WITH CORRECTIONS**
  (research substance, scope discipline and decision/status preservation passed; material
  report/document corrections required before finalization; no scope violation, status
  change or production implementation found).
- **Material findings and resolution:**
  - **M1 — missing candidate `*-check.txt` provenance:** only four of six claimed check
    logs existed; resolved by producing the missing `pakery-p256-check.txt`,
    `spake2-050-check.txt` and `spake2-conflux-check.txt` logs (all compiled); all seven
    scratch candidate logs now exist under `target/wp-r3c-a1/logs/`.
  - **M2 — A4 placeholder / forward references:** resolved by replacing the placeholder
    with this A4 record and reconciling header/§1.1/§13.4/Home references.
  - **M3 — stale verification/pending wording, inaccurate commit claim and Graphify
    record:** resolved by recording actual 2026-12-27 workspace verification and Graphify
    results in §15.3/§15.4, recording the baseline deny log artifact, and committing the
    final report and doc changes as one dedicated conventional commit without push
    (performed after report finalization; pre-existing untracked files excluded).
- **Minor findings resolved:** m1 `Home.md` vector count corrected to 4/4 RFC 9382
  P-256 Appendix B vectors (9/9 harness checks); m2 `STORAGE_DESIGN.md` §10
  future-purge wording corrected; m3 report §15.2 auth-bootstrap wording aligned with
  the canonical doc; m4 baseline `cargo deny` artifact path recorded
  (`target/wp-r3c-baseline-deny.txt`).
- **Verified passes:** report structure, disposition separation, test-not-proof
  limitations and verdict; advisory/candidate logs/dependency trees/harness JSONs/A2
  execution output/vendored source/repository source line facts; canonical doc edits
  minimal and status-preserving; relative links resolve (0 broken across the seven
  edited/added docs).
- **Reviewer limitations:** read-only; A4 did not re-run Rust workspace checks,
  candidate harnesses, `cargo deny` or `graphify` (the primary agent re-ran workspace
  checks and `graphify update .` and recorded outcomes in §15.3/§15.4); child session
  IDs are not independently verifiable from repository artifacts; no independent
  cryptographic audit, constant-time measurement, Valgrind/dudect run or native
  Windows/macOS/ARM testing was performed.

---

## 14. Residual risks, unacceptable issues and disposition summary

### 14.1 Unacceptable as-is (do not implement/ship)

1. Any use of `spake2 0.4.0`, `spake2 0.5.0-pre.0`, `spake2-conflux 0.6.0` or
   `cpace 0.1.0` as the pairing PAKE (legacy/unrelated protocols; advisory failures or
   only advisory-passing prerelease; degenerate point acceptance; CT/zeroization gaps).
2. `opaque-ke 5.0.0-pre.0` as a SPAKE2 drop-in (different protocol/flow, prerelease,
   audit covers old versions only, not deeply reviewed).
3. `pakery-spake2` Ristretto suite (non-RFC constants/no conformant peer).
4. Using the current `pairing.rs` DTO/validation or schema v1 as an M6 implementation/
   freeze target (strict validation/additive fields/secret hygiene/memory-only schema
   gaps).
5. Storing `pairing_session.secret_hash`/`short_code_hash` or any pairing-secret
   verifier in SQLite, or freezing/using schema v1 before D-07 closure (plaintext DB
   would contain an offline 10^6 code verifier).
6. Loopback-only or unauthenticated local-admin authentication; sending `vla_` without
   host SPKI/host_id pinning.
7. Suppressing RUSTSEC-2026-0620, broad `cargo-deny` exceptions, or relying only on
   AVX-512 build-flag workarounds.
8. Production pairing/TLS/auth code or dependency/schema changes before owner approvals.

### 14.2 Residual risks to carry forward

- **No independently audited candidate.** Pakery 0.6.2 is new and unaudited; its
  CT/fuzz/Miri/mutation/Valgrind claims are self-reported and not reproduced. No
  timing/dudect/ctgrind/fuzz runs were performed here.
- **New dependency surface/supply chain:** pakery-* and p256/elliptic-curve/crypto-bigint
  etc.; pins, notices/licenses, workspace `cargo-deny` CI and all-target builds still
  required; default-feature Ristretto trap; RNG adapter needed because `rand_core 0.10`
  has no OS RNG and README uses panic-on-failure `UnwrapErr`.
- **Wiping is best-effort** even in pakery (`K`, `CtOption` temporaries, registers/
  moved values); Veyra must zeroize wrapper copies and prevent secret logging/persistence.
- **Protocol integration risks:** empty identities/unknown key share, missing role byte/
  reflection, confirmation order not enforced by crate, AAD not binding `Ke`, raw
  compressed/uncompressed bytes entering `TT`, no MHF enforcement/caller-supplied `w`,
  error-class oracle leakage, RNG failure handling, canonical encoding/bounds, host-first
  ordering, atomic attempt limits/one-shot client.
- **Legacy crate traps:** `spake2 0.5.0-pre.0` passes advisory checks while remaining
  legacy/non-RFC and accepting degenerate points; conflux's optional confirmation helper
  is not called; plausible APIs/happy-path tests are not security evidence.
- **TLS/provider:** only prior Linux loopback `ring` evidence; `aws-lc-rs`/CMake/PQ/
  license/build validation unperformed; provider choice unresolved; no exporter/channel
  binding; SPKI/transcript binding used instead; native Windows/macOS/mobile evidence
  remains M6/M7.
- **D-15/M1-06/D-22/D-07 conditions remain:** Windows file fallback ACL hardening,
  macOS extended ACL check, native keychain evidence, M6-02 unlock UX; D-22 reset/
  recovery/startup fail-closed/API gaps; D-07 licensing/key-check/SQLCipher activation/
  schema freeze unclosed; schema v1 plaintext and no real user data.
- **Same-OS-user malware** can read OS secret storage/process memory; no absolute privacy
  claim; local-admin token does not defend same-user compromise. Code is only ~20 bits,
  so host atomic ≤5-attempt accounting/rate limits/generic errors and client one-shot/
  no-auto-retry are essential; QR screen exposure/UI sanitization/clock monotonicity/
  rate-limit/body-cap tuning remain implementation considerations.
- **Evidence scope:** local Linux x86_64 only; no native/ARM/timing/fuzz/audit/TLS
  production integration; RFC Appendix B only P-256 vectors; edwards25519 has no
  official Appendix B vectors here.

---

## 15. Migration and canonical documentation implications

### 15.1 Migration implications (none implemented)

- **No migration/schema change was made in WP-R3C.** Schema v1 remains provisional,
  unfrozen, plaintext at rest; no `StorageCipher`/SQLCipher; no real user data.
- **`0001_initial.sql` is checksum-enforced and must not be edited.** Future migration
  `0002` (scope in §10.4) is blocked behind D-07 conditions + ADR-0011 acceptance +
  owner/architecture authorization for schema-freeze/migration. Until then:
  - `pairing_session` is **never populated/read**; legacy rows are ignored and must be
    purged by any future migration/startup cleanup (existing expiry-only purge helper is
    insufficient for unexpired legacy rows).
  - No M6 pairing write path may be implemented before reconciliation; schema v1 cannot
    be frozen with secret columns.
  - Tests coupled to v1 (`tests/migrations.rs` table inventory,
    `tests/export_backup.rs` schema version, raw pairing_session insert) must be updated
    with the future migration, including v1→v2 fixtures and checksum-refusal tests.
- **No wire migration exists** for additive DTO fields (no shipped clients/servers), but
  fixtures/tests/contract text must be updated with D-06 approval; required `host_nonce`
  changes v1 semantic behavior and must be documented accordingly.

### 15.2 Documentation edited in WP-R3C (minimal, status-preserving)

All edits are in canonical project-local Obsidian `docs/` (no ADR/decision status
changed):

1. **`docs/reviews/WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md`** — this report.
2. **`docs/reviews/S-2_DEVICE_PAIRING_TLS_SPIKE.md`** — WP-R3C errata/addendum added
   after the WP-R3B errata, pointing to this report; original historical text retained.
3. **`docs/INTERFACE_CONTRACTS.md`** — §5 opening clarifies auth exceptions: pairing
   bootstrap (`POST /v1/pairing/start` requires local-admin authentication; `claim`/`confirm`
   require a live pairing window) and the TLS-only device-session bootstrap endpoints
   `POST /v1/auth/challenge` and `POST /v1/auth/token` (proposed, pending D-06);
   §1 adds a pending-format note for `pair_`/`chl_`/`vst_` and mentions `vla_` only as
   unaccepted D-21 Option A proposal; §5.5 states shipped `pairing.rs` DTOs do not yet
   contain proposed `protocol_version`/`host_nonce`/credential `device_name` fields and
   clarifies credential signature input choice pending D-06.
4. **`docs/STORAGE_DESIGN.md`** — §3.4 records memory-only target invariant (window
   secret/code/SPAKE2 state/proofs never persisted; `pairing_session` deprecated/unwritten
   and never read as authority; legacy rows purged/ignored; future additive `0002`
   removes/neutralizes secret columns; schema v1 unfrozen; no change now); §10 replaces
   expiry-only purge wording with memory-only state + legacy-row purge/restart discard
   wording; §3.2 records the factual G-8 `turn.origin_device_id` absence.
5. **`docs/DATA_FLOW.md`** — §1 startup inserts the D-22 key/`host_identity` consistency
   check and fail-closed matrix (load/derive/compare; missing key+row/mismatch/rollback
   fail closed; key-without-row metadata rebuild; first-run generation; cert repair same
   key/SPKI); §5 clarifies in-memory window consume + single DB transaction for device
   registration/audit, pending claim memory-only, legacy rows never authority.
6. **`docs/PHASE_1_BACKLOG.md`** — M6-03/M6-04 traceability only: memory-only pairing
   state/no `pairing_session` writes; schema reconciliation/migration decision; `/v1/auth/*`
   DTOs/golden fixtures; secret DTO redaction/zeroization acceptance items (pending
   D-06/D-21/D-07; no implementation claimed).
7. **No edits** to ADR-0010/0011 (remain Proposed), OPEN_DECISIONS D-06/D-21 (remain
   OPEN), D-07/D-15/D-22 approval statuses, SECURITY_DECISIONS approval record,
   schema `0001_initial.sql`/`migrations.rs`/`operations.rs`, `pairing.rs`, fixtures,
   Cargo manifests/lock, historical WP-R3B/S-2 original text, or pending qualifiers.
8. **`docs/Home.md`** — review-navigation link to this report added and S-2 entry updated
   to note the WP-R3C addendum.

### 15.3 Graphify and knowledge-management sync

Obsidian MCP bridge was unavailable (`ENOENT .../dist/emscripten-module.wasm`), so
canonical `docs/` was updated directly and this limitation is recorded (same as
WP-R3B). `graphify update .` was run on 2026-12-27 after the doc edits and again after
the A4 corrections and succeeded: incremental rebuilds re-extracted the changed files
(12 then 4 of 186 scanned files) and updated the graph to 3503 nodes / 8255 edges / 217
communities; it emitted the expected warning that one `.sql` file contributed nothing
because `tree_sitter_sql` is not installed. Generated artifacts remain gitignored in
`graphify-out/` and are not committed. A relative Markdown-link check across the seven
edited/added docs found 0 broken links.

### 15.4 Verification commands (actual results, 2026-12-27)

Run on Linux x86_64 with workspace Rust 1.95.0 (`~/.cargo/bin`) and cargo-deny 0.22.2
(no Rust source, manifest, lockfile, schema or fixture changed):

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — passed (finished
  dev profile; no warnings).
- `cargo test --workspace --locked` — passed: **222 passed, 0 failed, 1 ignored**
  (corrected by WP-R5; this section originally recorded the stale count 156 — see §15.5).
- `cargo test --workspace --locked --no-default-features` — passed: **222 passed, 0
  failed, 1 ignored** (corrected by WP-R5; original 156 was stale).
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` — passed.
- `cargo deny check` — passed: `advisories ok, bans ok, licenses ok, sources ok`; output
  retained at `target/wp-r3c-baseline-deny.txt`. (WP-R4 later recorded non-fatal warnings:
  unmatched `sqlcipher-src@421.0.0` exception, five unmatched license allowances and three
  duplicate crates `syn`/`windows-link`/`windows-sys`; see §15.5.)
- Candidate scratch `cargo check` builds — all seven scratch graphs compiled; logs at
  `target/wp-r3c-a1/logs/*-check.txt` (including the three generated after A4 M1).
- `graphify update .` — succeeded (outcome in §15.3).
- Relative-link check — 0 broken links across the seven edited/added docs.
- `git diff`/`git status` reviewed: only the six intended tracked `docs/` files changed
  plus the new report; no production code/dependency/schema/manifest/fixture changes;
  pre-existing untracked `.commandcode/` and `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`
  left untouched. Final changes are committed as one dedicated conventional commit
  without push.

### 15.5 WP-R5 verification-record reconciliation (2026-12-27)

WP-R5 reconciled this report's verification record with WP-R4's fresh current-HEAD evidence
without rerunning Cargo or attributing WP-R4 results to the original WP-R3C execution:

- **Workspace test count correction:** WP-R3C §15.4 originally recorded **156 passed, 0
  failed, 1 ignored** for both default and `--no-default-features`. WP-R4 fresh runs on
  2026-12-27 at HEAD `616c961` recorded **222 passed, 0 failed, 1 ignored** on both Rust
  1.95.0 (pinned) and Rust 1.100.1 (`RUSTUP_TOOLCHAIN=stable`), matching the M1-06 report and
  current tree. The 156 count was stale; §15.4 is corrected to 222 with this provenance note.
- **`cargo deny` warning detail:** WP-R4's `cargo deny check` (0.22.2) passed
  (`advisories ok, bans ok, licenses ok, sources ok`) with non-fatal warnings: unmatched
  `sqlcipher-src@421.0.0` exception (SQLCipher inactive), five unmatched global license
  allowances (`BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `ISC`, `Zlib`), and three duplicate
  crates (`syn` 2.0.119/3.0.10, `windows-link` 0.2.1/0.101.0, `windows-sys` 0.61.2/0.101.0).
  Earlier reports that mentioned only a duplicate `windows-sys` warning were incomplete.
- **Toolchain distinction:** the named Rust `1.100.1` toolchain lacks local clippy/rustfmt
  components; WP-R4's Rust 1.100.1 checks were run with `RUSTUP_TOOLCHAIN=stable`, which
  resolves to `rustc 1.100.1 (20ddd0171)`, clippy `0.1.100`, rustfmt `1.11.0-stable`.
  CI installs clippy/rustfmt explicitly per matrix toolchain. Rust 1.95.0 remained the pinned
  workspace toolchain.
- **Scope:** WP-R5 changed documentation only; no production code, tests, fixtures,
  manifests, lockfile, schema, CI, toolchain or decision status changed. WP-R4's full report
  is [WP_R4_M1_M2_INTEGRATION_REVIEW.md](WP_R4_M1_M2_INTEGRATION_REVIEW.md); WP-R5's
  reconciliation record is [WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md](WP_R5_GOVERNANCE_STATUS_RECONCILIATION_REPORT.md).

---

## 16. Recommended production cryptographic strategy

If and only if owner decisions D-06/D-21 (and prerequisites) are made and M6 is
authorized, the research-supported strategy is:

1. **Reject** `spake2 0.4.0`, `spake2 0.5.0-pre.0`, `spake2-conflux 0.6.0`, `cpace 0.1.0`
   and `opaque-ke 5.0.0-pre.0` for the SPAKE2 pairing implementation. Do not use pakery's
   Ristretto255 suite. Do not build in-house SPAKE2 ad hoc.
2. **Select `pakery-spake2 0.6.2` P-256 suite only as the conditional candidate:**
   - Pin exact versions (`=0.6.2` for pakery-spake2/core/crypto), disable defaults,
     enable only `std`/`p256`/`spake2` (verify no `curve25519-dalek` in P-256 graph),
     pin lockfile, run workspace fmt/clippy/test/doc/`cargo-deny` and add required
     notices/license texts/CI checks. Keep MSRV 1.88 (workspace 1.95.0) compatibility.
   - Build a strict Veyra wrapper (not in WP-R3C): exact RFC 9382 P-256 constants and
     transcript; enforce 65-byte uncompressed SEC1 on wire (reject compressed); reject
     empty identities; fix roles and bind `veyra-pair-v1` context/identities/AAD/full
     `T` (including `pairing_id`, host/device IDs/keys/SPKI/name, nonces, scopes, both
     messages); host-first confirmation retained; require `verify_peer_confirmation`
     before completing pairing/accepting device state; normalize peer errors; derive
     paired-device keys only after confirmation with domain-separated HKDF; never treat
     `K` as a shared secret.
   - Define a versioned `w` derivation policy: MHF (Argon2id with explicit
     parameters/salt/domain separation per D-15) for low-entropy codes/passphrases;
     documented versioned domain-separated derivation for high-entropy QR secret;
     RFC 8265 normalization where applicable; 64-byte output reduced via
     `scalar_from_wide_bytes`; record parameters and vectors.
   - Use Veyra platform secure RNG via a fallible adapter mapped to generic pairing
     failure (no `SysRng`/`UnwrapErr` panic in production); fresh scalars/nonces per
     claim; zeroize wrapper copies; memory-only pairing secrets; strict DTO validation/
     truncation before crypto; no secret logging.
   - **Gate before production/M6 completion:** independent security review/audit of the
     selected pakery version + Veyra integration covering protocol conformance, point
     validation, CT claims, zeroization and RNG failure handling (or equivalent explicit
     owner risk acceptance recorded in an ADR/owner record), plus TLS provider
     validation (`aws-lc-rs`/CMake/PQ vs `ring`) and native Windows/macOS evidence.
3. **If the owner does not accept a new unaudited dependency:** keep M6 pairing blocked;
   do not substitute legacy `spake2`/conflux/cpace/opaque. Options: commission independent
   review/audit, sponsor upstream audit/hardening and wait, or defer pairing. Record the
   replacement of the `spake2 0.4.0` dependency assumption and RUSTSEC-2026-0620
   explicitly in D-06/ADR-0010 when decided.
4. **Implementation order after approvals:** (1) D-06/D-21/D-22/D-07 owner decisions;
   (2) contract/DTO alignment package (additive fields, `/v1/auth/*` DTOs, strict
   validation, secret wrappers/redaction/zeroization, golden positive/negative fixtures,
   no schema change); (3) storage API hardening without schema (create-only host
   identity, device lookup/list/bulk revoke/reset, audit kinds; keep pairing/session
   memory-only); (4) schema-freeze/D-07 migration `0002` with fixtures; (5) M6 pairing/
   auth/TLS implementation with full negative/oracle/zeroization/audit/TLS tests, host
   identity startup/reset/repair, client one-shot/pinning, SSE revalidation; (6) native
   platform evidence.

---

## 17. Remaining owner decisions and gates

No decision status was changed by WP-R3C. D-06 and D-21 remain **OPEN**; D-22 remains
approved policy with implementation pending; D-15 remains approved with M1-06 conditions;
D-07 remains conditionally approved but **NOT closed**; ADR-0010/0011 remain **Proposed**;
schema v1 remains unfrozen; M6, Wave 1B/M3 and Phase 1 completion are not authorized.

| Decision | Status / what remains | Owner | Blocks |
|---|---|---|---|
| **D-06 — protocol/PAKE/TLS/contract** | OPEN. Accept/reject WP-R3B protocol + ADR-0010; decide PAKE: approve `pakery-spake2 0.6.2` P-256 as candidate with independent audit/risk acceptance vs defer/commission; accept host-first confirmation, `protocol_version` claim, `host_nonce` confirm, credential signature fields (additive fields vs outer response), canonical strict validation, fresh-device-key re-pair, default paired scopes/known set, TTL/attempt values, token TTL/idle/in-memory-vs-persisted, mTLS/DPoP deferral, address/name/host_name validation, start response `v`/allowed_scopes; select/validate TLS provider (`aws-lc-rs` vs documented `ring` fallback, CMake/PQ/license); record RUSTSEC-2026-0620 resolution and new dependency approvals. | Architect (owner informed) | Blocks all pairing/auth DTO/endpoint/crypto/TLS implementation and ADR-0010 acceptance. |
| **D-21 — local-admin auth** | OPEN. Choose A (with mandatory host SPKI/host_id pinning, token storage/rotation/recovery/lifecycle), B (UDS peer creds), C (Windows named-pipe ACL), or hybrid/F; loopback alone rejected; define header/delivery, service/OS-user context (D-12), delete-all/settings/local-import authz, device-management LocalAdmin, audit/rate limits, recovery when SecretStore/local-admin credential unavailable (no hidden loopback/remote reset backdoor). | Architect + owner | Blocks M6-02/M6-04 and reset implementation. |
| **D-22 implementation/bootstrap** | Policy approved 2026-12-25; implementation pending. Decide explicit OS-local reset bootstrap when host key + local-admin credential unavailable (A3 §3.3 proposal), confirm fresh-device-key re-pair policy, startup fail-closed/create-only identity API, local-admin token rotation on reset, optional encrypted identity backup timing, key separation/data-vs-identity restore, storage API changes and migration acceptance. | Owner + architect | Blocks M6/M7 identity/reset/recovery and schema migration. |
| **D-15 remaining conditions** | Approved with M1-06 conditions unchanged: Windows file fallback ACL/reparse-point hardening (remain fail-closed), macOS extended ACL checks, native Windows/macOS keychain evidence, M6-02 passphrase/unlock UX, Linux Secret Service caveats; pairing secrets memory-only in implementation. | Owner/architect (as recorded) | M6-02/M6-04/M7 conditions; no change from WP-R3C. |
| **D-07 / schema freeze / migration** | Conditionally approved, NOT closed; ADR-0011 Proposed; schema v1 unfrozen; no real user data. Decide acceptance of migration `0002` scope (pairing_session drop/metadata-only, device public-key unique index, session table drop/token-hash, optional turn origin column), key-check/hardening/licensing/notice/cargo-deny gates, Windows/macOS builds/M7-06 evidence and freeze timing; never edit `0001_initial.sql`. | Owner + architect | Blocks schema freeze, migration 0002, SQLCipher activation and real user data. |
| **WP-R3B conditions closure** | Decide whether WP-R3C evidence closes the PAKE-crate portion only; audit/risk acceptance, TLS provider, DTO/contract, secret DTO, local-admin pinning/reset, client one-shot, native evidence remain separate conditions. | Owner + architect | M6 gate closure. |
| **New/flagged choices (A3 §5)** | (a) persist sessions at all (in-memory recommended) and restart invalidation; (b) default paired scopes/known-scope set; (c) durable `turn.origin_device_id` requirement; (d) credential signature input: additive fields vs outer response; (e) LocalAdmin authz for device management; (f) start-response `v`/`allowed_scopes`; (g) `GET /v1/info` pre-auth (S-2 Q8); (h) host_name neutral default/UI display/terminal sanitization; (i) host-side device/scope confirmation UX (S-2 Q7); (j) rate-limit/body-cap numbers. | Architect + owner | Each blocks the corresponding M6 slice; none changes memory-only/D-22 policy. |

**Gates unchanged:** D-07 conditionally approved but NOT closed (mandatory conditions +
ADR-0011 acceptance before schema v1 freeze/real user data/M7); S-1 + D-05 before M4;
D-06 + D-21 + WP-R3B/WP-R3C conditions before M6; D-09 before M5-07; D-18 before M3-08;
D-15/D-22 approved policy/implementation pending; Wave 1B/M3 and M4–M7 gated; M1/M2 not
complete.

---

## 18. GO / CONDITIONAL GO / NO-GO verdict

**Final WP-R3C verdict: NO-GO for production pairing/M6 implementation on current
evidence; CONDITIONAL GO for the RFC 9382 P-256 research direction only.**

Basis:

- **NO-GO for production/M6:** `spake2 0.4.0`/`spake2-conflux 0.6.0` fail
  `cargo-deny` (RUSTSEC-2026-0620) and point validation/CT/audit gates;
  `spake2 0.5.0-pre.0` is a legacy non-RFC prerelease with degenerate point acceptance;
  `cpace 0.1.0` fails two advisories and is experimental/not SPAKE2; `opaque-ke` is a
  different protocol/pre-release with outdated audit; `pakery-spake2 0.6.2` P-256 passes
  RFC 9382 Appendix B vectors and P-256 validation but is new/unaudited with
  self-reported CT/zeroization evidence and needs a Veyra wrapper. The current
  `pairing.rs` DTOs/validation and schema v1 contain confirmed blockers (strict
  validation/additive fields/secret hygiene/memory-only conflict);
  D-06/D-21 are open; TLS provider `aws-lc-rs` unvalidated; D-07/schema v1 unfrozen;
  D-15/D-22 conditions/implementation pending.
- **CONDITIONAL GO for research direction:** the WP-R3B protocol architecture (TLS 1.3 +
  pinned Ed25519 SPKI, host-first confirmation, atomic ≤5-attempt SPAKE2 code path,
  memory-only window state, device-key auth sessions, separate local-admin auth) remains
  defensible. No protocol redesign is required; gaps are additive/reconcilable. The
  RFC 9382 final P-256 path via `pakery-spake2 0.6.2` is the only reviewed viable
  candidate, conditional on independent audit or explicit owner risk acceptance,
  wrapper duties, exact pins, notices/CI, contract/DTO alignment, memory-only schema
  reconciliation, TLS/provider validation, owner decisions and native evidence.
- **Not approved/implemented:** no production pairing/auth/TLS code exists; no
  production crypto dependency was added; no schema/migration/freeze/SQLCipher change
  was made; no strict-validation/additive DTO changes in `veyra-protocol` were made.
  This report and its doc corrections do not authorize M6, Wave 1B/M3 or Phase 1
  completion.

---

## Appendix A — Evidence paths, environment and provenance

- **Environment:** Linux x86_64 (Ubuntu local), Rust 1.95.0 pinned workspace toolchain
  and `cargo` 1.95.0; `cargo-deny` 0.22.2 at `~/.cargo/bin`; local-only execution; no
  Windows/macOS/ARM, no timing/CT/fuzz/audit runs; no `aws-lc-rs` build (CMake absent
  locally per prior evidence).
- **Git baseline:** branch `main`, HEAD `3e51dbb`; only pre-existing untracked
  `.commandcode/` and `docs/reviews/GIT_COMMIT_PUSH_REPORT.md`; no production changes.
- **Advisory:** `target/wp-r3c-a1/RUSTSEC-2026-0620.md`.
- **RFC text:** `target/wp-r3c-research/evidence/rfc9382.txt`.
- **Harness results:** `target/wp-r3c-research/harness-pakery/out/wp_r3c_pakery_results.json`
  (9/9), `target/wp-r3c-research/harness-spake2/out/wp_r3c_spake2_050_results.json`
  (2/3; S2 fail).
- **A1 logs/sources:** `target/wp-r3c-a1/logs/*-{check,deny,tree,run}.txt`,
  `spake2-conflux-point-props.txt`, `target/wp-r3c-baseline-deny.txt`,
  `target/wp-r3c-research/vendor/*`, `target/wp-r3c-research/evidence/pakery_*`.
- **A2 checks/output:** `target/wp-r3c-a2/src/main.rs`, `target/wp-r3c-a2/output.txt`,
  `target/wp-r3c-a2/A2_FINAL.md`.
- **A1 report:** `target/wp-r3c-a1/A1_FINAL.md`.
- **A3 report:** `target/wp-r3c-a3/WP_R3C_A3_ARCHITECTURE_ALIGNMENT_REVIEW.md`.
- **A4 report:** `target/wp-r3c-a4/A4_FINAL.md` (see §13.4).
- **Prior WP-R3B fixtures:** `docs/reviews/fixtures/WP_R3B_S2_TEST_RESULTS.json`,
  `WP_R3B_S2_REFERENCE_CHECK.json`, `WP_R3B_S2_HARNESS_MANIFEST.md`.

## Appendix B — Error/threat/risk/document cross-references

- `INTERFACE_CONTRACTS.md` §1 (identifiers), §5/§5.1 (auth exceptions/endpoints), §5.4
  (errors), §5.5/§5.5.2/§5.5.3 (pairing/auth JSON + WP-R3B additive proposals), §5.6
  (versioning).
- `STORAGE_DESIGN.md` §3.4 (host identity/devices/pairing/session/audit), §10
  (retention), §11 (test obligations), §12 (migration/freeze constraints).
- `DATA_FLOW.md` §1 (startup), §5 (pairing/auth flow and memory-only note).
- `THREAT_MODEL.md` T-02/T-03/T-05/T-40/T-59/T-60/T-61 and assumptions 14/16;
  `RISK_REGISTER.md` R-08/R-17/R-33/R-34; `PHASE_1_BACKLOG.md` M6-02…M6-05.
- `SECURITY_DECISIONS_APPROVAL_RECORD.md`: D-15/D-22/D-07 approvals and conditions;
  `OPEN_DECISIONS.md`: D-06/D-21 open, D-07 not closed, D-15/D-22 approved policy.
