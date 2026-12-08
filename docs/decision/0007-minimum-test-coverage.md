# 0007. Minimum test coverage

- Status: Accepted
- Date: 2026-12-08
- Affects: `.cargo/config.toml`, `.github/workflows/ci.yml`

## Context

Nothing stops new code from arriving without tests.

## Decision

`cargo coverage` runs `cargo-llvm-cov` and fails below 80% line coverage, counted over the whole application. `xtask/` is not counted. CI runs it in place of `cargo test`.

## Consequences

- A single file may be below 80% while the total passes.
- `windows-gnu` cannot measure coverage, so those machines rely on CI.
