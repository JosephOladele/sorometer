# ADR-001: Measure in the Soroban host from soroban-sdk, not by simulating on a network

- **Status:** Accepted
- **Date:** 2026-12-02

## Context

sorometer exists to answer "did this pull request make a contract call more expensive?" on every pull request. That needs numbers that:

- are the same on every run of the same code, so a change in the numbers means a change in the contract;
- need no network, no funded account and no deployed contract, so they work in any CI job and on a laptop;
- come from the same metering the network uses, so they mean something.

## Decision

Deploy the contract's WASM into the host from `soroban-sdk`'s test utilities (`Env::new_with_config`, `env.register`) and read what it metered for each call with `env.cost_estimate().resources()` and `env.cost_estimate().fee()`. Network limits come from `InvocationResourceLimits::mainnet()`, the snapshot that ships with the same crates.

`soroban-sdk` and `soroban-env-host` are pinned in the workspace `Cargo.toml`, so a version bump is a reviewed change.

## Alternatives considered

- **Simulate on a network** (`simulateTransaction` over RPC, as `stellar contract invoke --sim-only` does). Needs a live RPC, a deployed contract and funded accounts in CI. The numbers depend on the ledger state at that moment, so a difference between two runs mixes code changes with state changes, and testnet resets break the setup.
- **Ask projects to call `cost_estimate()` in their own tests.** That is what sorometer wraps, but every project would write its own setup, output and comparison, and there would be no shared report to compare across pull requests.
- **Estimate from the WASM statically.** Instruction counts depend on inputs and loops, and storage access depends on state, so a static estimate cannot be relied on for either.

## Consequences

- Runs are deterministic and offline. The action needs only Rust and the contract's WASM.
- The numbers come from the host version sorometer is built with. Bumping `soroban-sdk` can move every number at once; [#15](https://github.com/sorocon-labs/sorometer/issues/15) records the version in the report so such a change is visible.
- The ledger starts empty, so calls that are expensive because of large existing state are not covered until [#21](https://github.com/sorocon-labs/sorometer/issues/21) adds ledger snapshots.
- Authorization is mocked with `mock_all_auths`, so signature checks are not in the numbers ([#19](https://github.com/sorocon-labs/sorometer/issues/19)).
- Fees use the fee schedule snapshot in `soroban-sdk`, which overestimates rent on purpose. They are for comparing runs, not for predicting a network fee.
- Building the host takes minutes the first time, which is what [ADR-005](005-composite-action.md) has to deal with.

## References

- `crates/sorometer-core/src/runner.rs`: `run`, `measure`, `mainnet_limits`
- `Cargo.toml`: the pinned `soroban-sdk` and `soroban-env-host`
- [Limitations](https://github.com/sorocon-labs/sorometer#limitations) in the README
