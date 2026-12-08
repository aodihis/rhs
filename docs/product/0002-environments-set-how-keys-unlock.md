# 0002. Environments set how keys unlock

- Status: Accepted
- Date: 2026-12-07
- Affects: `src/vault/`, `src/commands/`

## Context

A passphrase on every run slows development. Without one, anything running as the user can read the keys.

## Decision

A project has environments. `dev` is open: it unlocks through the OS keychain. An added environment is locked with a passphrase unless created with `--open`.

## Consequences

- Daily work needs no typing.
- Real keys belong in locked environments.
- A folder using a project for the first time must be confirmed at a terminal.
