# 0004. Age encryption and OS keychain

- Status: Superseded
- Date: 2026-12-07
- Affects: `src/vault/`, `Cargo.toml`
- Superseded by: [0008](0008-empty-values-are-not-encrypted.md)

## Context

Secrets need encryption at rest without home-made cryptography.

## Decision

Use the `age` crate with its post-quantum keys. Each environment has a key pair, and values in SQLite are encrypted to the public key. The private key lives in the OS keychain, or in SQLite encrypted with a passphrase.

## Consequences

- Storing a value never needs a passphrase.
- Key names are readable in the database; values are not.
- Public keys are long, so `export --to` takes a file.
- An open environment needs an OS keychain, which headless servers lack.
