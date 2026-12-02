# ADR-003: A versioned JSON report is the baseline format, in a crate with no Soroban dependency

- **Status:** Accepted
- **Date:** 2026-12-02

## Context

A regression check compares two runs: usually one on `main` and one on a pull request. In CI those runs happen in different jobs, often days apart, so the result of the first has to be saved and read back by the second.

## Decision

A run's result is a `Report` (`version`, `limits`, `measurements`) serialized as JSON. `sorometer run -o` writes it, and `--baseline` and `sorometer compare` read it.

- `Report::VERSION` (currently 1) changes whenever the JSON shape changes, with a `CHANGELOG.md` entry.
- Calls are matched by name. Metrics are compared by the names in `Metric::name`.
- The report carries the limits it was checked against, so an old report renders the same percentages later.

The model, the renderers and the checks live in `sorometer-report`, which depends only on serde, serde_json, toml and thiserror.

## Alternatives considered

- **Build and run both versions in one invocation.** Needs both WASMs in the same job and doubles the run time, and a saved result could never be reused.
- **CSV.** Cannot hold the limits or a call's error. [#25](https://github.com/sorocon-labs/sorometer/issues/25) adds CSV as an output format, not as a baseline.
- **Only absolute caps in a budget file.** Catches a call crossing a fixed cap, but not slow growth below it. Budgets exist too, alongside baselines.
- **Keep everything in one crate.** Every tool that only reads reports would have to compile the Soroban host.

## Consequences

- A baseline can be a committed file or a CI artifact from `main`.
- Renaming a call breaks its link to the baseline. `check` warns about calls that are new or no longer run, so that is visible.
- Baselines from another report version are not yet handled explicitly; [#34](https://github.com/sorocon-labs/sorometer/issues/34) makes newer ones a clear error.
- The checks and renderers are tested without building the host, so `cargo test -p sorometer-report` takes seconds.

## References

- `crates/sorometer-report/src/model.rs`: `Report`, `Measurement`, `Metric`
- `crates/sorometer-report/src/lib.rs`
- [Architecture: the report](../architecture.md#the-report)
