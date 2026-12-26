# Veyra — WP-R3B S-2 Pairing/TLS Completion Report

- **Status:** **WP-R3B investigation COMPLETE — verdict CONDITIONAL GO**; **ADR-0010 remains
  Proposed**; **D-06 and D-21 remain OPEN**; D-22 remains approved at policy level
  (implementation pending M6/M7); D-15 approval and M1-06 conditions are unchanged.
- **Date:** 2026-12-26
- **Scope:** Phase 1 Wave 1A, P1-S2 completion (device pairing, transport/TLS identity,
  device authentication and local-admin authentication investigation).
- **Related:** [S-2 spike report](S-2_DEVICE_PAIRING_TLS_SPIKE.md),
  [ADR-0010](../adr/ADR-0010-host-client-transport-discovery-pairing.md),
  [OPEN_DECISIONS](../OPEN_DECISIONS.md),
  [INTERFACE_CONTRACTS](../INTERFACE_CONTRACTS.md),
  [SECURITY_RESEARCH](../SECURITY_RESEARCH.md),
  [THREAT_MODEL](../THREAT_MODEL.md),
  [STORAGE_DESIGN](../STORAGE_DESIGN.md),
  [M1-06 report](PHASE_1_M1_06_PLATFORM_SECRET_STORAGE_REPORT.md),
  [test-result fixture](fixtures/WP_R3B_S2_TEST_RESULTS.json),
  [reference-check fixture](fixtures/WP_R3B_S2_REFERENCE_CHECK.json),
  [harness manifest](fixtures/WP_R3B_S2_HARNESS_MANIFEST.md).
- **Independent child sessions (all read-only, general accessible reviewers):**
  A1 protocol architecture `bg-25-5ba6e8b2`; A2 security `bg-26-930fceb3`; A3 test/protocol
  `bg-27-185ab849`. See §13 for verdicts, limitations and reconciliation.
- **Scenario evidence:** Isolated Rust harness in gitignored
  `target/wp-r3b-s2-harness` (55 tests, 55 passed) + independent Python reference (38 checks
  passed). No production pairing/auth endpoint, TLS listener, storage schema change,
  SQLCipher change, schema freeze, GUI/voice/Companions/distributed-inference work or
  Wave 1B/M3 work was implemented. The production workspace dependency graph and schema
  migration were not changed.

> **Bottom line:** The architecture direction (TLS 1.3 + pinned Ed25519 host SPKI, Ed25519
> host/device keys, QR high-entropy secret, SPAKE2 short-code path, host-first mutual
> confirmation, short-lived device-key-authenticated sessions, separate OS-local
> local-admin authentication) is technically defensible and has executed negative-test
> evidence. It is **not** approved for implementation yet: D-06/D-21 stay open, the
> `spake2` dependency path has an active RustSec advisory and is unaudited/non-constant-time,
> storage schema/documentation must be reconciled as memory-only, and contract/UX/provider/
> native-platform conditions remain. This report does **not** claim pairing is implemented.

---

## 1. Executive summary

WP-R3B completed the S-2 investigation with independent reviews and executable protocol
tests. Key results:

1. **Original S-2 design is largely sound, but the draft correction proposed in the initial
   WP-R3B brief was itself wrong.** S-2's `host_confirm` in the claim response was initially
   thought to allow offline enumeration of the 6-digit code. Algebra, two independent
   reviewer sweeps of all 1,000,000 candidates, and our harness A8 test prove it does not:
   SPAKE2 binds the claimant's blinded guess into the host's key, so one claim tests at most
   the single candidate used to build `X`. S-2's host-first confirmation is retained.
2. **Real S-2/implementation gaps were found and addressed in the proposed specification:**
   - `pairing_id` must be **excluded from SPAKE2 `shared_ctx`** because a code-mode client
     cannot know it before claim (A2 B2); `T`, signatures and confirmations still bind it.
   - Retain host-first confirmation (host `host_confirm` in claim), add `host_nonce` to the
     confirm request to bind the pending claim and reject stale confirms without aborting a
     newer claim (A1 H-1), and add fresh per-claim host nonce/ephemeral scalar generation.
   - Add `protocol_version` to the claim response, bind `host_name` and all echoed fields,
     require strict canonical encoding/base64url/hex/scope validation, and bind credential
     `v`, protocol version and device name in the credential signature.
   - Pairing window state/attempt accounting must be atomic; malformed requests do not
     consume attempts; each evaluated claim consumes one attempt; 5th failed attempt locks;
     6th rejected; failed/timed-out confirm returns to `Open` without double-counting.
   - Re-pairing requires a **fresh device key**; keys matching any existing active or revoked
     device record are rejected (proposed policy; owner confirmation required).
   - Pairing/short-code/SPAKE2 state and `K` remain **memory-only**; schema v1's
     `pairing_session.secret_hash`/`short_code_hash` columns conflict with D-15 and must not
     be populated (pre-freeze schema decision needed).
   - Startup host identity must compare key-derived public key, `HostId` and SPKI fingerprint
     against `host_identity` metadata and fail closed on mismatch/rollback (D-22).
   - Local-admin Option A must require the local CLI/GUI to verify/pin the host
     SPKI/`host_id` before sending the `vla_` token to prevent loopback port-squatting/token
     capture (A2 B3); D-21 remains open.
   - Add client one-shot code-entry/no-auto-retry semantics against rogue-host brute force
     (A2 H4), secret-bearing DTO redaction/zeroization requirements (A2 H2), and complete
     startup/reset behavior when host key or local-admin credential is unavailable.
3. **Executed evidence:** isolated harness `55/55` tests passed; independent Python reference
   `38/38` checks passed; RFC 8032 TEST 1 matched. TLS loopback tests with rustls 0.23.49
   (`ring` provider) verified pinned handshake, pin mismatch, key/cert substitution, host
   identity change, untrusted cert, regenerated same-key cert, non-Ed25519 SPKI rejection,
   TLS 1.2 rejection, ALPN mismatch and plaintext rejection. No production code was added.
4. **Dependency gate fails:** `cargo deny check` on the isolated harness reports
   `advisories FAILED` — **RUSTSEC-2026-0620** in `curve25519-dalek 4.1.3` via `spake2
   0.4.0` (AVX-512 backend arithmetic bug; affected range 1.1.0–5.0.0 inclusive). `bans`,
   `licenses` (after declaring harness Apache-2.0) and `sources` pass. `spake2 0.5.0-pre.0`
   resolves `curve25519-dalek 5.1.0` but is a prerelease requiring a `rand_core 0.10`/`Rng`
   adapter; it is not approved. No production dependency was added to the workspace.
5. **Verdict: CONDITIONAL GO.** The S-2 investigation is complete and the architecture is
   sufficiently validated for owner decision review, subject to the explicitly listed
   conditions. D-06/D-21 approval and all M6 gates remain outstanding. ADR-0010 remains
   Proposed; M6 is not authorized; M1/M2 are not complete.

---

## 2. Original S-2 findings

The original [S-2 spike report](S-2_DEVICE_PAIRING_TLS_SPIKE.md) (2026-12-25) was a
read-only research/design investigation with no executed test vectors and no production
code. Its principal findings were:

- **Transport/identity:** rustls 0.23.49 TLS 1.3 only; Ed25519 host/device keys; self-signed
  host cert derived from the stored key; SPKI SHA-256 pinning; `aws-lc-rs` recommended as
  provider; loopback default / explicit LAN opt-in; no plaintext fallback; ALPN `http/1.1`;
  no session tickets/0-RTT.
- **Pairing:** local-admin-gated 5-minute single-use window; QR payload with host id/name,
  addresses, SPKI pin and 256-bit `pairing_secret`; code path with 6-digit short code and
  SPAKE2 over the pinned/provisional channel; transcript binding SPKI, nonces, identities,
  messages, scopes and device name; host signature and host confirmation; device credential
  issuance; ≤5 attempts; atomic consumption.
- **Sessions:** opaque bearer tokens from single-use device-key-signed challenges; 30-minute
  absolute/10-minute idle TTLs; server-authoritative clock; live scopes/revocation checks;
  in-memory sessions (restart invalidates).
- **Local admin:** Option A (OS-user-bound credential in SecretStore, loopback-only),
  Unix-domain-socket peer credentials, Windows named-pipe ACL, loopback-alone rejected;
  recommendation only (D-21 open).
- **Recovery:** D-22 host key loss/reset/certificate repair options; no central escrow; key
  mismatch fail-closed; explicit local-admin reset and re-pairing.
- **Known gaps/risks at S-2 time:** missing session/auth endpoints and pairing error codes;
  `spake2 0.4.0` unaudited/non-constant-time/duplicate dependencies; `aws-lc-rs` build and
  cargo-deny not validated; no test vectors or executed tests; no native platform evidence;
  D-06/D-21/D-22 open.

**State changes since S-2:** M1-03 later added shape-only pairing DTOs
(`crates/veyra-protocol/src/pairing.rs`) and the additive `pairing_failed` /
`pairing_unavailable` wire codes (`error.rs`); the contract already contains placeholder
rows for `/v1/auth/challenge` and `/v1/auth/token` with final shape pending D-06. M1-06
completed D-15 secret-storage adapters/fallback with conditions. D-22 was approved at policy
level (implementation pending M6/M7). The stale S-2 statements about missing endpoints/error
codes and D-22 "Open" are corrected in the S-2 errata banner; this report reflects the
current repository.

**S-2 hypothesis correction (important):** S-2's proposal to return `host_confirm` in the
claim response was initially suspected in the WP-R3B draft brief of permitting an offline
10^6-code attack. That suspicion was **wrong**; see §4 for the full retraction, test evidence
and independent reviewer confirmation. No production code existed then or now.

---

## 3. Protocol architecture

All items below are **S-2/WP-R3B proposed evidence for D-06**, not accepted decisions. They
preserve ADR-0010 as Proposed and do not implement endpoints.

### 3.1 Roles and identity

- **Host identity:** Ed25519 key generated on first run and stored in approved D-15 secret
  storage (not SQLite); `host_id = "host_" || hex_lower(SHA-256(LP("veyra:host-id:v1") ||
  LP(host_pub))[0..16])`; `key_fingerprint` = `spki_sha256`; TLS cert derived from the key
  with RFC 8410 Ed25519 SPKI.
- **Device identity:** Ed25519 key generated on the client at pairing; private key in client
  secret storage; host stores public key and derived `device_id = "dev_" ||
  hex_lower(SHA-256(LP("veyra:device-id:v1") || LP(device_pub))[0..16])`.
- **Key-purpose separation:** host identity, device identity, database encryption, and
  backup keys are distinct (D-22). Reject `device_pub == host_pub`; reject weak/small-order
  Ed25519 keys via `verify_strict`/`is_weak`; reject a device public key that matches any
  existing active **or revoked** device record (fresh device key required for re-pair;
  proposed policy pending owner confirmation).
- **SPKI:** `SPKI_DER = 302a300506032b6570032100 || host_pub` (44 bytes); `spki_sha256 =
  SHA-256(SPKI_DER)`; hash shown as 64 lowercase hex.

### 3.2 Pairing window and state machine

- `POST /v1/pairing/start` is **LocalAdmin only** (not loopback alone). It closes/zeroizes any
  existing window, generates a fresh `pairing_id = "pair_" + 32 lower hex`, 32-byte CSPRNG
  `pairing_secret`, uniform 6-digit `short_code` (rejection sampling, leading zeros retained,
  never persisted/logged), and a TTL default **300 s**, clamped **60–600 s**. One active window
  only. Host restart closes all windows; secrets are memory-only.
- States: `Open` -> `Claimed` (one pending claim, `claim_deadline = min(now + 60 s,
  expires_at)`) -> `Consumed`; `Open`/`Locked`/`Expired`/`Closed` terminal/recovery paths:
  - second claim while `Claimed`: generic `pairing_failed`, no new claim;
  - each evaluated claim (QR proof evaluation or code SPAKE2 session) consumes exactly one
    attempt; QR wrong proof and code claim each consume one; failed/timed-out confirm returns
    `Open` if attempts remain and does not double count;
  - fifth evaluated claim/failure reaches the cap; after five attempts state `Locked` and a
    sixth claim (even with the correct code/secret) is rejected; 4 failures + correct fifth
    claim can succeed;
  - malformed/syntax-invalid requests return `validation_failed` before window lookup and do
    not consume attempts (rate-limited; body caps apply);
  - expired/consumed/locked/closed/unknown window checks return generic `pairing_failed`
    (403) with no mode/attempt/remaining/window-state/secret fields; `pairing_unavailable`
    is reserved for host-level pairing disabled/unavailable (not a window-state oracle).
  - no active window -> generic `pairing_failed` (model C9); `pairing_unavailable` only when
    pairing subsystem is disabled/unavailable.
- Every `claim` generates a **fresh 32-byte host nonce** (production CSPRNG; harness derives
  deterministically from window/client nonce/time/previous for reproducibility) and a fresh
  per-claim host SPAKE2 ephemeral scalar. The `host_nonce` is bound into `T` and serves as
  the pending-claim identifier in `confirm`.
