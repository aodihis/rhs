# rhs

Keep project secrets out of files.

A `.env` file holds your API keys in plain text. Anything that can read the folder can read them, including AI coding agents, and one careless commit publishes them.

`rhs` stores those values encrypted, outside the project, and hands them to your program only when it runs.

```
rhs init                      set up the project
rhs set STRIPE_KEY            type the value once, at a hidden prompt
rhs exec -- npm run dev       your program gets it as an environment variable
```

## What you get

- **No plain text in the project.** `rhs import .env` moves the keys you already have.
- **Write-only values.** No command or screen shows a stored value again.
- **Locked environments.** Real keys can need a passphrase, which an agent running as you does not have.
- **Servers and CI.** Export an encrypted bundle that only one machine can open.

## Limitations

- **An AI agent can still see your keys** by running a program that prints them, such as `rhs exec -- env`. `dev` and other open environments need no passphrase, so keep only test keys there.
- **A locked environment is only as safe as what you run with it.** Code an agent changed can print or send the keys once you enter the passphrase.
- **Not a hosted secret manager.** Keys stay on your machine and are not synced or shared.

See [what is protected](docs/overview/usage.md#what-is-protected) before trusting it with real keys.

## Install

Linux and macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/aodihis/rhs/main/scripts/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/aodihis/rhs/main/scripts/install.ps1 | iex
```

With Rust, which is also the way to install on Alpine or an older Linux:

```
cargo install --locked rhs-cli
```

## Docs

- [Usage](docs/overview/usage.md): getting started, environments and limits
- [Commands](docs/overview/commands.md): every command and option
- [Docker](docs/overview/docker.md): run containers on a server
- [GitHub Actions](docs/overview/github-actions.md): use keys in a workflow

## License

[MIT](LICENSE)
