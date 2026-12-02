# ADR-004: Checks produce warnings and failures; exit codes 0, 1 and 2

- **Status:** Accepted
- **Date:** 2026-12-02

## Context

CI needs a yes or no, but not every signal should block a merge. A call at 85% of a limit is worth knowing about, while a call over its budget is not something to merge. CI also has to tell "your contract got more expensive" apart from "sorometer is misconfigured", because the first is for the pull request's author and the second for whoever maintains the pipeline.

## Decision

`check` returns a list of `Finding`s, each a `Warning` or a `Failure` with a message.

| Finding | Kind |
|---|---|
| A metric over its network limit | Failure |
| A metric over its budget cap | Failure |
| A metric grew more than `--tolerance` percent over the baseline (5 by default) | Failure |
| A call failed when the scenario expected success, or succeeded when it set `expect = "error"` | Failure, or Warning with `--allow-errors` |
| A metric at or above `--warn-at` percent of its network limit (80 by default) | Warning |
| The budget names a call the scenario does not run | Warning |
| A call is new, or is in the baseline but no longer runs | Warning |

Comparisons use integer percent, and a decrease never fails.

The binary exits with:

- **0** when there are no failures;
- **1** when at least one finding is a failure;
- **2** when the run itself could not complete: the scenario did not load, a WASM file is missing, or a deployment failed.

## Alternatives considered

- **Fail on any increase.** Small shifts, for example after a `soroban-sdk` bump, would block every pull request until someone refreshes the baseline.
- **One exit code for every problem.** CI could not tell a cost regression from a broken setup.
- **Floating-point percentages.** Integer arithmetic gives the same answer on every platform and leaves no rounding at the boundary to argue about.

## Consequences

- Pipelines can rely on the exit codes, so they are kept stable.
- With the baseline refreshed from `main` after every merge, a call can grow just under the tolerance in each of many pull requests. Budgets are the absolute cap for that.
- One tolerance applies to every metric. [#37](https://github.com/sorocon-labs/sorometer/issues/37) proposes one per metric.

## References

- `crates/sorometer-report/src/budget.rs`: `check`, `CheckOptions`, `Finding`
- `crates/sorometer-cli/src/main.rs`: `main`, `report_and_check`
- [cli module](../modules/cli.md#exit-codes)
