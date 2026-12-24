# ADR-0005 Amendment 1 — Model Role in the Canonical Model Identity

- **Status:** Accepted (amends ADR-0005; Phase 0 closure review correction)
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect
- **Amends:** [ADR-0005](ADR-0005-model-identity-alias-profile-separation.md)
- **Related:** [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md), [STORAGE_DESIGN.md](../STORAGE_DESIGN.md), [MODEL_SELECTION_AND_ONBOARDING.md](../MODEL_SELECTION_AND_ONBOARDING.md), [ADR-0015](ADR-0015-model-intelligence-responsibility-separation.md), [ADR-0018](ADR-0018-phase1-model-selection-contract-subset.md)

## Context

ADR-0005 (Accepted) defined the immutable `ModelIdentity` tuple as `source, repo_id,
revision, artifact_path, artifact_sha256, format, architecture`, hashed into
`ModelIdentityId`. The Model Intelligence & Selection addendum introduced `ModelRole`
(`llm`, `stt`, `tts`, `embedding`, future `vision_projector`) and updated
`INTERFACE_CONTRACTS.md`, `STORAGE_DESIGN.md` and `MODEL_SELECTION_AND_ONBOARDING.md` to
include `role` in the canonical tuple. That contradicts accepted ADR-0005 without an
amendment and would produce two different `mid_<sha256>` values for the same artifact.

## Decision

Include **`role`** and the **artifact manifest hash** in the canonical `ModelIdentity` tuple:

`source | repo_id | revision | artifact_path | artifact_sha256 | artifact_manifest_sha256 | format | role | architecture`

`ModelIdentityId` (`mid_<sha256>`) is computed from this tuple. The `role` is the artifact's
primary functional role (`llm`, `stt`, `tts`, `embedding`; `vision_projector` when added).
`artifact_manifest_sha256` hashes the canonical list of all artifacts (primary weights,
split shards, tokenizer/config files, projector) so multi-file models verify and deduplicate
as one identity. `artifact_sha256` remains required for a verified identity; pre-download
estimates use a `CandidateRef` rather than a `ModelIdentity` (see ADR-0018). Hash provenance
(`publisher_lfs` vs `locally_computed`) is stored as identity metadata and does not change
the tuple.

## Consequences

- Same bytes used under a different role produce a different `ModelIdentityId` (intended:
  role-specific capability, compatibility and selection are part of identity).
- `PROJECT_BRIEF.md` glossary, `PRODUCT_REQUIREMENTS.md` FR-MODEL-01, `INTERFACE_CONTRACTS.md`,
  `STORAGE_DESIGN.md` and `MODEL_SELECTION_AND_ONBOARDING.md` must agree on the tuple.
- ADR-0005's separation of identity, installation/display name and assistant profile is
  unchanged.

## Compliance

`P1-M1-01` canonical identity hash tests must use the amended tuple; repository UNI
constraint includes `role`; changing role creates a new identity rather than mutating one.
