# Troubleshooting

**`can't read WASM for contract `x` at ...`**
The path is relative to the scenario file, not to where you run sorometer. Build the contract first with `stellar contract build`.

**`deploying contract `x` failed: ...`**
The constructor panicked or the arguments do not match it. Check `constructor` in the scenario against the contract's `__constructor` signature, in order and type.

**`call `x`: `y` is not a valid ...`**
An argument does not parse. Every argument needs a type prefix (`u32:1`, not `1`), except `@name` and `void`. See [configuration](configuration.md#arguments).

**A call shows `error: Error(Contract, #N)`**
The contract returned its error code `N`. If that failure is what you want to measure, set `expect = "error"` on the call; otherwise fix the scenario so the call can succeed (missing balance, wrong order of calls, a value the contract rejects).

**A call shows `error: Error(Context, InvalidAction)`**
The host could not start the call: usually the function name is wrong, or the number or types of arguments do not match its signature (for example `string:` where the contract takes a `u32`). Check the function's signature with `stellar contract info interface --wasm <file>`.

**Fees look much higher than on a real network**
Fees use the Mainnet fee snapshot in `soroban-sdk`, which uses a deliberately high storage rent rate. Compare fees between runs, not with a live network.

**The first build is slow**
sorometer compiles the Soroban host from `soroban-sdk`. Later builds are cached; in CI, `Swatinem/rust-cache` keeps them between runs.

**`baseline.json was written by a newer sorometer (report format N)`**
The baseline came from a newer sorometer whose report format this one does not know, so comparing them could silently ignore fields. Upgrade sorometer to the version that wrote it, or write the baseline again with this one.

**Baseline check fails after updating soroban-sdk**
The run also warns that `the baseline was measured with` another soroban-sdk. A new host can meter the same code differently. Rerun on main with the new version, save a fresh baseline and review the diff.

Still stuck? Open a [bug report](https://github.com/sorocon-labs/sorometer/issues/new?template=bug_report.yml) with the scenario, the full output and your versions.
