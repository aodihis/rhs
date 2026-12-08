# rhs

Keep project secrets out of files. Values are stored encrypted, never shown again, and passed to your program when it runs.

## Use

```
rhs init                      create .rhs (holds only a project id)
rhs set STRIPE_KEY            asks for the value
rhs unset STRIPE_KEY
rhs                           manage keys in the terminal
rhs import .env               pick keys to store, optionally removing them from the file
rhs exec -- npm run dev       run with the keys as environment variables
```

If the folder has a `.gitignore`, `init` adds `.rhs` to it when creating the file. A new clone or worktree then has no `.rhs`: copy it over to reach the same keys, and confirm the folder when asked.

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
- A program started by `rhs exec` can read and print its keys.
- Anything that can change files as you can tamper with the vault, and root can read memory.
- A forgotten passphrase cannot be recovered.

## Docker on a server

`env_file` and `environment:` keep values in the container config, which `docker inspect` shows. Instead, `rhs` decrypts inside the container just before your app starts.

Add `rhs` to your image:

```dockerfile
FROM rust:1.99-alpine AS rhs
RUN apk add --no-cache build-base
RUN cargo install --locked --git https://github.com/aodihis/rhs rhs

FROM node:24-alpine
COPY --from=rhs /usr/local/cargo/bin/rhs /usr/local/bin/rhs
USER 1000
```

Once on the server, create its key and let only the container user read it:

```
docker run --rm --user 0 -v /etc/rhs:/etc/rhs your-image rhs keygen > server.pub
docker run --rm --user 0 -v /etc/rhs:/etc/rhs your-image chown 1000 /etc/rhs/key
```

On your machine, encrypt for that server and copy the result over:

```
rhs export -e prod --to server.pub -o prod.rhsb
```

Compose:

```yaml
services:
  app:
    image: your-image
    entrypoint: ["rhs", "exec", "--bundle", "/run/secrets/bundle", "--key", "/run/secrets/key", "--"]
    command: ["node", "server.js"]
    secrets: [key, bundle]
secrets:
  key: { file: /etc/rhs/key }
  bundle: { file: ./prod.rhsb }
```

Setting `entrypoint` replaces the one in the image, so `command` must name the whole program. Export again after changing a key. Anyone with root or Docker access on the server can still read the keys.
