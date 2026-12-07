# Architecture rules

```
src/      the application
xtask/    lint tooling, not imported by the application
docs/     decisions and rules
```

## Modules

See [0001](../decision/0001-module-driven-structure.md).

- A module is a folder in `src/` named after what it does, such as `commands/`.
- `mod.rs` declares the submodules and exposes what other modules use. Everything else stays private.
- Put each piece of behaviour in its own file, such as `commands/run.rs`.
- `main.rs` only wires modules together.
- Create a module when there is code to put in it, not before.
