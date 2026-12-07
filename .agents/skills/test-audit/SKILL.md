---
name: test-audit
description: Use when writing, changing or reviewing tests, or when asked to remove low-value or duplicate tests.
---

# Test audit

Aim for confidence, not for a number of tests.

## Before adding a test

1. What behaviour does it protect?
2. What realistic mistake would make it fail?
3. Why do existing tests not catch that already?
4. Does it need production code that only the test uses? If so, test at a real boundary instead.

A test for a bug must fail before the fix and pass after it.

## Do not write

- Tests without assertions.
- Expected values produced by the code under test.
- Tests that restate constants or configuration.
- Duplicates of another test.
- Tests that break under a refactor that keeps behaviour.

## Auditing existing tests

1. Pick one module.
2. Mark each test keep, rewrite, merge or delete, with the reason.
3. Show the list and wait for approval before deleting.
4. Apply it and run `cargo test --workspace`.
