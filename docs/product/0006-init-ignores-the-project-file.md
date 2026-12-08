# 0006. `init` ignores the project file

- Status: Accepted
- Date: 2026-12-08
- Affects: `src/project/`, `src/commands/init.rs`, `README.md`

## Context

`.rhs` names a project in one person's vault, so it is easily committed by accident.

## Decision

When `init` creates `.rhs` and the same folder has a `.gitignore`, it adds `.rhs` to it. It does not create a `.gitignore`, and leaves one that already names `.rhs`, including `!.rhs`, unchanged.

## Consequences

- A clone of such a repository has no `.rhs`.
- To share a project through the repository, remove the line from `.gitignore`.
