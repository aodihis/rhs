# Changelog

Changes that users can notice, newest first.

## 0.1.1 - 2026-12-08

### Added

- The install scripts ask whether to add `rhs` to your `PATH`.
- `--help` describes every argument and shows examples.
- A command reference in the docs.

### Changed

- The install scripts moved to `scripts/`, so their old links no longer work.
- After `import` removes keys from a file, it prints only `Removed.`.

## 0.1.0 - 2026-12-08

First release.

### Added

- Encrypted secrets for each project, never shown again once stored.
- `init`, `set`, `unset`, `import` and a terminal screen to manage keys.
- `exec` to run a program with the keys as environment variables.
- Environments, opened through the OS keychain or locked with a passphrase.
- `keygen`, `export` and `exec --bundle` for servers and CI.
- Binaries for Linux, macOS and Windows, with install scripts.
- The `rhs-cli` package on crates.io, which installs the `rhs` command.
- MIT license.
