# 0.40 Failure ABI trial · Fiber native Locks

The mapped Fiber native Locks matched **52/52 verdicts and numeric exits** in the original paired corpus. All 29 rejections agreed, up from 3/29 on the historical translation. The unmodified upstream Rust suite passed 19/19 with the two native Lock ELFs. The Type-group diagnostic entry is a separate control. Its results do not contribute to these totals. The original native translation passed 7/19. The mapped parent distinguishes a child rejection from a transport error. Corrupt settlement and revocation signatures now return 23. EXEC still replaces the funding parent. The two wrong signing cases still return 110 from the original child.

This study contributes to [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143). The [source](source/) is a second, opt-in translation against the same upstream revision. It preserves the historical implementation at [the baseline](https://github.com/CellScript-Labs/cellscript-fiber/tree/c52dc1c0bf416352dd7e3c1aa9eae87583743e41). New work is [MIT](../../LICENSE). See the [upstream attribution and scope](../../NOTICE.md). The trials establish behavior on selected inputs only. Production equivalence remains unproven.

## What changed

An invalid funding prefix returned 5 instead of 7. A stale commitment returned 5 instead of 17. Invalid settlement and revocation signatures stopped in the trusted adapter with 1 before a parent could assign 23. The direct guards restore the first two exits. Only a successful WAIT with nonzero child status maps to 23. Transport failure still terminates with 1. EXEC keeps its replacement semantics. Neither returning an integer from a Type entry nor catching an unverified result is required.

The ABI assigns signed nonzero exit bytes to module-local error names. An ordinary assertion, a failed predicate evaluation and a rejected external verifier remain distinct in compiler evidence. Runtime and business errors can share a byte, so a number alone cannot identify every cause. The first reached failure takes precedence. No new programmer-written effect declaration is involved.

## Three comparisons

1. The historical translation uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The project, upstream, VM and dependency pins are recorded in the [report](report.json), [manifest](../../Cargo.toml) and [dependency lock](../../Cargo.lock).
2. The unannotated source on `72c1bc7fa3f55c1218201bde1395682c7289fad6` produced the [control](control/) data. This compiler has the same Git tree as `5ee88b677`. Replaying the same source on `9cd120e5875083fdd4e9daf3d6c2de7211df37bd` reproduced the control rows byte for byte.
3. The [mapped results](candidate/) use the latter compiler and the edited source. They include the cost of protocol-specific preconditions. The numeric budgets and their timing are recorded [separately](BUDGETS.md).

| Corpus | Source | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| funding | control | 5 | 7 | 7023997 | 2805269 | 14512 | 5072 | 28672 |
| funding | mapped | 5 | 7 | 7024167 | 2801442 | 14528 | 5072 | 28672 |
| commitments | control | 18 | 22 | 31195965 | 3811099 | 53760 | 16832 | 81920 |
| commitments | mapped | 18 | 22 | 31040039 | 3805580 | 53832 | 16832 | 81920 |

Cycle columns sum the observed group executions by outcome. Stack and touched bytes are maxima for the selected program. Touched pages are a memory proxy. They do not measure host RSS. Code-cell capacity, source and ELF digests, and original Rust costs are in the raw results and report. Each program uses its own deployment identity. Identical fixtures can require different script hashes, messages and signatures.

Both Locks retain their process effects and stack maxima. The funding ELF grew by 16 bytes and the commitment ELF by 72 bytes. Expressing guards as positive predicates instead of negated comparisons saved 112 and 1,416 bytes respectively. Group cycles include the selected verifier. Rebuilding the parent changes the signing digest, so differences in verifier work cannot be assigned solely to the guards. Per-generation code hashes, touched pages and stacks remain in the raw rows. The strict no-increase target for the mapped program was missed. The separate same-source comparison passed.

| Entry | Source lines | Assigned identities | Failure proofs | Total proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| funding | 47 → 55 | 5 | 5 | 24 → 29 | Unchanged |
| commitment | 313 → 333 | 17 | 41 | 99 → 140 | Unchanged |

Lines include comments and blanks. Assignment counts cover the selected executable. The harness compares the emitted catalogue, effect sets and proof counts to the report and requires zero strict issues. It calls the independent artifact checker on ELF, metadata, lowering record and source map. These checks validate the emitted contract within the admitted scope. They cannot derive the upstream program's intended error ordering.

## Signed execution

[Fresh receipts](signed.json) were collected on a disposable CKB 0.207.0 chain at [the project pin](../../node/ckb.rev). The deployment and one shared opening preceded two commitments, two payouts and one revocation per implementation. Both legs committed. Eight negative dry runs per leg rejected at the same script group with exits 7, 110, 6, 15, 19, 18, 14 and 17. The two separate child-signature controls that return 23 are in the VM corpus. The [node patch](node.patch) removes historical exceptions for different error codes. The tests keep independent program identities and check the original numeric expectations. These controls stay outside the paired totals. Historical receipts remain untouched. No mainnet deployment was performed.

## Reproduce

Use a full Git clone containing the commit in [baseline.rev](baseline.rev) and the [project prerequisites](../../README.md#reproduce). The compiler in [compiler.rev](compiler.rev) was a local development commit at measurement time. A checkout containing that commit is required for live recompilation. The historical build and archived evidence tests run without that candidate. The scripts use isolated Cargo target directories to avoid reusing binaries from archived sources with older timestamps.

```bash
./scripts/prepare.sh
cargo test --locked --test failure_abi_evidence
./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --control
./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --candidate
```

The first replay compiles unannotated sources. The second uses the mapped source, runs the selected upstream tests and verifies the archived public node receipts. Both rebuild the original paired VM suites and compare full JSON output. The unrelated standalone predicate test runs in the ordinary project suite. The scripts use the pinned original programs from `./scripts/reference.sh`, building them when absent. Use `--control` with the control checkout for the earlier measurement. The default project CI checks the archived evidence, independently of access to the development compiler.

For fresh signed execution, set `CKB_BIN` to a trusted local executable built at the project pin. Set `TRIAL` to the directory printed by the candidate replay. The node client uses its original locked tooling dependencies.

```bash
./research/failure-abi/signed.sh "$TRIAL" --live
```

Fresh signatures and block hashes can differ. Compare committed status, deployment bindings, rejected groups, numeric codes and signature validity. Preserve the [witness policy](../../docs/WITNESS.md) when extending these controls.

## Limits

The shared hex4 helper currently requires a single mapping across all mapped calls, with at most one mapped call per callable. Multiple verifier policies would need separately bound call sites. The checker validates the parent and the pinned dependency binding. It cannot prove the child cryptography. Child cycle totals are included in group totals without attributing them to a single generation. See the [feedback register](../../CELLSCRIPT_FEEDBACK.md) for the open compatibility and performance work.