- Claim is atomic; confirm verifies the pending snapshot and atomically consumes the window,
  registers the device and writes `device_paired` audit. Confirmation of invalid proof/signature
  does not register a device. New start/admin cancel/host restart invalidates pending state.
- `POST /v1/pairing/claim` request: `v=1`, `mode` (`qr`/`code`), `pairing_id` (required for
  QR; optional for code, if supplied must match active window), 32-byte `client_nonce`,
  32-byte `device_public_key`, `device_name` (1..=64 non-control chars), `requested_scopes`,
  `client_proof` (QR only) or `spake2_msg` (code only, 33 bytes `'A'` + element).
- Claim response (host-first confirmation retained): `v`, `pairing_id`, `host_id`,
  `host_name`, `host_public_key`, `spki_sha256`, `host_nonce`, `protocol_version` (`"1.0"`),
  `granted_scopes = requested ∩ allowed` (canonical sorted), `host_signature`,
  `host_confirm`, and `spake2_msg` (`'B'` + element) in code mode only.
- **Client checklist before sending `confirm`:** validate formats/bounds/version/mode,
  `pairing_id`/`client_nonce`/`device_name`/scopes echo, QR payload equality in QR mode
  (`host_id`, `spki_sha256`, `host_name`, `pairing_id`), `host_id == derive_host_id(host_pub)`,
  `spki_sha256 == SHA-256(SPKI_DER(host_pub)) ==` TLS-observed SPKI/QR pin,
  `granted_scopes ⊆ requested_scopes`, host name/length/control rules, `host_signature` over
  recomputed `T`, and `host_confirm` over `T` with `pairing_secret` (QR) or `K` (code). Abort
  with no token/signature/pin persistence on any mismatch. (Code-mode client has no pin
  before claim; its observed SPKI is provisional and must equal the response SPKI and host
  key SPKI before any credential is accepted/stored; code-mode response loss requires a fresh
  window, not auto-pinning observed SPKI.)
- `POST /v1/pairing/confirm` request: `v`, `pairing_id`, **`host_nonce`** (additive binding to
  pending claim), 32-byte `client_confirm`, 64-byte `device_signature`. Host verifies
  `host_nonce` matches pending first (stale confirm rejected without aborting current claim),
  `client_confirm` constant-time, `device_signature` strict, duplicate/revoked device-key
  policy, then atomically consumes/registers. Response returns `device_id`, name, scopes,
  `paired_at`, `protocol_version`, and non-secret signed `credential`; **no bearer token** is
  issued by pairing. Client verifies credential signature, all fields, and derived
  `device_id` before persisting/using.
- QR pairing payload contains public host fields + `pairing_secret` (bearer secret for the
  short window); no reusable private credentials. Pairing secrets, short code, `K`, proofs,
  `host_confirm`/`client_confirm`, `device_signature` and `host_signature` are never persisted
  or logged.

### 3.3 Canonical transcript and encoding (proposed, byte-exact)

- `LP(x)` = 2-byte big-endian length of `x` || `x` bytes (`len <= 65535`); `LP(v)` for
  payload version `v: u8` is `LP([v])` (e.g., `v=1` is `00 01 01`); `LP(empty)` = `00 00`.
- `LPList(items)` = 2-byte big-endian count || `LP(item_utf8)` for each item, sorted ascending
  by ASCII byte order, **unique**; duplicate/unknown/malformed scopes rejected (do not
  silently dedupe); empty list = `00 00`. Scope grammar lowercase ASCII identifiers;
  requested/granted lists bounded.
- `S256(x)` = SHA-256; hashes are lowercase hex on the wire; fixed-size binary fields use
  unpadded base64url, decoded strictly (reject padding/whitespace/non-zero trailing bits;
  re-encode equality). `pairing_secret` decoding yields raw 32 bytes used as HMAC key, not
  the 43-character ASCII string. `paired_at` uses canonical RFC 3339 UTC millisecond string
  in real contracts (harness model uses integer seconds; flagged limitation).
- **SPAKE2 shared context (pre-claim-known fields only; excludes `pairing_id`):**
  ```
  shared_ctx = LP("veyra-pair-v1") || LP([1]) || LP("1.0") || LP(mode)
             || LP(spki_sha256_raw32) || LP(client_nonce32) || LP(device_pub32)
             || LP(device_name_utf8) || LPList(requested_scopes)
  idA = LP("veyra-pair-client-v1") || shared_ctx   // client / initiator A
  idB = LP("veyra-pair-host-v1")   || shared_ctx   // host / responder B
  ```
  `pairing_id` is intentionally **not** in `shared_ctx` (A2 B2): code-mode client does not
  know it until claim response; `T` binds it later. All other fields are available to a
  code-mode client (host address, TLS-observed SPKI, user-entered code, generated device key,
  device name and requested scopes).
- Password bytes: `b"veyra-pair-code-v1:" || short_code_ascii(6 bytes)`; `K` is the 32-byte
  SPAKE2 `finish` output. Client role A always; host role B always; messages 33 bytes with
  side tag `0x41`/`0x42`; role tags validated.
- **QR proof:** `T0 = S256(LP("veyra-pair-claim-v1") || LP([1]) || LP("1.0") || LP("qr") ||
  LP(pairing_id) || LP(host_id) || LP(spki_sha256_raw32) || LP(client_nonce32) ||
  LP(device_pub32) || LP(device_name_utf8) || LPList(requested_scopes))`;
  `client_proof = HMAC-SHA256(pairing_secret, LP("veyra-pair-claim-v1") || T0)`.
- **Full transcript `T` (both modes):**
  ```
  T = S256(LP("veyra-pair-transcript-v1") || LP([1]) || LP(protocol_version_ascii)
        || LP(pairing_id) || LP(mode) || LP(host_id_ascii) || LP(host_pub32)
        || LP(spki_sha256_raw32) || LP(host_name_utf8) || LP(client_nonce32)
        || LP(host_nonce32) || LP(device_pub32) || LP(device_name_utf8)
        || LPList(requested_scopes) || LPList(granted_scopes)
        || LP(spake2_msg_a_full33) || LP(spake2_msg_b_full33))
  ```
  In QR mode both SPAKE2 message fields are empty (encoded as `00 00` each). In code mode the
  full 33-byte role-tagged messages are included.
- **Base and confirmations:** `base = pairing_secret` (QR) or `K` (code);
  `client_confirm = HMAC-SHA256(base, LP("veyra-pair-confirm-client-v1") || T)`;
  `host_confirm = HMAC-SHA256(base, LP("veyra-pair-confirm-host-v1") || T)`;
  comparisons via constant-time equality.
- **Signatures:** `host_signature = Ed25519_sign(host_key, LP("veyra-pair-host-sig-v1") || T)`;
  `device_signature = Ed25519_sign(device_key, LP("veyra-pair-device-sig-v1") || T)`;
  verification with `verify_strict`; host-first: client verifies `host_confirm` and
  `host_signature` before sending `confirm`.
- **Credential signature (WP-R3B correction — binds all authoritative fields):**
  ```
  input = LP([1]) || LP("1.0") || LP(host_id_ascii) || LP(device_id_ascii)
        || LP(device_pub32) || LP(device_name_utf8) || LPList(granted_scopes)
        || LP(paired_at_rfc3339_ascii)
  credential.signature = Ed25519_sign(host_key, LP("veyra-device-credential-v1") || input)
  ```
  Credential is non-secret/non-authorizing; host DB remains authority.
- **Domain labels** are disjoint for host/device/credential/auth signatures, host/client
  confirmations, QR proof, host/device IDs, auth-v1 input and credential label. No custom
  cryptographic primitive is invented; established crates/constructions are used for
  SHA-256/HMAC, Ed25519, SPAKE2, AEAD (M1-06), TLS.

### 3.4 Device session authentication

- `POST /v1/auth/challenge` (unauthenticated bootstrap over TLS; no bearer):
  request `{v:1, device_id}`; response `{v:1, challenge_id:"chl_"+32hex, nonce:<b64u32>,
  expires_at, host_id, protocol_version:"1.0"}`. TTL 60 s, single-use, 32-byte CSPRNG nonce
  (harness deterministic seed), bounded per-device/global challenge table; unknown and
  revoked devices receive an indistinguishable nonce-shaped response; rate-limited.
- `POST /v1/auth/token`: request `{v:1, device_id, challenge_id, signature:<b64u64>}`;
  signed input `LP("veyra-auth-v1") || LP(host_id) || LP(device_id) || LP(challenge_id) ||
  LP(nonce32) || LP(protocol_version)` (direct Ed25519 sign; no extra signature label).
  Unknown/revoked/expired/replayed/wrong-signature all return generic 401 `unauthenticated`;
  challenge consumed atomically; no device enumeration.
- Token response: `{v:1, token:"vst_"+b64u32, token_type:"Bearer", expires_at,
  idle_timeout_seconds:600, scopes:[current device scopes], host_id, protocol_version}`.
  Server stores only `SHA-256(token)`; absolute TTL 30 min, idle 10 min refreshed on use;
  server-authoritative (recommend monotonic clocks for TTL/idle; wall clock display/audit
  only); live device revocation and scope checks on every request; revocation deletes/
  revokes sessions and pending challenges, revokes permission grants and closes live SSE;
  tokens never in URLs/query/env/logs; SSE revalidated periodically. mTLS/DPoP deferred;
  bearer-token theft residual until TTL/revocation.
- Pairing and routine auth are distinct: claim/confirm use window secret/SPAKE2 and issue
  only a credential; `/v1/auth/*` requires an already-paired device key; local admin is a
  separate channel and never a paired LAN device.

### 3.5 Recovery, revocation and contract boundaries

- **Startup identity matrix (D-22):** key present + row present + derived public/`HostId`/SPKI
  match -> ready; key present + row missing -> rebuild metadata row from key, devices absent
  -> all re-pair; key missing + row present -> **fail closed**, no silent keygen, no
  overwrite/no listener; key missing + row missing -> first-run generation; key present but
  row present with mismatched public/`HostId`/fingerprint -> **fail closed**, no overwrite
  (note `put_host_identity` is an upsert and must not be called in this path); corrupt/weak
  key -> loss path; cert missing/corrupt -> regenerate from same key, SPKI unchanged.
- **Explicit reset:** local-admin authenticated; new host key/HostId/SPKI; revoke all
  devices/sessions/grants/challenges/windows; close active SSE; rotate local-admin token;
  audit `host_identity_changed`/`device_revoked`; mandatory re-pair with fresh device keys.
  No central escrow, no undocumented backdoor, optional encrypted identity backup future;
  data-restoration vs host-identity-restoration distinct; data/host/device/backup keys
  separate (D-22). If host key or local-admin credential is missing/unavailable, the reset
  bootstrap must be an explicit OS-local authenticated procedure (owner-only local control/
  prompt) rather than an unauthenticated loopback/remote path (A2 H1; pending design/owner
  decision).
- **Client behavior:** pin/host_id mismatch -> hard fail, no TOFU/auto re-pin, no token or
  device signature sent; revoked device -> immediate rejection, explicit local-admin re-pair
  with fresh key; interrupted QR pairing commit response loss can be recovered only when the
  client has verified host pin (QR; deterministic device_id may permit normal re-auth) and
  local admin can revoke; code-mode response loss before host confirmation/credential
  verification requires a fresh window (no auto-pin of provisional SPKI).
- **Non-goals:** no production pairing/auth/TLS code, no schema freeze, no SQLCipher/D-07
  activation/closure, no M6/GUI/voice/Companions/distributed work.

---

## 4. QR and SPAKE2 analysis

### 4.1 QR path

- `pairing_secret` is 32 CSPRNG bytes (256-bit bearer secret for the 5-minute window),
  returned only to the local-admin caller in the QR payload, never logged/persisted/emitted
  in events/audit. QR payload carries only public host fields + `pairing_secret` +
  `pairing_id` (no long-term private credentials). The client pins the host SPKI from the QR
  and verifies TLS peer SPKI before sending `client_proof`. Host verifies `client_proof`
  constant-time before returning host values.
- QR mode is not offline-brute-forceable due to 256-bit secret; we did not attempt a
  10^6-style brute-force proof and record that limitation. The QR payload is trusted only as
  far as the user scans the real host's display: a malicious QR can point a client at an
  attacker-controlled host (SPKI/host_id in that QR); UI must display host name and
  SPKI fingerprint and local admin sees pairing. `host_name` is bound in `T` and must be
  validated 1..=80 non-control; addresses must be strictly `host:port` (no scheme/userinfo/
  path, port range, bracketed IPv6; current DTO validation only checks nonempty/contains `:`
  and must be tightened). Default host name should be neutral (no OS username).

### 4.2 SPAKE2 code path and the retracted offline-enumeration hypothesis

- Password is `b"veyra-pair-code-v1:" || short_code_ascii(6)`; client is A, host is B;
  messages are 33 bytes with 0x41/0x42 side tags; side tags/role mismatches are rejected by
  `spake2 0.4.0` `finish` and by our wrapper. `K` is 32 bytes; it binds `pw`, `idA`, `idB`,
  `X`, `Y` and the shared Ed25519 point.
