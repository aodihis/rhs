# Architecture rules

```
src/      the application
xtask/    lint tooling, not imported by the application
docs/     decisions and rules
```

## Layout of `src/`

| Module      | Holds                                  |
| ----------- | -------------------------------------- |
| `commands/` | one file per command                   |
| `vault/`    | storage, encryption and key custody    |
| `project/`  | the `.rhs` file and folder confirmation |
| `tui/`      | terminal screens                       |
| `dotenv/`   | reading and editing `.env` files       |
| `prompt/`   | questions asked at the terminal        |

No code outside `vault/` touches the database or encryption, and nothing prints a value.

## Modules

See [0001](../decision/0001-module-driven-structure.md).

- A module is a folder in `src/` named after what it does, such as `commands/`.
- `mod.rs` declares the submodules and exposes what other modules use. Everything else stays private.
- Put each piece of behaviour in its own file, such as `commands/run.rs`.
- `main.rs` only wires modules together.
- Create a module when there is code to put in it, not before.
