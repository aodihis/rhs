# 0001. Module-driven structure

- Status: Accepted
- Date: 2026-12-07
- Affects: `src/`, [architecture rules](../rules/architecture.md)

## Context

The code needs a predictable place for each feature as it grows.

## Decision

Group code by what it does. Each module is a folder in `src/` with a `mod.rs`:

```
src/
  main.rs
  commands/
    mod.rs
    run.rs
```

## Consequences

- Related code stays together.
- A small module still gets a folder, so every module looks the same.
