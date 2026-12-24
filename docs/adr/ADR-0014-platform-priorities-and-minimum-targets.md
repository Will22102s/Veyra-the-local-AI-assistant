# ADR-0014 — Platform Priorities and Minimum Targets

- **Status:** Accepted — owner-approved 2026-12-24 (D-02)
- **Date:** 2026-12-24
- **Deciders:** Project owner
- **Related:** [CROSS_PLATFORM_RESEARCH.md](../CROSS_PLATFORM_RESEARCH.md), [PRODUCT_SCOPE.md](../PRODUCT_SCOPE.md), [ROADMAP.md](../ROADMAP.md)

## Context

Veyra eventually targets Windows, Linux, macOS, Android and iOS/iPadOS, but build and
verification capacity is finite. Local inference hosting is strongest on desktops and Apple
Silicon; mobile background execution and memory constraints make mobile hosting a poor first
target. Platform order affects CI, packaging, signing and language/integration work.

## Proposed decision

- **Phase 1 (host + CLI) and Phase 2 (desktop client):**
  1. Windows 11 x64.
  2. Linux x64 — **Ubuntu 24.04 as the primary validation environment**, with Ubuntu 22.04
     compatibility where practical.
  3. macOS 14+ — Apple Silicon primary, Intel best-effort.
- **Phase 3 (future mobile clients):** 4. Android; 5. iOS/iPadOS (minimum versions chosen in
  D-14). Mobile implementation is postponed, not abandoned.
- **All five operating systems remain in the long-term product vision.** Mobile hosting is
  not part of the initial product and no initial mobile hosting commitment is implied; it
  remains future/best-effort only.
- **Quick Invoke (Phase 4):** every platform integration is optional and capability-detected;
  no background wake-word promise on iOS or Android; Linux Wayland shortcuts depend on portal
  support.
- Capability claims must be tied to tested OS versions/devices.

## Owner approval (2026-12-24)

D-02 was approved by the project owner with the priority order above and these conditions:

- All five operating systems remain in the long-term product vision.
- Mobile implementation is postponed, not abandoned.
- Do not imply an initial mobile hosting commitment.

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
- Ubuntu 24.04 is the primary validation environment; Ubuntu 22.04 compatibility is verified
  where practical rather than treated as the primary baseline.
- Changing the order is possible but must update CI, scope and this ADR.

## Compliance

CI runs on all three desktop OSes from Phase 1 M0 with pinned runner images matching the
owner-approved baseline (Ubuntu 24.04 primary / 22.04 where practical, Windows 11 x64,
macOS 14+ Apple Silicon primary). Platform-specific claims require evidence from real
devices/OS versions.
