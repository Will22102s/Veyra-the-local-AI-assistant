# ADR-0008 — Documentation and Knowledge Governance

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** Phase 0 architect (workflow adopted from the established project convention)
- **Related:** [AGENTS.md](../../AGENTS.md), [ENGINEERING_CONVENTIONS.md](../ENGINEERING_CONVENTIONS.md), [Home.md](../Home.md), [ADR_INDEX.md](../ADR_INDEX.md)

## Context

The project needs a durable, model-independent way to keep requirements, architecture,
research and decisions consistent across sessions and agents. The established workflow uses
`AGENTS.md`, a project-local Obsidian vault under `docs/`, ADRs, and optional Graphify
knowledge graph tooling.

## Decision

- `docs/` is the canonical, hand-written knowledge base and the Obsidian vault; `docs/Home.md`
  is the navigation entry point.
- `AGENTS.md` is the agent contract; `opencode.json` loads `docs/agent-context.md`.
- Significant decisions are ADRs in `docs/adr/` indexed by `docs/ADR_INDEX.md`; unresolved
  choices live in `docs/OPEN_DECISIONS.md`; assumptions in `docs/ASSUMPTIONS.md`.
- Each authoritative topic has exactly one document (doc map in `AGENTS.md`); other notes
  link to it instead of duplicating.
- Research records verified facts vs estimates vs opinions and cites sources with dates.
- Graphify output stays in gitignored `graphify-out/`; generated files are never hand-edited
  or copied into docs. Obsidian workspace/plugin state is local and gitignored; portable
  vault config is tracked.
- Every phase ends with the completion checklist (verification, doc sync, ADR sync, Obsidian
  sync, Graphify refresh when code exists, status update, honest report).
- Project instructions are model-independent and must not modify global OpenCode config or
  other projects.

## Alternatives considered

- Wiki/external docs — rejected: not in-repo, drifts from code, not versioned with changes.
- ADRs only, no narrative docs — rejected: research and architecture need explanation, not
  only decisions.
- Rely on chat history — rejected: not durable, not reviewable.

## Consequences

- Positive: durable context, reviewable decisions, consistent agent behavior.
- Negative: documentation maintenance cost; requires discipline to update in the same change.
- Stale docs are treated as defects.

## Compliance

The Phase completion checklist in AGENTS.md is mandatory. A change that alters behavior
without updating the authoritative document is incomplete.
