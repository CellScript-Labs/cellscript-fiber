# Default build and signed replay

The [compiler pin](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d) uses Edition 2027, authoring v17.
52 paired numeric exits match, including 29 rejections. Both Locks run all 19 upstream tests directly. The funding Lock transfers execution to the Schnorr verifier. The commitment Lock spawns the pinned authentication program. The signed review covers five committed spends and a positive dry run with reordered dependencies. The diagnostic harness has a separate entry type and supplies no deployment evidence.

| Corpus | Program | Pairs | Accepted | Group cycles | Tx bytes | ELF B | CKB | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [funding](funding.json) | Rust | 12 | 5 | 10,342,631 | 4,873 | 74,280 | 74,341 | 2,576 | 618,496 |
| [funding](funding.json) | CellScript | 12 | 5 | 9,725,251 | 4,873 | 14,328 | 14,389 | 3,904 | 24,576 |
| [commitments](commitments.json) | Rust | 40 | 18 | 36,593,315 | 22,691 | 107,472 | 107,533 | 3,776 | 655,360 |
| [commitments](commitments.json) | CellScript | 40 | 18 | 34,657,565 | 22,691 | 53,616 | 53,677 | 14,704 | 73,728 |

The v17 Locks use fixed witness widths and bulk hash appends. Settlement reads the little-endian amount through a typed witness view. Compared with the [previous default](https://github.com/CellScript-Labs/cellscript-fiber/blob/6b91db1cb2d7a9fc9cab9ef45f6af057cffbdfbf/docs/DEFAULT.md), Funding saves 91,502 cycles and adds 48 bytes of peak stack. Commitment saves 270,987 cycles and adds 128 bytes of peak stack and 320 ELF bytes. Transaction lengths and numeric exits agree in every pair.

Each program runs once per fixture. Cycles and serialized transaction
bytes are sums. The rows include rejected cases. Code dependency changes
can change transaction length. Stack and touched guest page bytes are
observed maxima for the initial program. Code Cell capacity assumes the
recorded deployment layout. Include separate verifier dependencies when
estimating the total capacity. Group cycles include any executed verifier.
The JSON rows retain individual observations.

## Reproduce

Build the pinned default programs using the [project prerequisites](../README.md#reproduce). Run the replay, witness and failure ABI tests. The [signed transactions](signed.json) can also be replayed with the node crate’s receipt tests. The [mixed bundle study](../research/mixed-bundle/) records the earlier SDK comparison.

The selected deployment identities are part of these fixtures. Any ELF
change requires fresh dependency resolution and signature review.
The [earlier project](https://github.com/CellScript-Labs/cellscript-fiber/tree/73123c2e2067aaf7d9c86a20b47bb68da82c67d9)
preserves its original artifacts and measurements. No production
equivalence or mainnet deployment is claimed.
