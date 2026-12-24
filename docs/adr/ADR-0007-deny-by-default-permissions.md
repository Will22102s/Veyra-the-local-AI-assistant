# ADR-0007 — Deny-by-Default Permissions and Explicit Security Boundaries

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect
- **Related:** [THREAT_MODEL.md](../THREAT_MODEL.md), [SECURITY_RESEARCH.md](../SECURITY_RESEARCH.md), [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md)

## Context

Veyra is an assistant that can read files, use the clipboard, run tools and control a host on
a local network. Prompt injection and model errors make "trust the model" unacceptable.
The brief requires that the assistant never receives unrestricted system access and that
sensitive operations need explicit permission.

## Decision

- **Tools are explicit and registered in code** with JSON schema, required permissions, risk
  level, reversibility and audit metadata. No dynamic loading of untrusted tool code in the
  core.
- **Deny by default.** Every tool call is authorized through `PermissionGate` against a
  scoped grant or an explicit per-call approval. Denials return structured tool errors.
- **Model output is untrusted.** Arguments are schema-validated; output is never executed
  directly; tool outputs and retrieved content are treated as untrusted input.
- **Inference sidecar is loopback-only** with a per-launch bearer token; built-in server
  tools, web UI, MCP proxy and CORS are disabled.
- **Model artifacts are verified** (pinned revision, SHA-256, format allowlist, no pickle)
  and parsed defensively.
- **Client access is scoped per device**; host admin and device management are restricted to
  the local admin by default.
- **Sensitive data** is redacted from logs; diagnostics are user-initiated.
- **Phase 1 ships no shell or destructive file-write tool**; any risky tool requires its own
  design and security review.

## Alternatives considered

- Allow-all tools with a warning — rejected: violates product principle, high impact.
- Rely on system prompt instructions to avoid dangerous actions — rejected: prompt injection
  defeats this.
- OS sandbox only, no permission model — rejected: sandboxes are inconsistent across
  platforms and do not express user intent; sandboxing is defense in depth.

## Consequences

- Positive: bounded blast radius, auditable actions, clear user control.
- Negative: more UX friction (permission prompts), more implementation work, some tasks
  require user interaction.
- Every new tool or trust boundary requires tests and a threat-model update.

## Compliance

Security tests for permission allow/deny/timeout/revoke, path containment, schema validation
and sidecar loopback binding are required before the related feature ships.
