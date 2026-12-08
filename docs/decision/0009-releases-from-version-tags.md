# 0009. Releases from version tags

- Status: Accepted
- Date: 2026-12-08
- Affects: `.github/workflows/release.yml`

## Context

Installing `rhs` needs a Rust toolchain and a C compiler.

## Decision

Pushing a `v*` tag builds binaries for Linux, macOS and Windows and attaches them to a GitHub release. The tag must be `v` followed by the version in `Cargo.toml`, or nothing is built.

## Consequences

- Bump the version in `Cargo.toml` and `Cargo.lock` before tagging.
- The release does not run the tests, so tag a commit that passed CI.
- Linux binaries need the glibc of Ubuntu 22.04 or newer, so Alpine images still build from source.
