# GitHub Actions

`rhs set` needs a person at a terminal, so a workflow cannot store keys. Instead, give the workflow its own private key and an encrypted bundle it can open.

## 1. Create a key for the workflow

On your machine, in the project folder:

```sh
rhs keygen -o ci.key > ci.pub
gh secret set RHS_KEY < ci.key
rm ci.key
```

In PowerShell, use `Get-Content ci.key | gh secret set RHS_KEY` for the second line.

This stores the private key as the repository secret `RHS_KEY`. You can also paste it under **Settings → Secrets and variables → Actions**.

## 2. Export and commit the bundle

```sh
rhs export -e prod --to ci.pub -o ci.rhsb
git add ci.pub ci.rhsb
git commit -m "Add the keys for CI"
```

Put only the keys the workflow needs in the environment you export, for example one made with `rhs env add ci`.

## 3. Use it in a workflow

```yaml
name: Deploy

on:
  push:
    branches: [main]

jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - run: cargo install --locked --git https://github.com/aodihis/rhs rhs-cli

      - name: Deploy with the keys
        env:
          RHS_KEY: ${{ secrets.RHS_KEY }}
        run: rhs exec --bundle ci.rhsb --key <(printf %s "$RHS_KEY") -- ./deploy.sh
```

Replace `./deploy.sh` with your command. It receives each key as an environment variable. `<(...)` passes the private key without writing it to a file, and needs `bash`.

## Good to know

- After changing a key, export and commit `ci.rhsb` again.
- GitHub masks `RHS_KEY` in logs, but not the values inside the bundle. Do not print them.
- Whoever has `RHS_KEY` can open every `ci.rhsb` in the git history. If it leaks, replace the keys at their providers, not only `RHS_KEY`.
- Pull requests from forks do not receive repository secrets.
- `cargo install` compiles `rhs` on every run.
