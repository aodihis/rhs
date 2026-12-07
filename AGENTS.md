# AGENTS.md

## Code

- Keep it as simple as possible. Do not add abstractions, options or error handling that nothing uses yet.
- Do not add a dependency without a reason the user can see.
- Do not disable or edit a lint rule to make a change pass. Change a rule only when the user asks.

## Comments

- Only a `fn`, `struct` or `trait` takes a doc comment (`///`). Write no other comments.
- Add one only when the name and signature do not say enough.
- A description is at most 50 words on a `fn` and 15 on a `struct` or `trait`.
- State what is true now. Do not narrate changes, bugs or the request that led to the code.

## Before finishing

- Run `cargo fmt --all`, then `cargo lint`. It must pass.
- Run `cargo test --workspace`.
- Report anything you skipped or could not verify.

## Git

- Commit only when asked. Never push without being asked.
