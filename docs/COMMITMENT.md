# Commitment Lock

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-fiber/blob/73123c2e2067aaf7d9c86a20b47bb68da82c67d9/docs/COMMITMENT.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

A party may enforce the channel state after a delay, resolve pending payments with a preimage or expiry, or revoke a commitment using a jointly signed output. This [implementation](../commitment/src/main.cell) follows the [pinned Rust entry](https://github.com/nervosnetwork/fiber-scripts/blob/6bfcebfb62f2eee2af2cec881eaa795595268c58/contracts/commitment-lock/src/main.rs). The settlement flag dates to [8387efd0d](https://github.com/nervosnetwork/fiber-scripts/commit/8387efd0d). The [full payment hash change](https://github.com/nervosnetwork/fiber-scripts/commit/7d112d9c5) extended the legacy format. The [successor Type restriction](https://github.com/nervosnetwork/fiber-scripts/commit/e7e1c9ba5) is also part of this reference. These are upstream protocol decisions.

## Wire behavior

- Exactly one group input. The 57-byte args hold a 20-byte aggregate key hash, an eight-byte little-endian relative epoch delay, an eight-byte big-endian version, a 20-byte settlement hash and one flag. The 58-byte layout appends feature byte 1.
- Four little-endian words of 16 precede the branch selector. A zero selector takes revocation. The new version may equal or exceed the current version. Schnorr auth binds output zero, its length-prefixed data, the first 28 argument bytes and the proposed version. The translation expects the canonical 96-byte key and signature suffix.
- A nonzero selector takes settlement. The hash commits to the pending count, the ordered entries and two key-hash and u128 amount pairs. The unlock stream runs to the witness end. Each unlock carries an index, preimage flag, 65-byte recoverable signature and optional 32-byte preimage. Signatures cover the raw transaction with empty CellDeps.
- Legacy HTLCs carry 20 payment hash bytes. Version 1 carries all 32. Both BLAKE2b and SHA-256 paths are exercised. The first settlement requires one third of the delay for a preimage, two thirds for expiry or the full delay for a party payout. Expiry selects the first absolute timestamp input. The party and direction select the signer.
- Unresolved entries keep their order. The successor at output zero retains script identity, the first 36 argument bytes and layout. It commits to the remaining entries and clears a settled party. A CKB successor must preserve the untyped form and remaining capacity. Typed successors preserve the Type hash and little-endian u128 amount. Pure HTLC settlements also check typed capacity. The fixtures include high words above 64 bits, saturating subtraction and a successor retaining the middle of three entries.
- Signature verification follows successor validation. Algorithms 0 and 7 use the [two helper bindings](../commitment/Cell.toml) and the same external [auth binary](FUNDING.md). The host does not emulate those checks. CellScript delegates each signature through SPAWN and WAIT. A rejected child fails closed.

## Reproduce and interpret

`./scripts/check.sh` builds the original release using the [same toolchain as funding](FUNDING.md). The 107,472-byte commitment reference has SHA-256 `b6f907bdc2d9393aafd2d15d3dccd1fdb7d8021c68ec6e9f7da21c1263f2d386`. It differs from the upstream release checksum. Keep this rebuilt reference separate from any deployed identity.

The [40 comparisons](commitments.json) run [synthetic fixtures](../tests/support/commitment.rs) under ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14 with a 100 million cycle ceiling. The selected group uses VM version 2. Each recorded VM must execute the expected code digest. Verification includes all Script groups. The group trace uses a separate run and checks agreement with the scheduler. The auxiliary input and token Type use always-success for isolation. The tests exercise token accounting in this Lock only. Capacity balance, token authorization and since maturity require additional validation outside these fixtures.

| Native program | Parent ELF bytes | Parent code Cell CKB | Sum over 18 accepts | Sum over 22 rejects | Parent peak stack bytes | Parent peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust | 107472 | 107533 | 31790341 | 4802974 | 3776 | 655360 |
| CellScript | 55520 | 55581 | 31209444 | 3802777 | 17472 | 77824 |

The [memory and capacity conventions](EQUIVALENCE.md) apply. The largest observed child stack displacement is 9,712 bytes and its touched pages total 163,840 bytes. The tables give per-VM maxima. Adding separate maxima cannot establish simultaneous peak memory. Child execution is included in group cycles. The native Lock uses substantially more parent stack. The Rust and CellScript entry files contain 568 and 284 lines excluding blanks and whole-line comments, including diagnostic or test code in either file. The count excludes dependencies, manifests and host infrastructure.

For successors the different code hashes change the signed output and can change auth costs. Four accepted comparisons have identical signing digests and witness bytes. `Subsequent`, `Saturating`, `Revoke` and `EqualVersion` sum to 5,931,833 versus 5,775,994 cycles. Treat the remaining comparisons as application workloads with different identities. The ratios do not isolate compiler optimization.

## Compatibility

| Entry used as a Lock in the test VM | Upstream tests passed | Funding exit differences | Commitment exit differences |
| --- | ---: | ---: | ---: |
| Rebuilt Rust | 19/19 | baseline | baseline |
| CellScript native `lock unlock` | **7/19** | 4/12 | 22/40 |
| CellScript `action diagnostic` | 19/19 | 0/12 | 2/40 |

The upstream suite includes four CI configuration tests. Run `./scripts/upstream.sh native` after the build for the unmodified failure result. One funding and eleven commitment tests stop at numeric rejection assertions. Some positive steps later in those tests are therefore unreachable. Run `./scripts/upstream.sh diagnostic` for the independent numeric comparison. Both wrappers call the same private validator. The numeric probe is a Type-group artifact in the compiler contract. It cannot stand in for a native Lock in assurance or deployment. The separate [signed replay](SIGNED_NODE.md) uses only native Locks.

All 52 paired verdicts agree. Numeric differences remain material to clients. Native false returns 5. A failed auth child on `WrongKey` or `WrongRevokeKey` exits through runtime code 1 in both CellScript artifacts, versus 23 in Rust. [Feedback and reproduction](../CELLSCRIPT_FEEDBACK.md) record the limitations. This corpus excludes arbitrary malformed slices, resource exhaustion, all combinations of invalid fields and the off-chain channel state machine.

## Artifact scope

For native funding and commitment the harness checks Lock-group metadata, 22 and 85 ProofPlan records, zero strict issues, 6 and 16 EffectFacts context reads, EXEC and SPAWN/WAIT respectively and no declared lifecycle operations. It also checks the two diagnostic artifact roles separately. The absence of lifecycle operations reflects direct byte-level validation. It does not prove state continuity or supply a Recipe. Independent artifact checking, VM verification and node inclusion carry different evidence. Developer and Architect ProtocolBundle acceptance remains open.
