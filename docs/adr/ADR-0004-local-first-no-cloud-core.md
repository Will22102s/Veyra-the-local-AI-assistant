# ADR-0004 — Local-First, No Cloud Dependency in the Essential Core

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect (product principle from brief)
- **Related:** [PRODUCT_REQUIREMENTS.md](../PRODUCT_REQUIREMENTS.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [NON_GOALS.md](../NON_GOALS.md)

## Context

"Private by design. Local by default." is the product's core promise. Cloud dependencies in
conversation, memory, tools, inference or pairing would contradict it and create account,
availability and data-governance obligations.

## Decision

- Essential assistant functionality (conversation, memory, tools, inference, host–client
  communication, pairing, storage) MUST work with no Veyra-operated cloud service and no user
  account.
- The only default outbound network access is **user-initiated model discovery/download**
  from an explicitly configured model source (Hugging Face first). The source is replaceable
  via the `ModelSource` port.
- No telemetry, analytics or crash upload by default. Diagnostics are user-initiated and
  redacted.
- Privacy and security capabilities remain in the free core edition; optional Pro features
  must not paywall them.
- Privacy claims must be limited to what the architecture can enforce (see
  SECURITY_RESEARCH §7.1).

## Alternatives considered

- Optional cloud sync/backup by default — rejected: expands threat model and contradicts
  positioning; may be added later as explicit opt-in with separate design.
- Cloud fallback when local model is missing — rejected: breaks local-first guarantee and
  surprises users.
- Telemetry for product improvement — rejected as default; any future diagnostics must be
  opt-in and redacted.

## Consequences

- Positive: trust, offline capability, no account system, simpler compliance.
- Negative: no cloud convenience features; model discovery depends on third-party source
  availability; support relies on user-provided diagnostics.
- Any future network integration requires an ADR and must be opt-in.

## Compliance

Network calls outside loopback must be auditable in code and documented. Tests must not
require network access by default. UI/marketing copy must follow the wording guidance.
