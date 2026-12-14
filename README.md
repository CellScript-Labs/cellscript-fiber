# Fiber Scripts in CellScript

[Signing execution on 0.40](research/checked-signing-v17/) follows both generated wallets through the Funding and Commitment Lock calls, including revocation and reordered dependencies.

[Signed replay on 0.40](research/checked-v17/) covers 5 entries and 351 proof records in each admission mode. Both modes passed 36 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 default build](docs/DEFAULT.md)** · 52 paired numeric exits match, including 29 rejections. [Signed SDK replay](research/mixed-bundle/)

[Reserved raw witness signatures](research/raw-session/) · Both signing sessions reconstruct five channel spends per development chain and preserve every byte before each signature.

[Checked funding, settlement and revocation](research/execution-review/) · Both SDKs match three admitted call locations before and after signing.

[Channel signer preflight](research/signer-preflight/) · Compare the Lock-selected digest before and after signing on two fresh chains.

**[Signed native Lock revalidation](research/current/)** · 19/19 upstream tests and 52/52 paired exits on the mapped Locks. Signed controls check failure order and external authorization on both implementations.

[Native reimplementation and interoperability](docs/NATIVE.md) · New deployments prioritize equivalent authority, business outcomes and asset flows. Existing clients and Cells retain their protocol-specific requirements.

**[Existing channel witnesses and external verification](research/mixed-bundle/)** · The two ProtocolBundle modes reproduce five signed spends and one valid dependency reorder. The original `ckb-auth` verifies the signatures. The [mapped Lock study](research/failure-abi/) passes 19/19 upstream tests on its separate development pin.

**[Frame allocation and verifier costs](research/function-frames/)** · All 52 exits hold across two compiler builds. Seven group cycle increases are split by VM generation.

**Experimental research.** The native funding and commitment Locks match all 52 paired verdicts. All 29 rejection codes match. Both Locks pass all 19 upstream tests. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [nervosnetwork/fiber-scripts](https://github.com/nervosnetwork/fiber-scripts) at [`6bfcebfb62f2eee2af2cec881eaa795595268c58`](https://github.com/nervosnetwork/fiber-scripts/tree/6bfcebfb62f2eee2af2cec881eaa795595268c58) |
| Original authors | Nervos Network, including quake, Quake Wang and jjy · [Full upstream history](https://github.com/nervosnetwork/fiber-scripts/commits/6bfcebfb62f2eee2af2cec881eaa795595268c58) |
| Upstream license | No repository-wide license found at this pin |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `246a0694`](https://github.com/CellScript-Labs/CellScript/commit/246a0694582619ed54f2f2d2f53d1fc730713fe9), Edition 2027, authoring v16 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## 0.40 Failure ABI trial

The mapped Fiber native Locks matched **52/52 verdicts and numeric exits** in the original paired corpus. All 29 rejections agreed, up from 3/29 on the historical translation. See the [separate source, signed node trials, costs and replay instructions](research/failure-abi/README.md). The default build now uses these errors.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

[Funding](funding/src/main.cell) validates the raw envelope, computes the channel signing digest and replaces its VM with the pinned Schnorr verifier. [Commitment](commitment/src/main.cell) handles partial settlement, both payment hash layouts, expiry, typed amounts and revocation. It spawns and waits for the original auth verifier. A [local node trial](docs/SIGNED_NODE.md) exercises a two-party opening, two jointly signed commitments per implementation, a split payout and a revocation on each side.

The [upstream suite](scripts/upstream.sh) checks the exact rejection codes of both deployed native Locks. The separate diagnostic entries remain isolated from signed trials.

[Funding measurements](docs/FUNDING.md) · [Commitment measurements](docs/COMMITMENT.md) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

## Reproduce

Use a full Git clone and Node 22.18 or newer with npm for the signed SDK replay.

On Linux x86-64, install Git, Bash, Rust via rustup, Clang 16+ and LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.85.1 --profile minimal --component llvm-tools-preview --target riscv64imac-unknown-none-elf
./research/mixed-bundle/replay.sh
```

The check builds the pinned sources, runs the original suite, compares the [funding](docs/funding.json) and [commitment](docs/commitments.json) fixtures, replays the earlier [framing probe](docs/measurements.json), runs the numeric diagnostic suite and verifies the saved signed transactions offline. All ELF, metadata, lowering records and source maps pass through the independent checker. No sibling workspace is required.

Run `./scripts/node.sh` to repeat the check and create a fresh local chain. See [node prerequisites](docs/SIGNED_NODE.md) and [handover notes](docs/HANDOVER.md). No production replacement, channel migration or mainnet deployment is authorized.
