# Fiber programs with external channel messages

Both ProtocolBundle modes reproduce five [committed spends and one positive dry run](../failure-abi/signed.json) byte for byte. This is a replay of the [Failure ABI experiment](../failure-abi/). It uses its original [funding and commitment sources](../failure-abi/source/), the two trusted-verifier manifests in this repository and the [development compiler](compiler.rev). The newly compiled ELFs match the deployed SHA-256 and CKB data hashes. The original `ckb-auth` program remains external.

| Transaction | Raw witness bytes | Signed bytes | Auth dependency index | Observed status |
| --- | ---: | ---: | ---: | --- |
| Funding A to commitment | 112 | 453 | 1 | Committed |
| Funding B to commitment | 112 | 453 | 1 | Committed |
| Funding A with reversed CellDeps | 112 | 453 | 0 | Dry run accepted |
| Partial settlement | 157 | 607 | 1 | Committed |
| Final settlement | 157 | 460 | 1 | Committed |
| Revocation | 121 | 431 | 1 | Committed |

The [records](evidence.json) pair each Recipe with the exact transaction hash, complete signed byte digest, raw witness digest, relative delay and actual dependency position. The two funding A variants are alternatives spending the same Cell. Only one committed. They have identical witnesses and different raw transaction hashes. The [original funding rule](../../node/src/receipts.rs) clears the dependency vector for this signature. A new dependency order still requires binding the deployed code and rechecking all affected programs. Do not generalize this signature rule to other inputs or protocols.

## Verification boundary

- [Recipe and materialization](src/main.rs) resolve each input from its parent, select one actual Lock and retain the original channel bytes. The verifier identity is checked separately. Both Developer and Architect reject a stale witness commitment and an entry rebound to the other implementation. The report types cannot be substituted for each other.
- [SDK verification](check.mjs) exercises both generated encoders. The Locks accept zero generated entry bytes. The signed bytes remain in one raw slot at position 0. The application packs the whole record once. No signer gains permission to edit it. The raw schema label describes this application packing contract.
- Funding has 29 ProofPlan records, six inferred context reads and process replacement via EXEC. Schema 80 carries the dynamic selector `selected`. The commitment Lock has 140 records, 16 reads and SPAWN/WAIT. Both strict checks pass. A checked invocation still relies on the external program for cryptography.
- [VM verification](verify.sh) reuses the independent receipt tests with the actual ELFs compiled here. The tests check original signatures, deployment bindings, committed transactions, positive dependency controls and expected rejections in both arms. Offline execution does not establish chain inclusion or relative epoch maturity. The [node study](../../docs/SIGNED_NODE.md) describes the local chain.

The two channel implementations have different code identities. The replay preserves each deployed wire contract. No deployed channel changes its Lock or acquires a new signing format. This study covers selected spends. Live client integration, token channels and live HTLC transitions remain separate work.

## Reproduce

Use the [project prerequisites](../../README.md#reproduce), Node 22.18 or later, a full Git clone with the [historical commit](../failure-abi/baseline.rev), and checkouts containing the [compiler](compiler.rev) and [SDK](sdk.rev) commits. The compiler revision may be unavailable on the public remote.

```bash
research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The script extracts pinned development dependencies into a separate target tree, uses the original upstream build when available, and checks both mode outputs and the receipt replay. Public CI runs `node research/mixed-bundle/check.mjs --records-only` on the saved evidence and the regular public-pin checks. These projections add no new transactions to the original verdict corpus.
