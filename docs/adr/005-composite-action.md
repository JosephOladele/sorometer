# ADR-005: The GitHub Action is composite and builds sorometer from its own checkout

- **Status:** Accepted
- **Date:** 2026-12-02

## Context

Most projects will use sorometer through its GitHub Action. The action has to:

- run on whatever runner the project's contract already builds on;
- run the exact version of sorometer the project asked for;
- put the report somewhere a reviewer will see it.

When the action was written there were no release binaries to download.

## Decision

`action.yml` is a composite action with two steps:

1. `cargo install --locked --path "$GITHUB_ACTION_PATH/crates/sorometer-cli"`, which builds sorometer from the same commit as the action.
2. `sorometer run --format markdown`, with the report appended to `$GITHUB_STEP_SUMMARY` and written as JSON to the `output` path.

Inputs reach the shell through `env:` and are never interpolated into the script.

## Alternatives considered

- **A Docker container action.** Runs only on Linux runners, and the image is one more thing to build and keep up to date. The contract's WASM is built on the runner anyway.
- **A JavaScript action.** Needs a Node wrapper around a binary that still has to come from somewhere.
- **Download a release binary.** There were no releases. The release workflow now publishes binaries, so this becomes possible; see Consequences.

## Consequences

- The action and the binary can never be different versions, because both come from the same commit.
- The first run compiles the Soroban host, which takes a few minutes. [#47](https://github.com/sorocon-labs/sorometer/issues/47) caches the build, and [#54](https://github.com/sorocon-labs/sorometer/issues/54) downloads the release binary for the runner when one exists and falls back to building.
- The runner needs Rust, which GitHub-hosted runners have.
- CI runs the action on the example contracts on every pull request, so a broken action fails before it is released.

## References

- `action.yml`
- `.github/workflows/ci.yml`: the `examples` job
- [action module](../modules/action.md)
