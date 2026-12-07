# 0001. Secrets are write-only

- Status: Accepted
- Date: 2026-12-07
- Affects: `src/commands/`, `src/tui/`

## Context

A value shown on screen can be read by people, logs and AI agents.

## Decision

No command or screen prints a stored value. Values are entered at a hidden prompt or imported from a file, never passed as an argument. A value can be replaced or deleted.

## Consequences

- To use a value, run a program with `rhs exec`.
- A lost value must be issued again by its provider.
