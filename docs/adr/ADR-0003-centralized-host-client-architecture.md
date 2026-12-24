# ADR-0003 — Centralized Host–Client Architecture (Architecture A)

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect (product direction confirmed by brief)
- **Related:** [ARCHITECTURE.md](../ARCHITECTURE.md), [DATA_FLOW.md](../DATA_FLOW.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md)

## Context

The initial product must work on a single powerful device and let phones, tablets and other
computers use it. Distributed local inference and hybrid operation are future goals but
premature now. Remote internet exposure is a security risk and must not be default.

## Decision

Adopt **Architecture A: one host, many clients**:

- The host (`veyra-hostd`) owns conversations, memory, model installations, hardware profile,
  inference and device registrations.
- Clients (CLI first, then desktop, then mobile) connect over loopback or an opt-in LAN
  listener using the versioned protocol v1 (TLS 1.3 + SSE).
- The host binds `127.0.0.1` by default. LAN exposure is an explicit setting. No UPnP, no NAT
  traversal, no relay, no remote internet exposure by default.
- The host is the source of truth; clients cache for offline reading and resume streams.
- Identifiers (UUIDv7, host/device IDs), protocol envelopes and the `InferenceRuntime` port
  are designed so a remote/worker runtime or additional host can be added later without
  changing the engine or client contract.

## Alternatives considered

- Peer-to-peer mesh / distributed inference first — rejected: much higher complexity,
  no initial user need, distracts from core.
- Cloud relay for cross-network access — rejected as default (violates local-first);
  possible later only as explicit opt-in with a separate design.
- Each device runs its own standalone assistant with no host — rejected: duplicates models
  and data, fails the multi-device sharing requirement.

## Consequences

- Positive: simple trust model, one data owner, one place for model management, clear future
  extension path.
- Negative: host must be online for live requests; LAN discovery/permission issues; single
  point of failure until Phase 6+.
- Security review required for pairing, transport and scope enforcement before LAN exposure
  ships.

## Compliance

No remote-listening or cloud-relay code may be enabled by default. The protocol major
version is part of the path (`/v1`). Distributed features require a new ADR.
