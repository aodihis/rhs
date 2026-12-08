# 0012. Install scripts offer to set PATH

- Status: Accepted
- Date: 2026-12-08
- Affects: `scripts/`, `README.md`

## Context

A binary outside `PATH` cannot be run by name. Editing `PATH` without asking changes the user's setup.

## Decision

`scripts/install.sh` and `scripts/install.ps1` download the binary of the latest [release](0009-releases-from-version-tags.md) into a folder of the current user, without administrator rights. If that folder is not on `PATH`, they ask before adding it. Without an answer, or without a terminal, `PATH` is left alone.

## Consequences

- The scripts work only once a release exists.
- Release file names and script paths are part of the contract. Changing them breaks installing.
- Downloads are protected by HTTPS only; releases publish no checksums.
