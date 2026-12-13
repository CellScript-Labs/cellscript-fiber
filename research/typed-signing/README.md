# Selecting the signing operation from a channel artifact

[CellScript e4e1b0984](compiler.rev) binds the raw transaction projection
and the packed gather to separate typed operations. The funding Lock
contains just the raw operation. The commitment Lock has two operations.
Selecting its first operation unconditionally would sign the wrong
message for both partial and final settlement.

| Translated Lock | Branch | Owner | Operation index | Signed bytes |
| --- | --- | --- | ---: | --- |
| Funding | Fund A or B, including a dependency reorder | `helper:validate` | 0 | Raw transaction rebuilt with empty CellDeps |
| Commitment | Partial or final settlement | `helper:validate` | 1 | Same projection |
| Commitment | Revoke | `helper:revoke` | 0 | Output zero, its serialized Bytes, 28 argument bytes and 8 version bytes |

The [site check](sites.mjs) compares the generated manifest with the
exported operation list. It requires the exact operation kinds and
owners. It chooses the branch using the channel transition, before
comparing the digest. The raw call takes no domain, field list or span
arguments. For revocation the host derives the ranges and suffix using
the resolved input, witness and transaction. Typed sites describe
possible operations. They cannot establish which branch executes.

The [fixture revision](fixtures.rev) provides the wire encoder, resolved
field checks and Rust signature and VM oracle. The recorded Lock hash
identifies the actual group. On original transactions, the generated
translated operation is an interoperability control only. The
`artifact` in a site record always identifies the translated artifact.
Only the translated arm deploys that artifact. The original wallets
use ordinary secp signing for the opening. Both assurance modes share
the same receipts. Only independent builders bind verified artifacts.

## Two fresh local chains

Each CKB 0.207.0 chain committed deployment, opening and five transitions
on each arm. Each arm also passed a dependency reorder dry run and
refused eight controls. The Rust replay verifies all signatures and VM
outcomes. In each mode the SDK reconstructed 28 requests across both
chains, including four ordinary opening requests. The 24 channel
requests exercised 20 raw operations and four packed gathers.
Changing output data changes the signed digest. Swapping review APIs,
using an unrelated input OutPoint or selecting an incompatible operation
fails. A higher revocation version changes the digest and invalidates the
old Schnorr signature in the host check. Node rejection of the earlier
version remains a separate observation.

| Trial | Node | Rust oracle | Field coverage | Typed operations |
| --- | --- | --- | --- | --- |
| First | [Transactions](one/signed.json) | [Messages](one/oracle.json) | [Coverage](one/coverage.json) | [Sites](one/sites.json) |
| Repeat | [Transactions](two/signed.json) | [Messages](two/oracle.json) | [Coverage](two/coverage.json) | [Sites](two/sites.json) |

| Transaction cycles | Original 1 | Translated 1 | Original 2 | Translated 2 |
| --- | ---: | ---: | ---: | ---: |
| Fund A | 1,450,037 | 1,400,297 | 1,433,440 | 1,391,936 |
| Reordered A, dry run | 1,449,453 | 1,399,006 | 1,432,856 | 1,390,645 |
| Fund B | 1,446,780 | 1,376,799 | 1,442,023 | 1,383,735 |
| Partial | 1,544,254 | 1,483,901 | 1,552,828 | 1,486,979 |
| Close | 1,516,799 | 1,419,134 | 1,511,839 | 1,447,373 |
| Revoke | 1,475,186 | 1,450,666 | 1,488,673 | 1,427,995 |

All four programs retain their [original SHA-256 values](../authoring-v16/signed/programs.sha256).
The metadata change adds no guest instructions. Cycle totals include
external verification on different messages. Several translated exits
still collapse to 5. No general channel equivalence is claimed.

## Reproduce

Use Node 22.18 or later, a Git checkout including [the fixture
revision](fixtures.rev) and the [signed study prerequisites](../authoring-v16/signed/).
Build a separate compiler at [compiler.rev](compiler.rev). The local node
driver uses its own pinned development tools.

```sh
./scripts/prepare.sh --node
./scripts/reference.sh
export CELLC=/absolute/path/to/cellc
research/typed-signing/replay.sh
```

Set `REFERENCE_DIR` to an absolute path to reuse built reference programs.
Set `CKB_BIN` to the pinned executable and append `--fresh` for two new
isolated local chain trials. The script prints the output directories and
preserves archived receipts.