- **Initial WP-R3B draft hypothesis (retracted):** returning `host_confirm` in the claim
  response supposedly allowed an active claimant to send arbitrary `X`, receive `Y` +
  `host_confirm`, and test all 10^6 code candidates offline. **This is false for
  `spake2 0.4.0`.** Host B computes `K_host = H(pw,idA,idB,X,Y,y*(X − M*p(w)))`; a claimant
  with scalar `x` and sent `X` can compute only `K'(w') = H(w',...,x*(Y − N*p(w')))`. For
  `X = xG + p(w0)M`, equality requires both `w0 = w` and `w' = w`; only the single candidate
  used to blind `X` can match, and only if it was already guessed. If `X` is unblinded or
  blinded with a wrong guess, no candidate matches.
- **Evidence:**
  - Harness A8: true code `000007`; wrong-guess `X` -> no candidate among 21 tested matches;
    true-guess `X` -> only `000007` matches. (`wrong_guess_offline_match=false (None);
    true_guess_match=true (Some("000007"))`).
  - Independent A1/A2 reviewers both built separate scratch replicas/harnesses and swept all
    1,000,000 codes: wrong guess `[]`; correct guess `[482913]`; unblinded `X` `[]`; A2 also
    cross-checked `msg_a`/`msg_b`/`K` against the real `spake2 0.4.0` crate. A1 recorded
    `cand 000000 false, cand 111111 false, cand 123456 true` for true code 123456.
  - Algebra and crate source: `spake2-0.4.0/src/lib.rs` `finish` (lines 394–438), blind
    construction `start_internal` (448–481), `ed25519.rs` hash transcript (132–173).
- **Consequences:** S-2's host-first confirmation ordering is **retained** (host `host_confirm`
  in claim; client verifies it before sending `client_confirm`/`device_signature`). This
  preserves client-side assurance: a rogue code-mode host cannot collect client confirmation
  or a device signature before proving knowledge of the code (A1 H-3/A2 B1). The earlier
  proposal to move `host_confirm` to the confirm response is **rejected**; no non-additive
  wire relocation is needed. The controlling online bound is **atomic per-claim attempt
  consumption** (≤5 evaluated claims per window, 6th rejected), not deferral. A single claim
  can test one online guess; the 20-bit code remains online-guessable only within the window
  and can be locked by an attacker (availability residual).
