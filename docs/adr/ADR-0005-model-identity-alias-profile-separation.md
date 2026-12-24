# ADR-0005 — Separate Model Identity, Installation Display Name and Assistant Profile

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect
- **Related:** [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [MODEL_INTELLIGENCE_RESEARCH.md](../MODEL_INTELLIGENCE_RESEARCH.md)
- **Amended by:** [ADR-0005 Amendment 1](ADR-0005-amendment-1-model-role-in-identity.md) (adds `role` to the canonical identity tuple)

## Context

Users must be able to give installed models custom display names. Model identity must stay
immutable for deduplication, verification, provenance, benchmarking and protocol addressing.
Assistant personas/settings are a third, separate concern.

## Decision

Model three separate concepts:

1. **`ModelIdentity`** — immutable tuple (source, repo_id, revision SHA, artifact path,
   artifact SHA-256, format, architecture) hashed into `ModelIdentityId` (`mid_<sha256>`).
   Insert-only; never edited.
2. **`Installation`** — per-host record referencing an identity, carrying a user-editable
   `display_name`, `enabled`, `default_for` task profiles, local path reference and
   verification state. `InstallationId` is the protocol/selection handle.
3. **`AssistantProfile`** — persona/system instructions, default model routing (by
   `InstallationId`), tool policy and memory settings. Independent of model identity and
   display name.

Renaming changes only `display_name`. Removing an installation does not delete a shared
artifact unless explicitly requested. Display names are not unique and are never used for
lookup or deduplication.

## Alternatives considered

- One `models` table with a mutable `name` column — rejected: conflates identity and label;
  breaks dedup/provenance when renamed.
- Storing the display name in the artifact filename — rejected: breaks content addressing and
  verification.
- Using model identity as the user-facing name — rejected: unreadable technical strings.

## Consequences

- Positive: clear semantics, safe rename, stable provenance, profiles survive model changes.
- Negative: joins between installation and identity; UI must disambiguate duplicate display
  names using short identity/quantization.
- Protocol DTOs must carry both `installation_id` and `model_identity_id` where relevant.

## Compliance

Repository and contract tests must prove rename does not change identity and that shared
artifacts survive installation removal.
