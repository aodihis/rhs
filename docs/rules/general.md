# General rules

Keep it pragmatic and as simple as possible.

## Commands

| Command                  | Purpose                                   |
| ------------------------ | ----------------------------------------- |
| `cargo fmt --all`        | Format                                    |
| `cargo lint`             | Format check, Clippy and the custom rules |
| `cargo test --workspace` | Run the tests                             |
| `cargo coverage`         | Run the tests and check coverage          |

## Lint rules

The custom rules live in `xtask/`. See [0002](../decision/0002-custom-lint-rules-in-xtask.md).

- **Comments:** only `///` on a `fn`, `struct` or `trait`, at most 25 words.
- **State:** no `static`.
- **Casts:** no chained `as`.
- **Spacing:** blank lines between items and between logical groups of statements.
- **Clippy:** no `unsafe`, `unwrap`, `expect`, `todo!`, `unimplemented!`, `dbg!` or `#[allow]`. Tests may use `unwrap` and `expect`.

## Coverage

Line coverage of `src/` must be at least 80% in total. CI enforces it. See [0007](../decision/0007-minimum-test-coverage.md).

`cargo coverage` needs `cargo-llvm-cov` and a toolchain with the profiler runtime, which `windows-gnu` lacks.

## Changelog

A change that users can notice adds a line to `CHANGELOG.md`, in the same change. Tests, CI and refactoring need none.

- Put it under `## Unreleased` at the top, adding that heading if it is missing.
- Group lines under `### Added`, `### Changed`, `### Fixed` or `### Removed`.
- When releasing, rename `Unreleased` to the version and date, in the change that bumps the version.

## Commits

A subject line, then `*` bullets for each change. Prefix the subject with `(FIX)` for bug fixes.
