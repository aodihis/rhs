# 0005. Confirm before `set` empties a value

- Status: Accepted
- Date: 2026-12-08
- Affects: `src/vault/`, `src/tui/`, `src/commands/`, `README.md`

## Context

Programs use variables that are set but empty, and `.env` files hold them. Input at a hidden prompt cannot be seen, so a failed paste looks like any other entry.

## Decision

A value can be empty. `set`, the terminal screen and `import` accept one. The screen lists its key without a mask. `set` asks before an empty value replaces one that is not empty.

## Consequences

- Pressing Enter on nothing while updating a key in the screen empties it. Esc cancels.
- An empty value is stored unencrypted. See [engineering 0008](../decision/0008-empty-values-are-not-encrypted.md).
