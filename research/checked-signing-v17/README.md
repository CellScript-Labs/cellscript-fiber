# Fiber signing execution on 0.40

This [#145](https://github.com/CellScript-Labs/CellScript/issues/145)
experiment compares the actual Funding and Commitment Lock calls with
the signing operation selected by each generated SDK. It uses a [new local
deployment](signed.json) and the [previous v17 deployment](../checked-v17/receipts/signed.json).
Both used CKB 0.207.0 at [the same revision](../../node/ckb.rev).
Each channel has five confirmed steps and one successful dry run that
changes dependency order. Blank seals and malformed headers are VM
controls constructed during replay.

## Call identity and ordered reads

On [this compiler](https://github.com/CellScript-Labs/CellScript/commit/8ce2dff0e2da4d9f5efaff40c365bbdfd9a1e5f6),
revocation uses operation 10 in block 19 of `helper:revoke`. Its call
instruction lies in a separate machine fragment. The [call map](map.mjs)
follows 14 conditional edges to the typed block, checking uniqueness,
reachability and helper ownership at each step. It also checks the
operation index, target, operand locals and result local. Controls reject
a second predecessor, another owner, an unreachable fragment, another
block, swapped operand identity and a changed result or operation.

The [second observer](observed.rs) independently admits the ELF, metadata,
lowering and source map. It compares the helper entry and return address
with [direct VM observation](../executed-operations/observe.rs).
The checker reads the actual transaction ranges and compares the completed
digest with the wallet request. Revocation uses the first serialized output,
its framed data, 28 Lock argument bytes and an eight-byte version.
The other five steps use the raw transaction hash without dependencies.

| Step | Helper PC | Return PC | Transaction reads | Copied bytes | First group cycles | Second group cycles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Funding | 68,800 | 66,996 | 3 | 255 | 1,383,097 | 1,402,241 |
| Second funding | 68,800 | 66,996 | 3 | 255 | 1,384,763 | 1,394,823 |
| Reordered dependencies | 68,800 | 66,996 | 3 | 255 | 1,382,434 | 1,401,578 |
| Partial settlement | 82,584 | 78,548 | 4 | 364 | 1,467,021 | 1,491,244 |
| Close | 82,584 | 78,548 | 3 | 217 | 1,460,869 | 1,442,944 |
| Revocation | 79,768 | 68,808 | 3 | 108 | 1,424,408 | 1,446,575 |

Read counts include successful transaction size probes. Cycles include
the parent, child and loading costs for the signed Lock group.
[First execution](one-execution.json) and [second execution](two-execution.json)
split those costs and retain eight additional rejections per deployment.
Both SDKs reproduce 14 wallet requests per deployment, including the
original programs and opening transaction. The [first](one-bindings.json)
and [second](two-bindings.json) sets of bundle commitments cover the six
translated steps in each assurance mode.

A malformed header exits before hashing or launching a child, with
code 7 for [Funding](../../funding/src/main.cell) and 14 for
[Commitment](../../commitment/src/main.cell). Zeroing only the seal
preserves the observed operation, digest and read counts. The blank
Funding request exits 110 and the blank Commitment request exits 23.
The signed requests exit zero. Digest agreement alone grants no authority.

## Reproduce

Use a full clone, Node 22.18 or newer, the pinned Rust toolchains and
the [project reference build](../../scripts/reference.sh). From the
project root run the following commands.

```sh
./scripts/prepare.sh --node
./scripts/reference.sh
research/checked-signing-v17/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The [offline replay](replay.sh) starts from [the driver pin](driver.rev)
and builds the CLI and both admission modes from [compiler.rev](compiler.rev).
It checks both Lock ELFs against the [program manifest](../checked-v17/programs.sha256).
The [patch](replay.patch) combines the existing SDK comparison, VM
observation and Lock binding checks. Local and archived bundle identities
are recomputed with their own build paths. All execution rows must match
the [archived results](receipts.sha256). The root observer trusts the
local VM runner to supply the actual steps. Replay cannot refresh node
inclusion or establish behavior for other scripts or transaction shapes.
