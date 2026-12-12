# Fiber Scripts in CellScript

**Experimental research.** The funding Lock matches 12 paired CKB-VM verdicts and passes the upstream MuSig2 success case. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [nervosnetwork/fiber-scripts](https://github.com/nervosnetwork/fiber-scripts) at [`6bfcebfb62f2eee2af2cec881eaa795595268c58`](https://github.com/nervosnetwork/fiber-scripts/tree/6bfcebfb62f2eee2af2cec881eaa795595268c58) |
| Original authors | Nervos Network, including quake, Quake Wang and jjy · [Full upstream history](https://github.com/nervosnetwork/fiber-scripts/commits/6bfcebfb62f2eee2af2cec881eaa795595268c58) |
| Upstream license | No repository-wide license found at this pin |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `1f465296`](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Edition 2027, authoring v14 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

The funding Lock checks the raw 112-byte witness, computes the signing message with cleared CellDeps and calls the hash-bound upstream ckb-auth Schnorr verifier. The first eight-case [envelope probe](src/main.cell) is retained separately.

[Funding Lock](funding/src/main.cell) · [Signed replay](docs/FUNDING.md) · [Original entry](https://github.com/nervosnetwork/fiber-scripts/blob/6bfcebfb62f2eee2af2cec881eaa795595268c58/contracts/funding-lock/src/main.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

Commitment scripts, HTLCs, signed node inclusion and complete channel transitions remain open. This project depends on the pinned upstream auth binary.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, Clang 16+ and LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.85.1 --profile minimal --component llvm-tools-preview --target riscv64imac-unknown-none-elf
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The funding replay compares `target/funding.json` with [paired results](docs/funding.json). The earlier probe writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.
