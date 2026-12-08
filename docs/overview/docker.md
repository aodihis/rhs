# Docker on a server

`env_file` and `environment:` keep values in the container config, which `docker inspect` shows. Instead, `rhs` decrypts inside the container just before your app starts.

## 1. Add `rhs` to your image

```dockerfile
FROM rust:1.99-alpine AS rhs
RUN apk add --no-cache build-base
RUN cargo install --locked --git https://github.com/aodihis/rhs rhs-cli

FROM node:24-alpine
COPY --from=rhs /usr/local/cargo/bin/rhs /usr/local/bin/rhs
WORKDIR /app
COPY . .
USER 1000
```

## 2. Create the server's key

Once, on the server. Only the container user can read it.

```sh
docker run --rm --user 0 -v /etc/rhs:/etc/rhs your-image rhs keygen > server.pub
docker run --rm --user 0 -v /etc/rhs:/etc/rhs your-image chown 1000 /etc/rhs/key
```

Copy `server.pub` to your machine. It is not secret.

## 3. Export the keys

On your machine, in the project folder:

```sh
rhs export -e prod --to server.pub -o prod.rhsb
```

Copy `prod.rhsb` to the server, next to your Compose file.

## 4. Start the app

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

Setting `entrypoint` replaces the one in the image, so `command` must name the whole program.

## Good to know

- Export again after changing a key, then recreate the container.
- Anyone with root or Docker access on the server can still read the keys.
