# Fiber native Lock revalidation

The original Rust Locks and the mapped CellScript Locks each pass **19 of 19** unmodified upstream tests. The paired corpus agrees on all **23 accepts and 29 refusals**, including every numeric exit. The original boolean translation agrees on verdicts and matches three refusal codes. The Type diagnostic entry contributes no results to these counts.

## Reproduce

Start from a full clone with the [repository prerequisites](../../README.md), Node 22.18.0 and the toolchains in [CI](../../.github/workflows/replay.yml).

```sh
./research/current/replay.sh
FIBER_COMPILER=control ./research/current/replay.sh
CKB_BIN=/absolute/path/to/ckb ./research/current/replay.sh --fresh
```

The [translation commit](translation.rev) pins both the boolean source and the [typed Lock study](../failure-abi/). The current compiler is [b52e7e278](compiler.rev). The archived signed run used [6e4438686](control-compiler.rev). Each invocation rebuilds the original reference and both translation variants. The script extracts exact commits into a new directory under `target`. Local Git object stores can be supplied through `CELLSCRIPT_REPO` and `CKB_SDK_REPO`. The optional live step requires the [pinned local node](../../node/ckb.rev) and creates new participants, signatures and outpoints. It keeps the reviewed files intact.

The boolean run checks every row against the [earlier frame experiment](../function-frames/candidate/). The mapped run checks the independent ELF records, process effects, proof counts and failure catalogue against the [reviewed manifest](../failure-abi/report.json). Funding has 29 ProofPlan records and commitment has 140. Both report zero strict issues. The checker verifies the admitted parent and dependency contract. External cryptography remains a separate trust boundary.

## Failure priority on signed transactions

[Node receipts](signed.json) and [group traces](signed-groups.json) cover two deployments, original and translated. Each side has five confirmed spends, one successful dependency reorder in a dry run and twelve refusals. The reorder changes the transaction hash while retaining the same witness bytes. Both ProtocolBundle assurance modes reproduce all six successful bodies on the translated side. See [SDK evidence](evidence.json). No refusal counts as a committed transaction.

| Condition | Exit | External execution |
| --- | ---: | --- |
| Other participant signs the local settlement | 23 | Child rejects |
| Same wrong participant signs a settlement with zero delay | 6 | No child |
| Wrong signer, stale successor and one shannon missing | 19 | No child |
| Damaged revocation seal | 23 | Child rejects |
| Invalid funding signature | 110 | EXEC replaces the parent |

The [node controls](node.patch) reconstruct altered transactions and check the signer for re-signed settlements. The [trace check](trace.rs) resolves the input Lock, measures each VM generation and reconciles stepped and authoritative group cycles. The two early exits above constrain check ordering in these examples. No syscall transport failure is inferred from a child refusal.

## Cost with one compiler and two source variants

Totals cover the [12 funding](funding.json) and [40 commitment](commitments.json) paired cases. The separate live sample has fresh transaction identities. Stack is the largest observed parent stack in each paired set, in bytes.

| Group | Variant | ELF bytes | Stack | Group cycles |
| --- | --- | ---: | ---: | ---: |
| Funding | Rust | 74,280 | 2,576 | 10,342,631 |
| Funding | Boolean | 14,440 | 3,904 | 9,854,485 |
| Funding | Mapped | 14,456 | 3,904 | 9,844,089 |
| Commitment | Rust | 107,472 | 3,776 | 36,593,315 |
| Commitment | Boolean | 53,688 | 14,624 | 34,876,732 |
| Commitment | Mapped | 53,760 | 14,624 | 34,893,042 |

[Reconciliation](compare.mjs) splits the mapped minus boolean difference into parent, verifier and remaining loading or scheduling work. Funding changes by +144, −10,588 and +48 cycles. Commitment changes by +8,260, +7,330 and +720. Deployment changes alter the signing digest. The same verifier can therefore have a different cost. Both mapped ELFs grow. This experiment misses a strict zero-overhead target.

These observations cover the pinned cases and original auth binary. They leave full protocol equivalence, client migration and production deployment open.
