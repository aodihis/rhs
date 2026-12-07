# 0003. Servers receive encrypted bundles

- Status: Accepted
- Date: 2026-12-07
- Affects: `src/commands/`, `src/vault/bundle.rs`, `README.md`

## Context

Environment variables in a container config are visible through `docker inspect`. Servers restart without anyone to type a passphrase.

## Decision

A server holds its own private key. `rhs export` encrypts an environment for it, and `rhs exec --bundle` decrypts it as the container starts.

## Consequences

- `docker inspect` shows no values.
- A changed key needs a new export.
- Root on the server can still read the keys.
