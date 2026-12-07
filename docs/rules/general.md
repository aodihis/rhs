# General rules

Keep it pragmatic and as simple as possible.

## Commands

| Command                  | Purpose                                   |
| ------------------------ | ----------------------------------------- |
| `cargo fmt --all`        | Format                                    |
| `cargo lint`             | Format check, Clippy and the custom rules |
| `cargo test --workspace` | Run the tests                             |

## Lint rules

The custom rules live in `xtask/`. See [0002](../decision/0002-custom-lint-rules-in-xtask.md).

- **Comments:** only `///` on a `fn`, `struct` or `trait`, at most 25 words.
- **State:** no `static`.
- **Casts:** no chained `as`.
- **Spacing:** blank lines between items and between logical groups of statements.
- **Clippy:** no `unsafe`, `unwrap`, `expect`, `todo!`, `unimplemented!`, `dbg!` or `#[allow]`. Tests may use `unwrap` and `expect`.

## Commits

A subject line, then `*` bullets for each change. Prefix the subject with `(FIX)` for bug fixes.
