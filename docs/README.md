# Docs

| Folder                  | Purpose                                              |
| ----------------------- | ---------------------------------------------------- |
| [`overview/`](overview) | How to use rhs.                                      |
| [`decision/`](decision) | Engineering decisions.                               |
| [`product/`](product)   | Product decisions: scope and behaviour.              |
| [`rules/`](rules)       | Constraints and guides for working in this codebase. |

## Decisions

Both `decision/` and `product/` use files named `NNNN-meaningful-name.md`, numbered in order and never reused.

| Status       | Meaning                              |
| ------------ | ------------------------------------ |
| `Accepted`   | In force.                            |
| `Rejected`   | Considered and not adopted.          |
| `Deprecated` | No longer recommended, not replaced. |
| `Superseded` | Replaced by a newer decision.        |

Do not rewrite an accepted decision. Add a new one and mark the old one `Superseded`.

## Template

```md
# NNNN. Title

- Status: Accepted | Rejected | Deprecated | Superseded
- Date: YYYY-MM-DD
- Affects: paths touched by this decision
- Superseded by: link, only when superseded

## Context

## Decision

## Consequences
```
