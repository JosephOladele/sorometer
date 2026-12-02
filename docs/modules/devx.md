# Module: devx

Label: `module:devx`

CI, the docs site, the example contracts and contributor tooling.

| Path | What it holds |
|---|---|
| `.github/workflows/ci.yml` | fmt, clippy and tests; example contracts built and profiled through the action; docs site build |
| `.github/workflows/release.yml` | Release binaries for five targets and `SHA256SUMS` on a `v*` tag; a dry run on pull requests that change it |
| `.github/workflows/security.yml` | `cargo audit` for the workspace and the examples |
| `.github/workflows/malware-guard.yml`, `.github/scripts/malware-guard.sh` | Read-only scan of every pull request for known malware indicators |
| `.github/workflows/labeler.yml`, `.github/labeler.yml` | `module:*` labels on PRs |
| `.github/workflows/issue-module-label.yml` | `module:*` label from the issue form's Module dropdown |
| `examples/` | `counter` and `notes` contracts, `sorometer.toml` and `budget.toml` |
| `book.toml`, `docs/` | The documentation site (mdBook) |

## Cut a release

1. Set the new `version` under `[workspace.package]` in `Cargo.toml` (and the matching `version` of the path dependencies), then run `cargo check` to update `Cargo.lock`.
2. Move the `Unreleased` entries in `CHANGELOG.md` under the new version and date.
3. Merge that to `main`, then tag it and push the tag:

```bash
git tag v0.2.0
git push origin v0.2.0
```

The release workflow refuses a tag that does not match the version in `Cargo.toml`.

## Build the docs site

```bash
mdbook build    # output in target/book
```
