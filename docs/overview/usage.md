# Usage

## Everyday commands

See [all commands](commands.md) for every option.

```
rhs init                      create .rhs (holds only a project id)
rhs set STRIPE_KEY            asks for the value
rhs unset STRIPE_KEY
rhs                           manage keys in the terminal
rhs import .env               pick keys to store, optionally removing them from the file
rhs exec -- npm run dev       run with the keys as environment variables
```

If the folder has a `.gitignore`, `init` adds `.rhs` to it when creating the file. A new clone or worktree then has no `.rhs`: copy it over to reach the same keys, and confirm the folder when asked. Running `rhs init` there without it starts an empty project.

A value can be empty; the screen then shows the key with nothing beside it, and `set` asks before replacing a value with nothing. `set` and the terminal screen take single-line values; use `import` for multi-line ones. `import` leaves in the file any value that uses `$` outside single quotes, so add those with `rhs set`.

## Environments

`dev` is created by `init` and unlocks through the OS keychain without a prompt. Add a locked one for real keys:

```
rhs env add prod              asks for a passphrase
rhs set STRIPE_KEY -e prod
rhs exec -e prod -- ./server  asks for the passphrase
```

Add `--open` to `env add` to skip the passphrase.

## What is protected

- **Locked environments** cannot be decrypted without the passphrase, including by AI agents running as you.
- **Open environments** can be read by anything running as you, for example with `rhs exec env`. Use them for test keys.
- A program started by `rhs exec` can read and print its keys, so whoever sees its output sees them. This includes an AI agent that runs it, or whose code you run.
- Anything that can change files as you can tamper with the vault, and root can read memory.
- A forgotten passphrase cannot be recovered.
