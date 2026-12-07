# Module: report

Label: `module:report`

The report model, its JSON format and its table and Markdown output. This crate has no Soroban dependency.

| Path | What it holds |
|---|---|
| `crates/sorometer-report/src/model.rs` | `Report`, `Measurement`, `Resources`, `Fee`, `Limits`, `Outcome`, `Metric` and `METRICS` |
| `crates/sorometer-report/src/render.rs` | `render`, `render_diff` (the `compare` view), `Format`, `thousands` |

## Rules

- `Report::VERSION` is bumped whenever the JSON shape changes, and the change is in `CHANGELOG.md`. Baselines written by older versions must still load or fail with a clear message.
- Every value with a network limit is shown with its share of that limit.

## Test

```bash
cargo test -p sorometer-report
```
