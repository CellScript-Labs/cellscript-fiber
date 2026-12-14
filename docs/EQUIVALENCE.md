# Fiber Scripts evidence · 2026-12-12

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-fiber/blob/73123c2e2067aaf7d9c86a20b47bb68da82c67d9/docs/EQUIVALENCE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

## Reference and coverage

[Upstream revision](https://github.com/nervosnetwork/fiber-scripts/tree/6bfcebfb62f2eee2af2cec881eaa795595268c58) · [Entry source](https://github.com/nervosnetwork/fiber-scripts/blob/6bfcebfb62f2eee2af2cec881eaa795595268c58/contracts/funding-lock/src/main.rs) · [Entry history](https://github.com/nervosnetwork/fiber-scripts/commits/6bfcebfb62f2eee2af2cec881eaa795595268c58/contracts/funding-lock/src/main.rs)

Commit ba2c0e3 clears CellDeps in the raw funding signing message. A generic transaction hash would differ.

A funding spend uses a single group input and 112 raw witness bytes. The Type test mirrors this cardinality and reads all four little-endian words of the empty WitnessArgs prefix before the 32-byte public key and 64-byte signature.

The original funding Lock delegates Schnorr authentication to ckb-auth. The Rust commitment Lock and the external verifier require separate cycle budgets and code identities.

## Native Lock comparison

The native Lock artifacts have 23 accepted and 29 rejected comparisons across [funding](FUNDING.md) and [commitment](COMMITMENT.md). Verdicts match. Rejection numbers differ on 26 rows. The unchanged reference suite passes 19 tests on Rust, 7 on native Locks and 19 on separate numeric diagnostics. Only the native Locks run in the [paired signed trial](SIGNED_NODE.md). These are different checks. The framing experiment below predates all three.

## Earlier Type-group experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `1f465296`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Type group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

This is a CellScript-only predicate experiment. Expected verdicts come from reading the named upstream branch. Original-ELF results are absent. The fixture uses an auxiliary Type group to exercise these rules, and always-success Locks for isolation. Synthetic input and output counts refer to the selected group. Script verification here excludes node-level capacity balance, signature and deployment checks.

[Recorded rows](measurements.json) contain 8 cases with 1 expected acceptance and 7 expected rejections. The test checks all rows against the tracked results. The CellScript source has 9 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CellScript | 2328 | 2389 | 3931 | 23077 | 2624 | 12288 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. A relative speed or size comparison requires the matching original program.

## Framing experiment boundary

The test stops before authentication. It does not compute the funding digest, bind the 20-byte Lock argument, run Schnorr verification, execute commitment paths or infer a live channel state. Synthetic signature bytes only exercise framing.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. No Developer or Architect ProtocolBundle acceptance, production authorization, audit or mainnet identity is claimed. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).
