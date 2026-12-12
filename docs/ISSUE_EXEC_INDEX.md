# Show runtime-selected dependency indices in EXEC proof summaries

Unfiled CellScript issue candidate. Medium severity for proof review and diagnostics. Reproduced with [1f465296](https://github.com/CellScript-Labs/CellScript/tree/1f465296582894c0269e890a6fd05c8f9fc1e1b8), 0.33.0-alpha.2, Edition 2027, x86-64 Linux and Rust 1.97.1.

## Reproduce

In a clean checkout of [the funding case](https://github.com/CellScript-Labs/cellscript-fiber/tree/c1f42e455b7dc710287bc2d585a55b6dcaf1249c) install the README prerequisites and jq. A metadata-only observation needs no signatures or CKB node.

```sh
./scripts/prepare.sh
cargo run --locked
jq -r '.runtime | (.ckb_runtime_accesses[] | select(.syscall == "EXEC") |
  [.source, .index, .provenance.index.kind, .provenance.index.binding] | @tsv),
  (.proof_plan[] | select(.feature | startswith("exec-process-replacement")) | .detail)' \
  target/artifacts/funding.elf.meta.json
```

The structured access records a dynamic index bound to `selected` and a numeric placeholder of 0. The generated detail reads `EXEC exec-process-replacement from CellDep#0 bound to ckb::exec_cell_dep_hex4`. A reviewer relying on the summary can incorrectly conclude that the verifier must occupy slot 0.

## Independent evidence

The [funding fixtures](../tests/support/funding.rs) select auth by hash. Run `./scripts/check.sh` for the full two-generation CKB-VM comparison. Signed spends pass with auth at positions 0, 1 and 2. A missing dependency rejects. Each execution verifies the SHA-256 of each VM program. The same display occurs for the u8 argument adapter.

| Lock | Dynamic binding | Verified dependency position in the fixture |
| --- | --- | --- |
| [Fiber](../funding/src/main.cell) | selected | 0, 1, 2 |
| [RGB++](https://github.com/CellScript-Labs/cellscript-rgbpp/blob/5b3cd8a638eb637f4da2600c82a08561ff1d69da/tests/support/time_lock.rs) | position | 4 for the first genuine proof |
| [ML-DSA-65](https://github.com/CellScript-Labs/cellscript-mldsa-falcon/blob/59ba8803283a1b44d3d29badd704f9384ffcb8c8/tests/support/signed.rs) | position | 1 |
| [SLH-DSA](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/blob/80d468e7e605147c4fd6389a6c35cdb6ed5e3741/tests/support/signed.rs) | position | 1 |

## Expected result and acceptance

Render the binding when the structured index is dynamic. Use a literal position only for a statically resolved index. Exercise a literal zero and both dynamic adapters, check consistency of summaries and references, and retain independent artifact validation. If a stable claim identifier includes this text, account for the versioned identity change. The evidence concerns presentation. Runtime hash checking and execution selected the intended verifier in these cases.

## Resolution check · 2026-12-12

Local change `79b5b531c` passed the dynamic and literal index checks in the compiler and editor. A VM-only downstream consumer exercised the eleven selected Locks across these four projects. The renderings now use `CellDep#$selected` or `CellDep#$position`. The eleven executables matched their pinned builds byte for byte. Recreate proof summaries and any metadata-bound bundle identities after upgrading. The research repositories retain their original compiler pin. Keep this candidate unfiled while the development fix awaits publication.

## Current development contract

Local compiler `5ee88b677` requires metadata schema 80. Read the selector from `provenance.index`. A static selector has a value, while a dynamic selector names its binding. The runtime access has no separate numeric index. The independent checker rejects a schema 79 record, a missing selector and a mixed record with an extra top-level numeric field. The VM-only consumer repeated the eleven strict checks and ELF comparisons on schema 80. All passed. Rebuild metadata, proof records and ProtocolBundle identities when moving to this compiler.
