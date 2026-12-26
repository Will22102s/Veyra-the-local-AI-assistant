# ADR-0010 — Host–Client Transport, Discovery and Pairing

- **Status:** Proposed — S-2/S-3 research and WP-R3B S-2 completion evidence recorded 2026-12-26 (CONDITIONAL GO); D-06 owner/architect approval remains pending; no pairing/TLS implementation exists
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect; project owner informed
- **Related:** [ARCHITECTURE.md](../ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [THREAT_MODEL.md](../THREAT_MODEL.md)

## Context

Clients must find and securely connect to a host on a possibly hostile LAN, with pairing
that resists eavesdropping and offline guessing, per-device revocation, and streaming with
reconnect/resume. The design must be implementable with vetted Rust crates and stay simple
enough to test.

## Proposed decision

- **Transport:** TLS 1.3 via `rustls`; HTTP API under `/v1` with SSE for turn streams.
  Per-host certificate pinned by SPKI SHA-256 established during pairing. No plaintext LAN
  mode.
- **Discovery:** mDNS/DNS-SD service `_veyra._tcp.local` with minimal TXT records (host ID,
  protocol major, pairing flag, capabilities); manual `host:port` entry always available;
  discovery never grants trust.
- **Identity:** host Ed25519 key (private key in OS secure storage, `HostId` from fingerprint);
  per-device Ed25519 keys generated on the client, private key never leaves secure storage;
  host stores device public keys.
- **Pairing:** local admin opens a ≈5-minute single-use window.
  - QR path: QR carries host addresses, host ID, SPKI fingerprint and a random 256-bit
    pairing secret; client proves possession over the pinned TLS channel.
  - Code path: short numeric code + SPAKE2 PAKE with attempt limit (≤5) and window closure.
  - Both paths exchange long-term device public keys and issue a device credential; session
    tokens are short-lived and bound to the device key.
- **Authorization:** per-device scopes (`chat`, `models.read`, `models.manage`,
  `devices.*`, `memory.*`, `data.export`, `host.admin`, …); default paired-client scopes
  exclude admin/device management; revocation invalidates sessions immediately.
- **Streaming/recovery:** `turn_id` + per-turn `seq`; SSE `Last-Event-ID` resume; persisted
  messages with per-conversation `seq`; interrupted turns marked after restart.
- **No remote exposure:** no UPnP/NAT traversal/relay in the initial product.

## Alternatives considered

- Noise protocol over TCP — viable; less standard HTTP tooling and more custom code; TLS 1.3
  via rustls is more audited and easier to test with standard tooling.
- Plain HTTP on LAN with token — rejected: passive sniffing exposes data/tokens.
- Trust-on-first-use without pairing secret — rejected: rogue host/MITM risk.
- Cloud relay for pairing/remote access — rejected by default (ADR-0004).

## Consequences

- Positive: strong default security, standard transport, testable flows, per-device revocation.
- Negative: certificate pinning/rotation and pairing UX complexity; local network permission
  prompts on macOS/iOS/Android; TLS dependency.
- Spike S-2 must finalize: TLS suite, certificate encoding/rotation/repair, SPAKE2 group and
  transcript, token vs mTLS choice, QR payload encoding, and test vectors.

## Compliance

Security tests required: wrong secret/code, expired/replayed pairing, attempt lockout, revoked
device, scope denial, no plaintext fallback, pinned certificate enforcement. ADR status flips
to Accepted only after S-2 evidence is recorded and the owner/architect accepts D-06.

**WP-R3B S-2 completion evidence (2026-12-26):** isolated protocol/TLS harness 55/55 tests and
independent Python reference 38/38 checks passed; independent A1/A2/A3 reviews recorded;
verdict **CONDITIONAL GO** — see
[WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md](../reviews/WP_R3B_S2_PAIRING_TLS_COMPLETION_REPORT.md).
Host-first confirmation is retained (`host_confirm` in claim; offline-enumeration hypothesis
retracted); code-mode `shared_ctx` excludes `pairing_id`; `confirm` binds pending claim with
`host_nonce`; claim response adds `protocol_version`; strict canonical/client validation and
credential field binding proposed; D-06 and D-21 remain OPEN; conditions include
`spake2 0.4.0`/`curve25519-dalek 4.1.3` **RUSTSEC-2026-0620** advisory, unaudited/non-constant-
time PAKE, TLS provider (`aws-lc-rs`/CMake/PQ) validation, memory-only pairing schema
reconciliation, secret DTO/zeroization, client one-shot/no-retry and host-confirmation UX,
contract/DTO alignment and native platform evidence. **This evidence does not flip the ADR to
Accepted; no production pairing/TLS/auth code exists.**
