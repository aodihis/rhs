# 0011. Package name

- Status: Accepted
- Date: 2026-12-08
- Affects: `Cargo.toml`, `src/main.rs`, `.github/workflows/release.yml`

## Context

The name `rhs` is taken on crates.io.

## Decision

The package is `rhs-cli`. The command and the library stay `rhs`.

## Consequences

- `cargo install rhs-cli` installs the `rhs` command.
- Cargo commands that pick a package use `rhs-cli`.
