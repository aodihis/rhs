# 0006. Tests replace the keychain

- Status: Accepted
- Date: 2026-12-08
- Affects: `Cargo.toml`, `src/lib.rs`, `src/vault/`, `tests/`

## Context

Tests must not touch the user's keychain, and CI has none. End-to-end tests run the binary, so an in-memory fake cannot reach it.

## Decision

The `test-keys` feature adds a file-backed key store, used when `RHS_TEST_KEYS` names a folder. Only the dev-dependency of `rhs` on itself turns it on. `src/lib.rs` exposes the modules to `tests/integration/`. `tests/e2e/` drives the binary through `portable-pty`.

## Consequences

- Release builds and `cargo install` cannot use the file store.
- A binary built by `cargo test` or `cargo lint` includes it.
- The real keychain is not covered by tests.
