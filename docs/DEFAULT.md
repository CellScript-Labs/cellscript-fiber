# Default build and signed replay

The [compiler pin](https://github.com/CellScript-Labs/CellScript/commit/246a0694582619ed54f2f2d2f53d1fc730713fe9) uses Edition 2027, authoring v16.
52 paired numeric exits match, including 29 rejections. Both Locks run all 19 upstream tests directly. The funding Lock transfers execution to the Schnorr verifier. The commitment Lock spawns the pinned authentication program. The signed review covers five committed spends and a positive dry run with reordered dependencies. The diagnostic harness has a separate entry type and supplies no deployment evidence.

| Corpus | Program | Pairs | Accepted | Group cycles | Tx bytes | ELF B | CKB | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [funding](funding.json) | Rust | 12 | 5 | 10,342,631 | 4,873 | 74,280 | 74,341 | 2,576 | 618,496 |
| [funding](funding.json) | CellScript | 12 | 5 | 9,816,753 | 4,873 | 14,328 | 14,389 | 3,856 | 24,576 |
| [commitments](commitments.json) | Rust | 40 | 18 | 36,593,315 | 22,691 | 107,472 | 107,533 | 3,776 | 655,360 |
| [commitments](commitments.json) | CellScript | 40 | 18 | 34,928,552 | 22,691 | 53,296 | 53,357 | 14,576 | 73,728 |

Each program runs once per fixture. Cycles and serialized transaction
bytes are sums. The rows include rejected cases. Code dependency changes
can change transaction length. Stack and touched guest page bytes are
observed maxima for the initial program. Code Cell capacity assumes the
recorded deployment layout. Include separate verifier dependencies when
estimating the total capacity. Group cycles include any executed verifier.
The JSON rows retain individual observations.

## Reproduce

Start with a full Git clone, the [project toolchain](../README.md#reproduce)
and Node 22.18 or newer with npm. From the repository root, run

```sh
./research/mixed-bundle/replay.sh
```

This includes the paired VM suite and [offline node replay](signed.json).
The [signed review](../research/mixed-bundle/) checks transaction bytes
through the generated Developer and Architect builders. The two modes
share the same [compiler revision](../compiler.rev) and use the
[pinned SDK](../research/mixed-bundle/sdk.rev).

The selected deployment identities are part of these fixtures. Any ELF
change requires fresh dependency resolution and signature review.
The [earlier project](https://github.com/CellScript-Labs/cellscript-fiber/tree/73123c2e2067aaf7d9c86a20b47bb68da82c67d9)
preserves its original artifacts and measurements. No production
equivalence or mainnet deployment is claimed.
