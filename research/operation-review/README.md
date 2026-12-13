# Transaction operations in the generated builders

[CellScript 4b653752c](https://github.com/CellScript-Labs/CellScript/commit/4b653752c8dafea7e0f4ea74c067bb3c1440216a)
compiled the [authoring v16 sources](../authoring-v16/) twice. Each
Developer build and its independently checked Architect counterpart
produced identical ELF bytes. Each mode passed 36 generated tests
and skipped 24 conditional tests.

| Entry | ELF bytes | Versus migration ELF | ProofPlan rows | Operations | Pass per mode | Skip per mode |
| --- | ---: | --- | ---: | --- | ---: | ---: |
| `commitment-unlock` | 53288 | same | 101 | packed, raw-without-cell-deps | 3 | 9 |
| `commitment-diagnostic` | 53248 | same | 101 | packed, raw-without-cell-deps | 10 | 2 |
| `funding-unlock` | 14344 | same | 25 | raw-without-cell-deps | 3 | 9 |
| `funding-diagnostic` | 14304 | same | 25 | raw-without-cell-deps | 10 | 2 |
| `src_main.cell-verify` | 2256 | same | 7 | none | 10 | 2 |

The [bound Lock study](../lock-bindings/) selects the operation by channel transition. The diagnostic entries repeat the same two code paths. Only the actual Locks in that study have deployment evidence. Four additional ProofPlan rows bind the raw projection, one in each affected entry.

The [records](records.json) bind both program digests, plan digests
and the exact ordered operations. The [check](verify.mjs) verifies
the previous entry EffectFacts and all pre-existing plans. It compares
the two interfaces, typed semantics, runtime ABI, codecs, handles,
witness contracts, domains and operation lists. Only the independent
builder carries a verified bundle ID. Matching ELFs establish equal
guest code for these two build modes. A changed ELF needs its own
deployment review even when the size stays the same.

See [the SDK and transaction comparison](../dual-sdk/) and
[earlier signed receipts](../authoring-v16/signed/) for their exact
fixture and compiler revisions. This check adds no signed transactions,
deployment claims or execution measurements.

## Reproduce

Use a clean checkout with Node 22.23.2, npm 10.9.8 and TypeScript 5.9.3
on PATH. Build a separate native compiler at [compiler.rev](compiler.rev).
Run from the repository root.

```sh
CELLC=/absolute/path/to/cellc node research/operation-review/verify.mjs
```

The script builds under a temporary directory in `target/`, checks
the complete records and removes only that temporary directory.
