# Channel signing coverage

Two disposable CKB 0.207.0 chains at [the node pin](../../node/ckb.rev)
each committed deployment, opening and ten channel transactions. The
opening uses two standard wallets. The original and translated Locks
each exercise two funding transactions, a partial settlement, a close
and a revocation. Each arm also succeeds on a dependency reorder by dry
run and rejects eight controls. The four programs match the archived
[SHA-256 manifest](../authoring-v16/signed/programs.sha256).

The [SDK review](check.mjs) selects the complete resolved Lock by Script
hash. The [reference](oracle.rs) first calls the existing Rust receipt
verifier. It checks the actual ECDSA and aggregate Schnorr signatures,
the transactions, original failure identities, translated failure
identities, external verifier identity and VM costs. It then exports
independent message digests and full packed hashes using ckb-types.

Each assurance mode checked 14 requests per chain. The SDKs produced
identical coverage records in both trials. The opening wallets have
equal digests and different coverage descriptors. Funding and ordinary
settlement replace CellDepVec with an empty vector. Reordering changes
the packed hash while retaining the signature. Revocation covers output
zero, its packed Bytes, the first 28 Lock argument bytes and the next
big-endian version. The node refused an earlier version. Separately, a
higher version changed the digest and failed the old Schnorr signature
in the host verifier. The SDK also checks a seal edit, changed output
data and a mismatched OutPoint on each request.

| Evidence | Signed transactions | Independent digests | Wallet coverage |
| --- | --- | --- | --- |
| First trial | [Node](one/signed.json) | [Rust](one/oracle.json) | [SDK](one/coverage.json) |
| Repeat | [Node](two/signed.json) | [Rust](two/oracle.json) | [SDK](two/coverage.json) |

| Group transaction | Original 1 | Translated 1 | Original 2 | Translated 2 |
| --- | ---: | ---: | ---: | ---: |
| Fund A | 1,440,932 | 1,398,927 | 1,436,775 | 1,386,718 |
| Reordered A, dry run | 1,440,348 | 1,397,636 | 1,436,191 | 1,385,427 |
| Fund B | 1,436,177 | 1,393,647 | 1,462,412 | 1,407,353 |
| Partial | 1,534,276 | 1,480,458 | 1,561,715 | 1,503,631 |
| Close | 1,495,290 | 1,456,366 | 1,513,003 | 1,449,045 |
| Revoke | 1,482,287 | 1,425,097 | 1,461,052 | 1,447,297 |

Cycles include the external auth program. Deployment identities and
messages differ between arms. These totals cannot isolate the cost of
a language construct. The SDK work is off chain. Both modes use the
same signed transactions. The translated Lock still maps several
failures to 5. Coverage parity leaves this difference intact. The
selected paths do not establish full channel equivalence.

## Reproduce

Use Node 22.18 or later, full history including [fixtures.rev](fixtures.rev)
and the prerequisites in the [signed study](../authoring-v16/signed/).
Prepare the reference programs and build a separate CellScript binary
at [compiler.rev](compiler.rev). The node harness keeps the repository's
pinned development tooling. The external binary builds the two translated
Locks with both assurance settings, verifies the independent artifacts
and generates both SDKs.

```sh
./scripts/prepare.sh --node
./scripts/reference.sh
export CELLC=/absolute/path/to/cellc
research/wallet-coverage/replay.sh
```

Set `REFERENCE_DIR` to the absolute directory of already-built reference
ELFs to reuse them. To create two new local chains, set `CKB_BIN` to the
absolute pinned CKB executable and add `--fresh`. The script prints the
new evidence directories. It never replaces the archived receipts.
