# Funding Lock and external Schnorr verification

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-fiber/blob/73123c2e2067aaf7d9c86a20b47bb68da82c67d9/docs/FUNDING.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

The [funding package](../funding/src/main.cell) implements the [upstream funding entry](https://github.com/nervosnetwork/fiber-scripts/blob/6bfcebfb62f2eee2af2cec881eaa795595268c58/contracts/funding-lock/src/main.rs). It admits one group input, requires the 16-byte empty WitnessArgs marker followed by a 32-byte x-only public key and a 64-byte signature, and uses the first 20 bytes of Script arguments as the expected key hash. The test includes trailing argument bytes. For a shorter argument the translation explicitly rejects. The reference's slice failure on short arguments is outside the tested exit contract.

Following [ba2c0e3](https://github.com/nervosnetwork/fiber-scripts/commit/ba2c0e3), the signing digest is CKB Blake2b over the raw transaction with its CellDep vector replaced by an empty vector. The Lock locates the upstream auth program by data hash. It invokes EXEC with four hex arguments carrying algorithm 7, the 96-byte witness suffix, that digest and the expected key hash. A returning call cannot authorize a spend.

## Trust boundary

[Cell.toml](../funding/Cell.toml) binds `helper:validate` to the exact verifier hash and `hex4-v1` adapter. The compiler runs with `DenyFailClosed`. The artifact checker admits the generated files and the test checks the runtime declaration, the dynamic dependency selection and `compiler_proves_internal_semantics = false`. The hash is enforced before delegation. The 40 nonblank, non-comment lines produce 22 ProofPlan records and zero strict findings with compiler 1f465296.

[Upstream provenance](https://github.com/nervosnetwork/fiber-scripts/blob/6bfcebfb62f2eee2af2cec881eaa795595268c58/deps/README.md) names ckb-auth b95f62ce. We check the actual upstream binary by SHA-256 `51d06e5c5b088424c51a6205eeede1a33054fd752a101cad0d545f32e01da33d` and CKB hash `24cbc0576afd0bb1e73871363d4724d5a09f428c16090a0f2cb71de6a4221372`. Its C and cryptographic implementation remains external. This experiment does not claim a source rebuild or proof of auth internals.

## Reproduction

Run `./scripts/check.sh` on Linux x86-64. The [reference builder](../scripts/reference.sh) uses the upstream Makefile, lockfile, Rust 1.85.1 and release profile with debug assertions. The Cargo source prefix is normalized. Host C compilers produced different binaries on Linux and CI. The reference now pins Zig 0.14.1 for target C and Rust 1.85.1 llvm-tools-preview for archive and strip operations. The measured funding ELF has SHA-256 `ab4663cbccacfb68f2c2158180f9954d56d8c99b437632a3ade0268991d9c966`. It differs from [upstream distribution checksums](https://github.com/nervosnetwork/fiber-scripts/blob/6bfcebfb62f2eee2af2cec881eaa795595268c58/checksums.txt). All four upstream funding tests pass on this reference. With the native Lock the MuSig2, duplicate group and wrong signature tests pass. The marker test rejects with code 5 where the upstream test requires 7. The diagnostic entry passes all four tests.

The [paired fixtures](../tests/support/funding.rs) use deterministic local Schnorr vectors, fixed synthetic input OutPoints and the [host VM versions](EQUIVALENCE.md) with a 10 million cycle ceiling. The two ELFs have distinct Script identities. Except for the intentional wrong-domain case, both sides sign the same digest and use the same witness bytes. Wrong-domain signatures use the respective unmodified raw transaction. The evidence compares scheduler cycles with a separate instrumented execution and checks the program digest at each EXEC generation.

## Observations

All 12 verdicts agreed. The five successful rows cover standard signing, reversed dependency order, an additional dependency, trailing Lock arguments and a shifted funding input. The seven rejections cover duplicate inputs, a malformed marker, short and long witnesses, a different signer, a different signing domain and missing auth. Both signature failures reach the actual verifier and return 110. The native Lock maps four of the earlier rejections to 5. The diagnostic entry preserves all 12 upstream numbers. See [all results](funding.json).

| Funding implementation | Parent ELF bytes | Parent code Cell CKB | Accept group cycles, sum | Reject group cycles, sum | Parent peak stack bytes | Parent peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust | 74280 | 74341 | 7274693 | 3067938 | 2576 | 618496 |
| CellScript | 14512 | 14573 | 7023997 | 2805269 | 5072 | 28672 |

A standard funding spend used 1,457,644 versus 1,407,188 cycles. Group costs include the actual auth execution whenever reached. The parent stack peak increased. The separate 150,904-byte auth ELF has an observed 9,616-byte stack peak and 163,840 touched page bytes on both sides. With a 20-byte Lock and no Type, its code Cell would cost another 150,965 CKB if deployed separately. EXEC replaces the parent. Generation peaks are reported separately.

The Rust entry file has 90 physical lines using the same counting rule. The CellScript count includes the diagnostic wrapper. See [commitment](COMMITMENT.md) and [signed channel replay](SIGNED_NODE.md) for the next transitions. Developer and Architect composition remain open.
