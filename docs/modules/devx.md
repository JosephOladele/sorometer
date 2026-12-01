# Module: devx

Label: `module:devx`

CI, the docs site, the example contracts and contributor tooling.

| Path | What it holds |
|---|---|
| `.github/workflows/ci.yml` | fmt, clippy and tests; example contracts built and profiled through the action; docs site build |
| `.github/workflows/security.yml` | `cargo audit` for the workspace and the examples |
| `.github/workflows/malware-guard.yml`, `.github/scripts/malware-guard.sh` | Read-only scan of every pull request for known malware indicators |
| `.github/workflows/labeler.yml`, `.github/labeler.yml` | `module:*` labels on PRs |
| `.github/workflows/issue-module-label.yml` | `module:*` label from the issue form's Module dropdown |
| `examples/` | `counter` and `notes` contracts, `sorometer.toml` and `budget.toml` |
| `book.toml`, `docs/` | The documentation site (mdBook) |

## Build the docs site

```bash
mdbook build    # output in target/book
```
