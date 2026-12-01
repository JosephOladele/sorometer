# sorometer

sorometer measures what each call to a Soroban contract costs and fails CI when a call exceeds a budget, grows past a baseline or approaches a Mainnet per-transaction limit.

It deploys your contract's real WASM into the Soroban host from `soroban-sdk`'s test utilities, runs the calls listed in a scenario file, and reads the resources and fee estimate the host records for each one. Limits and fee rates come from the snapshots that ship with `soroban-sdk`.

Start with [Install](install.md), then [Configuration](configuration.md).
