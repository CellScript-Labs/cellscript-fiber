# Confirm channel message selection before signing

Two fresh local CKB 0.207.0 chains used [97d7eacd5](compiler.rev) with
the exact programs and published controls from the [driver](fixtures.rev).
Each trial committed deployment, opening, five original spends and
five translated spends. The [first](one/signed.json) and
[second](two/signed.json) receipts retain the sixteen expected node
refusals and two valid dependency reorder dry runs per chain. Each
assurance mode checked fourteen requests per trial. Opening uses the
ordinary CKB signing route. The channel delegates signature verification
to the pinned upstream auth program.

## Before each translated spend

The [test driver](driver.patch) checks five calls before it asks for
MuSig2 or ECDSA signatures. It retains the actual message
fields and the aggregate public key for joint signatures. Only the
last 64 joint signature bytes or 65 recoverable signature bytes are
zeroed. The [observer](preflight.rs) resolves the actual input Lock,
checks the parent and auth program hashes and reads the executed
helper address, return address and digest. The helper must match the
independently derived message and the intended operation. A separate
malformed header control stops before hashing at exit 5 every time.

| Step | Site | [First probe](one/before.json) cycles | [First signed](one/after.json) cycles | [Repeat probe](two/before.json) cycles | [Repeat signed](two/after.json) cycles |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fund A | 0 | 1,137,742 | 1,401,230 | 1,120,882 | 1,405,479 |
| Fund B | 0 | 1,141,086 | 1,376,463 | 1,146,165 | 1,397,071 |
| Partial settlement | 1 | 269,008 | 1,477,262 | 269,350 | 1,475,444 |
| Final settlement | 1 | 225,400 | 1,457,891 | 225,508 | 1,458,463 |
| Revoke | 0 | 1,196,496 | 1,444,189 | 1,177,294 | 1,398,488 |

Probe cycles are additional local VM work. The unsigned funding probes
end with 110. The three commitment probes end with 1. All final groups
exit with zero and reproduce the node cycles. The transaction hashes
stay fixed while the full packed hashes change. Funding and settlement
hash the raw transaction with an empty CellDepVec. Revocation reads a
packed output, its packed data, 28 Lock argument bytes and eight witness
bytes. The [wallet comparison](compare.mjs) requires both generated
SDKs to reproduce the same digest, artifact and selected operation.
The channel's existing negative exit differences remain visible.

This checks the observed branches of these deployments. A future
signature can change a branch in another program. Every submitted
transaction still requires independent verification with its real
seals and actual active groups. Reordering dependencies is a separate
signed dry run and does not trigger another signer request here.

## Reproduce

Prepare the [pinned original programs](../authoring-v16/signed/) and
dependencies in the repository root. Set REFERENCE_DIR if the two
original ELF files are stored outside target. Use Rust 1.97.1, Node 22,
a full compiler checkout and the cellc binary from the recorded pin.

```sh
export CELLC=/absolute/path/to/cellc
research/signer-preflight/replay.sh /path/to/CellScript
```

The script rebuilds the Locks and SDKs, checks the [receipt hashes](receipts.sha256),
runs the complete signed replay, reconstructs the probes and checks
their results against final execution. To collect new trials, set
CKB_BIN to the pinned local development executable and append `--fresh`.
Fresh results are isolated from the checked receipts.
