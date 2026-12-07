# 0002. Custom lint rules in xtask

- Status: Accepted
- Date: 2026-12-07
- Affects: `xtask/`, `.cargo/config.toml`, `.github/workflows/ci.yml`, [general rules](../rules/general.md)

## Context

Some code style rules are not covered by rustfmt or Clippy, and stable Rust has no lint plugins.

## Decision

Write those rules in an `xtask` crate. `cargo lint` runs the format check, Clippy and the custom rules.

## Consequences

- One command checks everything, locally and in CI.
- The rules are ours to maintain.
- The lexer dependency is pinned and must match the compiler, so CI pins the Rust version.
