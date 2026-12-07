---
name: review-fix
description: Review changed code, then fix the confirmed findings and verify. Use when the user asks to review, audit or check recent changes, a branch, a PR or "what I just wrote".
---

# Review and fix

Findings come before fixes. Never fix what was not confirmed. `AGENTS.md` takes precedence over anything here.

## Steps

1. **Scope.** Review uncommitted changes (`git diff HEAD`, plus untracked files). If the tree is clean, review `git diff main...HEAD`. Do not review the whole repository.
2. **Read** `docs/rules/`, the accepted decisions, and the callers and tests of changed code.
3. **Review** through each lens below.
4. **Confirm** each finding by naming the input or state that goes wrong. Mark it `Plausible` if you could not check it.
5. **Report**, most severe first. Stop here if the user asked only for a review.
6. **Fix** the confirmed findings with the smallest diff. Ask first before changing behaviour or a public interface beyond the finding.
7. **Verify** with `cargo lint` and `cargo test --workspace`.

## Lenses

- **Security:** untrusted input reaching a shell command or file path, secrets in code or logs, risky new dependencies.
- **Correctness:** wrong conditions, off-by-one errors, unhandled empty values, swallowed errors, casts that truncate, panics from indexing or slicing.
- **Performance:** only costs that grow with input size, such as needless clones or collects in loops.
- **Reliability:** partial writes, missing cleanup, calls without a timeout.
- **Simplicity:** code the standard library or an existing crate covers, dead code, abstractions with one use.

Do not report what `cargo lint` already catches.

## Report format

```
### [High | Medium | Low] short title
`src/file.rs:42` (Confirmed | Plausible)
What is wrong and the input that shows it.
Fix: the change to make.
```

End with what was fixed, what was skipped and what could not be verified.
