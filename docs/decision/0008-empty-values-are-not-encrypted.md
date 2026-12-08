# 0008. Empty values are not encrypted

- Status: Accepted
- Date: 2026-12-08
- Affects: `src/vault/`, `Cargo.toml`

## Context

Secrets need encryption at rest without home-made cryptography. The screen must know which values are empty without unlocking an environment.

## Decision

Use the `age` crate with its post-quantum keys. Each environment has a key pair, and values in SQLite are encrypted to the public key. An empty value is stored as an empty blob instead. The private key lives in the OS keychain, or in SQLite encrypted with a passphrase.

## Consequences

- Storing a value never needs a passphrase.
- Key names and which values are empty are readable in the database; other values are not.
- Public keys are long, so `export --to` takes a file.
- An open environment needs an OS keychain, which headless servers lack.
