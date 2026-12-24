# ADR-0014 — Platform Priorities and Minimum Targets

- **Status:** Proposed — requires owner approval (D-02)
- **Date:** 2026-12-24
- **Deciders:** Project owner
- **Related:** [CROSS_PLATFORM_RESEARCH.md](../CROSS_PLATFORM_RESEARCH.md), [PRODUCT_SCOPE.md](../PRODUCT_SCOPE.md), [ROADMAP.md](../ROADMAP.md)

## Context

Veyra eventually targets Windows, Linux, macOS, Android and iOS/iPadOS, but build and
verification capacity is finite. Local inference hosting is strongest on desktops and Apple
Silicon; mobile background execution and memory constraints make mobile hosting a poor first
target. Platform order affects CI, packaging, signing and language/integration work.

## Proposed decision

- **Phase 1 (host + CLI):** Windows 11 x64, Linux x64 (Ubuntu 22.04+/24.04 baseline),
  macOS 14+ with Apple Silicon as the primary target and Intel as best-effort.
- **Phase 2 (desktop client):** the same three platforms.
- **Phase 3 (mobile clients):** Android client (minimum API level chosen in D-14) and
  iOS/iPadOS client (minimum version chosen in D-14).
- **Mobile hosting:** not part of the initial product; future best-effort.
- **Quick Invoke (Phase 4):** every platform integration is optional and capability-detected;
  no background wake-word promise on iOS or Android; Linux Wayland shortcuts depend on portal
  support.
- Capability claims must be tied to tested OS versions/devices.

## Alternatives considered

- Windows-only first — rejected: contradicts cross-platform core requirement and leaves
  Apple Silicon (a strong local-inference platform) out.
- Mobile-first — rejected: background/memory constraints, poor hosting story, store policy
  risk.
- Linux-only — rejected: smaller consumer reach and Wayland/sandbox friction.

## Consequences

- Positive: validates the host on the strongest inference platforms first; matches the
  centralized architecture; CI matrix is manageable.
- Negative: three desktop OSes still require platform-specific probes, permissions and
  packaging; Android/iOS wait until Phase 3.
- Changing the order is possible but must update CI, scope and this ADR.

## Compliance

CI runs on all three desktop OSes from Phase 1 M0. Platform-specific claims require evidence
from real devices/OS versions. Owner approval flips this ADR to Accepted.
