# Architecture decision records

Short records of the decisions that shape sorometer, with the alternatives that lost. Read the relevant one before reopening a settled design question.

| ADR | Decision |
|---|---|
| [001](001-measure-in-the-host.md) | Measure in the Soroban host from `soroban-sdk`, not by simulating on a network |
| [002](002-measure-past-limits.md) | Measure calls that exceed the network limits instead of aborting them |
| [003](003-json-report.md) | A versioned JSON report is the baseline format, in a crate with no Soroban dependency |
| [004](004-findings-and-exit-codes.md) | Checks produce warnings and failures; exit codes 0, 1 and 2 |
| [005](005-composite-action.md) | The GitHub Action is composite and builds sorometer from its own checkout |
| [006](006-typed-arguments.md) | Call arguments carry their type, as in `u32:1` and `@alice` |

To add one, copy [000-template.md](000-template.md), give it the next free number and open a pull request. To change a decision, add a new ADR and set the old one's status to `Superseded by ADR-NNN`. Do not rewrite an accepted record.
