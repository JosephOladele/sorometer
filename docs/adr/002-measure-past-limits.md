# ADR-002: Measure calls that exceed the network limits instead of aborting them

- **Status:** Accepted
- **Date:** 2026-12-02

## Context

`soroban-sdk`'s test environment enforces the Mainnet per-transaction limits by default. A call that goes over fails with a budget error, and the host reports no numbers for it.

That is the call a developer most needs numbers for. Someone optimizing a function that is 30% over the instruction limit needs to see 130% go to 110% and then to 95%. A bare "budget exceeded" on every run tells them nothing.

## Decision

The runner calls `env.cost_estimate().disable_resource_limits()` before any call, so every call runs to completion and is measured. Staying within the limits becomes a check instead of a crash:

- `check` reports a **failure** for any metric over its network limit;
- and a **warning** for any metric at or above `--warn-at` percent of its limit (80 by default).

Each value in the table shows its share of the limit, for example `1,234,567 (3%)`.

## Alternatives considered

- **Keep enforcement on.** Over-limit calls would appear as errors with no numbers, so progress towards the limit would be invisible.
- **Run each call twice, enforced and not.** Doubles the run time to learn something the numbers already show.

## Consequences

- A scenario that would fail on the network still runs to the end. The failure comes from the check, so it exits with 1 like any other failed check, not 2.
- The limits are those of Mainnet, recorded in each report's `limits` with their source. Checking against another network's limits is [#38](https://github.com/sorocon-labs/sorometer/issues/38).
- Transaction size is not metered, so a call can pass every check and still be too large to submit.

## References

- `crates/sorometer-core/src/runner.rs`: `run`
- `crates/sorometer-report/src/budget.rs`: the network limit part of `check`
- `crates/sorometer-report/src/render.rs`: `cell`
