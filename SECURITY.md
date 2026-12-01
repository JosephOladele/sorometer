# Security policy

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private vulnerability reporting: [report a vulnerability](https://github.com/sorocon-labs/sorometer/security/advisories/new).

Expect an answer within a few days. Once a fix is released, the advisory is published with credit to the reporter unless they prefer otherwise.

## Scope

sorometer runs contract WASM you give it inside the Soroban host from `soroban-sdk`'s test utilities, on your own machine or CI runner. It sends nothing to a network and holds no keys.

In scope:

- A scenario or report file that makes sorometer read or write files outside the paths it was given
- The GitHub Action running something other than the sorometer it was given, or leaking secrets into the step summary
- A check that passes when it should fail (a budget, baseline or network limit that is silently not enforced)

Out of scope:

- Vulnerabilities in the contracts you profile
- Differences between sorometer's estimates and a live network's fees. Fees come from the fee snapshot built into `soroban-sdk`, which says itself that it is approximate
