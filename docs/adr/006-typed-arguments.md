# ADR-006: Call arguments carry their type, as in `u32:1` and `@alice`

- **Status:** Accepted, to be revisited by [#12](https://github.com/sorocon-labs/sorometer/issues/12)
- **Date:** 2026-12-02

## Context

The host invokes a function with a list of `Val`s, and each needs an exact Soroban type: `1` as a `u32` and `1` as an `i128` are different values. A TOML number does not say which type it is. The contract's interface in the WASM does say, but reading it means parsing the contract spec and matching every argument against it.

## Decision

Arguments in the scenario are strings of the form `type:value`, parsed by `parse_arg` into an `Arg` and converted with `Arg::to_val`:

- Numbers: `u32`, `i32`, `u64`, `i64`, `u128` and `i128`, with `_` allowed as a digit separator.
- `bool`, `symbol`, `string`, `bytes` (hex) and `void`.
- `@name` (or `address:name`) for an account, token or contract defined in the scenario, resolved to its address when the run starts.

Every argument is parsed when the scenario loads, before the host starts, and errors name the call they belong to.

## Alternatives considered

- **Infer the type from TOML.** `1` could be any of six integer types, so a guess would be wrong for many functions.
- **Read the contract spec now.** The right end state, but more work than a first release needed. It is [#12](https://github.com/sorocon-labs/sorometer/issues/12).

## Consequences

- Scenarios are more verbose than they need to be.
- A type that does not match the function's signature is found when the call runs, not when the scenario loads.
- Vectors, maps and contract types cannot be written yet ([#10](https://github.com/sorocon-labs/sorometer/issues/10)), nor `u256` and `i256` ([#7](https://github.com/sorocon-labs/sorometer/issues/7)).
- When #12 lands, untyped arguments can be typed from the spec, and this ADR is superseded. The prefixed form should keep working so that existing scenarios still load.

## References

- `crates/sorometer-core/src/args.rs`: `Arg`, `parse_arg`, `Arg::to_val`
- `crates/sorometer-core/src/scenario.rs`: `validate`
- [Configuration](../configuration.md)
