# Signed Fiber channel transitions

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-fiber/blob/73123c2e2067aaf7d9c86a20b47bb68da82c67d9/docs/SIGNED_NODE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

Run `./scripts/check.sh` to replay the [saved public transactions](signed.json) without a node. To generate fresh evidence, install the [project prerequisites](../README.md), Rust 1.95.0, Clang, libclang, CMake and the CKB native build dependencies. Run `./scripts/node.sh`. It builds the pinned node unless `CKB_BIN` points to an existing matching executable. The launcher checks the reported version and revision prefix. Record the binary SHA-256 for every run. A matching version string alone cannot attest a binary.

The [node revision](../node/ckb.rev) is [CKB 0.207.0](https://github.com/nervosnetwork/ckb/commit/f7fa4436737756f97a24e254f22c13a36316ecea). The retained run used SHA-256 `1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b`. Genesis is `0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5`. The harness only starts a disposable local integration chain. It creates fresh keys and nonce seeds in process. Neither private keys nor secret nonces are recorded.

## One run

1. The development miner deploys the five code cells and funds two ordinary secp256k1 accounts. The deployment uses the devnet always-success Lock. Each account contributes 2,000 CKB. Two separate recoverable signatures authorize one transaction funding four disjoint channel outputs of 1,000 CKB.
2. For each implementation the same pair of participants spends two separate funding cells into v1 commitments. Both parties exchange public nonces and partial signatures. Both aggregations must agree. The resulting Schnorr signatures bind raw transactions with CellDeps cleared. Reversing dependencies preserves validity in a dry run.
3. After mining additional blocks the first commitment pays 600 CKB to the local signer and retains 400 CKB in a marked successor. The input uses the agreed relative epoch fraction of 1/1000. The remote signer spends the successor at zero delay. Both signatures are recoverable ECDSA.
4. The second commitment is revoked from version 42 to 43. Both parties sign the first output, its nonempty length-prefixed data, the 28-byte args prefix and the version using MuSig2.

Each run commits 12 transactions, 11 of them signed. The 12 final signatures comprise six ECDSA and six aggregate Schnorr signatures. [Live checks](../node/src/chain.rs) bind the transaction hash, committed witnesses, status, spent inputs and live outputs. The public report omits the five ELF bodies. [Replay](../node/src/receipts.rs) restores them from pinned builds, restores the two genesis dependencies from ckb-system-scripts 0.5.4, checks the transactions and recovers or verifies the signatures. It runs all 11 signed transactions and both positive controls through CKB-VM and checks exact dry-run cycles. Offline replay does not prove block inclusion or epoch maturity. Use the live runner for those checks.

| Signed spend | Rust cycles | Native CellScript cycles |
| --- | ---: | ---: |
| Commitment A | 1422309 | 1380937 |
| Commitment B | 1447043 | 1408284 |
| Local partial | 1554424 | 1471235 |
| Remote final | 1529492 | 1445592 |
| Revocation | 1488723 | 1454061 |

These costs belong to the saved trial. OutPoints, code identities, signatures and execution costs change on a fresh chain. Use the [controlled comparison](COMMITMENT.md) for performance analysis.

## Negative controls

Each leg checks eight dry-run rejections and replays them offline against the exact input Lock, code hash and numeric exit. Header corruption, an altered aggregate signature, zero delay, a changed settlement hash, stale successor args, a one-shannon shortfall, an invalid final header and a lower revocation version produce Rust codes 7, 110, 6, 15, 19, 18, 14 and 17. Native codes are 5, 110, 5, 5, 5, 5, 5 and 5. The changed delay, successor args and amount have fresh valid signatures. The stale version check precedes signature verification. Tests also reject a swapped witness, a false expected code and a modified cost.

The [trace](../node/src/lifecycle.rs) tests the channel Scripts using local key pairs. It excludes routing, network coordination, off-chain key derivation, wallet integration, live HTLC and token settlement, adversarial scheduling and public deployment. Native and rebuilt programs use different data hashes. Existing channels cannot be assumed to accept a new Lock identity. Re-evaluate successor hashes, input grouping, outpoints, signing commitments and recovery plans before any proposed migration.
