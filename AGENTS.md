# AGENTS.md

Constraints for working in this repository.

## Simplicity

- Keep everything dead simple.
- Do not write what the standard library or an established crate already covers.
- Do not add abstractions, options or error handling that nothing uses yet.
- Change only what the task needs.

## Comments

- Only add `///` above a function, struct or trait, with at most 25 words.
- Do not add comments when fixing code.
- Keep them generic. Do not mention a bug, ticket, request or earlier version.

## Docs

- Before changing code, read `docs/rules/`.
- Do not contradict an `Accepted` decision in `docs/decision/` or `docs/product/`. Ask first.
- Record a new decision as a new file, using the template in `docs/README.md`.
- Do not rewrite an accepted decision. Add a new one and mark the old one `Superseded`.
- Change a rule only when the user asks. Never to make your change pass.
- If the docs and the code disagree, say so.

## Before finishing

- Run `cargo fmt --all`, `cargo lint` and `cargo test --workspace`. All must pass.
- Keep line coverage at 80% or above, checked by `cargo coverage`. Do not lower it or exclude files to pass.
- Do not disable a lint rule to get around it.
- Update `CHANGELOG.md` as `docs/rules/general.md` describes.
- Report anything you skipped or could not verify.

## Git

- Commit or push only when asked.
- Use the commit format in `docs/rules/general.md`.
