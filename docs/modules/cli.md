# Module: cli

Label: `module:cli`

The `sorometer` binary.

| Path | What it holds |
|---|---|
| `crates/sorometer-cli/src/main.rs` | `run`, `compare` and `init` commands, flags, exit codes |
| `crates/sorometer-cli/src/starter.toml` | The file `sorometer init` writes |
| `crates/sorometer-cli/tests/cli.rs` | End-to-end tests of the binary |

## Exit codes

0 when every check passed, 1 when a check failed, 2 when the run could not complete. Keep these stable: CI pipelines depend on them.

## Test

```bash
cargo test -p sorometer-cli
```
