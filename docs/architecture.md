# Architecture

sorometer is three crates and a GitHub Action. A run reads a scenario file, deploys the contracts it names into the Soroban host, measures every call, and checks the measurements against network limits, a budget and a baseline.

## Crates

| Crate | Depends on | Holds |
|---|---|---|
| `sorometer-report` | serde, serde_json, toml | The report model, the table, Markdown and JSON renderers, and the checks (`budget.rs`) |
| `sorometer-core` | `sorometer-report`, `soroban-sdk` (testutils), `soroban-env-host` | The scenario file and argument parser, and the runner |
| `sorometer-cli` | both | The `sorometer` binary: `run`, `compare` and `init` |

```text
sorometer-cli ──> sorometer-core ──> soroban-sdk, soroban-env-host
      │                 │
      └────────────> sorometer-report
```

`sorometer-report` has no Soroban dependency, so another tool can read, render and compare reports without building the host ([ADR-003](adr/003-json-report.md)). Everything that touches the host lives in `sorometer-core`.

The action (`action.yml`) is not a crate: it installs `sorometer-cli` from its own checkout and runs it ([ADR-005](adr/005-composite-action.md)).

## A run, step by step

1. **Load.** `Scenario::load` reads `sorometer.toml` and `Scenario::parse` deserializes it with unknown keys rejected.
2. **Validate.** `Scenario::validate` checks every name is unique, every reference points at a defined account, token or contract, every function name is a valid symbol, and every argument parses. Nothing has run yet, so a scenario that loads cannot fail later on a typo.
3. **Set up the host.** `runner::run` creates an `Env` with snapshot capture off, mocks all authorization and turns off resource limit enforcement ([ADR-002](adr/002-measure-past-limits.md)). It sets the ledger time and sequence, generates the accounts, registers a Stellar Asset Contract for each token and mints the balances, then registers each contract's WASM with its constructor arguments.
4. **Measure.** For each call, `measure` advances the clock if `advance_seconds` is set (about one ledger every five seconds), invokes the function `repeat` times with `try_invoke_contract`, and reads `cost_estimate().resources()` and `cost_estimate().fee()` for the last invocation.
5. **Report.** The measurements and `mainnet_limits()` go into a `Report`. With `-o`, it is written as JSON.
6. **Check.** `check` compares the report with the limits, an optional budget file and an optional baseline report, and returns findings ([ADR-004](adr/004-findings-and-exit-codes.md)).
7. **Render and exit.** `render` prints the report and the findings as a table, Markdown or JSON. The exit code is 0, 1 when a finding is a failure, or 2 when the run could not complete.

Every call shares one ledger, so later calls see what earlier calls wrote. A call is measured as it would run in a transaction of its own.

## The report

Trimmed from a run of `examples/sorometer.toml`:

```json
{
  "version": 1,
  "limits": {
    "source": "Stellar Mainnet snapshot in soroban-sdk 30.0.0",
    "instructions": 400000000,
    "mem_bytes": 41943040,
    "write_bytes": 132096
  },
  "measurements": [
    {
      "name": "counter first increment",
      "contract": "counter",
      "function": "increment",
      "outcome": { "status": "ok" },
      "resources": {
        "instructions": 226286,
        "mem_bytes": 1130869,
        "memory_read_entries": 2,
        "write_entries": 1,
        "write_bytes": 132
      },
      "fee": { "total": 7983, "write_entries": 2500, "persistent_entry_rent": 3648 }
    }
  ]
}
```

- `version` is `Report::VERSION`. It changes whenever the shape changes, and the change goes in `CHANGELOG.md`.
- `limits` records the limits the run was checked against, so a report read later still renders its percentages.
- Calls are matched by `name` when a report is compared with a baseline.
- Budgets and baselines refer to metrics by the names in `Metric::name`: `instructions`, `mem_bytes`, `read_entries`, `write_entries`, `ledger_entries`, `read_bytes`, `write_bytes`, `events_bytes` and `fee`.

## Errors

| Error | Where | Exit code |
|---|---|---|
| `ScenarioError` | The file could not be read, parsed or validated | 2 |
| `ArgError` | An argument did not parse or names nothing in the scenario | 2 |
| `RunError` | A WASM file is missing, a deployment or mint failed, or `advance_seconds` overflowed the ledger clock | 2 |
| A call returned an error or panicked | Recorded on that call as `Outcome::Error`, then reported by `check` | 1, or 0 with `--allow-errors` |

Host panics are caught with `catch_unwind` and turned into one of the rows above, so a broken contract never crashes sorometer.

## What sorometer does not do

- It never connects to a network and never signs anything.
- Ledger state starts empty: only what the scenario creates exists ([#21](https://github.com/sorocon-labs/sorometer/issues/21)).
- Authorization is mocked, so real signature checks are not in the numbers ([#19](https://github.com/sorocon-labs/sorometer/issues/19)).
- Transaction size and the return value are not metered.

See [Limitations](https://github.com/sorocon-labs/sorometer#limitations) in the README, and the [decision records](adr/README.md) for why it works this way.
