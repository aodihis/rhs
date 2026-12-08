# 0010. Install scripts

- Status: Accepted
- Date: 2026-12-08
- Affects: `install.sh`, `install.ps1`, `README.md`

## Context

Building `rhs` needs a Rust toolchain and a C compiler.

## Decision

`install.sh` and `install.ps1` download the binary of the latest [release](0009-releases-from-version-tags.md) into a folder of the current user. They need no administrator rights and do not change `PATH`.

## Consequences

- The scripts work only once a release exists.
- Release file names are part of the contract. Changing them breaks the scripts.
- Downloads are protected by HTTPS only; releases publish no checksums.
