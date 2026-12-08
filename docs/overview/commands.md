# Commands

| Command | Does |
| --- | --- |
| [`rhs init`](#rhs-init) | Set up the project in this folder |
| [`rhs`](#rhs) | Manage keys in the terminal |
| [`rhs set`](#rhs-set) | Store a key |
| [`rhs unset`](#rhs-unset) | Delete a key |
| [`rhs import`](#rhs-import) | Move keys from a `.env` file |
| [`rhs exec`](#rhs-exec) | Run a program with the keys |
| [`rhs env add`](#rhs-env-add) | Add an environment |
| [`rhs keygen`](#rhs-keygen) | Create a key pair for a server |
| [`rhs export`](#rhs-export) | Encrypt an environment for a server |

`set`, `unset`, `import`, `exec` and `export` take `-e`, `--env <ENV>`, which defaults to `dev`.

`rhs --help`, `rhs help <COMMAND>` and `rhs <COMMAND> --help` print help. `rhs --version` prints the version.

Questions and hidden prompts need a person at a terminal, so they fail in scripts and CI.

## rhs init

```
rhs init
```

Creates `.rhs`, which holds only a project id, and the `dev` environment. If the folder has a `.gitignore`, `.rhs` is added to it.

In a folder that already has `.rhs`, it registers that project on this machine instead.

## rhs

```
rhs
```

Opens the key manager on `dev`. Values are never shown.

| Key | Does |
| --- | --- |
| `↑` `↓` or `k` `j` | Move |
| `n` | New key |
| `e` | Replace the value |
| `d` | Delete, after `y` |
| `Tab` | Next environment |
| `Enter` / `Esc` | Save or cancel what you are typing |
| `q`, `Esc` or `Ctrl+C` | Quit |

## rhs set

```
rhs set STRIPE_KEY
rhs set STRIPE_KEY -e prod
```

Asks for the value at a hidden prompt, and replaces any stored one. The value cannot be given as an argument, so it stays out of your shell history. It asks before replacing a value with nothing.

A name uses letters, digits and `_`, and does not start with a digit. A value is one line; use `import` for several. Storing needs no passphrase, even in a locked environment.

## rhs unset

```
rhs unset STRIPE_KEY
rhs unset STRIPE_KEY -e prod
```

Deletes the key at once, without asking.

## rhs import

```
rhs import              reads .env
rhs import .env.local -e prod
```

Shows the keys in the file. `Space` picks one, `a` picks all, `Enter` imports and `Esc` cancels. A picked key replaces a stored one of the same name.

Afterwards it asks whether to remove the imported keys from the file.

Entries with an unsupported name, or using `$` outside single quotes, stay in the file. Add those with `rhs set`.

## rhs exec

```
rhs exec pnpm run dev
rhs exec -e prod ./server
rhs exec --bundle prod.rhsb --key /etc/rhs/key ./server
```

Runs the program with each key as an environment variable, replacing any variable of the same name. The exit code is the program's. A locked environment asks for its passphrase.

Put options of `rhs` before the program. In `rhs exec pnpm run dev -e prod`, `-e prod` goes to `pnpm`, and the keys come from `dev`.

Your shell reads `&&` and `|` before `rhs` does. To give the keys to a whole line, run a shell:

```
rhs exec sh -c "pnpm build && pnpm start"
rhs exec cmd /c "pnpm build && pnpm start"     Windows
```

| Option | Does |
| --- | --- |
| `--bundle <FILE>` | Read an exported bundle instead of the vault |
| `--key <FILE>` | Private key that opens the bundle |

`--bundle` and `--key` go together, and need no `.rhs` or vault. They cannot be combined with `-e`.

## rhs env add

```
rhs env add prod
rhs env add staging --open
```

Adds an environment locked with a passphrase of at least 8 characters. A forgotten passphrase cannot be recovered.

`--open` skips the passphrase and unlocks through the OS keychain. A name uses `a-z`, `0-9`, `-` and `_`.

## rhs keygen

```
rhs keygen -o ci.key > ci.pub
```

Writes a new private key and prints its public key. `-o`, `--output` defaults to `/etc/rhs/key`. An existing file is never overwritten.

## rhs export

```
rhs export -e prod --to server.pub -o prod.rhsb
```

Encrypts an environment so that only the holder of the matching private key can read it.

| Option | Does |
| --- | --- |
| `--to <FILE>` | Public key from `keygen` |
| `-o`, `--output <FILE>` | Bundle to write |

See [Docker](docker.md) and [GitHub Actions](github-actions.md).

## Where keys are stored

Encrypted, in `vault.db` in your user data folder:

| System | Folder |
| --- | --- |
| Linux | `~/.local/share/rhs` |
| macOS | `~/Library/Application Support/rhs` |
| Windows | `%APPDATA%\rhs\data` |
