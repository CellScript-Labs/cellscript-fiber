# Preserve application rejection identity in Lock diagnostics

Unfiled issue candidate for the language, runtime, metadata and SDK maintainers. Compiler 1f465296, 0.33.0-alpha.2. High impact for migration clients that consume numeric codes.

## Reproduce

Run `./scripts/check.sh` and `./scripts/upstream.sh native`. Compare `BadPrefix` in [funding](funding.json), `OlderVersion`, `WrongKey` and `WrongRevokeKey` in [commitments](commitments.json). The two public entry wrappers in each package call the same validator. The numeric wrapper is only a diagnostic experiment. Its Type-group contract makes it unsuitable for Lock admission.

| Condition | Rust | Native Lock | Numeric probe |
| --- | ---: | ---: | ---: |
| Bad funding prefix | 7 | 5 | 7 |
| Lower revocation version | 17 | 5 | 17 |
| Rejected settlement signature | 23 | 1 | 1 |
| Rejected revocation signature | 23 | 1 | 1 |

A Lock returns a boolean. False collapses distinct business decisions into 5. For the two rejected auth children the trusted adapter fails closed before the source can map the error. This follows the current [adapter contract](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/docs/CELLSCRIPT_TRUSTED_EXTERNAL_VERIFIERS.md). The observations concern external compatibility. No authorization failure was accepted.

## Proposed direction

Evaluate a generic declarative mapping from a rejected predicate to an explicitly reserved nonzero code. Preserve the false-only result contract, require independent checker agreement, forbid mapping failure to success and keep process failures distinguishable. Until then, expose typed origins to client tooling, including whether a child failed or a Lock evaluated to false. Never derive a unique business reason from 5 alone. See also the [multi-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).
