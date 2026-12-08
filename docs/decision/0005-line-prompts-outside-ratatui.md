# 0005. Line prompts outside ratatui

- Status: Accepted
- Date: 2026-12-08
- Affects: `Cargo.toml`, `src/`

## Context

The application needs a terminal interface and local storage. Single-line questions do not need a full screen.

## Decision

Use `ratatui` for full screens and `rusqlite` for SQLite, with its `bundled` feature. Use `rpassword` for hidden line input and the standard library for other line prompts.

## Consequences

- Full screens go through `ratatui` and its `crossterm` re-export.
- Line editing is not written by hand.
- SQLite is compiled into the binary, so users install nothing extra.
- Building needs a C compiler.
