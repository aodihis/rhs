# 0004. Values can be empty

- Status: Superseded
- Date: 2026-12-08
- Affects: `src/vault/`, `src/tui/`, `src/commands/`, `README.md`
- Superseded by: [0005](0005-confirm-before-set-empties-a-value.md)

## Context

Programs use variables that are set but empty, and `.env` files hold them.

## Decision

A value can be empty. `set`, the terminal screen and `import` accept one. The screen lists its key without a mask. An empty value is stored as an empty blob, not encrypted.

## Consequences

- Anyone who can read the database can tell which values are empty.
- Pressing Enter on nothing while updating a key empties it. Esc cancels.
