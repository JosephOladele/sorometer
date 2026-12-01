# Module: budget

Label: `module:budget`

Checks a report against network limits, a budget file and a baseline report.

| Path | What it holds |
|---|---|
| `crates/sorometer-report/src/budget.rs` | `Budget`, `CallBudget`, `CheckOptions`, `check`, `Finding`, `FindingKind` |

## Rules

- A check produces `Finding`s; only `Failure` findings change the exit code.
- Improvements never fail. Growth is compared per metric, in integer percent.
- Unknown metric names in a budget file are an error, not ignored.

## Test

```bash
cargo test -p sorometer-report budget
```
