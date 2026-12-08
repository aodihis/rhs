# 0003. Ratatui and SQLite

- Status: Superseded
- Date: 2026-12-07
- Affects: `Cargo.toml`, `src/`
- Superseded by: [0005](0005-line-prompts-outside-ratatui.md)

## Context

The application needs a terminal interface and local storage.

## Decision

Use `ratatui` for the interface and `rusqlite` for SQLite, with its `bundled` feature.

## Consequences

- Terminal input and output go through `ratatui` and its `crossterm` re-export.
- SQLite is compiled into the binary, so users install nothing extra.
- Building needs a C compiler.
