# WP-R3B S-2 Test Harness Manifest

- **Date:** 2026-12-26
- **Scope:** Test-only secure-linking/pairing/TLS spike for WP-R3B; not production code.
- **Isolation:** The Rust harness was built in the gitignored path `target/wp-r3b-s2-harness`
  with its own `[workspace]` and `Cargo.lock`; it is not a workspace member and was not added to
  `crates/*`, `Cargo.toml`, `Cargo.lock`, or the production dependency graph. The workspace
  dependency set and architecture guard tests were not changed.
- **Executed environment:** Linux x86_64; Rust 1.95.0 (`rustc 1.95.0 (59807616e 2026-04-14)`),
  Cargo 1.95.0 (`f2d3ce0bd 2026-03-21`); no Windows/macOS/mobile execution.

## Captured fixtures

| File | SHA-256 | Description |
|---|---|---|
| `WP_R3B_S2_TEST_RESULTS.json` | `79f8bb5607c350d1ea8c25c44ac4de52f074309150e0ddda63184cccbda61f2e` | 55 executed tests (all passed), environment metadata, deterministic fixed-seed vectors |
| `WP_R3B_S2_REFERENCE_CHECK.json` | `f3ea56dcdc9040bfbdfce649202b115a5cd8cb10cef6710c1b3a8e2bb6f05a3b` | Independent Python reference check (38 checks passed) |
| `WP_R3B_S2_REFERENCE_CHECK.py` | — | Reproducible independent Python checker; run `python3 WP_R3B_S2_REFERENCE_CHECK.py` in this directory against the committed fixture (requires Python 3 + `cryptography`) |

The fixtures are captured regression vectors plus an independent Python recomputation of
canonical encodings, IDs, SPKI hashes, HMACs, Ed25519 signatures and RFC 8032 TEST 1. Captured
vectors are not a formal proof or an independent cryptographic audit.

## Harness dependencies (isolated; not production-approved)

- `spake2 = 0.4.0` (ed25519 group; `start_a_with_rng`/`start_b_with_rng` used for
  deterministic test vectors; unaudited, documented as non-constant-time, no state
  serialization, no password zeroization)
- `ed25519-dalek = 3.0.0`, `curve25519-dalek = 4.1.3` (direct wrapper subgroup check plus
  `spake2` transitive), `sha2 = 0.11.3`, `hmac = 0.13.0`, `subtle = 2.6.1`, `base64 = 0.23.1`
- `rustls = 0.23.49` with `ring` provider; `ring 0.17.14`; `rustls-pki-types = 1.16.0`;
  `rustls` `tls12` feature was enabled in the harness solely to construct a negative TLS 1.2
  client; server protocol list is TLS 1.3 only. `aws-lc-rs` was not built locally because
  `cmake` is unavailable in this environment.
- `rcgen = 0.14.12` (Ed25519 RFC 8410 cert generation), `x509-parser = 0.18.1`
- `time = 0.3.55`, `serde = 1.0.230`, `serde_json = 1.0.157`, `getrandom = 0.4.4`,
  `rand_core = 0.6.4`, `hex = 0.4.3`, `zeroize = 1.9.2`

## Reproduced commands

```bash
# Isolated harness (not committed; created under gitignored target/ during WP-R3B):
cd target/wp-r3b-s2-harness
cargo run                      # writes out/wp_r3b_s2_results.json; 55/55 passed
cargo deny check               # advisories FAILED RUSTSEC-2026-0620; bans ok; licenses ok; sources ok

# Committed independent verification of the captured fixture:
cd ../../docs/reviews/fixtures
python3 WP_R3B_S2_REFERENCE_CHECK.py   # reconciles committed fixture; 38/38 passed
```

`cargo deny check` used the workspace `deny.toml` policy on the isolated harness (harness
declares `license = "Apache-2.0"`). The advisory failure is `RUSTSEC-2026-0620` for
`curve25519-dalek 4.1.3` via `spake2 0.4.0` (AVX-512 backend arithmetic bug; affected range
1.1.0–5.0.0 inclusive); this is a production dependency gate, not waived by the spike.
`spake2 0.5.0-pre.0` resolved `curve25519-dalek 5.1.0` in a scratch copy, but it is a
prerelease and requires a `rand_core 0.10`/`Rng` adaptation; it was not accepted.

## Fixed-seed vector derivation

- `fixed_bytes(label) = SHA-256("wp-r3b-s2:" || label)`; host/device Ed25519 seeds use
  labels `host-key` and `device-key`.
- Pairing ID = `pair_` + lowercase hex of `SHA-256("wp-r3b-s2:pairing-id")[0..16]`.
- Pairing secret, client nonce, host nonce, challenge ID/nonce, session token come from the
  corresponding labels; short code `482913` and names/scopes are fixed in the vector capture.
- `LP(x) = u16_be(len(x)) || x`; `LP(v) = LP([v])` (`v=1` is `00 01 01`); list =
  `u16_be(count) || LP(item)...`, sorted bytewise, unique; absent SPAKE2 message = `LP(empty)`.
- SPAKE2 code password = `b"veyra-pair-code-v1:" || six ASCII digits`; SPAKE2 identities use
  `shared_ctx` **without** `pairing_id` (a code-mode client cannot know it before claim; T
  binds it later).
- Host/device/credential/auth signature inputs and labels are specified in the WP-R3B
  completion report §3–§5; the Python reference script independently recomputes them.

## Limitations

- Protocol model and loopback rustls tests only; no HTTP endpoints, no database/OS keychain,
  no native Windows/macOS/Android/iOS evidence, no real LAN/mDNS/MITM network tests, no
  timing/constant-time measurements, no fuzzing, no formal cryptographic audit.
- The main harness's A8 candidate sweep checks a small sample (wrong guess: no match; true
  guess: exact match), not all 10^6 candidates; independent reviewer A1/A2 scratch harnesses
  performed full 10^6 sweeps showing the early-`host_confirm` offline-enumeration hypothesis is
  false. The algebra and crate source are documented in the completion report.
- Local-admin tests are provisional policy-contract tests (`AuthContext`/peer-address model),
  not D-21 implementation/OS-user validation; D-21 remains OPEN.
- `host-signature`/`T` harness vectors are deterministic with fixed keys/nonces; SPAKE2 test
  messages use deterministic test RNGs and must never be used in production.
