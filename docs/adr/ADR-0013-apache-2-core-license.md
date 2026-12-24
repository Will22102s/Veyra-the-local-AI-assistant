# ADR-0013 — Core License: Apache-2.0

- **Status:** Accepted — owner-approved 2026-12-24 (D-01)
- **Date:** 2026-12-24
- **Deciders:** Project owner
- **Related:** [LICENSING_RESEARCH.md](../LICENSING_RESEARCH.md), [PRODUCT_REQUIREMENTS.md](../PRODUCT_REQUIREMENTS.md), [RISK_REGISTER.md](../RISK_REGISTER.md)

## Context

Veyra is intended to be free and open-source with optional commercial Pro capabilities in the
future. The core must remain open, support a plugin/companion ecosystem, be compatible with
MIT/Apache-2.0 dependencies (llama.cpp MIT, Tauri, Rust ecosystem), and avoid App Store
friction. MIT, Apache-2.0 and GPL-3.0 were compared in LICENSING_RESEARCH.md.

## Proposed decision

Adopt **Apache-2.0** for the Veyra core application and libraries:

- Explicit patent grant and patent-litigation termination.
- Permissive: allows optional proprietary Pro components and third-party plugins.
- Compatible with verified dependency licenses; standard in the Rust/Tauri ecosystem.
- Avoids GPL-3.0 App Store and Pro-integration friction.

Safeguards:

- Privacy, security and core local inference stay in the free core (product requirement
  NFR-PRIV-03 and owner commitment, not a license term).
- Model weights remain under their publishers' licenses; Veyra surfaces and records them.
- SQLCipher attribution (if chosen) and third-party NOTICE obligations appear in an
  accessible About/Licenses screen.
- Contribution policy: DCO sign-off (or minimal CLA if owner requires) decided in D-13.
- `cargo-deny` license allowlist in CI from Phase 1; SBOM for releases.

## Alternatives considered

- **MIT** — simplest and familiar; lacks an explicit patent grant.
- **GPL-3.0** — guarantees core freedom and prevents proprietary forks, but conflicts with
  App Store distribution ambiguity, complicates Pro integration and deters some contributors
  and corporate adopters.
- **Dual MIT/Apache-2.0** — common for Rust libraries; no material benefit for an
  application and more complex to communicate.

## Consequences

- Positive: patent protection, permissive ecosystem, Pro/plugin compatibility, low friction.
- Negative: does not prevent a proprietary fork; relies on governance/owner commitment to keep
  the free core open; requires NOTICE/attribution hygiene.
- Not irreversible yet: before public release and external contributions, the license can
  still change. After that, changes require contributor consent.

## Owner approval (2026-12-24)

D-01 was approved by the project owner with these conditions:

- The core application and libraries use **Apache-2.0**.
- Future Pro components must remain compatible with the licensing strategy.
- Essential privacy, security and local inference remain available in the free core.
- Downloaded model weights retain their respective publishers' licenses.
- Third-party dependencies must undergo license compatibility checks.

## Compliance

Root `LICENSE`, Cargo SPDX metadata, NOTICE, in-app license screen, model license display,
CI license checks. Legal review recommended before public release.