- **SPAKE2 crate limitations (real findings):**
  - `spake2 0.4.0` has no independent audit, is documented as probably non-constant-time/not
    timing-protected, has no state serialization, and does not zeroize its password buffers.
  - Its `bytes_to_element` only decompresses 32 bytes; it does not reject identity/torsion/
    low-order points. A3/A3b show 32×0xff and all-zero elements are accepted by the crate; our
    protocol wrapper unblinds with the password and rejects identity/torsion/prime-order
    violations (test A3/A3b), but this wrapper is harness-only; production needs a vetted
    adapter or equivalent validation and a crypto review.
  - **Dependency advisory:** `cargo deny check` fails `advisories` with
    **RUSTSEC-2026-0620** in `curve25519-dalek 4.1.3` (AVX-512 backend arithmetic bug;
    affected 1.1.0–5.0.0 inclusive), pulled by `spake2 0.4.0`'s `curve25519-dalek ^4`.
    `spake2 0.5.0-pre.0` resolves `curve25519-dalek 5.1.0` (outside the range) but is a
    prerelease and its RNG API requires `rand_core 0.10`/`Rng` adaptation; it is not approved
    for production. D-06 must resolve the PAKE dependency/advisory (and provider) before M6.
  - The crate's public deterministic constructors `start_a_with_rng`/`start_b_with_rng`
    exist (contrary to the initial draft's assumption), enabling reproducible test vectors;
    test RNGs are test-only, production must use CSPRNG fresh scalars/nonces.
- **Client rogue-host retry policy (A2 H4):** a malicious host can spend one online guess per
  SPAKE2 execution. Client must treat the code as one-shot, abort and destroy it after a
  failed host confirmation, never auto-retry/reuse a cached code; require user re-entry/
  re-scan for another attempt. Host attempt limit protects only the real host.
- **Short-code generation:** uniform rejection sampling over `000000..=999999`; leading zeros
  retained as six ASCII characters; CSPRNG; memory-only; no short-code hash/verifier stored.
  The existing schema's `pairing_session.short_code_hash` column is a trap (see §9/§14).

---

## 5. Transcript validation

- **Bindings validated:** all 15 `T` fields (payload version, protocol version, pairing id,
  mode, host id, host public key, SPKI hash, host name, client/host nonces, device public key,
  device name, requested/granted scopes, SPAKE2 A/B messages) are length-prefixed and hashed;
  mutating any one changes `T` and invalidates host/device signatures and client/host
  confirmations (B7: 15/15 mutations). Separately, SPAKE2 identity mutations (device name,
  version, client nonce, device pub, mode) change identities/keys; pairing_id is intentionally
  excluded from `shared_ctx` but changes `T`/signatures/confirmations (A5).
- **Client verification negatives:** 15 mutated claim/confirm response fields (host_confirm,
  host_name, host_pub, spki, host_id, host_nonce, protocol_version, host_signature, granted
  scopes; device_id, credential_signature, scopes, device_name, host_id, protocol_version)
  are all rejected (C11); wrong code causes client-side `host_confirm` rejection before
  confirm, and a forced wrong confirm is rejected by the host with no device (C4). QR field
  equality and granted-scope subset checks are specified in §3.2 and must be enforced in M6
  client tests.
- **Unknown-key-share/cross-protocol:** host/device public keys are bound in `T`/transcript;
  host identity is derived from host pub and SPKI; device pub is in shared context and `T`;
  all labels are disjoint; auth signed input includes host/device/challenge/nonce/protocol
  version; credential input binds v/protocol/name/scopes. Tests cover identity mismatch,
  small-order keys, wrong key, modified payload, domain substitution, auth vs pairing
  signature separation, credential wrong key and host/device ID label separation (B2/B5/B5b/
  B6). No custom crypto was introduced; no formal proof or constant-time proof is claimed.
- **Version/downgrade:** v1 fixes protocol `"1.0"`, modes `qr`/`code`, Ed25519, SPAKE2
  Ed25519Group and cipher constructions; unknown version/mode rejected; no algorithm
  negotiation in v1; modified version mutates `T`/identities and rejects (A5/B7/C11). Claim
  response exposes `protocol_version` additively; client verifies it. `v` is `LP([1])` byte
  encoding; scopes use exact bytewise sorted unique `LPList`.
- **Canonical/golden vector provenance:** fixed seeds and formulas are recorded in
  [the manifest](fixtures/WP_R3B_S2_HARNESS_MANIFEST.md). Rust harness and an independent
  Python script (`reference_check.py`) agree on 38 checks covering LP/LPList, IDs, SPKI
  hashes, HMACs, Ed25519 signatures, credential/auth inputs, auth token prefix/hash and RFC
  8032 TEST 1. SPAKE2 message/key vectors are crate outputs with fixed test RNG; independent
  A1/A2 replicas cross-checked the crate's message/K math. Captured values are regression
  fixtures, not an independent cryptographic proof; a future independent-language reference
  should freeze them before M6 implementation accepts D-06.

---

## 6. TLS and SPKI analysis

- **Recommendation:** rustls 0.23.49, TLS 1.3 only (`tls12` feature not compiled in
  production; protocol version list only TLS 1.3), ALPN `http/1.1`, no session tickets
  (`send_tls13_tickets=0`), no 0-RTT (`max_early_data_size=0`), no key logging, loopback
  default/explicit LAN opt-in, no plaintext listener. `aws-lc-rs` remains the S-2 preferred
  provider (non-deprecated, PQ hybrid); `ring` is the documented fallback (but
  `ring::default_provider()` is deprecated since rustls 0.23.48 and lacks PQ; a manual
  provider construction would be needed). Provider choice is **not finalized** by this
  report; D-06 must select and validate it.
- **Host certificate:** self-signed X.509 v3 Ed25519 cert generated from the stored host key
  (stable SPKI across re-issue; serial/dates may change); RFC 8410 SPKI DER prefix
  `302a300506032b6570032100` + 32-byte public key. Cert is a carrier for the key; trust is
  SPKI pinning/Ed25519 host signature, not a CA chain. Key usage is separated by distinct
  LP domain labels (TLS CertificateVerify vs pairing/credential/auth signatures).
- **Client verifier requirements (implemented test harness):** exactly one end-entity cert;
  reject nonempty intermediates; reject OCSP response; strict DER with no trailing bytes;
  Ed25519 algorithm + 32-byte key + exact RFC 8410 SPKI prefix/length; SHA-256 SPKI pin
  compared constant-time; verify TLS 1.3 `CertificateVerify` via provider algorithms; only
  `ED25519` supported verify scheme; `verify_tls12_signature` fails closed; ignore cert
  name/dates/self-signature only because pin + CertificateVerify prove possession; dummy
  `ServerName`; QR mode pins SPKI before sending client proof; code mode provisional
  acceptance is scoped only to pairing claim/confirm with strict cert/SPKI checks and must
  never be reused for normal API/auth traffic or persisted as a pin before host-confirm/
  credential verification.
- **Executed Linux loopback results (rustls 0.23.49, ring provider):** D0/D0b config and SPKI
  relation; D1 correct pin/TLS1.3/ALPN success; D2 unexpected pin rejected before app
  exchange; D3 cert/key substitution rejected; D4 host identity change rejected fail-closed;
  D5 untrusted self-signed cert rejected by webpki client; D6 regenerated same-key cert
  accepted (SPKI unchanged); D7 non-Ed25519 (P-256) SPKI rejected; D8 TLS 1.2-only client
  rejected; D9 ALPN mismatch rejected; D10 plaintext HTTP to TLS port produced no HTTP
  response (server rejected invalid record; client read 7 bytes); D11 cert regeneration from
  same key preserves SPKI. Actual strings are in the fixtures/report §9.
- **Limitations/provider gap:** `cmake` is absent in this environment, so `aws-lc-rs` was not
  built/tested; all actual TLS evidence is Linux loopback with `ring`. The harness enabled
  rustls `tls12` feature solely to construct the TLS1.2 negative client; production must
  compile it out and verify `axum-server tls-rustls-no-provider`/feature graph. No native
  Windows/macOS/mobile TLS tests, no real LAN/MITM/proxy tests, no OS trust-store test, no
  certificate validity/name policy tests beyond pin behavior, no TLS exporter/channel binding
  (axum-server `TlsInfo` does not expose exporter; SPKI/transcript binding used instead), no
  independent TLS audit. `aws-lc-sys` build/PQ/license gates remain before D-06 acceptance.
- **Host identity/rotation:** cert derived from stored key; repair = regenerate cert same
  key/SPKI; rotation = explicit local-admin identity reset (new key/HostId/SPKI, revoke
  devices, mandatory re-pair; D-22). Client stores pin/host_id; mismatch hard-fails; never
  TOFU/auto-repin. Startup verifies key-derived identity against `host_identity` row;
  mismatch/rollback fails closed (see §3.5/F5).

---

## 7. Authentication API contract assessment

**Current contract state:** `INTERFACE_CONTRACTS.md` §5.1 already lists session-bootstrap
endpoint placeholders `/v1/auth/challenge` and `/v1/auth/token` with final shape pending
D-06; §5.4 defines 43 error codes including `pairing_failed`, `pairing_unavailable` (both
403 in current `veyra-protocol`), `unauthenticated` (401), `local_admin_required` (403),
`origin_device_mismatch` (403), `validation_failed` (422), `rate_limited` (429). S-2's
"missing endpoints/error codes" statements are stale and corrected in the S-2 errata. No
endpoints were implemented in WP-R3B.

**Proposed contract (pending D-06; documented in INTERFACE_CONTRACTS §5.5.2):**

- `/v1/auth/challenge` and `/v1/auth/token` shapes exactly as §3.4; TLS-only; no bearer/device
  auth required on challenge/token (device-key proof is the authentication); distinct from
  pairing claim/confirm (pairing window creds vs paired device key). Challenge response is
  nonce-shaped/indistinguishable for unknown and revoked devices; token failures are generic
  401 `unauthenticated`, no enumeration/details; malformed input 422 `validation_failed`;
  rate limits 429 `rate_limited`; no client timestamp (server-authoritative), so client
  clock skew does not affect validation; challenge TTL 60 s; token absolute 30 min/idle
  10 min; live scopes; revocation immediate; SSE revalidated/closed; logout/revocation
  semantics specified for M6 (optional logout endpoint; tokens only in Authorization header,
  never URLs/logs; `Cache-Control: no-store` on token response recommended).
- **Idempotency/retry:** pairing claim/confirm and challenge/token are single-use
  non-idempotent state transitions; duplicate/retried requests return generic failure/401
  after consumption (no silent replay); a client must request a fresh challenge or a new
  pairing window. Malformed requests do not consume pairing attempts; token endpoint consumes
  challenge atomically on attempt (model behavior; document trade-off vs preserving challenge
  on transient server error; retry requires new challenge).
- **Rate limiting/body caps:** pairing claim/confirm per source/window/global; auth
  challenge/token per device/source/global; bounded challenge/session tables; body/header
  limits; challenge caps per-device 8/global 256 (model values; production numbers to
  tune); rate limits must not become state/secret oracles; loopback rate limits must not let
  one local user lock out admin (soft limits/backoff).
- **Pairing error semantics:** `pairing_failed` 403 generic for unknown/expired/locked/
  consumed/wrong proof/wrong code/duplicate/replay/second-claim; no details/mode/attempt/
  remaining info; `pairing_unavailable` 403 only for host-level disabled/unavailable pairing
  (current wire mapping), not window-state; malformed syntax -> `validation_failed` 422 before
  window lookup. Contract must freeze exact status/body/header equality and `retryable=false`.
- **Token lifecycle:** 32-byte opaque `vst_` token; store SHA-256 only; no bearer issued by
  pairing; scopes returned are current device scopes (not placeholder `[]`); absolute/idle
  TTLs; idle refresh rule explicit; live scope changes affect existing tokens; device
  revocation invalidates tokens/challenges/grants/SSE; host restart invalidates in-memory
  sessions/challenges; persistence model to be decided under D-07/M6 (if persisted, token
  hash column missing in schema v1 and restart invalidation must be preserved).
- **Local-admin separation:** local-admin authentication is a separate OS-local channel; never
  accepted from LAN; device tokens with `host.admin` never satisfy local-admin-only routes;
  origin-device binding allows LocalAdmin or origin device, returns `origin_device_mismatch`
  otherwise; sensitive settings/delete-all/local-import rules must be reconciled with the
  existing contract (`host.admin` or LocalAdmin for sensitive settings; `host.admin` +
  local-admin auth for delete-all; local path LocalAdmin or configured import dir) without
  weakening them.
- **Not implemented:** no auth endpoints, middleware, HTTP status/body integration, rate
  limiter, or SSE revalidation code exists; M6-01/M6-04 must implement and test. Contract
  changes are proposed in docs marked pending D-06; production DTO alignment
  (`PairingClaimResponse` required `host_confirm` remains; add `protocol_version`; confirm
  request add `host_nonce`; strict canonical validation; credential signature fields) is
  deferred to D-06/M6 and is not silently changed in code.

---

## 8. Local administrator authentication alternatives

**Current decision:** D-21 remains **OPEN**; no mechanism is selected. Loopback alone is not
authentication (T-59): any local user/process can connect to `127.0.0.1`/`::1`; a local
process can also bind the loopback port when the host is down. The model tests in E6/E7 are
provisional policy-contract tests, not D-21 validation or OS-user binding.

| Option | Description | Advantages | Consequences / risks | Status |
|---|---|---|---|---|
| **A. OS-user-bound token in SecretStore + loopback** | Random 32-byte `vla_` token per host, stored in OS SecretStore/D-15 fallback, accepted only from loopback peer IP, constant-time compare, audit/rate limit; CLI/GUI sends `Authorization` over loopback TLS. | Cross-platform; reuses TLS/HTTP stack; blocks other local users/LAN; no second listener. | Same-OS-user malware can read token (T-40 residual); D-15 fallback/passphrase/UX and Linux keyring headless/WSL issues; token delivery/rotation/recovery; **must verify/pin host SPKI/`host_id` before sending `vla_`** or loopback port-squatting steals token (A2 B3); token never argv/env/logs/WebView/SQLite/backups; rotate on reset/compromise; bind to host_id; service/OS-user context (D-12). | Open |
| **B. Unix-domain socket + peer credentials** | Owner-only runtime dir/socket (`0700`/`0600`), check `SO_PEERCRED`/`LOCAL_PEERCRED` uid (and pid/gid), no symlink/abstract socket, reject proxies. | Kernel-authenticated local identity; no bearer secret; strong on Linux/macOS; blocks other local users. | Unix-only; second listener/proxy or route duplication; path/symlink/socket-squatting protection; client must verify server identity/path; same-uid malware residual; server-account semantics. | Open |
| **C. Windows named pipe ACL** | Dedicated pipe/DACL restricted to owner SID + SYSTEM/Administrators; `PIPE_REJECT_REMOTE_CLIENTS`; `FILE_FLAG_FIRST_PIPE_INSTANCE`; verify client/server token/SID; impersonation error handling. | Windows-native local identity without bearer; blocks other local users. | Windows-only; ACL/security-descriptor complexity; second listener; same-user malware residual; server/client pipe-squatting risks. | Open |
| **D. Loopback alone** | Treat 127.0.0.1/::1 as trusted. | Simple. | **Rejected** — any local process/user can open pairing, call delete-all/security settings; T-59. | Rejected |
| **E. Console per-run token** | Print token at startup/use console. | No SecretStore dependency. | Token in terminal/history/argv/screen capture; not OS-user-bound; fragile for services/GUI. | Rejected |
| **F. OS-native presence/re-authentication** | Optional Windows Hello/macOS LocalAuthentication/polkit-style prompt or passphrase for high-risk operations (delete-all, host reset, key rotation). | Stronger user-presence assurance; can complement A/B/C; supports reauthentication. | Platform-specific UX; not a complete local-admin identity mechanism alone; not Phase 1 baseline without decision. | Evaluate/enhancement |

**Recommendation for owner review (not a decision):** prefer an **OS-local-admin channel**
that either (i) uses Option A with mandatory client-side host SPKI/`host_id` pinning,
per-host random 32-byte token in SecretStore (no SQLite/export), rotation/recovery, or
(ii) uses OS peer-credential IPC (B on Unix, C on Windows) behind `PlatformServices`, with A
as a closed-fallback only if explicitly chosen. Consider F/reauth for destructive operations.
Authorization boundaries: LocalAdmin context is separate from `Device{device_id,scopes}`;
paired LAN devices never local-admin; delete-all must require local-admin auth and
host.admin as contract states; sensitive settings follow the contract; local import path
allowlist as contract; pairing start/admin reset/HF token local-admin; origin-bound
cancel/permission allows LocalAdmin. Failed auth is audited without secrets, rate-limited
without creating a loopback lockout DoS; recovery requires explicit OS-local access and must
not create a hidden loopback/remote backdoor. Same-OS-user malware remains an accepted
residual; the token/host key cannot be protected from the OS user, but D-15 fail-closed
requirements remain unchanged.

---

## 9. Executable test-vector results

### 9.1 Environment, harness and provenance

- **Harness:** isolated Rust project `target/wp-r3b-s2-harness` (gitignored, own
  `[workspace]`, not a workspace member; production crates/Cargo.lock/schema unchanged).
  Exact manifest: [WP_R3B_S2_HARNESS_MANIFEST.md](fixtures/WP_R3B_S2_HARNESS_MANIFEST.md).
- **Environment:** Linux x86_64; Rust 1.95.0 (`59807616e 2026-04-14`), Cargo 1.95.0;
  crates: spake2 0.4.0, ed25519-dalek 3.0.0, rustls 0.23.49 (ring provider), rcgen 0.14.12,
  x509-parser 0.18.1, sha2 0.11.3, hmac 0.13.0, curve25519-dalek 4.1.3, base64 0.23.1,
  subtle 2.6.1, rand_core 0.6.4, getrandom 0.4.4, zeroize 1.9.2, time 0.3.55.
- **Results:** 55/55 harness tests passed (all security expectations evaluated as
  pass/fail; `A3/A3b` record crate acceptance of degenerate points as a limitation addressed
  by the wrapper); independent Python reference `38/38` checks passed; RFC 8032 TEST 1
  matched in both Rust and Python. Full results are in
  [WP_R3B_S2_TEST_RESULTS.json](fixtures/WP_R3B_S2_TEST_RESULTS.json); reference summary in
  [WP_R3B_S2_REFERENCE_CHECK.json](fixtures/WP_R3B_S2_REFERENCE_CHECK.json).
- **cargo-deny:** on the isolated harness with workspace `deny.toml`:
  `advisories FAILED, bans ok, licenses ok, sources ok`. Failure:
  **RUSTSEC-2026-0620** in `curve25519-dalek 4.1.3` via `spake2 0.4.0` (AVX-512 backend
  arithmetic bug; affected range 1.1.0–5.0.0 inclusive). `spake2 0.5.0-pre.0` resolves
  `curve25519-dalek 5.1.0` in a scratch copy but is a prerelease and needs `rand_core 0.10`/
  `Rng` adapter. No production dependency was added; D-06 dependency resolution is a
  condition.
- **Reviewer external evidence:** A1 and A2 independently built scratch-only SPAKE2
  replicas and executed 1,000,000-candidate sweeps (A1 also recorded message/K agreement);
  A3 reviewed the pre-harness design brief and returned test-matrix gaps; see §13.

### 9.2 Fixed vectors (selected values; full set in fixture)

| Item | Value |
|---|---|
| host seed (hex) | `e9ec918d07894105b23f5bbed4753bf80e5cac6e29d710ae89b2160d98668ffb` |
| host public key (hex) | `3872a4ecacf2e2ffbc86d5d38a1fcc32847e5119c30008a5f59dc23a3ece1669` |
| `host_id` | `host_3a8745f92b1796b8a78b8695d5ed1be0` |
| device seed (hex) | `2af6b597a631c2f93295c146999323be72e0fe6849f624d20b8341628eb25db7` |
| device public key (hex) | `dec5bc04c1ff7606309082110ed3882e7197623b9b5980244fde1a579a9ae930` |
| `device_id` | `dev_d2aa169bb1b9deb1ff94c49a1c05f71d` |
| SPKI DER (hex) | `302a300506032b65700321003872a4ecacf2e2ffbc86d5d38a1fcc32847e5119c30008a5f59dc23a3ece1669` |
| `spki_sha256` | `7827c21bbfeac9fb1b6fab69db2989062496ca6a3eb896ae46d6d3934349db7f` |
| `pairing_id` | `pair_9dec2ef7253431a9e77dfafa98d92b39` |
| `pairing_secret` (hex) | `114d91e253466e4d292dacf4d3c953e674029743b033a922ce24d61853ca6ca4` |
| `client_nonce` / `host_nonce` (hex) | `24fcfc845c36397efbeb60f6f6520760913e1fdd3d158fe290ceeda252a86cec` / `caf0fe21754ae1011a3517042cb3c1930fe23bb7923661b35599003e904d41c7` |
| QR `T0` / `T` (hex) | `fc5de2b8b6388487c05a1c83a7e80b3069e02e8d60157067c5786e9a0584c988` / `01f9e80e20b47d89cd5bf9aef75e8e6dfee16f91b4c4520793cb116f67661b08` |
| QR `client_proof` / `host_confirm` / `client_confirm` | `829ffba0...b6f` / `8b528134...cdd` / `cbd7126b...5eb` (full hex in fixture) |
| QR host/device/credential signatures | full hex in fixture; verified independently |
| Code password (hex) | `76657972612d706169722d636f64652d76313a343832393133` (`veyra-pair-code-v1:482913`) |
| Code SPAKE2 A/B (hex) | `41ac7cf0c1d3e02c58541c84280320e415d6a0a7992ae7bb186172ed42c73cb86a` / `42c66f57b53b7608cdd12c8eb7599f17d7c3dd2da1b6699c3f89be020cda4660bd` |
| Code `K` (hex) | `601f91ecb2e5133d65226270e37855a1d596e4cc6284e0063fb42984538594c0` |
| Code `T` / confirms / signatures | full hex in fixture; independently cross-checked |
| Auth challenge ID / nonce | `chl_341afd5b2e747d8be59efdc3157959df` / `fb85edd9dd8e418baa10fb7373acfa296a13e45618d9a67daaff7875a3856e55` |
| Auth signing input / signature | full hex in fixture (`LP("veyra-auth-v1") || LP(host_id) || LP(device_id) || LP(challenge_id) || LP(nonce) || LP("1.0")`, direct Ed25519) |
| Example session token / SHA-256 | `vst_` + base64url(32B fixed seed) / `096...` (full in fixture) |

All bytes above were computed by executed code; expected security outcomes are properties
(reject/accept/equal/unequal), not invented byte strings. The canonical/ID/HMAC/signature
vectors were recomputed independently in Python; SPAKE2 vectors are deterministic crate
outputs cross-checked by independent reviewer replica math. Captured fixtures are regression
locks, not an independent cryptographic proof.

### 9.3 Executed test table (55 tests)

Columns: identifier, group, security property, setup, expected, actual (abbreviated; full text
in fixture), pass/fail, remaining limitation. All tests are on Linux x86_64 unless noted.

| ID | Grp | Security property | Setup | Expected | Actual (abbreviated) | P/F | Remaining limitation |
|---|---|---|---|---|---|---|---|
| A1 | A | SPAKE2 valid initiator/responder agreement with deterministic RNG seeds | fixed password veyra-pair-code-v1:482913 and fixed identities; deterministic RNG seeds | 32-byte equal keys; messages 33 bytes with A/B role tags; repeated run identical | key_hex=601f91ecb2e5133d65226270e37855a1d596e4cc6284e0063fb42984538594c0; msg_a_len=33; msg_b_len=33; tags_ok=true; deterministic=true | PASS | Linux x86_64 harness; spake2 0.4.0 unaudited/non-constant-time; deterministic RNG is test-only |
| A2 | A | SPAKE2 wrong shared secret derives different keys | client code 000000, host code 482913, same identities | different keys; host confirmation fails for client candidate | keys_differ=true; host_confirm_matches_client_candidate=false | PASS | One execution; online attempt accounting is tested in pairing model |
| A3 | A | SPAKE2 malformed length, role tag and degenerate point encodings | wrong length, tag 0x43, 32x0xff compressed point; host state and protocol wrapper | wrong length and wrong role rejected by crate and wrapper; degenerate compressed points rejected by protocol wrapper (crate acceptance recorded as a … | wrong_length: crate=reject wrapper=reject; bad_role_0x43: crate=reject wrapper=reject; malformed_point_ff: crate=ACCEPT wrapper=reject | PASS | spake2 0.4.0 accepts any decompressible compressed point (including all-zero/identity/torsion and 32x0xff); wrapper validation is required |
| A3b | A | SPAKE2 crate accepts potentially degenerate points without subgroup check | all-zero compressed element and identity-like [1,0..] message with tag A | protocol wrapper rejects low-order/identity/torsion elements even if crate accepts | crate_all_zero=ACCEPT (limitation); wrapper_all_zero=reject: SPAKE2 element is identity or has a torsion component; wrapper_identity=reject: SPAKE2 element is identity or has a torsion component | PASS | Wrapper validation is harness-only; production needs a vetted PAKE adapter or equivalent validation |
| A4 | A | SPAKE2 role separation and reflection resistance | client A and host B states, reflected self-messages, wrong tag, wrong-role message | all reflected/wrong-role messages rejected | client_reflect_a_rejected=true; host_reflect_b_rejected=true; tag_mismatch_rejected=true; b_message_to_host_rejected=true | PASS | spake2 crate enforces side identifiers in finish; wrapper additionally checks tag/length |
| A5 | A | SPAKE2 identity/transcript binding; pairing_id intentionally bound only in T, not shared_ctx | mutate device_name/version/client_nonce/device_pub/pairing_id/mode; verify identities/T/signatures/confirmations | pre-claim-known fields change identities; pairing_id changes T/signature/confirmation but not SPAKE2 identity; all mutations reject | mutations=6/6; pairing_id_excluded_from_shared_ctx=true; device_name:ids=true,T=true,sig_reject=true,confirm_reject=true; version:ids=true,T=true,sig_reject=true,confirm_reject=true; client_nonce:ids=true,T=tr… | PASS | Code-mode client cannot know pairing_id pre-claim; T/signatures/confirmations bind it; no pairing_id requirement in shared_ctx |
| A8 | A | S-2 early host_confirm ordering: tested for offline 6-digit enumeration | true code 000007; hostile claimant sends SPAKE2 A message for a single guess; checks 21 candidate derivations against early host_confirm | SPAKE2 binds the sender's blinded guess: wrong guess finds no match; only chosen true guess matches (one guess per claim, not offline enumeration) | wrong_guess_offline_match=false (None); true_guess_match=true (Some("000007")) | PASS | Tested 21 of 1,000,000 candidates for the wrong-guess scan; algebra shows candidate scan does not map to host key for arbitrary guesses; not an exhau… |
| A9 | A | Deterministic test RNG reproducibility and sensitivity | fixed seed, same/different seed, 64 bytes | same seed identical; different seed differs | same_seed_equal=true; different_seed_differs=true | PASS | Test-only SplitMix/SHA-256 counter RNG; not used for production key generation |
| B0 | B | RFC 8032 Ed25519 known-answer vector (TEST 1, empty message) | seed 9d61...7f60; verify public key, raw signature and verify_strict | public key and signature match RFC 8032 TEST 1; verify_strict accepts | pub_matches=true; raw_sig_matches=true; raw_verify_strict_ok=true; labeled_verify_ok=true; seed_hex=9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60; raw_sig_hex=e5564300c360ac729086e2cc806e828… | PASS | Standard RFC 8032 vector; independent of harness transcript encoder |
| B1 | B | Ed25519 valid host/device signatures over T | fixed seeds, host-sig/device-sig domain labels, verify_strict | both signatures verify; deterministic; distinct by key/domain | host_sig_ok=true; device_sig_ok=true; deterministic=true; domain_signatures_distinct=true; t_hex=01f9e80e20b47d89cd5bf9aef75e8e6dfee16f91b4c4520793cb116f67661b08; host_sig_hex=8ddb54f127f6439f8d2e1930fd57815f3… | PASS | Deterministic RFC 8032 signatures; no private key zeroization measurement in harness |
| B2 | B | Ed25519 invalid signatures, wrong key, modified payload and domain mismatch rejected | tampered signature byte, modified host_name, device key against host signature, cross-label verification | all four verifications fail | invalid_sig_rejected=true; modified_payload_rejected=true; wrong_key_rejected=true; cross_domain_rejected=true | PASS | verify_strict used; weak keys separately tested |
| B5 | B | Ed25519 weak-key rejection, ID derivation, SPKI encoding and key-purpose separation | identity point [1,0..], wrong host key, RFC 8410 SPKI prefix | weak keys rejected; IDs derive from public keys; SPKI 44 bytes; device key must differ from host key | weak_identity_rejected=true; weak_verify_rejected=true; ids_derived_ok=true; host_id_mismatch_detects=true; device_key_equals_host=false; spki_ok=true | PASS | Weak-key check uses ed25519-dalek is_weak/verify_strict; identity point encoding is one representative |
| B5b | B | Small-order Ed25519 public keys and host/device ID label separation | identity/order-2/order-4/order-8 compressed points; same public bytes for host vs device ID derivation | all weak keys rejected by parsing/verify_strict; host and device ID derivations are domain-separated | rejected=4/4; label_separated=true; identity:parse_reject=true,verify_reject=true; order4_y0:parse_reject=true,verify_reject=true; order8_c7176a70:parse_reject=true,verify_reject=true; order8_26e8958f:parse_re… | PASS | Representative small-order encodings; ed25519-dalek is_weak/verify_strict used |
| B6 | B | Credential and authentication signatures are domain-separated from pairing signatures | credential signature, client/host confirmation labels, auth challenge signature | correct domain verifies; wrong key/label rejected; host/client confirm labels distinct | credential_ok=true; credential_wrong_key_rejected=true; client_host_confirm_distinct=true; auth_sig_ok=true; auth_sig_wrong_domain_rejected=true | PASS | String field canonicalization is tested separately; no JSON canonicalization needed for binary transcript |
| B7 | B | Every transcript field is bound: mutating any field changes T and invalidates signatures/confirmations | 15 field mutations: version/pairing/mode/host_id/host_pub/spki/host_name/nonces/device_pub/device_name/scopes/spake2 messages | all 15 mutations change T and fail host/device signatures and client/host confirmation checks | mutations_checked=15; failures=[]; base_t_hex=01f9e80e20b47d89cd5bf9aef75e8e6dfee16f91b4c4520793cb116f67661b08 | PASS | Tests hash/signature verification against mutated contexts; does not prove absence of all possible canonical collisions |
| B8 | B | Canonical encoding validation (LP, sorted scopes, strict base64url/hex) | 32-byte secret, padded/noncanonical base64url, uppercase hex, unsorted/duplicate/invalid scopes | canonical inputs accept; noncanonical/invalid inputs reject | b64_roundtrip=true; padding_rejected=true; noncanonical_trailing_rejected=true; uppercase_hex_rejected=true; short_hex_rejected=true; scope_list_canonical=true; duplicate_scope_rejected=true; invalid_scope_rej… | PASS | Strict canonicality is a protocol-level requirement; current veyra-protocol::pairing validation is charset/length-only and must be tightened before M6 |
| C1 | C | QR pairing end-to-end: start → claim → confirm → credential | local-admin start; fixed host/device Ed25519 keys; QR 256-bit secret; single window | QR payload valid; host_confirm verifies before client confirm; device registered with scopes; no bearer token issued | qr_payload_ok=true; claim_confirm_ok=true; device_id=dev_d2aa169bb1b9deb1ff94c49a1c05f71d; scopes=["chat", "models.read"]; audit=true; pairing_issued_no_session=true; host_confirm_in_claim=true; host_confirm_v… | PASS | Protocol state model only; no HTTP/TLS endpoint implementation; paired_at is integer in harness |
| C2 | C | Code pairing end-to-end with SPAKE2 and host-first confirmation (client lacks pairing_id pre-claim) | host opens window; client (knowing only address/code, not pairing_id) sends A message; host returns B + host signature + host_confirm; clie… | host_confirm verifies in claim before client sends confirm; credential issued after client proof; pre-claim shared context excludes pairing_id | pairing_id_unknown_preclaim=true; code_claim_confirm_ok=true; key_hex=a4670ab1696f2f993529efd2a47298b9686c4fbb7858e0bef870657e00642a8c; msg_a_len=33; msg_b_len=33; host_confirm_in_claim=true; host_confirm_veri… | PASS | Linux x86_64 harness; deterministic RNGs test-only; spake2 crate limitations noted |
| C3 | C | Wrong QR proof consumes attempts and locks window at five attempts | five wrong QR proofs then correct proof | all wrong proofs rejected; state Locked; sixth correct claim rejected | first_rejected=true; attempts=5; state_after_5=Some(Locked); sixth_correct_after_lock_rejected=true | PASS | Attempt cap tested in model; per-IP rate limiting not modeled |
| C4 | C | Wrong 6-digit code: client rejects host_confirm before confirm; host rejects forced wrong confirm | client uses wrong code in SPAKE2; host uses window short code; client verifies host_confirm with wrong K; then sends forced confirm for hos… | host signature verifies but client-side host_confirm check fails (client aborts); forced confirm rejected; no device; attempt consumed | host_signature_ok=true; client_rejects_host_confirm_for_wrong_code=true; wrong_code_confirm_rejected=true; devices=0; state_after=Some(Open); host_confirm_in_claim=true | PASS | Attempt accounting model; host-first ordering prevents client device_signature being sent when host_confirm fails |
| C5 | C | Pairing window TTL clamp and expiry rejection | start ttl=900 clamped to 600; advance host clock beyond expires_at; QR claim | expiry enforced; state Expired; claim rejected | ttl_clamped_to_600=true; claim_after_expiry_rejected=true; state=Some(Expired) | PASS | Fake host clock; no wall-clock skew measurement |
| C6 | C | Single-use pairing: replay of claim/confirm after consumption rejected | complete QR pairing, then repeat confirm and claim | first succeeds; second confirm and claim rejected; state Consumed | first_confirm_ok=true; duplicate_confirm_rejected=true; replay_claim_rejected=true; state=Some(Consumed) | PASS | State model; no HTTP replay cache beyond pairing_id state |
| C7 | C | One in-flight claim and bounded claim deadline prevent stalled-window abuse | claim then second claim; advance clock beyond 60s claim deadline; confirm then reclaim | second concurrent claim rejected; timed-out confirm rejected; state reopens if attempts remain | second_claim_while_claimed_rejected=true; confirm_after_claim_timeout_rejected=true; state_after_timeout=Some(Open); reclaim_after_timeout=true | PASS | State model; claim deadline is min(now+60, window expires_at) |
| C8 | C | Concurrent pairing claims: atomic single winner | four threads race the same QR claim against a mutex-guarded host state | exactly one claim succeeds | concurrent_claims=4; barrier_synchronized=true; successes=1 | PASS | Atomicity is provided by the harness mutex; production must enforce equivalent storage/state atomicity |
| C9 | C | Scope intersection, no default admin escalation, duplicate device rejection and pairing error taxonomy | allowed=[chat], request=[chat,host.admin]; duplicate active device; invalid scope; pairing disabled; no window | granted=[chat]; host.admin absent; duplicate rejected; invalid scope rejected; PairingUnavailable only for disabled subsystem; no window → PairingFai… | granted=["chat"]; host_admin_not_granted=true; duplicate_active_device_rejected=Ok(true); invalid_scope_rejected=true; pairing_disabled_error=Some("pairing_unavailable"); no_window_claim=Some("pairing_failed")… | PASS | Scope set and error mapping are proposed pending D-06; no HTTP status code emitted in model |
| C10 | C | TTL boundaries, new-start invalidation, generic pairing failure and malformed-vs-attempt accounting | start ttl 0/59/601; old pairing_id; malformed v=2; wrong QR proof | TTL clamps 60/60/600; new start invalidates old window; malformed → validation_failed without attempt; wrong proof → pairing_failed with +1 attempt | ttl0=60; ttl59=60; ttl601=600; old_start_invalidated=true; malformed_validation=true; malformed_no_attempt=true ; wrong_proof_generic=true; attempts_before=0; after_malformed=0; after_wrong=1 | PASS | State-model enum equality; no HTTP status/body/header equality tested here |
| C11 | C | Client verification rejects mutated host/claim/confirm fields (host-first confirmation) | mutate host_confirm/host_name/host_pub/spki/host_id/host_nonce/protocol_version/host_signature/granted_scopes in claim; device_id/credentia… | all 15 mutated responses rejected; combined with earlier tests this covers client checklist hard-fail | claim_and_confirm_mutations_rejected=15/15; failures=[]; claim_req_id=pair_cb699230db1d9dd0a32d12bf81a44861; device_confirm_id=dev_d2aa169bb1b9deb1ff94c49a1c05f71d | PASS | Client-verification logic is modeled in harness; no TOFU/auto-repin UI or persisted client pin exists |
| C12 | C | Short code and pairing secret remain memory-only; audit/log canary | fresh pairing window; inspect audit events; note schema inspection separately | short code/pairing secret/tokens absent from audit; secrets held in in-memory window | short_code_absent_from_audit=true; pairing_secret_absent_from_audit=true; no_tokens_in_audit=true; code_and_secret_present_only_in_memory_window=true; audit_events=1 | PASS | Model only; existing schema v1 still has pairing_session.short_code_hash column (currently unused) and must not be populated/removed before freeze; n… |
| C13 | C | Stale confirm cannot abort a newer pending claim; confirm binds host_nonce | claim1 expires; claim2 starts with fresh host_nonce; stale confirm1 sent during claim2; then valid confirm2 | stale confirm1 rejected without state change; claim2 remains Claimed; valid confirm2 succeeds; host_nonce fresh across claims | expired_confirm_rejected=true; state_after_timeout=Some(Open); fresh_host_nonce_per_claim=true; confirm_binds_host_nonce=true; stale_confirm_rejected=true; state_after_stale=Some(Claimed); pending_claim_preser… | PASS | State model only; confirms binding is additive host_nonce field proposal; production atomicity/DB transaction required |
| D0 | D | host certificate SPKI equals RFC 8410 Ed25519 SPKI prefix + host public key | fixed host seed, rcgen 0.14.12 cert, x509-parser 0.18.1 | cert SPKI matches 44-byte Ed25519 SPKI and SHA-256 pin | match=true; pin=7827c21bbfeac9fb1b6fab69db2989062496ca6a3eb896ae46d6d3934349db7f; server_tickets=0; early_data=0; alpn=[[104, 116, 116, 112, 47, 49, 46, 49]] | PASS | Linux x86_64 harness; ring provider; no native Windows/macOS/aws-lc-rs verification |
| D0b | D | server TLS config restricts TLS1.3, ALPN http/1.1, tickets and early data | rustls ServerConfig builder_with_provider ring, with_protocol_versions TLS13 only | tickets=0, early_data=0, ALPN=[http/1.1] | tickets=0, early_data=0, alpn=[[104, 116, 116, 112, 47, 49, 46, 49]], provider_suite_count=9 | PASS | Configuration assertion only; TLS1.2 feature not compiled out in this harness because a TLS1.2 client test is included |
| D1 | D | TLS 1.3 handshake with correct pinned SPKI and matching ALPN | loopback 127.0.0.1 ephemeral port; rcgen Ed25519 host cert; custom ServerCertVerifier | handshake succeeds and ALPN is http/1.1 | success; negotiated ALPN=Some([104, 116, 116, 112, 47, 49, 46, 49]) | PASS | Linux loopback only; app-layer ping/pong; no production HTTP server |
| D2 | D | unexpected server SPKI pin is rejected before application data is accepted | same host cert, client pin flipped in byte 0 | client certificate verification error; no successful application exchange | rejected: client write: unexpected error: server SPKI pin mismatch; server error: server read: received fatal alert: HandshakeFailure | PASS | Linux loopback; error text from rustls/ring; custom verifier returns generic pin mismatch |
| D3 | D | certificate/key substitution by a different host key is rejected by pinned client | server presents Ed25519 cert signed by attacker seed; client pins original host SPKI | handshake rejected; no application exchange | rejected: client write: unexpected error: server SPKI pin mismatch; server error: server read: received fatal alert: HandshakeFailure | PASS | Linux loopback; does not measure MITM proxy behavior; TLS CertificateVerify must also fail for same-SPKI forgery |
| D4 | D | host identity change (new key/SPKI) fails closed against old pin | server uses a new host key; client retains old SPKI/host_id pin | handshake rejected; no automatic re-pin or fallback | rejected: client write: unexpected error: server SPKI pin mismatch; server error: server read: received fatal alert: HandshakeFailure | PASS | State-model behavior; no client implementation exists yet |
| D5 | D | untrusted self-signed host certificate rejected by standard webpki client | rustls webpki verifier with empty root store | handshake rejected as untrusted | rejected: client write: invalid peer certificate: UnknownIssuer; server error: server read: received fatal alert: UnknownCA | PASS | Custom pin verifier is the intended client path; this confirms generic PKI distrust of the self-signed cert |
| D6 | D | regenerated certificate with same key rotates serial/dates but retains SPKI pin | second rcgen cert from same fixed key seed, different serial/not_before | new cert SPKI hash equals old pin; handshake succeeds | renewed_pin_matches=true ; handshake=success | PASS | Certificate validity dates are intentionally ignored by pin verifier; no production rotation UX |
| D7 | D | non-Ed25519 SPKI (ECDSA P-256) is rejected even if its hash is supplied as pin | server uses P-256 cert; client verifier requires Ed25519 SPKI prefix | client certificate verification error | rejected: client write: received fatal alert: HandshakeFailure; server error: server read: peer is incompatible: NoSignatureSchemesInCommon | PASS | Verifier rejects any non-Ed25519 SPKI; P-256 cert generated locally |
| D8 | D | TLS 1.2-only client fails against TLS 1.3-only server | client protocol list [TLS12]; server protocol list [TLS13] | handshake rejected due to protocol version mismatch | rejected: client write: received fatal alert: ProtocolVersion; server error: server read: peer is incompatible: Tls12NotOfferedOrEnabled | PASS | Harness enables rustls tls12 feature to construct the negative client; production should compile tls12 out |
| D9 | D | ALPN mismatch is rejected | client offers h2; server offers http/1.1 | handshake rejected (no_application_protocol) | rejected: client write: received fatal alert: NoApplicationProtocol; server error: server read: peer doesn't support any known protocol | PASS | Linux loopback rustls test; ALPN behavior may differ in mobile/HTTP stacks |
| D10 | D | plaintext HTTP to TLS listener produces no HTTP response | GET /v1/health sent as cleartext to TLS 1.3 listener | no HTTP response; TLS parser rejects/closes | no HTTP response; read 7 bytes; server rejected plaintext: received corrupt message of type InvalidContentType | PASS | Linux loopback; rustls no plaintext listener exists in harness |
| D11 | D | certificate regeneration from same host key repairs cert while preserving SPKI | serial/date regenerated from fixed host seed | SPKI pin unchanged | repaired_pin_matches=true ; repaired_cert_der_bytes=268 | PASS | Certificate generation is stateless in harness; no host key store integration |
| E1 | E | Valid device-key challenge → token → authorized request sequence | paired device signs host_id/device_id/challenge_id/nonce/protocol_version | challenge fields valid; token format/TTL/scopes valid; authorized as that device | headers_ok=true; token_format_ok=true; actor=Device { device_id: "dev_d2aa169bb1b9deb1ff94c49a1c05f71d" }; expires_at=1767227400; idle=600; scopes=["chat", "models.read"] | PASS | Model only; no HTTP endpoint; bearer token issued after pairing is distinct from pairing flow |
| E2 | E | Invalid auth attempts return generic failures and unknown-device challenge is non-enumerating | bad signature, unknown device, wrong device binding | bad signature/unknown device rejected; challenge shape identical for unknown device | unknown_challenge_shape_same=true; bad_signature_rejected=true; unknown_device_generic_rejected=true; wrong_device_rejected=true | PASS | Timing side-channel of dummy vs real Ed25519 verification is not measured in harness |
| E3 | E | Challenge TTL, single-use replay resistance and atomic concurrent exchange | expired challenge; reuse; four threads race one challenge | expired rejected; first use succeeds; replay rejected; exactly one concurrent winner | expired_rejected=true; first_use_ok=true; replay_rejected=true; concurrent_successes=1; expired_challenge_not_consumed=true | PASS | Model mutex supplies atomicity; production needs DB/in-memory atomic consume semantics |
| E4 | E | Token absolute/idle TTL, live scope checks, origin-device binding and hash-only session storage | two tokens; idle expiry and refresh; absolute expiry; scope addition; origin mismatch; local admin origin | expiry enforced; live scopes; origin mismatch rejected; local admin allowed; no plaintext token stored/audited | idle_rejected=true; refreshed_ok=true; absolute_rejected=true; missing_scope_rejected=true; origin_other=Err(OriginDeviceMismatch); origin_same=Ok(()); origin_admin=Ok(()); live_scope_update_effective=true; se… | PASS | Server-authoritative clock; no client timestamp; bearer token theft remains residual until TTL/revocation |
| E5 | E | Device revocation invalidates tokens/challenges/SSE; re-pair requires fresh device key | paired device with token and pending challenge; revoke; attempt same-key re-pair; explicit pairing with fresh key | token/challenge rejected; SSE closed; audit; old device revoked; revoked key re-pair rejected; fresh key yields new device_id and auth works | revoke_ok=true; token_rejected=true; challenge_rejected=true; sse_closed=true; audit=true; device_revoked=true; revoked_key_repair_rejected=true; explicit_repair_fresh_key_new_device_id=true; new_auth_ok=true | PASS | Fresh-device-key policy proposed pending owner confirmation; permission grants not modeled as rows; no SSE implementation |
| E6 | E | Local-admin authentication: loopback-only, explicit credential, device-token separation, audit | loopback v4/v6/mapped vs LAN/OtherLocal; missing/wrong token; device token hash; failed audits | only loopback + correct 32-byte local-admin token accepted; LAN/missing/wrong/device token rejected; failures audited | peer_policy=[LoopbackV4:true,LoopbackV6:true,LoopbackMappedV4:true,Lan:false,OtherLocal:false]; lan_start_rejected=true; wrong_token_rejected=true; missing_token_rejected=true; device_token_as_local_admin_reje… | PASS | D-21 remains OPEN; model does not verify OS user identity, token delivery/rotation/reauth or same-user malware; 32-byte raw token comparison |
| E7 | E | Bounded challenge table and audit/log secret canary | 8 challenges for one device; ninth rejected; advance beyond TTL; inspect audit for pairing secret | per-device cap enforced; expired challenges purged; no pairing secret/token/short code in audit | per_device_challenge_cap=true; expiry_cleanup_allows_new=true; pairing_secret_short_code_tokens_not_in_audit=true; session_hashes_only=true; audit_events=1 | PASS | Global cap/rate limits not fully exercised; audit canary is model-level, not log redaction tests |
| E8 | E | Auth contract binding negatives: cross-host/device, legacy input, tampered token, unknown/revoked parity, restart | wrong host_id signature; device B key for device A; S-2 legacy signed input; mutated token; revoked/unknown challenge; fresh host model | all rejected; challenge response shape indistinguishable for revoked/unknown; restart invalidates old token/device until re-pair/persistence design | cross_host_rejected=true; wrong_device_key_rejected=true; legacy_signed_input_rejected=true; tampered_token_rejected=true; unknown_token_rejected=true; revoked_unknown_shape_parity=true; revoked_rejected=true;… | PASS | Model-level auth; no HTTP status/headers/body equivalence; host persistence/restart behavior assumes in-memory session/device store pending M6 |
| F1 | F | Explicit local-admin host identity reset creates new key/HostId/SPKI, revokes devices and mandates re-pair | paired device/token; unauthorized LAN reset rejected; explicit loopback reset; old token/device; new pairing | unauthorized reset fails closed; new HostId/SPKI; old token/device rejected; new device pairs and authenticates | unauthorized_reset_rejected=true; identity_unchanged_when_unauthorized=true; new_host_id_differs=true; new_spki_differs=true; old_token_rejected=true; old_device_revoked=true; old_device_rejected=true; mandato… | PASS | D-22 implementation is a model only; no OS key store/Database transaction; no central escrow or recovery path exists in model |
| F2 | F | Host key loss fails closed; key-without-row rebuilds metadata; fresh host starts new identity | load_host_identity combinations; deterministic SPKI derivation from host key | missing key with existing row → FailClosedMissingKeyWithRow; key without row → RebuildMetadataOnly; fresh → Ready; SPKI stable | missing_key_with_row=FailClosedMissingKeyWithRow; key_without_row=RebuildMetadataOnly; fresh=Ready; ready=Ready; spki_from_key_stable=true | PASS | Model-level outcomes; no actual OS SecretStore/DB integration in harness |
| F3 | F | Interrupted pairing commit recovery and host identity mismatch fail-closed semantics | host commits device then simulated lost confirm response; deterministic device_id allows normal re-auth; new key gives new pin/HostId | window consumed and device exists; client re-authenticates via device key; host identity change fails old pin | interrupted_response_loss_device_registered=true;  window_consumed=true;  recovery_auth_after_lost_response=true;  host_identity_change_detected_by_pin=true;  host_id_changes=true;  confirm_device_id_matches_d… | PASS | Interrupted recovery uses deterministic device_id derivation; production UX must present this clearly and local admin can revoke; no client implement… |
| F4 | F | No automated/backdoor host key recovery; reset requires explicit local-admin auth and clears pairing state | reset with valid admin; second reset without credential | old pairing window removed; reset without credential rejected; audit records reset | old_pairing_window_cleared=true; old_pairing_id=pair_cb699230db1d9dd0a32d12bf81a44861; new_host_id=host_da341e9de0994011da0c2b99ded17bab; reset_without_admin_rejected=true; host_identity_changed_events=1 | PASS | D-22 policy-level only; optional encrypted identity backup is future work and not modeled |
| F5 | F | Startup host identity consistency validation fails closed on key/public/HostId/SPKI mismatch | loaded key derived public/HostId/SPKI compared with host_identity row metadata; each mismatch mutated | consistent record accepted; mismatches and missing-key-with-row rejected; first run allowed | consistent_ok=true; wrong_public_key_rejected=true; wrong_host_id_rejected=true; wrong_spki_rejected=true; missing_key_with_row_rejected=true; first_run_allowed=true | PASS | Consistency logic modeled in harness; production must load key from SecretStore and compare DB metadata before listener startup |

Full per-test actual/limitation text is preserved in the fixture JSON. Test identifiers are grouped for readability; execution order differs. All tests passed on the isolated Linux harness; no failed test is omitted.

### 9.4 What the tests do not prove

- No full 10^6 sweep in the main harness A8 (21-candidate sample + algebra; independent A1/A2
  scratch harnesses performed full sweeps). No timing/constant-time measurement; `spake2` is
  documented non-constant-time; body/status equality is not timing equality.
- No HTTP handler/wire-body/header equality, no production rate limiter/body caps, no SSE
  idle/revalidation/revocation stream test, no DB/WAL/log/export/backup secret scan, no
  OS keychain/SecretStore integration, no real loopback port-squatting/UDS/named-pipe test.
- No formal crypto proof, no independent crate audit, no fuzzing, no real LAN/MITM/mDNS/
  firewall test, no mobile/Windows/macOS native evidence, no `aws-lc-rs`/PQ TLS test.
- Model uses integer timestamps and deterministic RNGs; production contracts use RFC 3339
  strings and CSPRNG; model does not implement transactions or persistence.

---

## 10. Negative-test matrix

Our executed tests map to the required A–F matrix as follows (details and actuals in §9.3 and
the fixture). Remaining M6 implementation obligations are explicitly listed below.

| Required area | Executed evidence (IDs) | Result / remaining limitation |
|---|---|---|
| **A. SPAKE2** valid agreement, wrong secret, invalid messages, role separation, transcript mismatch, modified version/identity/nonce | A1, A2, A3, A3b, A4, A5, A8, A9 | All executed pass. Wrong code differs; roles/reflection/wrong tag rejected; 6/6 identity/T mutations reject; A8 proves one-guess-per-claim and retracts offline enumeration; crate accepts degenerate points (wrapper rejects; production adapter/audit needed). |
| **B. Identity signatures** valid/invalid Ed25519, wrong key, modified payload, identity mismatch, weak keys, domain separation, canonical vectors | B0, B1, B2, B5, B5b, B6, B7, B8 | RFC 8032 TEST 1 match; 15/15 T mutations reject; small-order key list rejected; credential/auth/domain separation; strict base64/hex/scopes. No constant-time/zeroization measurement; credential v/protocol/name binding added. |
| **C. Replay/challenge handling** valid first use, reuse, expiry, invalid/duplicate requests, concurrent claims, lockout, stale confirm | C1–C13 (including C3/C5/C6/C7/C8/C10/C12/C13) | QR/code host-first success; lockout at 5; expiry; replay; claim timeout/reclaim; concurrent single winner; TTL clamps; malformed no-attempt; stale confirm rejected without aborting current pending claim; memory-only/audit canary. Remaining: HTTP-level failure equality/timing, per-IP rate limits, production atomic DB transaction. |
| **D. TLS/SPKI** correct pin, unexpected SPKI, cert substitution, host identity change, untrusted cert, regenerated cert, non-Ed25519, TLS1.2/ALPN/plaintext | D0, D0b, D1–D11 | All executed Linux loopback with rustls 0.23.49/ring. Correct pin/ALPN success; mismatch/substitution/identity change/untrusted/non-Ed25519/TLS1.2/ALPN mismatch/plaintext rejected; same-key cert regeneration accepted; config tickets/early-data 0. Remaining: aws-lc-rs/PQ, intermediate-cert/tampered-CertificateVerify/malformed-DER direct cases, native platforms, real network. |
| **E. Authentication contracts** valid challenge/token, invalid auth, expired/replayed challenge, revoked device, unauthorized local-admin, origin binding | E1–E8 + C9/C13 | Valid sequence; unknown/revoked shape parity; 60 s/30 min/10 min TTLs; idle refresh; live scopes; origin mismatch; hash-only sessions; revocation/challenges/SSE; cross-host/device/legacy/tamper/restart negatives; local-admin loopback + token separation; caps/canary; pairing vs auth distinct. D-21 remains open; model only, no HTTP/OS peer credentials/same-user tests. |
| **F. Recovery/revocation** host reset, device invalidation, mandatory re-pair, missing host key, host identity mismatch | F1–F5 + E5 | Explicit reset auth/new HostId/SPKI/revocation/re-pair; revoked device immediate rejection; missing key with row fails closed; key without row metadata rebuild; cert repair same SPKI; interrupted QR response-loss model; identity consistency mismatches fail closed; no escrow/backdoor. Remaining: authenticated OS-local reset bootstrap when key/local-admin credential is unavailable, real DB/SecretStore, code-mode response-loss fresh-window policy, host-side confirmation UX. |

**Still required before M6 implementation acceptance (not covered by this spike):**
exact HTTP status/body/header equality and no-oracle test on real handlers; real rate-limit/
body-size/timeouts; database/OS-keychain integration and restart/session-persistence policy;
SSE idle/revalidation/revocation; production transaction atomicity; UI host-name/SPKI display
and host-side device confirmation; client one-shot/no-retry policy; secret DTO redaction and
zeroization review; fuzz/property tests for JSON/DER/base64url/SPAKE2 parsing; native
Windows/macOS/mobile evidence; provider (`aws-lc-rs`) build/cargo-deny and PAKE advisory
resolution.

---

## 11. Cross-platform compatibility

**Only Linux x86_64 local loopback execution was performed.** No native Windows, macOS,
Android or iOS runtime evidence is claimed; S-2/WP-R3B compile/runtime evidence does not
replace M7 native evidence or CI Windows Server 2025 proxy caveats.

| Platform / role | Library/identity/TLS | Key storage & local admin | Discovery/QR/background considerations | Evidence |
|---|---|---|---|---|
| **Windows 11 x64** host/client | Rust/rustls TLS 1.3 + Ed25519; `aws-lc-rs` build needs CMake/MSVC (not validated); ring fallback; Windows certificate handling via rustls custom verifier; no native build/test here. | Credential Manager local persistence per M1-06; file fallback currently fail-closed pending owner-only ACL/reparse-point hardening; local-admin Option A token needs host SPKI pin; named-pipe ACL (Option C) needs DACL/first-instance/remote-client rejection/SID verification. | mDNS/firewall/local loopback; QR scan via phone/desktop camera or manual code; Windows background service/lifecycle and service-account context unresolved. | None native; M1-06 compile-only conditions remain. |
| **Linux x64** host/client | Tested rustls 0.23.49 ring loopback TLS/Ed25519; aws-lc-rs not built locally (cmake missing); SPAKE2/Ed25519 tested on Linux. | Secret Service primary; headless/WSL/keyring lock limitations; D-15 wrapped file fallback exists (Linux/macOS) with owner-only checks; local-admin A token or UDS peer creds (B) with 0700/0600 + `SO_PEERCRED`; same-user residual. | mDNS/Avahi availability varies; loopback both families/port squatting; QR terminal display/camera; no GUI; firewall. | **Linux x86_64 harness executed** (55 tests, loopback, ring); no real keychain/network/LAN. |
| **macOS 14+ (Apple Silicon primary, Intel best-effort)** host/client | rustls TLS 1.3/Ed25519 expected; custom verifier; `aws-lc-rs`/ring build not validated on macOS; Keychain integration per M1-06 conditions. | Login Keychain; M1-06 macOS extended ACL check/native evidence pending; D-15 passphrase fallback; local-admin A token/UDS `LOCAL_PEERCRED`; app sandbox/entitlements; service user. | Local Network privacy prompt/permissions (macOS version-dependent), Bonjour/mDNS; QR camera; App Sandbox network entitlements; not verified. | None native; compile/conditions not exercised here. |
| **Android (future client)** | Rust client via UniFFI/D-24; TLS 1.3/Ed25519 via Rust or platform; certificate pin custom verifier; platform build not tested. | Keystore-backed device key (D-24 boundary), QR camera permission, local-admin not applicable (client), local network; background restrictions/Doze; no hosting commitment. | Camera QR UX, SPAKE2 code entry, local network/Wi-Fi discovery, foreground service/background restrictions; no native evidence. | Future platform; not implemented/tested. |
| **iOS/iPadOS (future client)** | Swift/UniFFI + Rust client; TLS/Ed25519 custom pin; not tested. | Keychain device key, local network permission (iOS 14+), QR camera; background/SSE restrictions; no background wake-word; D-24 boundary. | Bonjour/NSD; local network privacy prompt; App Store policy (R-10); no native evidence. | Future platform; not implemented/tested. |

**Common residual:** no platform-native SPAKE2/TLS implementation evidence; rustls provider
selection affects PQ hybrid; mobile background/connection restrictions and D-24/D-12/D-15/
M1-06 conditions remain open; self-signed cert custom verifier requires UI trust guidance;
no claims of native verification.

---

## 12. Threat-model updates

The following updates were made/applied to [THREAT_MODEL](../THREAT_MODEL.md),
[SECURITY_RESEARCH](../SECURITY_RESEARCH.md), [RISK_REGISTER](../RISK_REGISTER.md) and
[STORAGE_DESIGN](../STORAGE_DESIGN.md) (canonical docs remain authoritative; see also
§14):

- **T-02 (pairing hijack/MITM):** corrected SPAKE2 analysis: early `host_confirm` is not an
  offline 10^6 oracle; one claim yields one online guess; ≤5 evaluated claims/window; client
  must use one-shot code entry/no auto-retry against rogue host; host-first confirmation
  retained; host_name/SPKI displayed/verified; QR pin checked before proof; provisional
  code-mode verifier scoped only to pairing and no auto-pin after response loss; attempt
  lockout DoS and rogue-host retry residual documented; SPAKE2 crate limitations/advisory.
- **T-03 (replay):** single-use window/challenge, host_nonce pending-claim binding, exact
  transcript/binding, token TTLs/idle/revocation; bearer token theft residual; SSE
  revalidation/close on expiry/revocation/scope change; clock rollback risk requires
  monotonic timers (server-authoritative wall clock alone insufficient).
- **T-05 (DoS):** pairing 5-attempt lockout DoS, malformed flood/rate limits/body caps,
  bounded challenge/session tables, loopback rate-limit/admin DoS, audit flood; caps/backoff
  need production tuning/tests.
- **T-40 (local unprivileged process):** local-admin token/SecureStore/DB plaintext until
  D-07; short_code_hash/secret_hash schema trap; local-admin loopback port squatting; same-
  user malware residual; token delivery/Debug/log leakage.
- **T-44 (supply chain):** `spake2 0.4.0` unaudited/non-constant-time/no zeroization/
  duplicate deps + **RUSTSEC-2026-0620** in `curve25519-dalek 4.1.3`; `0.5.0-pre.0`
  prerelease; provider divergence (`aws-lc-rs` unvalidated, ring deprecated default/no PQ);
  new crypto crates need cargo-deny/license/advisory approval before M6.
- **T-59 (local-admin loopback abuse):** loopback alone rejected; explicit local-admin
  credential/OS peer credential; Option A must pin host SPKI/host_id before sending token;
  UDS/named-pipe squatters/ACL/server identity; service-user context; browser CSRF; rate
  limits/audit; same-user residual. D-21 remains OPEN.
- **T-60 (QR/pairing secret exposure):** 256-bit QR secret, memory-only, no logs/persist,
  short TTL, host-side scope selection/confirmation UX, display sanitization, shared-screen
  warning, QR pin/fingerprint display.
- **T-61 (key loss/rotation/recovery):** D-22 approved policy; startup key/row/public/SPKI
  consistency fail-closed (no overwrite/upsert), missing key+row fail-closed, key-without-row
  rebuild, cert repair same SPKI, explicit OS-local authenticated reset bootstrap when key/
  local-admin credential unavailable, fresh device key on re-pair, revoke devices/sessions/
  grants/challenges/SSE, rotate local-admin token, data vs identity restoration, optional
  encrypted backup future, `VYRKEY01` rollback residual; no central escrow/backdoor.
- **New/updated residual threats:** local-admin loopback impersonation/token capture; client
  retry amplification against rogue host; host clock rollback; secret Debug/log leakage;
  accidental schema persistence of short-code/secret hashes; challenge/session state
  exhaustion; host-key dual-use signature domain separation; code-mode response-loss auto-pin
  risk; `host_confirm` placement trade-off (host-first retained).
- **Security assumptions (§6 updates proposed):** host OS user owns/manages local-admin
  credential and host pin; clients verify/pin host SPKI/host_id before sending local-admin
  token or device proofs; user verifies host name/fingerprint/QR from real host; code entry is
  one-shot/user-entered; clocks/monotonic timers behave; OS secure storage per D-15/M1-06
  conditions; same-OS-user malware/physical attacker remain residual; no absolute privacy/
  security claims.
- **What happens when device identity cannot be established:** **deny/fail closed** — no
  TOFU, no auto re-pin, no plaintext or fallback authentication, no generic loopback admin;
  unknown/revoked device gets generic auth failure; host key/row mismatch fails closed with
  no silent keygen; client pin/host_id mismatch hard-fails with no token/signature sent;
  explicit local-admin reset/re-pair required.

---

## 13. Independent subagent findings

All three reviews were real background child sessions launched with the configured `agent`
tool. The accessible `general` profile with explicit read-only instructions was used for all
three repository-reading reviewers; specialized reviewer profiles were not relied on because
prior workspace practice documented toolless/limited specialized profiles (limitation
recorded; reviewers did read repository files and A1/A2 wrote only scratchpad test replicas).
No reviewer modified canonical project files; final integration/edits were by the primary
agent.

| Reviewer | Child session | Runtime evidence | Verdict on draft | Key findings and disposition |
|---|---|---|---|---|
| **A1 Protocol architecture** | `bg-25-5ba6e8b2` (general, read-only) | Completed; 53 tool uses, 31 turns, ~702.6 s; inspected repo docs/source + scratch `spake2_check` replicas | **CHANGES REQUESTED** | **B-1** offline enumeration claim false; host-first preferred (accepted; retracted hypothesis). **H-1** confirm not bound to pending claim/stale confirm (accepted; added `host_nonce` to confirm and C13). **H-2** schema short_code_hash contradiction (accepted; memory-only documented). **H-3** deferred confirmation weakens client assurance (accepted; retained host-first). **H-4** startup key/row consistency (accepted; F5/proposed rules). **H-5** client verification checklist negatives (accepted; C11/spec). **H-6** code-mode provisional TLS/response-loss constraints (accepted; report). Deferred confirm/DTO relocation rejected; contract/docs/M-8 provider limitations recorded. |
| **A2 Independent security** | `bg-26-930fceb3` (general, read-only) | Completed; 59 tool uses, 38 turns, ~1871.7 s; scratch `spake2_check` cross-checked crate messages/K and swept 10^6 candidates (Case1 `[]`, Case2 `[482913]`, Case3 `[]`) | **CONDITIONAL PASS** (not PASS as drafted) | **B1** offline claim false/deferral regression (accepted; host-first). **B2** `pairing_id` in `shared_ctx` unknown to code-mode client (accepted; removed from shared_ctx + C2/A5). **B3** Option A local-admin token lacks host pinning (accepted; report/threat/§8). **H1** missing key/local-admin reset bootstrap (recorded as open owner decision). **H2** secret-bearing DTO Debug/Clone/zeroization + spake2 password buffers (recorded as M6 conditions). **H3** storage schema conflict (accepted; docs). **H4** rogue-host client retry amplification (recorded; one-shot policy). **H5** host key mismatch upsert (accepted; F5/startup rules). **H6** provider unvalidated (recorded; cargo-deny advisory). **M5** credential v/protocol/name binding (implemented in harness spec); **M6** fresh device key re-pair (implemented/proposed); M7–M13/local-method/TLS/clock/name/audit/scope notes recorded. |
| **A3 Test and protocol** | `bg-27-185ab849` (general, read-only) | Completed; 27 tool uses, 9 turns, ~295.6 s; reviewed draft pre-harness; no executed tests by A3 | **NEEDS CHANGES** (test plan) | Flagged non-executable anti-oracle test, independent reference need, D-21 provisional labeling, short-code persistence canary, error-equality/attempt table, client checks, strict TLS/Ed25519, recovery/concurrency/auth gaps. Responses: built isolated 55-test harness + Python 38-check reference + RFC 8032; added C10–C13, C11 client negatives, E8, F5, canary, barrier concurrency; documented remaining HTTP/timing/fuzz/native/D-21 gaps and schema trap. A3's assumption that spake2 has no RNG seam was corrected by crate inspection (`start_a_with_rng`/`start_b_with_rng`). |

**Contradiction resolution:** Initial WP-R3B draft (and A3's critique of its premise) treated
early `host_confirm` as a likely offline flaw; A1, A2, our A8 test and crate source all show
the opposite. The final protocol retains S-2's host-first confirmation, retracts the
hypothesis in the S-2 errata/report, and treats atomic per-claim attempts as the controlling
bound. A2's code-mode shared-context issue was accepted and fixed. A1/A2 disagreements
(deferral vs host-first; policy choices) resolved in favor of host-first plus explicit
contract/owner conditions. No reviewer findings were silently ignored; unresolved items are
listed in §14.

**Reviewer limitations:** First-pass draft brief was reviewed before the harness existed for
A3 (so its "no harness exists" verification is historical); A1/A2 did not run the main
harness; no reviewer is a formal cryptographer/auditor; no native platform access; the
specialized-profile access limitation above applies.

---

## 14. Remaining owner decisions (and conditions)

D-06 and D-21 **remain OPEN**; D-22 remains approved policy with implementation pending; D-15
remains approved with M1-06 conditions. ADR-0010 remains **Proposed**. No decision status was
changed by WP-R3B.

1. **D-06 (owner/architect):** accept/reject the final pairing/TLS/transcript/auth proposal
   and ADR-0010; select TLS provider (`aws-lc-rs` with CI CMake/PQ validation vs documented
   ring fallback with manual provider); resolve SPAKE2 dependency (**RUSTSEC-2026-0620** in
   `spake2 0.4.0`/curve25519-dalek 4.1.3; evaluate `spake2 0.5.0-pre.0` prerelease or
   alternate vetted PAKE; accept audit/non-constant-time/no-zeroization risks or replace);
   approve host-first confirmation + `protocol_version` claim response + `host_nonce` confirm
   binding + credential signature fields/contract updates; approve canonical encoding and
   strict validation; approve fresh-device-key re-pair policy; approve default paired scopes
   and scope/known-set rules; session TTL/idle/in-memory-vs-persisted model; mTLS/DPoP/
   exporter deferral; JWT/URL/exporter decisions.
2. **D-21 (owner/architect):** choose OS-local admin mechanism among A (with mandatory host
   SPKI pinning/token storage/rotation/recovery), B (UDS peer creds), C (Windows named pipe
   ACL), or hybrid/F; keep loopback alone rejected; define local-admin token lifecycle,
   CLI/GUI delivery, service/OS-user context (D-12), delete-all/sensitive-settings/local-
   import authz mapping, audit/rate limits, and recovery when SecretStore/credential is
   unavailable (avoid hidden loopback/remote reset backdoor).
3. **D-22 implementation/M6-M7:** implement and validate startup key/row consistency fail-
   closed (no upsert overwrite), missing-key/local-admin credential OS-local reset bootstrap,
   explicit reset revocations/new HostId/SPKI/local-admin token rotation, cert repair same
   SPKI, fresh-key re-pair/new device_id, client pin hard-fail/no TOFU, optional encrypted
   identity backup future, data-vs-identity restoration and key separation.
4. **D-15/M1-06 conditions (unchanged):** Windows file fallback ACL/reparse-point hardening
   decision (remain fail-closed), macOS extended ACL checks, native Windows/macOS keychain
   evidence, M6-02 passphrase-strength/unlock UX; Linux Secret Service session-bound/headless
   caveats; `VYRKEY01` rollback residual; fail-closed requirements must not be weakened.
5. **Storage/schema reconciliation before freeze/M6:** keep pairing secret/short code/K
   memory-only; do not populate/prohibit `pairing_session.secret_hash`/`short_code_hash` (note
   schema v1 requires `secret_hash NOT NULL` and has `short_code_hash`); decide metadata-only
   table/removal/session token-hash column; schema v1 remains unfrozen and D-07 is NOT closed;
   no SQLCipher/D-07/schema change was made.
6. **Contract/fixture alignment (pending D-06/M6):** update `INTERFACE_CONTRACTS` auth
   endpoint shapes/error semantics, pairing additive fields, strict validation, memory-only
   notes and audit kinds; align `crates/veyra-protocol` DTOs (claim `protocol_version`;
   confirm `host_nonce`; keep host-first `host_confirm` in claim; credential signature `v`/
   protocol/name; strict base64url decode; scoped/name/address validation; secret DTO
   redaction/Debug) and golden fixtures before implementation; no production code changed in
   WP-R3B.
7. **Client/host UX and policy:** host-side device/scope confirmation (S-2 open item 7),
   neutral host_name/privacy, address/name terminal/UI sanitization, QR screen exposure
   warning, client one-shot code entry/no auto-retry/backoff, code-mode response-loss
   fresh-window requirement, local-admin client host pinning, SSE idle/revalidation behavior,
   monotonic TTL clocks, rate-limit/body-cap numbers, audit event kinds/retention.
8. **Cross-platform/native evidence:** Windows/macOS keychain + TLS/CA/ACL/named-pipe/UDS/
   local-network/mobile tests remain M6/M7/D-24/D-12; Windows Server 2025 proxy/CI and
   `macos-15` CI are not native Windows 11/macOS evidence; `aws-lc-rs` build/license/advisory
   gates remain.
9. **Scope gates unchanged:** D-07 conditionally approved but NOT closed; ADR-0011 Proposed;
   schema v1 unfrozen; M1-06 conditions; M6 gated by S-2 evidence + D-06 + D-21 + all
   prerequisites; Wave 1B/M3 gated; M1/M2 not complete.

**Knowledge-management sync (2026-12-26):** The Obsidian MCP bridge remains unavailable in
this environment (`obsidian_list_vaults` failed with `ENOENT: .../dist/emscripten-module.wasm`);
the project-local Obsidian vault is the repository `docs/` tree, so all notes were updated
directly in canonical Markdown. The Graphify CLI refresh succeeded: `graphify update .`
rebuilt **3412 nodes / 8095 edges / 205 communities** (warning: one `.sql` file contributed
nothing because optional `tree_sitter_sql` is not installed); a durable WP-R3B result was
saved to local `graphify-out/memory/` via `graphify save-result`. Graphify MCP
remember/list calls were unavailable through the same MCP bridge failure and are documented
as a limitation; repository docs remain authoritative.

---

## 15. GO/NO-GO assessment

**Verdict: CONDITIONAL GO — S-2 investigation complete; architecture direction sufficiently
validated for owner decision review, with explicit conditions.**

Basis:

- **Positive:** independent reviews and executed tests confirm the core architecture
  (TLS1.3/SPKI pinning, Ed25519 identity/signatures, QR 256-bit path, SPAKE2 6-digit path
  with host-first confirmation and ≤5 atomic attempts, transcript domain separation,
  session token lifecycle, startup fail-closed host identity and explicit reset policy).
  The false offline-enumeration hypothesis was caught and retracted; code-mode shared
  context/confirm-binding/client-check/credential-binding/re-pair/schema/identity-consistency
  fixes are identified and tested in the isolated harness. Executed vectors satisfy the
  S-2 deliverable requirement with recorded provenance and limitations.
- **Conditions blocking GO:** D-06 and D-21 are open owner decisions; ADR-0010 Proposed;
  `spake2 0.4.0`/`curve25519-dalek 4.1.3` fails `cargo deny advisories` (RUSTSEC-2026-0620)
  and is unaudited/non-constant-time; provider (`aws-lc-rs`/CMake/PQ) unvalidated; storage
  schema memory-only conflict; local-admin host pinning/reset bootstrap/secret-DTO/token
  lifecycle/client-retry/host-side UX and contract updates are outstanding; only Linux
  loopback evidence exists (no native Windows/macOS/mobile/aws-lc-rs/network/timing tests).
  These are explicitly identified and resolvable; no critical break in the core protocol
  was found in the scope tested.
- **Not a NO-GO:** no demonstrable break of SPAKE2, TLS pinning, identity binding, attempt
  bound, revocation/reset model, or D-15/D-22 policy was found in the executed scope; the
  dependency advisory is a production dependency gate rather than proof the protocol is
  broken, and concrete alternatives/conditions are identified.
- **M6 remains gated:** this verdict does **not** authorize M6 implementation. M6 requires
  D-06 and D-21 owner approval, resolution of the PAKE/provider/dependency gates, contract/
  schema reconciliation, M1-06 conditions/other prerequisites, and implementation tests.
  Work that is now safe to consider for future implementation (only after those gates):
  contract/fixture alignment and implementation test scaffolding; TLS provider/CI setup and
  cargo-deny/license resolution; storage schema memory-only decision before freeze;
  local-admin host-pinning/peer-credential design; retrieval/recovery implementation
  planning; and native platform evidence planning. No production pairing/auth/TLS code has
  been implemented; no pairing is claimed implemented; M1 and M2 are not complete.
