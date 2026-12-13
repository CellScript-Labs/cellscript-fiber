# Which operation actually executed in the channel Lock?

The [first](one.json) and [second](two.json) reports replay the two
[typed signing trials](../typed-signing/) at the [compiler revision](compiler.rev)
used for [Lock binding](../lock-bindings/). There are no new node transactions.
The guest ELF files match the deployed data2 programs byte for byte.

The [call map](map.mjs) requires one unambiguous machine call edge per
typed operation. It uses the checked lowering block, owner and runtime
entry, before reading a wallet selection. The [observer](observe.rs) reads
the parent VM at the helper entry and return, including the actual output
buffer and, for revocation, both span vectors and both local byte vectors.
The [test](executed.rs) compares the selected operation, complete packed
transaction, digest and underlying fields with the independent Molecule
reconstruction and both archived SDK reviews. The ordinary group verifier
runs separately. The diagnostic replay must match its exit and cycles.

| Step in each trial | Site | Entry PC | Return PC | Parent peak stack bytes | First group cycles | Repeat group cycles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Fund A | 0 | 68828 | 66980 | 3904 | 1400297 | 1391936 |
| Fund B | 0 | 68828 | 66980 | 3904 | 1376799 | 1383735 |
| Reorder A, dry run | 0 | 68828 | 66980 | 3904 | 1399006 | 1390645 |
| Partial settlement | 1 | 83648 | 79696 | 11408 | 1483901 | 1486979 |
| Final settlement | 1 | 83648 | 79696 | 6976 | 1419134 | 1447373 |
| Revoke | 0 | 80904 | 68800 | 14624 | 1450666 | 1427995 |

Settlement and funding both execute the raw projection with an empty
CellDepVec. The two revocations execute the packed operation. Seven
negative cases per trial exit with 5 before reaching either helper.
The incorrect funding signature computes a valid digest and exits
with 110 in both trials. A digest cannot grant signature authority.

Each record separates parent instruction and synchronous syscall cycles,
external verification, and scheduler and loading cost. The stack baseline
is the initial guest stack pointer. Observation reads could touch memory,
so this study makes no peak page claim. It covers only these executable
identities, inputs, and call edges. This is retrospective execution
evidence. General branch selection before signing remains open.

## Reproduction

Use the pinned Rust toolchain, Node 22 and a full Git checkout with
[these fixtures](fixtures.rev). Build a separate cellc at the compiler
revision. Prepare the reference build as in the repository README.

```sh
./scripts/prepare.sh --node
./scripts/reference.sh
export CELLC=/absolute/path/to/cellc
research/executed-operations/replay.sh /path/to/CellScript
```

Set REFERENCE_DIR to an absolute path to reuse the original ELF files.
The replay checks their SHA-256 digests and requires both reports to match.
