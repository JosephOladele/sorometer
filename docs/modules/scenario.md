# Module: scenario

Label: `module:scenario`

Parses and validates `sorometer.toml` and the `type:value` argument syntax.

| Path | What it holds |
|---|---|
| `crates/sorometer-core/src/scenario.rs` | `Scenario`, `LedgerSpec`, `TokenSpec`, `ContractSpec`, `Call`, `Expect`; `Scenario::load` and `parse`; validation of names, references, functions and arguments |
| `crates/sorometer-core/src/args.rs` | `Arg`, `parse_arg`, `Arg::to_val` (conversion to a host `Val`), `is_symbol` |

## Rules

- Every error names the scenario element it came from (`call `deposit``, `token `usdc` admin`) so users can find it.
- Validation runs before the host starts: a scenario that loads must not fail later because of a name or argument.
- New keys need `#[serde(default)]` or are required on purpose, and are documented in `docs/configuration.md`.

## Test

```bash
cargo test -p sorometer-core scenario
cargo test -p sorometer-core args
```
