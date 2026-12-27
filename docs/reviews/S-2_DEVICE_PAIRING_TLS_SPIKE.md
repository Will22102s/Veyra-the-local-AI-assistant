# Veyra — S-2 Spike Report: Host–Client Pairing, Transport and Local-Admin Authentication

- **Status:** Spike complete — **WP-R3B completion evidence recorded 2026-12-26 (CONDITIONAL GO; see [WP_R3B report](WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md))**; **WP-R3C cryptographic remediation research recorded 2026-12-27 (NO-GO for M6/production on current evidence; conditional RFC 9382 P-256 research direction only; see [WP_R3C report](WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md))**; ADR-0010 remains **Proposed**; D-06 and D-21 remain **Open**; D-22 approved at policy level 2026-12-25 (implementation pending M6/M7); D-15 approved 2026-12-25 (M1-06 complete with conditions)
- **Date:** 2026-12-25 (original); WP-R3B errata/update 2026-12-26; WP-R3C addendum 2026-12-27
- **Milestone / task:** P1-S2 (M2); informs D-06, D-21 and D-22
- **Prepared by:** Subagent A3 (`security-reviewer`) evidence; integrated into the repository by the primary agent; WP-R3B completion report, tests and independent reviews recorded 2026-12-26
- **Child sessions:** original S-2 `ses_d56f252bdffePzpsKM32Shumn4`; WP-R3B A1 `bg-25-5ba6e8b2`, A2 `bg-26-930fceb3`, A3 `bg-27-185ab849`
- **Related:** [ADR-0010](../adr/ADR-0010-host-client-transport-discovery-pairing.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [THREAT_MODEL.md](../THREAT_MODEL.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [OPEN_DECISIONS.md](../OPEN_DECISIONS.md), [PHASE_1_BACKLOG.md](../PHASE_1_BACKLOG.md), [PHASE_1_WP_R1_M2_RECOVERY_REPORT.md](PHASE_1_WP_R1_M2_RECOVERY_REPORT.md), **[WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md)**

> Spike evidence only. No pairing/TLS/auth implementation was written in the original S-2
> spike. **WP-R3B subsequently executed isolated test-only protocol/TLS harnesses and an
> independent reference check** (55/55 harness tests, 38/38 Python reference checks), without
> adding production code or workspace dependencies. ADR-0010 remains **Proposed**; D-06 and
> D-21 remain **Open**; D-22 is approved at policy level (implementation pending M6/M7). M6
> work is not authorized. The session/auth endpoint placeholders and pairing error codes are
> now present in the contract/protocol code; final shapes remain pending D-06/M6.

## WP-R3B errata and completion update (2026-12-26)

The original S-2 report is retained below as historical findings. Where it differs from the
current evidence, the [WP-R3B completion report](WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md)
and this errata supersede it:

1. **Retraction — early `host_confirm` is not an offline code oracle.** The original S-2
   proposal keeps `host_confirm` in the claim response (host-first confirmation). A WP-R3B
   draft briefly hypothesized that this allowed an active claimant to test all 10^6 code
   candidates offline from one response; algebra, crate source, the harness A8 test and
   independent A1/A2 10^6-candidate sweeps show this is **false**. SPAKE2 binds the
   claimant's blinded guess into the host key; one claim tests at most the single candidate
   embedded in the claimant's A message. **Host-first confirmation is retained**; the
   proposed relocation of `host_confirm` to the confirm response is rejected. The controlling
   online bound is atomic per-claim attempt consumption (≤5 evaluated claims; 6th rejected).
2. **Protocol refinements adopted as proposed evidence (pending D-06):**
   - `shared_ctx` excludes `pairing_id` (a code-mode client cannot know it before claim; T,
     signatures and confirmations bind it).
   - `confirm` request adds additive `host_nonce` to bind the pending claim; stale confirms
     are rejected without aborting a newer pending claim. Fresh per-claim host nonces and
     host SPAKE2 scalars are required.
   - Claim response adds `protocol_version`; `T` binds protocol version, host name, nonces,
     identities, scopes and both SPAKE2 messages; strict canonical LP/LPList/UTF-8/base64url/
     hex validation is required.
   - Credential signature binds payload version, protocol version, host/device IDs, device
     public key, device name, scopes and canonical `paired_at`.
   - Re-pair requires a fresh device key (matching any active or revoked device key is
     rejected); explicit reset revokes all devices/sessions/grants/challenges/windows and
     rotates authentication state.
   - Pairing short code/secret/`K` and pending state are **memory-only**. Schema v1's
     `pairing_session.secret_hash`/`short_code_hash` conflict with D-15 and must not be
     populated; reconcile before schema freeze/M6.
   - Startup compares key-derived public key/`HostId`/SPKI against `host_identity` metadata
     and fails closed on mismatch/rollback (no upsert overwrite).
   - Local-admin Option A requires client host SPKI/`host_id` pinning before sending `vla_`
     (loopback port-squatting defense); D-21 remains open.
3. **Current repository state:** M1-03 added shape-only pairing DTOs and `pairing_failed` /
   `pairing_unavailable` wire codes; `INTERFACE_CONTRACTS` already has placeholder
   `/v1/auth/challenge` and `/v1/auth/token` rows. Final shapes and additive fields remain
   pending D-06; no production pairing/auth/TLS endpoints exist.
4. **Dependency/test evidence:** `spake2 0.4.0` is unaudited/non-constant-time, accepts
   degenerate compressed points without subgroup checks, and its transitive
   `curve25519-dalek 4.1.3` fails `cargo deny` with **RUSTSEC-2026-0620** (AVX-512 backend bug;
   affected 1.1.0–5.0.0). `spake2 0.5.0-pre.0` resolves curve25519-dalek 5.1.0 but is a
   prerelease requiring RNG API adaptation; not approved. TLS harness evidence is Linux
   loopback rustls 0.23.49 with `ring` (`aws-lc-rs` not built locally; cmake unavailable).
   These are D-06 conditions, not closure of D-06.
5. **Decision statuses unchanged:** ADR-0010 Proposed; D-06 OPEN; D-21 OPEN; D-22 approved
   policy/implementation pending; D-15 approved/M1-06 conditions remain; D-07 NOT closed;
   schema v1 unfrozen; M1/M2 not complete.

## WP-R3C cryptographic remediation addendum (2026-12-27)

The original S-2 report and WP-R3B errata above are retained as historical records. WP-R3C
([WP-R3C report](WP_R3C_CRYPTOGRAPHIC_REMEDIATION_REPORT.md)) assessed the PAKE dependency
and alignment gaps without adding production code/dependencies or changing any decision:

1. **Verdict:** research complete; **NO-GO for M6/production pairing on current evidence**;
   **CONDITIONAL GO only for the RFC 9382 P-256 research direction** via
   `pakery-spake2 0.6.2` (P-256 suite only, exact pins, defaults disabled, Veyra wrapper,
   independent audit or explicit owner risk acceptance). `spake2 0.4.0`,
   `spake2 0.5.0-pre.0`, `spake2-conflux 0.6.0`, `cpace 0.1.0` and `opaque-ke 5.0.0-pre.0`
   are rejected/not SPAKE2 candidates; pakery Ristretto is non-RFC. RUSTSEC-2026-0620
   remains unresolved for `spake2 0.4.0`/conflux (dalek 4.1.3); no suppression or
   build-flag-only workaround accepted. See report §3–§8, §16.
2. **Point-validation/CT/transcript evidence:** legacy spake2 0.4/0.5 and conflux accept
   degenerate/mixed points (details in WP-R3C §4–§6); pakery P-256 reproduced all four
   RFC 9382 Appendix B P-256 vectors byte-exact and passed P-256 validation harness (9/9)
   but is new/unaudited; passing vectors are regression evidence, not a security proof.
3. **Memory-only pairing-secret reconciliation:** target invariant recorded in
   `STORAGE_DESIGN.md` §3.4/§10 and `DATA_FLOW.md` §5; `pairing_session` is deprecated/
   never authority; future checksum-safe additive migration `0002` (not implemented) must
   remove/neutralize secret columns; schema v1 remains unfrozen; no schema/code change.
4. **Contract/DTO gaps:** confirmed in `pairing.rs` (noncanonical base64url, loose
   addresses, unvalidated `host_name`, role-tag/point checks, silently ignored
   `protocol_version`/`host_nonce`, missing `/v1/auth/*` DTOs, secret DTO `Debug`/`Clone`
   over plain `String`s). Minimal canonical clarifications applied to
   `INTERFACE_CONTRACTS.md`, `STORAGE_DESIGN.md`, `DATA_FLOW.md`, `PHASE_1_BACKLOG.md`
   (traceability only); all implementation remains pending D-06/D-21/D-07.
5. **Decision statuses unchanged:** ADR-0010 Proposed; D-06 OPEN; D-21 OPEN; D-22 approved
   policy/implementation pending; D-15 approved/M1-06 conditions unchanged; D-07 NOT
   closed; schema v1 unfrozen; no production pairing/TLS/auth code or crypto deps; M6,
   Wave 1B/M3 and Phase 1 completion not authorized.

**Assignment:** A3 / P1-S2 (S-2 pairing/transport cryptography spike)
**Repository:** `/home/rin9111/Documents/Project_Veyra`, branch `main`, base commit `30bcd2d9ae8c9a144788189afbf61b17ec4893ca`
**Research date:** 2026-12-25
**Status:** Research/design evidence only (historical). **ADR-0010 remains Proposed. D-06 and D-21 remain Open (owner/architect); D-22 was approved at policy level on 2026-12-25 with implementation pending (see WP-R3B errata above).** No production pairing code was implemented and no repository file was modified by this original assignment.

> **Working-tree note:** `git status --porcelain` at the start and end of this audit showed **pre-existing uncommitted changes by another session** (`Cargo.toml`, `crates/veyra-core/*`, untracked M1 modules such as `ids.rs`, `conversation.rs`, etc.). None were made or touched by me. I read docs at HEAD `30bcd2d`; the uncommitted `Cargo.toml` diff was observed only to check version consistency (it adds `sha2 0.11.3`, `getrandom 0.4.4`, `zeroize 1.9.2`, `time 0.3.55`, consistent with the versions verified below).

---

## 1. Scope, method, environment, evidence labels

### 1.1 Scope (bounded contract)
Design and evidence for:
- TLS 1.3 via rustls: certificate type/encoding, SPKI SHA-256 pinning, provider/features, suites, ALPN, client/server cert behavior, rotation/repair/re-pairing implications (D-22), no plaintext fallback.
- Host and device Ed25519 identity, ID derivation, SecretStore storage, challenge/signature use.
- Pairing protocol: local-admin-opened ~5-minute single-use window; QR path; short-code SPAKE2 path with SPKI bound into transcript; exact transcript spec; single-use/TTL/clock skew; device key exchange; session credential model; revocation.
- Local-admin authentication options (D-21) and T-59 local-process analysis; recommendation **without deciding D-21**.
- Scopes/authz, origin-device binding, audit events.
- Negative/security test matrix and M6-02/03/04/05 acceptance criteria.
- Crate/version/license/MSRV verification against crates.io/docs.rs/GitHub (read-only HTTPS).

**Out of scope / not done:** production code, test execution, test-vector generation by execution, Windows/macOS/mobile runtime validation, local-admin UDS/named-pipe prototype, fuzzing, formal crypto review, network/device testing.

### 1.2 Method
1. Read authoritative repo docs (list in §8.1).
2. Inspected M0 skeleton sources and architecture guard test (read-only) to confirm no pairing/auth code exists yet.
3. Queried crates.io API v1 for crate metadata, features and dependency metadata (2026-12-25).
4. Read docs.rs API pages and upstream GitHub release notes/README/source for API and deprecation facts (2026-12-25).
5. Queried GitHub API for repository maintenance signals (last push/archived).
6. Did **not** compile, link, run `cargo deny`, or execute any new dependency; therefore no test vector or build claim is made.

### 1.3 Environment (observed)
- Linux x86_64; `rustc 1.95.0 (59807616e 2026-04-14)`; `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` from `~/.cargo/bin`; `rust-toolchain.toml` pins `1.95.0`.
- crates.io/docs.rs/GitHub API reachable (read-only HTTPS GETs succeeded).
- No Windows/macOS/mobile devices available.
- Workspace at M0: ten skeleton crates + two binaries; `veyra-host` and `veyra-client` are documentation-only skeletons; `veyra-protocol` has no DTOs yet; `veyra-core` has `VeyraError` skeleton and `FakeClock`/`FakeIdGenerator`.

### 1.4 Evidence labels used below
- **[VERIFIED]** — observed directly on crates.io/docs.rs/GitHub on 2026-12-25 (URLs in §8).
- **[DOC]** — stated in the repository's authoritative documents (file/section cited).
- **[DESIGN]** — architectural recommendation/opinion from this spike, not yet accepted.
- **[ESTIMATE]** — approximate figure not measured.
- **[UNVERIFIED]** — requires implementation/build/runtime validation; explicitly not claimed.

---

## 2. Recommended transport / identity / pairing / session architecture

All items in this section are **S-2 recommendations pending D-06/D-21/D-22**; they do not accept ADR-0010.

### 2.1 Transport (TLS 1.3, rustls)

#### 2.1.1 Library and features
| Item | Recommendation | Evidence |
|---|---|---|
| TLS library | `rustls` **0.23.49** (do not use `0.24.0-dev.4`) | [VERIFIED] crates.io: 0.23.49 is latest stable (2026-12-11); 0.24.0-dev.4 is a pre-release. Releases 0.23.45–0.23.47 contain security fixes (GHSA-2mjx-qc3c-rqvc, GHSA-h2v8-394m-p7vv, GHSA-c8m5-c952-6cm4, GHSA-w44r-93j7-qv28, GHSA-vp88-798v-h67f); pin ≥ 0.23.47, use 0.23.49. |
| Provider | **`aws-lc-rs`** (primary recommendation); `ring` only as documented fallback | [VERIFIED] `rustls::crypto::ring::default_provider()` is **deprecated since rustls 0.23.48** ("no support for post-quantum algorithms"); `rustls::crypto::aws_lc_rs::default_provider()` is not deprecated; 0.23.48 release notes: "Post-quantum key exchange: aws-lc-rs provider now prefers X25519MLKEM768"; 0.23.49 release notes: implicit process-default constructors (`ServerConfig::builder()`, `ClientConfig::builder()`, `builder_with_protocol_versions()`) are deprecated — use `builder_with_provider()`. |
| rustls features | `rustls = { version = "0.23.49", default-features = false, features = ["aws_lc_rs", "std", "logging"] }` — **omit `tls12`** to compile out TLS 1.2 | [VERIFIED] 0.23.49 default features are `["aws_lc_rs","logging","prefer-post-quantum","std","tls12"]`; `tls12` feature is separate; `aws_lc_rs` enables `aws-lc-rs/prebuilt-nasm` (so NASM not required on Windows x64). |
| Protocol versions | `ServerConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider())).with_protocol_versions(&[&rustls::version::TLS13])?` and the equivalent client builder | [VERIFIED] `builder_with_provider` and `with_protocol_versions` exist on `ServerConfig`/`ConfigBuilder` in 0.23.49. |
| TLS 1.2 | Disabled (compile feature off **and** protocol list only `TLS13`); no fallback | [DESIGN] |
| Cipher suites | TLS 1.3 defaults: `TLS13_AES_256_GCM_SHA384`, `TLS13_AES_128_GCM_SHA256`, `TLS13_CHACHA20_POLY1305_SHA256` | [VERIFIED] rustls provider exposes default TLS 1.3 suites; restricting to AES-256-GCM + ChaCha20 is optional [DESIGN]. |
| Key exchange | aws-lc-rs default: `X25519MLKEM768` (PQ hybrid) preferred, then P-384/P-521/X448/X25519/P-256 | [VERIFIED] 0.23.48/0.23.49 release notes. |
| ALPN | Server and client both set `alpn_protocols = [b"http/1.1"]`; HTTP/1.1 only for v1 (SSE works); `h2` deferred | [DESIGN] axum-server `RustlsConfig::from_config` doc: "You need to set ALPN protocols (like http/1.1 or h2) manually" [VERIFIED]. |
| Session tickets / 0-RTT | `send_tls13_tickets = 0`, `max_early_data_size = 0`; no resumption in Phase 1 | [DESIGN] avoids stale ticket state; each connection full handshake. |
| Key log | Not enabled; no `SSLKEYLOGFILE` in release | [DESIGN] |

**Provider trade-off (to record in ADR-0010 when accepted):**
- `aws-lc-rs 1.20.0`: license `ISC AND (Apache-2.0 OR ISC)` [VERIFIED], MSRV 1.71 [VERIFIED], updated 2026-12-12, repo pushed 2026-12-23 [VERIFIED]. Builds `aws-lc-sys 0.48.0` (license expression `ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)`, MSRV 1.71 [VERIFIED]; required build-deps `cc`, `cmake`, `dunce`, `pkg-config`, optional `bindgen` [VERIFIED]). Requires CMake + C/C++ compiler at build time; rustls enables `prebuilt-nasm` [VERIFIED]. **Policy tension:** `docs/RUST_WORKSPACE_DESIGN.md` §10 says "Avoid crates that pull C/C++ build systems into the core" [DOC]; both rustls providers use C/asm, so this must be recorded as an accepted exception or feature-gated build consideration. License allowlist check: `MIT-0` is not in `deny.toml` allowlist, but it appears only in an `OR` branch satisfied by allowed `Apache-2.0`/`ISC`; `cargo deny check licenses` must still be run when added [UNVERIFIED].
- `ring 0.17.14`: license `Apache-2.0 AND ISC`, MSRV 1.66, released 2025-03-11 (no crates.io release in ~21 months), repo pushed 2026-12-24 [VERIFIED]. Simpler build; **but** `ring::default_provider()` is deprecated in rustls 0.23.48+ and provides no PQ hybrid. Using ring without deprecated API would require manually assembling a `CryptoProvider` from ring module statics [DESIGN].
- **Recommendation:** aws-lc-rs for Phase 1/M6. Revisit only if CMake/C build fails on a required CI target (e.g. `ubuntu-22.04` best-effort job) or if the architect prefers ring's simpler build and accepts no PQ + deprecated constructor (with `#[allow(deprecated)]` or manual provider) [DESIGN].

#### 2.1.2 Certificate type and encoding
- **Host certificate:** self-signed X.509 v3 certificate whose key is the host Ed25519 key (RFC 8410, OID `1.3.101.112`). Generated with `rcgen 0.14.12`: `KeyPair::generate_for(&rcgen::PKCS_ED25519)` and `CertificateParams::self_signed(&key_pair)` [VERIFIED that `PKCS_ED25519`, `generate_for`, `self_signed` exist in rcgen 0.14.12]. rcgen's default `KeyPair::generate()` is P-384, so Ed25519 **must** be specified explicitly [VERIFIED].
- **Certificate contents [DESIGN]:** version 3; subject = issuer = `CN=Veyra Host` (optionally plus `host_id`); random 16-byte serial derived deterministically from key (e.g., first 16 bytes of `SHA-256("veyra-host-cert-v1" || host_pub)` as positive integer); `not_before` = host identity creation time; `not_after` = +10 years; SAN: one fixed DNS name (e.g., `veyra-host.invalid`) — the client's custom verifier ignores names/validity, but rustls requires a `ServerName` for the client connection; client uses a fixed dummy `ServerName` (e.g., `veyra-host.invalid`). No client-cert auth (`with_no_client_auth()`).
- **Why X.509 self-signed rather than raw public keys:** rustls 0.23 requires a certificate chain in `Certificate`/`CertificateVerify`; RFC 7250 raw public keys are not supported by rustls [DESIGN/VERIFIED absence of such API]. The cert is only a transport carrier for the Ed25519 public key; trust comes from SPKI pinning.
- **Certificate regeneration:** the cert is **derived at host startup from the stored host private key** (not stored on disk, or stored only as cache). This makes SPKI stable across cert re-issue and makes "certificate repair" trivial (regenerate from key) [DESIGN].

#### 2.1.3 Pinning (SPKI SHA-256)
- **Pinned value:** `spki_sha256 = SHA-256(DER(SubjectPublicKeyInfo))`, lowercase hex (64 chars), matching `INTERFACE_CONTRACTS.md` §1 "Hashes lowercase hex" [DOC].
- For an Ed25519 key, SPKI DER is 44 bytes: `302a300506032b6570032100` (12-byte prefix) || 32-byte public key [DESIGN; standard RFC 8410 DER structure; to be asserted by test].
- **Client verifier** (custom `rustls::client::danger::ServerCertVerifier`):
  - `verify_server_cert`: parse `end_entity` with `x509-parser 0.18.1` and obtain `SubjectPublicKeyInfo.raw` [VERIFIED `SubjectPublicKeyInfo { algorithm, subject_public_key, raw }` exists]; reject if `intermediates` non-empty; reject if SPKI algorithm is not Ed25519 or key length ≠ 32; compute `SHA-256(SPKI DER)` and compare to pinned `spki_sha256`; return `ServerCertVerified` only on exact match. Validity dates, name, and self-signature are **not** used (pinning replaces PKI validation) [DESIGN].
  - `verify_tls13_signature`: delegate to `rustls::crypto::verify_tls13_signature(msg, cert, dss, &provider.signature_verification_algorithms)` [VERIFIED signature].
  - `verify_tls12_signature`: unreachable; return an error.
  - `supported_verify_schemes`: `vec![SignatureScheme::ED25519]` [VERIFIED `verify_tls13_signature` exists and `ServerCertVerifier` has these four required methods].
  - Because `verify_tls13_signature` verifies the TLS `CertificateVerify` using the cert's public key, pinning SPKI + verifying `CertificateVerify` proves possession of the pinned key; checking the self-signature is unnecessary [DESIGN].
- **Pin comparison** is over public data; constant-time comparison is not security-critical, but use `subtle::ConstantTimeEq` for uniformity [DESIGN].
- **Pinning SPKI, not full cert DER:** cert re-issue (expiry/metadata) with the same key keeps the pin valid [DESIGN]. Pinning the raw 32-byte public key is equivalent for Ed25519; SPKI hash is chosen because it is a standard representation and the same value can be shown in QR/CLI/status [DESIGN].
- **No plaintext fallback:** the host binds **only** a TLS listener; no HTTP listener on any interface; no "insecure" switch; loopback default, LAN explicit opt-in [DOC: ADR-0010; ARCHITECTURE §12]. TLS 1.2 and plaintext clients fail at the handshake; `/v1/health` is also TLS-only [DESIGN].

#### 2.1.4 Server integration
- **Recommendation:** `axum-server 0.9.2` with feature **`tls-rustls-no-provider`** (not `tls-rustls` or `tls-rustls-ring`, which force `rustls/tls12` and select a provider) + `RustlsConfig::from_config(Arc<ServerConfig>)` [VERIFIED feature definitions and `from_config`]. axum-server adds `TlsInfo { server_name, alpn_protocol, peer_certificates }` to request extensions as `Arc<TlsInfo>` [VERIFIED].
- **Finding:** `TlsInfo` does **not** expose the rustls connection or TLS exporter [VERIFIED]. Therefore **do not** rely on TLS exporter channel binding with axum-server; use SPKI binding + nonces + pairing_id + host signature in the transcript. TLS exporter binding is an optional future hardening only if a custom `tokio-rustls` listener is adopted [DESIGN]. (rustls 0.23.49 does expose `ConnectionCommon::export_keying_material` [VERIFIED from source], so this is an integration choice, not a rustls limitation.)
- **Alternative:** custom `tokio-rustls 0.26.6` accept loop + hyper/axum `Listener` impl — gives exporter and connection IDs, but ~100+ lines of accept/timeout/graceful-shutdown code and a less-standard listener path; keep behind an internal listener abstraction so it can replace axum-server later [DESIGN].
- **Binding:** default `127.0.0.1:7443` (and `[::1]:7443` if IPv6 enabled); LAN opt-in binds explicit configured interface address(es); default port 7443 configurable; `/v1/status` reports bound addresses [DESIGN; example port 7443 in INTERFACE_CONTRACTS §5.5].
- **axum-server maintenance note:** MIT license, MSRV 1.82, repo `programatik29/axum-server` pushed 2026-11-11, 265 stars [VERIFIED] — small single-maintainer project; note as supply-chain review item (T-44) [DESIGN].

---

### 2.2 Host and device identity (Ed25519)

| Item | Recommendation | Evidence |
|---|---|---|
| Library | `ed25519-dalek 3.0.0` (`BSD-3-Clause`, MSRV 1.85, released 2026-07-06) | [VERIFIED] crates.io |
| Features | default `["fast","zeroize"]` + `rand_core` (key generation); use `getrandom 0.4.4` `SysRng` per crate docs example | [VERIFIED] feature list and docs example: `use getrandom::{SysRng, rand_core::UnwrapErr}; SigningKey::generate(&mut csprng)` |
| Verification | `VerifyingKey::verify_strict`; reject `VerifyingKey::is_weak()` public keys at pairing | [VERIFIED] `verify_strict`, `is_weak` exist in ed25519-dalek 3.0.0 |
| Host key | 32-byte Ed25519 seed in OS `SecretStore` (e.g., key `veyra.host_identity.v1`); never in SQLite, exports, backups, logs | [DOC: STORAGE_DESIGN §3.4, §8] |
| Device key | generated on the client at pairing; private key in client `SecretStore`; host stores 32-byte public key | [DOC: ADR-0010; SECURITY_RESEARCH §3.2] |
| Zeroization | `zeroize 1.9.2`; wrap seed/pairing secrets/short code in `Zeroizing`; zeroize on drop/expiry | [VERIFIED] crates.io |
| Domain separation | every signature/HMAC input starts with a length-prefixed context label (`LP(label)`) | [DESIGN] |

**ID derivation [DESIGN; matches `INTERFACE_CONTRACTS.md` §1 formats [DOC]]:**
- `host_id = "host_" || hex_lower( SHA-256( LP("veyra:host-id:v1") || LP(host_pub) )[0..16] )` → `host_` + 32 hex.
- `device_id = "dev_" || hex_lower( SHA-256( LP("veyra:device-id:v1") || LP(device_pub) )[0..16] )` → `dev_` + 32 hex.
- Host derives `device_id` from `device_pub` and returns it; client verifies the derivation. 128-bit truncated hash is adequate for a local device registry; collision resistance is ~64-bit birthday bound — acceptable for a handful of local devices; architect to confirm truncation [DESIGN/ESTIMATE].
- `host_identity.key_fingerprint` = `spki_sha256` (64 hex) [DESIGN].
- `spki_sha256 = SHA-256( SPKI_DER(host_pub) )`; `SPKI_DER = 302a300506032b6570032100 || host_pub`.

**SecretStore semantics:** private keys never leave secure storage in the sense of never being persisted elsewhere or transmitted; they are loaded into process memory transiently for signing/TLS, which is unavoidable and must be documented honestly [DESIGN]. Headless fallback is D-15 (open) and affects both host key and local-admin token storage.

---

### 2.3 Pairing protocol

#### 2.3.1 Window lifecycle
- Local admin calls `POST /v1/pairing/start` over a **local-admin-authenticated** channel (see §4; never loopback alone) [DOC: INTERFACE_CONTRACTS §5.1].
- Server creates exactly **one** active pairing window; a new `start` closes any previous window. Window TTL default **300 s**, clamp **60–600 s** [DESIGN; "≈5-minute" per ADR-0010].
- State machine (host): `Open` → `Claimed` (one in-flight claim) → `Consumed`; transitions to `Locked` at 5 failed attempts, `Expired` at `expires_at`, `Closed` on new start / admin cancel / host restart [DESIGN].
- **Attempt limit:** ≤ **5** attempts per window; every `claim` that passes basic validation and every failed proof/confirm increments `attempts`; at 5 the window closes and secrets are zeroized [DOC: SECURITY_RESEARCH §3.2; DESIGN].
- **Single-use:** `pairing_id` consumed atomically on successful `confirm`; any later claim/confirm for it fails [DESIGN].
- **Secrets not persisted:** `pairing_secret` (QR) and `short_code` (code) are held only in host process memory (zeroized on close); the DB `pairing_session` row stores `id`, `secret_hash` (SHA-256 of `pairing_secret`), `state`, `attempts`, `created_at`, `expires_at`, `consumed_at`; host restart invalidates any active window [DESIGN; STORAGE_DESIGN §3.4 lists these columns and says "short_code_hash (or SPAKE2 verifier)" — note: SPAKE2 needs the actual short code, so the short code must be memory-only, which is a deviation to document].
- **Only one active window** makes the code path resolvable without `pairing_id` (client types only host address + 6-digit code) [DESIGN].

#### 2.3.2 QR payload (`qr_payload` in `pairing/start` response)
Exactly per `INTERFACE_CONTRACTS.md` §5.5 [DOC]:
```json
{
  "v": 1,
  "host_id": "host_<32 hex>",
  "host_name": "Living Room PC",
  "addresses": ["192.168.1.20:7443", "[fe80::1]:7443"],
  "spki_sha256": "<64 hex>",
  "pairing_secret": "<base64url(32 random bytes), 43 chars>",
  "pairing_id": "pair_<32 hex>"
}
```
- `pairing_secret` = 32 bytes from OS CSPRNG (`getrandom`), base64url no padding [DESIGN].
- `pairing_id` = `"pair_" || 32 hex` (16 random bytes) [DESIGN].
- QR encoding: UTF-8 JSON of exactly these fields (optionally wrapped as `veyra://pair/v1/<base64url(JSON)>`); bounded size (~350 bytes) [DESIGN]. Client treats all fields as untrusted input (lengths, base64url/hex decode, address format `host:port` only, no credentials/paths).
- `addresses` = actually bound addresses; if LAN is disabled, only loopback addresses (same-machine CLI/desktop pairing works) [DESIGN].
- `host_name` = user-configured display name; avoid leaking OS username (default neutral name) [DESIGN].
- QR payload is returned only to the local-admin caller, never logged, never persisted, never placed in events/audit [DESIGN].
- `short_code` = 6 decimal digits from CSPRNG with rejection sampling, displayed locally; never logged [DESIGN]. (20 bits entropy; with ≤5 attempts, online success ≤ 5×10⁻⁶ per window [ESTIMATE].)

#### 2.3.3 Canonical encoding and transcript specification
Helper notation:
- `LP(x)` = 2-byte big-endian length (u16) followed by `x` bytes (fields ≤ 65535 bytes).
- `LPList([a,b,…])` = `LP(u16 count)` followed by `LP(a) || LP(b) || …` (list sorted ascending by ASCII bytes; scopes are unique lowercase ASCII).
- `S256(x)` = SHA-256(x) (32 bytes).
- `B64U(x)` = base64url without padding; `HEX(x)` = lowercase hex.

**Shared context (both modes, SPAKE2 identities):**
```
shared_ctx = LP(b"veyra-pair-v1") || LP([v_u8]) || LP(spki_sha256) || LP(client_nonce) || LP(device_pub)
idA        = LP(b"veyra-pair-client-v1") || shared_ctx      // client identity string
idB        = LP(b"veyra-pair-host-v1")   || shared_ctx      // host identity string
```
- `v` = 1 (u8). `spki_sha256` = 32 bytes (from TLS peer cert on client; from own key on host). `client_nonce` = 32 bytes random. `device_pub` = 32 bytes.
- **Why no TLS exporter here:** axum-server does not expose it (§2.1.4); SPKI binding is what blocks MITM (§3, T-02).

**SPAKE2 password (code mode):**
```
pake_password = b"veyra-pair-code-v1:" || short_code_ascii(6 bytes)
```
Both sides use `Spake2::<Ed25519Group>::start_a / start_b(&Password::new(pake_password), &Identity::new(idA), &Identity::new(idB))` and `state.finish(&peer_msg)` → 32-byte `K` [VERIFIED spake2 0.4.0 API; `finish` returns `S256(S256(pw)||S256(idA)||S256(idB)||X||Y||K_bytes)` per source]. `spake2_msg_a`/`spake2_msg_b` are 33 bytes each (1-byte side tag `'A'`=0x41 / `'B'`=0x42 + 32-byte element) [VERIFIED].

**Claim transcript (QR mode proof):**
```
scopes_canonical(x) = LPList(sorted x)
T0 = S256( LP(b"veyra-pair-claim-v1") || LP([v_u8]) || LP(pairing_id_ascii)
           || LP(spki_sha256) || LP(client_nonce) || LP(device_pub)
           || LP(device_name_utf8) || LP(scopes_canonical(requested_scopes)) )
client_proof = HMAC-SHA256( pairing_secret, LP(b"veyra-pair-claim-v1") || T0 )
```

**Full transcript `T` (both modes):**
```
T = S256(
      LP(b"veyra-pair-transcript-v1")
   || LP([v_u8])
   || LP(protocol_version_ascii)          // "1.0"
   || LP(pairing_id_ascii)
   || LP(mode_ascii)                      // "qr" | "code"
   || LP(host_id_ascii)
   || LP(host_pub)                        // 32 bytes
   || LP(spki_sha256)                     // 32 bytes
   || LP(client_nonce)                    // 32 bytes
   || LP(host_nonce)                      // 32 bytes
   || LP(device_pub)                      // 32 bytes
   || LP(device_name_utf8)
   || LP(scopes_canonical(requested_scopes))
   || LP(scopes_canonical(granted_scopes))
   || LP(spake2_msg_a)                    // 33 bytes in code mode; LP(empty) in qr mode
   || LP(spake2_msg_b)                    // 33 bytes in code mode; LP(empty) in qr mode
)
```
**Key-confirmation base:**
```
base = pairing_secret (QR mode, 32 bytes)
     = K              (code mode, 32 bytes from spake2 finish)
```
**Derived values:**
```
host_confirm    = HMAC-SHA256(base, LP(b"veyra-pair-confirm-host-v1")   || T)
client_confirm  = HMAC-SHA256(base, LP(b"veyra-pair-confirm-client-v1") || T)
host_signature  = Ed25519_sign(host_key,   LP(b"veyra-pair-host-sig-v1")   || T)
device_signature= Ed25519_sign(device_key, LP(b"veyra-pair-device-sig-v1") || T)
```
- Verification: all HMAC comparisons with `subtle::ConstantTimeEq`; signatures with `verify_strict`; reject weak keys.
- Client verification checklist after `claim` response: (1) `host_id == derive_host_id(host_pub)`; (2) `spki_sha256 == SHA-256(SPKI_DER(host_pub))`; (3) `spki_sha256` equals the TLS peer cert SPKI hash observed on this connection; (4) `host_signature` valid; (5) `host_confirm` valid (for code mode this proves the host used the same code/identities; for QR mode it proves the host knows `pairing_secret`).
- Host verification checklist on `confirm`: `pairing_id` matches pending claim; `client_confirm` valid (constant-time); `device_signature` valid with `device_pub` from claim and equals `derive_device_id(device_pub)`; device pubkey not already paired (or conflict); then atomically consume window and insert device.

**Note on SPAKE2 identity binding:** identities include `v`, `spki_sha256`, `client_nonce`, `device_pub`; the full `T` additionally binds `pairing_id`, `host_id`, `host_pub`, `host_nonce`, `granted_scopes`, `device_name`, and both SPAKE2 messages. A MITM presenting a different cert produces a different `spki_sha256` → different `idA/idB` → different `K` → `host_confirm`/`client_confirm` fail; the attacker gets at most one online guess per PAKE execution, capped at 5 per window [DESIGN].

**Test vectors:** originally not generated in this spike (no code executed). **WP-R3B
(2026-12-26) executed isolated test-only vectors** (55 harness tests + 38 independent Python
checks; see [WP_R3B completion report](WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md) and
[fixtures](fixtures/WP_R3B_S2_TEST_RESULTS.json)) covering `T0`, `client_proof`, `idA`,
`idB`, deterministic `spake2_msg_a/b`, `K`, `T`, `host_confirm`, `client_confirm`,
`host_signature`, `device_signature`, `spki_sha256`, RFC 8032 and negative cases. Vectors are
regression evidence, not an independent crypto audit; SPAKE2 uses deterministic test RNGs
(`start_a_with_rng`/`start_b_with_rng`) and must use CSPRNG in production. WP-R3B errata:
`shared_ctx` excludes `pairing_id` (code-mode client does not know it pre-claim); T binds it.
`host_confirm` in the claim response is retained (host-first); the draft offline-enumeration
hypothesis was disproven (see top errata).

#### 2.3.4 Wire messages (exact shapes; additive within v1)
Binary fields are base64url-no-padding unless noted; hashes are lowercase hex (per §1).

**(a) `POST /v1/pairing/start` — LocalAdmin only**
```json
// request (all fields optional)
{ "v": 1, "ttl_seconds": 300, "allowed_scopes": ["chat", "models.read"] }
// response 200
{
  "v": 1,
  "pairing_id": "pair_<32 hex>",
  "expires_at": "2026-12-25T12:05:00.000Z",
  "short_code": "482913",
  "allowed_scopes": ["chat", "models.read"],
  "qr_payload": {
    "v": 1,
    "host_id": "host_<32 hex>",
    "host_name": "Living Room PC",
    "addresses": ["192.168.1.20:7443"],
    "spki_sha256": "<64 hex>",
    "pairing_secret": "<B64U(32)>",
    "pairing_id": "pair_<32 hex>"
  }
}
```
`allowed_scopes` defaults to `DEFAULT_PAIRED_SCOPES` (see §2.6); server validates each name against the known scope set; `host.admin`/`devices.manage`/`data.export` are only included if the local admin explicitly listed them [DOC: SECURITY_RESEARCH §3.2; DESIGN].

**(b) `POST /v1/pairing/claim` — pairing window (unauthenticated; rate-limited)**
```json
// request
{
  "v": 1,
  "mode": "qr",                      // "qr" | "code"
  "pairing_id": "pair_<32 hex>",     // required for "qr"; optional for "code" (resolves the single open window)
  "client_nonce": "<B64U(32)>",
  "device_public_key": "<B64U(32)>",
  "device_name": "Alice's phone",    // 1..=64 UTF-8 chars
  "requested_scopes": ["chat", "models.read"],  // optional; omitted => DEFAULT_PAIRED_SCOPES requested
  "client_proof": "<B64U(32)>",      // "qr" only
  "spake2_msg": "<B64U(33)>"         // "code" only ('A' || element)
}
// response 200
{
  "v": 1,
  "pairing_id": "pair_<32 hex>",
  "host_id": "host_<32 hex>",
  "host_name": "Living Room PC",
  "host_public_key": "<B64U(32)>",
  "spki_sha256": "<64 hex>",
  "host_nonce": "<B64U(32)>",
  "granted_scopes": ["chat", "models.read"],
  "host_signature": "<B64U(64)>",
  "host_confirm": "<B64U(32)>",
  "spake2_msg": "<B64U(33)>"         // "code" only ('B' || element)
}
```
- Host computes `granted_scopes = requested ∩ allowed_scopes` (order canonicalized) and includes it in `T`; client confirms it.
- One in-flight claim per window: a second claim while `Claimed` returns the generic failure.
- All claim failures (unknown/expired/closed/locked `pairing_id`, wrong `client_proof`, malformed `spake2_msg`, duplicate device key) return the **same generic error** `pairing_failed` (HTTP 403) to avoid oracles; internal audit records the reason class [DESIGN]. (Additive error codes `pairing_failed`, `pairing_unavailable` may be added; §5.4 codes are additive [DOC].)

**(c) `POST /v1/pairing/confirm` — pairing window (unauthenticated; rate-limited)**
```json
// request
{
  "v": 1,
  "pairing_id": "pair_<32 hex>",
  "client_confirm": "<B64U(32)>",
  "device_signature": "<B64U(64)>"
}
// response 200
{
  "v": 1,
  "host_id": "host_<32 hex>",
  "device_id": "dev_<32 hex>",
  "device_name": "Alice's phone",
  "granted_scopes": ["chat", "models.read"],
  "paired_at": "2026-12-25T12:00:00.000Z",
  "protocol_version": "1.0",
  "credential": {
    "v": 1,
    "host_id": "host_<32 hex>",
    "device_id": "dev_<32 hex>",
    "device_public_key": "<B64U(32)>",
    "granted_scopes": ["chat", "models.read"],
    "paired_at": "2026-12-25T12:00:00.000Z",
    "signature": "<B64U(64)>"
  }
}
```
- `credential.signature = Ed25519_sign(host_key, LP(b"veyra-device-credential-v1") || LP(host_id) || LP(device_id) || LP(device_pub) || LP(scopes_canonical(granted_scopes)) || LP(paired_at_ascii))`. It is a non-secret record for the client to display/store; **authorization is always the host DB**, not this credential [DESIGN].
- `confirm` does not issue a session token; the client obtains one via `/v1/auth/*` (§2.4). This matches DATA_FLOW §5 ("After pairing: client requests session token by proving possession of the device private key") [DOC].

#### 2.3.5 Flow summary
- **QR:** start (admin) → client connects TLS, verifies cert SPKI == QR `spki_sha256` → claim with `client_proof` → host verifies, returns `host_nonce`, `host_signature`, `host_confirm` → client verifies → confirm with `client_confirm` + `device_signature` → host consumes window, creates device, returns `device_id` + `credential`.
- **Code:** start (admin) → client connects TLS (provisional cert acceptance; records `spki_sha256`), runs SPAKE2 `start_a`, claim with `spake2_msg` + nonces + device pubkey → host resolves active window, runs `start_b`, computes `K`, `T`, returns `host_nonce`, `host_pub`, `host_id`, `granted_scopes`, `spake2_msg`, `host_signature`, `host_confirm` → client computes `K`, `T`, verifies host values/signature/confirm → confirm with `client_confirm` + `device_signature` → host consumes, creates device, returns `device_id` + `credential`.

---

### 2.4 Session / device credential model

**Recommendation: short-lived opaque bearer session tokens bound to device identity, issued by single-use challenge-response, with server-authoritative expiry and immediate revocation. mTLS/per-request signatures deferred (alternatives below).**

| Item | Recommendation | Evidence / notes |
|---|---|---|
| Challenge endpoint | `POST /v1/auth/challenge` body `{ "v":1, "device_id":"dev_..." }` → `{ "v":1, "challenge_id":"chl_<32 hex>", "nonce":"<B64U(32)>", "expires_at":"...", "host_id":"host_..." }` | **Gap:** `INTERFACE_CONTRACTS.md` §5.1 endpoint map has no session/auth endpoints; these are additive and must be added to the contract (architect approval) [DOC] |
| Challenge properties | 32-byte random nonce; single-use; TTL 60 s; stored in memory keyed by `challenge_id` with `device_id`; consumed atomically; caps (e.g., 8 per device, 256 global); rate-limited; response is nonce-shaped even for unknown/revoked device to avoid enumeration | [DESIGN] |
| Token endpoint | `POST /v1/auth/token` body `{ "v":1, "device_id":"dev_...", "challenge_id":"chl_...", "signature":"<B64U(64)>" }` → `{ "v":1, "token":"vst_<B64U(32)>", "token_type":"Bearer", "expires_at":"...", "idle_timeout_seconds":600, "scopes":[...], "host_id":"host_...", "protocol_version":"1.0" }` | [DESIGN] |
| Signed challenge input | `Ed25519_sign(device_key, LP(b"veyra-auth-v1") || LP(host_id_ascii) || LP(device_id_ascii) || LP(nonce))` | binds host and device; prevents cross-host replay [DESIGN] |
| Token | opaque 32-byte random `vst_<B64U(32)>`; server stores only `SHA-256(token)`; token never logged | [DESIGN] |
| Session store | **in-memory** sessions `{ token_hash, device_id, issued_at, expires_at, last_used_at, revoked }`; host restart invalidates all tokens (clients re-auth via device key) | simpler immediate revocation; `STORAGE_DESIGN.md` §3.4 lists `session` as optional persisted metadata [DOC] |
| TTL / idle | absolute **30 min** (1800 s); idle **10 min** (600 s), refreshed on each authenticated request; server-authoritative clock only; SSE connection checked periodically (heartbeat) and closed when session/device invalid | [DESIGN] |
| Per-request authz | `Authorization: Bearer vst_...`; hash token → lookup → check `expires_at`, `last_used_at`, `revoked`, `device.revoked_at`; load scopes **live from device row** (never snapshot in token); check required scope for route; throttled `last_used_at` update | scope changes/revocation immediate [DOC: ARCHITECTURE §12] |
| Revocation | `DELETE /v1/devices/{id}` (`devices.manage` or LocalAdmin): set `device.revoked_at`, delete/revoke all sessions for device, revoke all `permission_grant` rows for device, close live SSE connections for device, emit `device_revoked` event + audit | [DOC: STORAGE_DESIGN §8 deletion table] |
| Clock skew | server-authoritative expiry; no client timestamp in signed auth message; client preemptive refresh with 60 s margin; if a client timestamp is ever added, tolerance ±60 s | [DESIGN] |
| Rate limits | challenge/token per device + per source IP (e.g., 10/min) and global cap; pairing claim/confirm per IP + window attempts ≤5 | [DESIGN] |

**Alternatives considered:**
- **mTLS (device self-signed Ed25519 cert, host custom `ClientCertVerifier`):** per-request cryptographic binding, no bearer token, fresh TLS nonces; but needs custom client verifier, optional client auth for pairing bootstrap (single ServerConfig with `client_auth_mandatory = false` + app-layer requirement), device cert generation/storage, and SSE/revocation handling. axum-server exposes `TlsInfo.peer_certificates` [VERIFIED], so it is feasible. Deferred: more moving parts for Phase 1; revisit if bearer-token residual is unacceptable [DESIGN].
- **Per-request DPoP-like signature:** each request signed with device key over method/path/body hash/nonce/timestamp; requires replay cache + clock skew handling + canonicalization care; harder for SSE. Deferred [DESIGN].
- **Stateless signed tokens (JWT-like):** rejected for Phase 1 because immediate revocation and idle timeout require server state anyway [DESIGN].

---

### 2.5 Scopes and authorization

**Known scopes [DOC: SECURITY_RESEARCH §3.2]:** `chat`, `models.read`, `models.manage`, `hardware.read`, `devices.read`, `devices.manage`, `memory.read`, `memory.write`, `profiles.manage`, `settings.read`, `settings.write`, `data.export`, `host.admin`.

**Recommended default paired scopes (`DEFAULT_PAIRED_SCOPES`) [DESIGN, product decision for architect]:**
`chat`, `models.read`, `hardware.read`, `settings.read`, `memory.read`.
- Excluded by default: `models.manage`, `memory.write`, `profiles.manage`, `settings.write`, `devices.read`, `devices.manage`, `data.export`, `host.admin`.
- `host.admin`, `devices.manage`, `data.export` are never default and only granted if the local admin explicitly includes them in `allowed_scopes` at `pairing/start` [DOC: SECURITY_RESEARCH §3.2].
- `POST /v1/delete-all` requires **both** `host.admin` scope and local-admin authentication; because local-admin tokens are only accepted from loopback, a LAN device cannot satisfy it [DOC: INTERFACE_CONTRACTS §5.1; DESIGN].
- Security-sensitive settings (LAN enable/bind/port, retention, logging/diagnostics, network exposure, allowed import dirs, local-admin/tls config) require `host.admin` or LocalAdmin, never default `settings.write` [DOC: INTERFACE_CONTRACTS §5.1].
- `models/import` local path: local admin or configured import directory only [DOC: §5.1].
- **Origin-device binding:** turn rows store `origin_device_id`; `POST /v1/turns/{turn_id}/cancel` and `/permission` accept only `auth.device_id == origin_device_id` or LocalAdmin; otherwise `origin_device_mismatch` [DOC: §5.1; SECURITY_RESEARCH §5.1].
- **Host-level `/v1/events`:** event-filtered by scopes (`device_*` requires `devices.read` or LocalAdmin; model events require `models.read`; etc.) [DESIGN; §5.3].
- **Scope changes:** `PATCH /v1/devices/{id}` requires `devices.manage` or LocalAdmin; live scope check makes changes immediate [DESIGN].
- **Audit events (additive to STORAGE_DESIGN §3.5 list):** `pairing_started`, `pairing_failed` (pairing_id, mode, reason class, attempts), `pairing_locked`, `device_paired` (device_id, name, scopes, mode), `device_revoked`, `device_scope_changed`, `device_auth_failed`, `local_admin_auth_failed`, `host_identity_created`, `host_identity_changed`. No secrets, codes, proofs, signatures, or tokens in audit/logs [DESIGN].

---

## 3. Threat analysis mapping (THREAT_MODEL)

| Threat | Control in this design | Residual risk | Tests (§6) |
|---|---|---|---|
| **T-01** Unauthorized client connects | TLS 1.3 only + pinned host SPKI; device Ed25519 challenge-response; per-request scope check; loopback default, LAN opt-in; no default password; rate limits | Low after controls; LAN port reachable when enabled | TLS-1/2/3, AUTH-1..6, AUTHZ-1 |
| **T-02** Pairing hijack / MITM | QR: high-entropy 256-bit secret + pinned SPKI before secret is sent. Code: SPAKE2 over pinned channel with `spki_sha256` + nonces + device pubkey in identities and `T`, host signature, mutual confirmation; 5-min single-use window; ≤5 attempts; local-admin gated; generic `pairing_failed`; UI shows host_name + SPKI fingerprint | Low–Medium (user may scan attacker's QR; UI must display host name and fingerprint; local admin sees device_paired) | PAIR-1..12, TLS-4, PAIR-MITM |
| **T-03** Replay of captured requests/tokens | TLS 1.3; single-use pairing window; single-use 60 s challenge nonce; short-lived tokens (30 min / 10 min idle); signature binds host_id/device_id/nonce; server-side revocation | Low | AUTH-2/3/5, PAIR-6/8 |
| **T-04** Malicious paired device abuses scopes | Least-privilege defaults; live scope checks; `devices.manage`/`host.admin`/`data.export` not default; local-admin-only endpoints; origin binding for cancel/permission; revocation incl. grants; audit | Medium (paired device is semi-trusted by design) | AUTHZ-1..5 |
| **T-05** DoS against host | Body limits; timeouts; rate limits (pairing claim/confirm, auth challenge/token); ≤5 pairing attempts; bounded challenge/session tables; per-device quotas; cancellation | Medium | RATE-1..3 |
| **T-06** mDNS leak / spoofing | Minimal TXT (host_id, protocol major, pairing flag, capabilities); no pairing_id/secret in mDNS; discovery never grants trust; pinning/QR verification; manual address fallback | Low | DISC-1 (M6-07) |
| **T-07** Accidental internet exposure | No UPnP/NAT traversal/relay; loopback default; explicit LAN bind; bound addresses in `/v1/status`; docs | Low–Medium (user-controlled network) | M6-02 loopback assertion |
| **T-40** Local unprivileged process reads host data | Local-admin credential in SecretStore (per OS user); OS permissions; at-rest encryption pending D-07 | Medium (same-user malware remains OS-level; local-admin auth does not stop it) | LOCAL-1..6 |
| **T-44** Supply-chain compromise | Lockfile; cargo-deny; minimal deps; pin versions; note spake2 audit warning and duplicate dependency versions; pin CI actions | Medium | `cargo deny check` at M6 |
| **T-59** Local-process loopback abuse of admin endpoints | Explicit local-admin credential (SecretStore, OS-user-bound) verified on every request + loopback-only acceptance + constant-time compare + rate limit + audit; optional UDS/named-pipe peer credentials; never loopback alone; negative tests | Low–Medium (same-user malware remains OS-level) | LOCAL-1..7 |
| **T-60** QR/pairing-secret exposure or over-broad pairing scopes | 5-min single-use local-admin-gated window; one active window; QR/secrets never logged or persisted; secrets memory-only zeroized; scope selection least-privilege; audit | Low | PAIR-9/10, LOG-1 |
| **T-61** Host/device key loss, keychain wipe, compromise, cert expiry | Cert derived from key so SPKI stable; cert expiry irrelevant to pin; key loss/reinstall → new HostId + revoke all + explicit reset flow + client hard-fail on pin change (no TOFU); device key loss → re-pair; optional encrypted identity backup pending D-22 | Medium (loss forces re-pair; encrypted data may be unrecoverable per D-07) | KEY-1..5 |

**Design-specific residual risks to record:**
- `spake2 0.4.0` has **never received an independent third-party audit**, is documented as "probably not constant-time" and "does not protect against timing attacks", and cannot serialize state [VERIFIED from crate docs]. Mitigation: 5-min single-use window, ≤5 attempts, single-use code, short code not reused; network timing noise; residual Low–Medium [DESIGN/ESTIMATE]. Consider future independent review or replacement.
- 6-digit code = ~20 bits; ≤5 online attempts/window; SPAKE2 prevents offline dictionary attack; MITM gets one guess per PAKE execution (capped) [ESTIMATE].
- Bearer token stolen from client memory is usable until TTL (≤30 min); tokens are memory-only on client, never persisted/logged; short TTL + immediate revocation; mTLS/DPoP deferred [DESIGN].
- Host key compromise is not detectable by clients until re-pair (pinning has no revocation channel) [DESIGN].
- Local-admin credential is readable by same-OS-user malware (Keychain unlocked / 0600 file / same-uid UDS/named pipe) — accepted OS-level residual (assumption 1/2) [DOC: THREAT_MODEL §6].
- If `ring` is chosen instead of `aws-lc-rs`, no PQ hybrid key exchange (harvest-now-decrypt-later on captured LAN traffic) [DESIGN].
- If D-15 fallback stores keys in an unencrypted 0600 file, host key and local-admin token protection is reduced to file permissions; must be surfaced to the user [DESIGN].

---

## 4. Local-admin authentication analysis (D-21 — recommendation only, not decided)

**Requirement:** pairing start, delete-all, `host.admin` endpoints, local-path import, security-sensitive settings, HF-token setup must require explicit local-admin authentication; **loopback alone is not authentication** [DOC: INTERFACE_CONTRACTS §5.1; SECURITY_RESEARCH §3.3; D-21].

**Threat analysis (T-59):**
- On Linux/Windows/macOS, **any local process of any user** can connect to `127.0.0.1:7443`. Without local-admin auth, an unprivileged local user/process could open a pairing window (obtaining the QR secret and pairing its own device), call `delete-all`, or change security settings. This is exactly T-59.
- Same-user malware can read SecretStore/0600 files/UDS of the same uid and can connect to loopback; local-admin auth cannot stop it (OS boundary assumption).
- Browser-based CSRF to loopback is mitigated by TLS with an untrusted self-signed cert (browser rejects) plus credential + no CORS [DESIGN].

**Options:**

| Option | Pros | Cons | Platforms |
|---|---|---|---|
| **A. OS-user-bound credential in SecretStore** (`vla_<B64U(32)>`, stored per host user; sent as `Authorization: Bearer vla_...` over loopback TLS; accepted only when peer address is loopback; constant-time compare; never argv/env/logs) | Cross-platform with existing HTTP/TLS stack; no second listener; works with axum-server/TlsInfo; ties to OS user's secure storage; blocks other local users and all LAN peers | Same-user processes can read SecretStore; requires D-15 fallback on headless Linux; must ensure CLI doesn't leak token; SecretStore may be locked/unavailable in service context | Linux, macOS, Windows |
| **B. Unix-domain socket with peer credentials** (`$XDG_RUNTIME_DIR/veyra/admin.sock`, mode 0600; check `SO_PEERCRED`/`LOCAL_PEERCRED` uid == host user uid) | Kernel-authenticated peer identity; no secret to manage; blocks other local users | Unix-only; second listener/route duplication or proxy; same-uid malware still allowed; axum-on-UDS plumbing needed; no Windows equivalent | Linux, macOS |
| **C. Windows named pipe ACL** (`\\.\pipe\veyra-admin`; DACL limited to host user SID + SYSTEM/Administrators; verify client token/impersonation) | Native Windows peer identity; blocks other local users | Windows-only; ACL/token code complexity; second listener; same-uid malware still allowed | Windows |
| **D. Loopback alone** | Simple | **Rejected** — any local process can call admin endpoints (T-59); explicitly disallowed by docs | — |
| **E. Loopback + shared per-run token printed on console** | No SecretStore dependency | Token in terminal/history/argv risk; not OS-user-bound; weak | — |

**Recommendation (pending D-21 owner/architect decision) [DESIGN]:**
- **Phase 1/M6 baseline (cross-platform): Option A** — 256-bit random local-admin token generated at host first run, stored in OS `SecretStore` under the host OS user (key `veyra.local_admin.v1`), accepted **only** on loopback peer addresses, constant-time verified on every local-admin request, rate-limited, audited on failure, never logged/argv/env. On headless Linux without Secret Service, apply D-15 fallback (0600 file with explicit warning or refuse) [DOC: D-15 open].
- **Platform enhancement (recommended follow-up, or D-21 alternative if owner prefers):** add OS peer-credential channel — UDS with `SO_PEERCRED`/`LOCAL_PEERCRED` on Unix (B) and named-pipe ACL on Windows (C) — behind `PlatformServices`; keep A as fallback.
- **Request classification:** `AuthContext = LocalAdmin | Device { device_id, scopes }`. Local-admin tokens are accepted only from loopback and only for local-admin-authorized routes; a LAN device presenting a `vla_` token is rejected and audited. `delete-all` requires LocalAdmin context (satisfying "host.admin + local admin auth"); sensitive settings accept `host.admin` scope or LocalAdmin; pairing start and HF-token setup are LocalAdmin-only.
- **Honest claim:** local-admin auth protects against other local users and remote LAN clients and prevents ambient loopback access; it does not protect against malware running as the same OS user (document in SECURITY_RESEARCH/THREAT_MODEL).

---

## 5. Key management, rotation, revocation, recovery/repair (D-22 pending)

**Host key lifecycle [DESIGN; D-22 owner decision]**
- Generated once on first run (Ed25519 seed in SecretStore). `host_identity` DB row stores `host_id`, `public_key`, `key_fingerprint` (= `spki_sha256`), `created_at`, `key_storage`; private key not in DB [DOC: STORAGE_DESIGN §3.4].
- Certificate is derived from the stored key at startup (deterministic params); cert re-issue/repair keeps SPKI → no re-pairing. Cert validity is not security-relevant because the client verifier pins SPKI and ignores dates.
- **Host key loss / keychain wipe / reinstall:** if SecretStore key is missing but `host_identity` row exists → **fail closed**; require explicit local-admin `host identity reset` which generates a new key, derives new `HostId`/SPKI, marks all devices revoked, emits `host_identity_changed`, and requires all devices to re-pair. If key exists but DB row is missing (DB lost/restored) → regenerate row from key; all device records are gone → all devices re-pair.
- **Rotation:** no automatic or in-place host key rotation in Phase 1 (changing key changes HostId and invalidates all pins anyway = reset + re-pair). Optional future explicit rotation = reset flow.
- **Backup/escrow (D-22 open):** options — (a) no escrow (default; key loss = re-pair; data encrypted under data key may be unrecoverable if data key also lost — ties D-07/S-3); (b) optional user-initiated passphrase-encrypted identity backup containing host key (+ data key if D-07 says so), never automatic, excluded from standard backups [DOC: STORAGE_DESIGN §8]. **Do not decide here.**

**Device key lifecycle**
- Device key generated on client at pairing; private key in client SecretStore; host stores public key + derived `device_id`. No in-place device key rotation in Phase 1: re-pair creates a new `device_id`; local admin revokes the old device. Device key loss → device cannot authenticate → local admin revokes + device re-pairs.
- Device revocation is immediate: sessions deleted, permission grants revoked, live SSE closed, token rejected next request [DOC: STORAGE_DESIGN §8].

**Client behavior on host identity change**
- Client stores per-host record (`host_id`, `spki_sha256`, `device_id`, device key ref, optional `credential`). On connect: SPKI pin mismatch or `host_id` mismatch → **hard fail**; never auto re-pin/TOFU; show "Host identity changed — re-pair required"; do not send token or device signatures. Re-pair requires local admin on host (revoke old device first if same device key; or new device row) [DESIGN].

**Certificate repair**
- Corrupt/missing cert → regenerate from key at startup (same SPKI); no client action. Corrupt/missing key → treat as key loss (above).

**Open D-22 items:** whether host identity key is backed up/escrowed; whether rotation UI/flow is required in Phase 1; data-key recovery vs explicit irrecoverability (ties D-07); lost-OS-keychain behavior; whether encrypted identity backup is in Phase 1 or Phase 2.

---

## 6. Negative test matrix and acceptance criteria for M6-02/03/04/05

No tests below have been executed; this is the required matrix for implementation [UNVERIFIED until run].

### 6.1 M6-02 — Host identity, TLS listener, pinning, local-admin auth
| ID | Test | Expected |
|---|---|---|
| TLS-1 | TLS 1.2 client connects | Handshake rejected (no TLS 1.2 compiled/enabled) |
| TLS-2 | TLS 1.3 client with correct pin | Handshake succeeds; ALPN `http/1.1` negotiated |
| TLS-3 | Plaintext HTTP request to TLS port | No HTTP response; connection closed/TLS alert |
| TLS-4 | Client pin mismatch (different host key/cert SPKI) | Client rejects before sending any HTTP request |
| TLS-5 | Cert regenerated with same key (different serial/dates) | Client accepts (SPKI pin stable) |
| TLS-6 | Server presents non-Ed25519 SPKI | Client verifier rejects |
| TLS-7 | ALPN mismatch | Handshake rejected |
| TLS-8 | Assert no plaintext listener; default bind is loopback | Listener config test |
| TLS-9 | No TLS session tickets / 0-RTT enabled | Config assertion |
| KEY-1 | `host_id` format `host_`+32 hex, stable across restarts | Unit test |
| KEY-2 | `device_id` format `dev_`+32 hex, derived from pubkey | Unit test |
| KEY-3 | Host private key never in DB/export/logs (canary) | Search/redaction test |
| LOCAL-1 | Loopback request to `/v1/pairing/start` **without** local-admin credential | 401/403 `local_admin_required` |
| LOCAL-2 | Loopback request to `/v1/delete-all`, `/v1/secrets/hf-token`, sensitive settings without credential | Denied |
| LOCAL-3 | Local-admin token from non-loopback peer | Rejected + audited |
| LOCAL-4 | Wrong local-admin token | Rejected; constant-time compare; rate-limited |
| LOCAL-5 | Valid local-admin token from loopback | Allowed for local-admin routes |
| LOCAL-6 | Paired device token (even with `host.admin`) on local-admin-only route | Rejected |
| LOCAL-7 | Local-admin token not in logs/argv/env (canary) | Test |

### 6.2 M6-03 — Pairing subsystem
| ID | Test | Expected |
|---|---|---|
| PAIR-1 | QR valid: claim proof + confirm | Device created; `device_id`/scopes returned; audit `device_paired` |
| PAIR-2 | QR wrong `pairing_secret` | Generic `pairing_failed`; attempts++ |
| PAIR-3 | Code correct 6-digit code | SPAKE2 succeeds; device created |
| PAIR-4 | Code wrong code | Client `host_confirm` fails (or host `client_confirm` fails); no device; attempts++ |
| PAIR-5 | Window expired (fake clock at `expires_at`+) | Generic `pairing_failed`; no claim accepted |
| PAIR-6 | Replay of claim/confirm after consumption | Rejected (single-use) |
| PAIR-7 | Second claim while `Claimed` | Rejected |
| PAIR-8 | 5 failed attempts, then 6th with correct code/secret | Window closed; 6th rejected; audit `pairing_locked` |
| PAIR-9 | QR secret/short code not in logs/events/audit (canary) | Test |
| PAIR-10 | QR payload not persisted in DB | Test |
| PAIR-11 | Scope escalation: request scopes not in `allowed_scopes` | Granted = intersection; sensitive scopes absent unless allowed |
| PAIR-12 | Device pubkey already paired (non-revoked) | `conflict` / rejected; no silent scope change |
| PAIR-MITM-1 | Code path with attacker cert (different SPKI) | Confirmations fail both sides; attacker gets no oracle beyond attempt count |
| PAIR-MITM-2 | Tampered `spake2_msg` (length/side tag/element) | Rejected |
| PAIR-MITM-3 | Replayed `spake2_msg` from prior window | Fails (nonce/SPKI/T mismatch) |
| PAIR-SIG-1 | Invalid `host_signature` / `device_signature` | Rejected |
| PAIR-SIG-2 | Weak/small-order device public key | Rejected at claim |
| PAIR-13 | Device pubkey/name mismatch between claim and confirm | Rejected |
| PAIR-14 | `pairing/start` without local-admin auth | Denied |
| PAIR-15 | Only one active window; new start closes previous | Test |

### 6.3 M6-04 — Device registry, sessions, scopes, revocation
| ID | Test | Expected |
|---|---|---|
| AUTH-1 | Valid challenge → signature → token | Token issued; scopes returned |
| AUTH-2 | Challenge reused | Rejected |
| AUTH-3 | Challenge expired (60 s, fake clock) | Rejected |
| AUTH-4 | Wrong signature / unknown device / revoked device | Generic `unauthenticated`; no enumeration |
| AUTH-5 | Token expired (absolute TTL) and idle timeout | 401 `unauthenticated` |
| AUTH-6 | Token for device A used to act as device B | Rejected (token bound to device) |
| AUTH-7 | Cross-host challenge replay (signature includes host_id) | Rejected |
| AUTH-8 | Token stored hashed only; not in logs (canary) | Test |
| AUTH-9 | Clock skew: client clock ±5 min | Auth still works (server-authoritative) |
| AUTHZ-1 | Default scopes exclude `host.admin`, `devices.manage`, `data.export` | Test |
| AUTHZ-2 | Missing scope on endpoint | 403 `permission_denied` |
| AUTHZ-3 | Scope change via `PATCH /v1/devices/{id}` | Immediate effect on existing token |
| AUTHZ-4 | Revoke device | Token rejected immediately; grants revoked; SSE closed; `device_revoked` event/audit |
| AUTHZ-5 | Sensitive settings with only `settings.write` | Denied; requires `host.admin`/LocalAdmin |
| RATE-1/2/3 | Rate limits on pairing claim/confirm, auth challenge/token, body size limits | 429 / 413 / bounded tables |

### 6.4 M6-05 — Turns, SSE, origin binding
| ID | Test | Expected |
|---|---|---|
| ORIGIN-1 | Cancel/permission from non-origin device | 403 `origin_device_mismatch` |
| ORIGIN-2 | Cancel/permission from origin device | Allowed |
| ORIGIN-3 | Cancel/permission from LocalAdmin | Allowed |
| SSE-1 | Reconnect with `Last-Event-ID` during live turn | Replay > id then live |
| SSE-2 | Reconnect after turn finished | `turn_state` + persisted messages |
| SSE-3 | Revoked device with open SSE | Stream closed |
| IDEM-1 | Duplicate POST with same `Idempotency-Key` survives restart | No duplicate turn |

### 6.5 Acceptance criteria (summary)
- **M6-02:** TLS 1.3-only pinned listener works on loopback default; LAN explicit opt-in; no plaintext fallback; cert derived from host key; local-admin auth implemented per D-21 decision; TLS/KEY/LOCAL tests green.
- **M6-03:** QR and SPAKE2 code pairing implemented with exact transcript spec and recorded golden test vectors; window expiry/single-use/≤5 attempts/scope intersection/device credential; PAIR tests green; no secrets in logs.
- **M6-04:** device registry, challenge-response session tokens (single-use nonce, TTL/idle, server clock), scope middleware, revocation incl. grants, local-admin-only routes, sensitive settings classification; AUTH/AUTHZ/RATE tests green; default scopes exclude admin/device management/data export; non-admin loopback refusal.
- **M6-05:** turn SSE resume, cancel/permission origin binding, host-level events; ORIGIN/SSE/IDEM tests green.
- **Contract update required before M6-04:** add `/v1/auth/challenge` and `/v1/auth/token` (and optionally `/v1/auth/logout`) to `INTERFACE_CONTRACTS.md` §5.1, add error codes `pairing_failed`/`pairing_unavailable` (additive) and golden fixtures in `veyra-protocol` (M1-03); update `STORAGE_DESIGN` audit kinds if new audit events are added.

---

## 7. Unresolved decisions and open questions

**Remain open — do not treat as decided:**
- **D-06** (host–client transport & pairing cryptography): this report is spike evidence; architect/owner decision pending; **ADR-0010 stays Proposed**.
- **D-21** (local-admin authentication mechanism): options analyzed; recommendation above; owner/architect decision pending.
- **D-22** (host key recovery/rotation/certificate repair): options analyzed; owner/architect decision pending.
- **D-15** (headless secure-storage fallback) affects host key and local-admin token storage.
- **D-07** (encryption at rest) affects key-recovery/irrecoverability and D-22.
- **D-24** (mobile platform boundary) affects device key storage and native pairing UX.

**New items raised by S-2 (need architect/owner decision before M6):**
1. Add session/auth endpoints to `INTERFACE_CONTRACTS.md` §5.1 and error codes `pairing_failed`, `pairing_unavailable`; update `veyra-protocol` fixtures (M1-03) before M6-03/04.
2. TLS provider choice: `aws-lc-rs` (recommended; CMake/C build, PQ hybrid, non-deprecated) vs `ring` (simpler build; deprecated `default_provider()`, no PQ). Requires build validation on CI and `cargo deny check licenses` with new crates (including `aws-lc-sys` compound license and `MIT-0` OR-branch).
3. `spake2` version: `0.4.0` stable (MSRV 1.60; pulls older `curve25519-dalek ^4`, `sha2 ^0.10`, `hkdf ^0.12`, `rand_core ^0.6` → duplicate-version warnings with ed25519-dalek 3.0/sha2 0.11) vs `0.5.0-pre.0` (prerelease; aligned deps). Decide whether to accept duplicates or pin prerelease/await 0.5 stable; isolate behind a thin PAKE adapter in `veyra-host`.
4. Default paired scope set (recommended `chat`, `models.read`, `hardware.read`, `settings.read`, `memory.read`) — product/architect confirmation.
5. `host_id`/`device_id` truncation to 128 bits (32 hex) — confirm; `key_fingerprint` = `spki_sha256`.
6. Session token TTL/idle values (30 min / 10 min) and in-memory vs persisted session store — confirm.
7. Whether to require host-side user confirmation of device/scopes at pairing in GUI (headless CLI uses local-admin `start` with `allowed_scopes` as confirmation).
8. Whether `GET /v1/info` should remain authenticated (currently per §5.1) or offer a minimal unauthenticated pre-auth variant.
9. `host_name` default/privacy in QR.
10. Rate-limit numbers and body-size limits (M6-01/M6-04 tuning).
11. Whether mTLS/DPoP per-request binding is required in Phase 1 or deferred.
12. Whether TLS exporter channel binding is desired (requires custom tokio-rustls listener instead of axum-server, or an axum-server enhancement).

---

## 8. Commands/sources checked, results, limitations

### 8.1 Repository documents read (read-only)
- `AGENTS.md`, `docs/agent-context.md`
- `docs/adr/ADR-0010-host-client-transport-discovery-pairing.md` (Proposed; S-2 must finalize TLS suite, cert encoding/rotation, SPAKE2 group/transcript, token vs mTLS, QR encoding, test vectors)
- `docs/adr/ADR-0007-deny-by-default-permissions.md`
- `docs/INTERFACE_CONTRACTS.md` §1 (ID formats), §5.1 (endpoint map, local-admin note, sensitive settings, HF token), §5.4 (error codes), §5.5 (pairing message shapes), §5.6 (versioning)
- `docs/THREAT_MODEL.md` (T-01..T-07, T-40, T-44, T-59..T-61, assumptions §6)
- `docs/SECURITY_RESEARCH.md` §3 (identity/pairing/transport, open items), §9 (security testing), §10 (open decisions)
- `docs/OPEN_DECISIONS.md` (D-06, D-15, D-21, D-22, D-24)
- `docs/PHASE_1_BACKLOG.md` (P1-S2, M6-02..05)
- `docs/ARCHITECTURE.md` §11–§12
- `docs/RUST_WORKSPACE_DESIGN.md` §3, §4, §10 (dependency policy/shortlist), §12
- `docs/DATA_FLOW.md` §5–§6
- `docs/STORAGE_DESIGN.md` §3.4, §8 (key loss, deletion/revocation)
- `deny.toml`, `Cargo.toml`, `rust-toolchain.toml`
- Sources inspected: `crates/veyra-core/src/{lib,error,testing}.rs`, `crates/veyra-core/tests/architecture.rs`, `crates/veyra-protocol/src/lib.rs`, `crates/veyra-host/src/lib.rs`, `crates/veyra-client/src/lib.rs`, `crates/veyra-platform/src/lib.rs`, `crates/veyra-storage/src/lib.rs`

### 8.2 Commands run and observed results
- `git rev-parse HEAD` → `30bcd2d9ae8c9a144788189afbf61b17ec4893ca`; branch `main`.
- `git status --porcelain` → 4 modified files + 16 untracked entries from a **concurrent session** (not created by me); HEAD docs unaffected. I made no file writes.
- `rustc --version` → `rustc 1.95.0 (59807616e 2026-04-14)`; `cargo --version` → `cargo 1.95.0 (f2d3ce0bd 2026-03-21)`.
- `cat rust-toolchain.toml` → `channel = "1.95.0"`, edition 2024 / MSRV 1.95 per root `Cargo.toml`.
- No `cargo build`, `cargo test`, `cargo deny`, or code execution was performed (read-only audit; new deps not added).

### 8.3 crates.io metadata observed (2026-12-25; non-yanked latest unless noted)
| Crate | Version | License | MSRV | Released/updated | Notes |
|---|---|---|---|---|---|
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | 1.71 | 2026-12-11 | 0.24.0-dev.4 is prerelease; default features `aws_lc_rs, logging, prefer-post-quantum, std, tls12` |
| aws-lc-rs | 1.20.0 | ISC AND (Apache-2.0 OR ISC) | 1.71 | 2026-12-12 | rustls default provider; PQ |
| aws-lc-sys | 0.48.0 | compound (incl. `MIT-0` OR-branch) | 1.71 | — | build-deps `cc`, `cmake`, `dunce`, `pkg-config`; optional `bindgen` |
| ring | 0.17.14 | Apache-2.0 AND ISC | 1.66 | 2025-03-11 | repo pushed 2026-12-24; `default_provider()` deprecated in rustls 0.23.48 |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | 1.71 | 2026-09-28 | default features `logging, tls12, aws_lc_rs` |
| axum-server | 0.9.2 | MIT | 1.82 | 2026-11-11 | repo `programatik29/axum-server` pushed 2026-11-11 |
| ed25519-dalek | 3.0.0 | BSD-3-Clause | 1.85 | 2026-07-06 | default `fast, zeroize`; `rand_core` feature; `verify_strict`, `is_weak` |
| x25519-dalek | 3.0.0 | BSD-3-Clause | 1.85 | 2026-07-06 | not required by this design |
| spake2 | 0.4.0 | MIT OR Apache-2.0 | 1.60 | 2023-07-28 | Ed25519Group only; 33-byte msgs; deps curve25519-dalek ^4, hkdf ^0.12, rand_core ^0.6, sha2 ^0.10; no audit; non-constant-time; no state serialization |
| spake2 | 0.5.0-pre.0 | MIT OR Apache-2.0 | 1.85 | 2026-01-25 | prerelease; deps curve25519-dalek ^5, hkdf 0.13, rand_core 0.10, sha2 0.11, getrandom 0.4 |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | 1.88 | 2026-11-30 | |
| hmac | 0.13.0 | MIT OR Apache-2.0 | 1.85 | 2026-03-29 | |
| hkdf | 0.13.0 | MIT OR Apache-2.0 | 1.85 | 2026-03-30 | optional; not required |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | 1.85 | 2026-11-17 | |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | 1.85 | 2026-12-07 | `SysRng` |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | — | 2026-09-02 | via ed25519-dalek |
| subtle | 2.6.1 | BSD-3-Clause | not declared | 2024-06-24 | |
| rcgen | 0.14.12 | MIT OR Apache-2.0 | 1.88 | 2026-12-07 | default `crypto, pem, ring`; supports `PKCS_ED25519`, `KeyPair::generate_for`, `CertificateParams::self_signed`; deps time 0.3.55 (MSRV 1.88), yasna, pem, rustls-pki-types |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | 1.60 | 2026-11-10 | |
| x509-parser | 0.18.1 | MIT OR Apache-2.0 | 1.67 | 2026-02-05 | `SubjectPublicKeyInfo.raw`; transitive nom/der-parser/asn1-rs/oid-registry |
| base64 | 0.23.1 | MIT OR Apache-2.0 | 1.71 | 2026-08-04 | |
| axum | 0.8.9 | MIT | 1.80 | 2026-04-14 | shortlist |
| tokio | 1.55.0 | MIT | 1.85 | 2026-12-20 | shortlist |
| serde / serde_json | 1.0.230 / 1.0.157 | MIT OR Apache-2.0 | 1.71 | 2026-12 | shortlist |

All recommended versions have MSRV ≤ 1.95 [VERIFIED]. All direct licenses are within the `deny.toml` allowlist; `aws-lc-sys` compound expression and `MIT-0` OR-branch require `cargo deny check licenses` confirmation when added [UNVERIFIED].

### 8.4 Key API/deprecation facts observed (docs.rs / upstream)
- `rustls::crypto::ring::default_provider()` deprecated since 0.23.48 ("no support for post-quantum algorithms") [VERIFIED].
- rustls 0.23.49 release notes: implicit process-default constructors (`ServerConfig::builder()`, `ClientConfig::builder()`, `builder_with_protocol_versions()`, `WebPki*Verifier::builder()`) deprecated; use `builder_with_provider()` [VERIFIED].
- rustls 0.23.48/0.23.49 release notes: aws-lc-rs prefers `X25519MLKEM768`; server picks most secure group; security fixes in 0.23.45–0.23.47 [VERIFIED].
- `ServerConfig::builder_with_provider` exists; `ServerCertVerifier` required methods `verify_server_cert`, `verify_tls12_signature`, `verify_tls13_signature`, `supported_verify_schemes`; `rustls::crypto::verify_tls13_signature(msg, cert, dss, &WebPkiSupportedAlgorithms)` exists; `ConnectionCommon::export_keying_material` exists in source [VERIFIED].
- `axum_server::tls_rustls::RustlsConfig::from_config(Arc<ServerConfig>)`; ALPN must be set manually; `TlsInfo { server_name, alpn_protocol, peer_certificates }`; features `tls-rustls-no-provider` (no provider, no tls12) vs `tls-rustls`/`tls-rustls-ring` (force tls12 + provider) [VERIFIED].
- `rcgen 0.14.12`: `KeyPair::generate()` defaults to P-384; `generate_for(&PKCS_ED25519)`; `CertificateParams::self_signed` [VERIFIED].
- `ed25519-dalek 3.0.0`: `SigningKey::generate(&mut csprng)` with `getrandom::{SysRng, rand_core::UnwrapErr}` and `rand_core` feature; `VerifyingKey::verify_strict`, `is_weak` [VERIFIED].
- `spake2 0.4.0`: `Spake2::<Ed25519Group>::start_a/start_b(&Password, &Identity, &Identity)`; `finish(&msg2) -> Vec<u8>` (32-byte key = SHA-256 of transcript); message = 1-byte side tag + 32-byte element; "never received an independent third party audit", "probably not constant-time", no state serialization [VERIFIED].

### 8.5 Limitations / unverified items
- **No compilation or execution**: no build of rustls/aws-lc-rs/rcgen/spake2/x509-parser on Linux, Windows, macOS, or mobile; no `cargo deny check licenses/advisories` run with these crates; no test vectors computed or verified.
- **No platform validation**: Windows named-pipe ACL, macOS Keychain/Local Network permission, Linux Secret Service headless fallback (D-15), mobile Keychain/Keystore (D-24) were not exercised.
- **No local-admin UDS/named-pipe prototype** was built or run.
- **No network/LAN/mDNS testing**, no interoperability test with a real TLS client, no fuzzing of JSON/DER/SPAKE2 parsing.
- **spake2** is unaudited and documented as non-constant-time; timing behavior not measured.
- **aws-lc-sys build** (CMake/C compiler on CI runners, `ubuntu-22.04` best-effort) not validated.
- **Concurrent working tree changes** by another session were observed but not reviewed; findings rely on HEAD `30bcd2d` docs and observed metadata.
- Estimates (code entropy, token TTLs, rate limits, table caps) are design proposals, not measurements.

**Overall assessment (historical):** **Findings present** — not a vulnerability report against existing code (no pairing/auth code exists at HEAD), but the spike identified concrete design decisions, contract gaps (session/auth endpoint shapes and pairing error codes; placeholders/codes were later added by M1-03), integration constraints (axum-server does not expose TLS exporter; rustls ring provider deprecated), dependency concerns (`spake2 0.4.0` audit/duplicate deps/advisory; `aws-lc-sys` build), and unresolved owner decisions (D-06, D-21, D-22). **WP-R3B update (2026-12-26):** isolated tests/vectors executed and independent reviews recorded; verdict **CONDITIONAL GO** with conditions (D-06/D-21 open, PAKE advisory, provider/build validation, schema memory-only, contract/UX/native evidence). **ADR-0010 remains Proposed; no owner decision is accepted by this report.**
