---
name: unit-testing
description: Use when writing or changing Rust tests. Covers where tests live, what to assert and how to replace collaborators. Use together with the test-audit skill.
---

# Unit testing

Check the [test-audit](../test-audit/SKILL.md) gate before adding a test.

## Where tests live

- Unit tests go in `#[cfg(test)] mod tests` at the bottom of the file they test.
- Tests of the program from the outside go in `tests/`.

## Writing a test

- Call the code once through its interface and assert the result or the error.
- Name the test after the behaviour, such as `rejects_empty_input`.
- Put similar cases in one table-driven test.
- Prefer real values. For pure functions, replace nothing.
- To replace a collaborator, pass it in as an argument and hand the test a small fake.
- Ask before adding a mocking or testing crate.

## Running

```
cargo test --workspace
cargo test name_of_test
```
