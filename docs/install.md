# Install

## Requirements

| Tool | Needed for |
|---|---|
| [Rust](https://rustup.rs) stable | Building sorometer |
| [Stellar CLI](https://developers.stellar.org/docs/tools/cli) and the `wasm32v1-none` target | Building the contract WASM you profile |

sorometer itself never talks to a network.

## Install the CLI

```bash
cargo install --locked --git https://github.com/sorocon-labs/sorometer sorometer-cli
sorometer --version
```

The first build compiles the Soroban host and takes a few minutes.

## Profile your contract

```bash
cd my-contract
stellar contract build
sorometer init
```

Edit `sorometer.toml`: point the `[[contracts]]` entry at your WASM (for example `target/wasm32v1-none/release/my_contract.wasm`) and list the calls to measure. Then:

```bash
sorometer run
```

## Keep a baseline

```bash
sorometer run -o sorometer-report.json     # on main, commit or upload the file
sorometer run --baseline sorometer-report.json
```

The second command exits with 1 when any metric of any call grew more than `--tolerance` percent (5 by default).

## Try the examples in this repository

```bash
git clone https://github.com/sorocon-labs/sorometer
cd sorometer
rustup target add wasm32v1-none
(cd examples && stellar contract build)
cargo run -p sorometer-cli -- run -c examples/sorometer.toml --budget examples/budget.toml
```

Next: [configuration](configuration.md), or [troubleshooting](troubleshooting.md) if something fails.
