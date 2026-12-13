# Sign the reserved tail of a channel witness

These [two deployments](one/signed.json) of the [same five steps](two/signed.json)
use fresh participants and the original external authorization binary.
The raw witness includes a header and protocol fields before the signature.
The new host session fills only the tail. The funding and commitment ELFs
remain byte-identical to the [v16 programs](../authoring-v16/signed/programs.sha256).

| Step | Signature | Start including header | Width | Witness bytes | Message |
|---|---|---:|---:|---:|---|
| First and second funding spend | MuSig2 | 48 | 64 | 112 | Raw transaction with empty CellDeps |
| Partial and final settlement | Recoverable ECDSA | 92 | 65 | 157 | Raw transaction with empty CellDeps |
| Revocation | MuSig2 | 57 | 64 | 121 | Output, output data, first 28 Lock argument bytes and eight version bytes at offset 17 |

## What the wallet checks

[The builder](bundle.rs) freezes each channel package against the local
genesis and reconstructs the Recipe from the previous output and proposed
spend. The unsigned commitment hashes the entire witness with a zero
signature. The exclusive Lock claim binds a second digest over the writer
identity, layout, domain, unsigned commitment and exact interval.
The application selects one aggregate key or one settlement key based on
the step. The application checks the two materializations separately.

[The signing driver](session.rs) requires the Developer and Architect
requests to agree on coverage, descriptor and digest before invoking the
signer once. The blank Lock must reach the expected checked operation.
A corrupted response must fail without changing the checkpoint. Restoring
an older checkpoint against the current commitment and importing the
other assurance mode's checkpoint must both fail. A successful restore
rechecks the signature and executes the complete transaction in the VM.
Both sessions must emit byte-identical transactions.

[The SDK comparison](check.mjs) rebuilds the layout digest in both
generated SDKs and checks that shifting the start one byte changes it.
The independent wallet review and the VM observations must match each
candidate. The same signed bytes must be reconstructed on offline replay.

| Recorded evidence | First chain | Second chain |
|---|---:|---:|
| Session plans, messages and packed hashes | [Five](one/sessions.json) | [Five](two/sessions.json) |
| SDK operation selections | [One](one/sites.json) | [Two](two/sites.json) |
| Checked calls | [One](one/vm.json) | [Two](two/vm.json) |
| Five unsigned probes, cycles | [3,890,281](one/before.json) | [3,936,149](two/before.json) |
| Five signed translated spends, cycles | [7,156,252](one/after.json) | [7,207,693](two/after.json) |
| Five signed original spends, cycles | [7,419,675](one/signed.json) | [7,367,769](two/signed.json) |

Each isolated CKB 0.207.0 node committed deployment, opening, five original
spends and five translated spends. It rejected eight controls per arm and
accepted one dependency reorder per arm in dry runs. The reorder has no
separate signature reservation. Costs are observed VM cycles for distinct
transactions and signatures. Host work, deployment, opening, negative
controls and dry runs are excluded from the signed totals.

The claim binds a host policy. Its digest adds no fields to the protocol
message. The example controls both participants and keeps the current
checkpoint commitment in memory. It neither persists signer state nor
proves the external verifier. It covers one fixed tail per direct Lock
and requires the original protocol codec. See the [original attribution](../../NOTICE.md).

## Reproduce

Use the [reference build instructions](../authoring-v16/signed/) and
Rust 1.97.1 with Node 22.18 or later. Provide Git history containing
[the driver](driver.rev), [the compiler](compiler.rev) and
[the Rust SDK](sdk.rev). Set `REFERENCE_DIR` if the two reference ELF
files are outside the default target directory.

```sh
export CELLC=/absolute/path/to/the/pinned/cellc
research/raw-session/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The default run verifies the [hashes](receipts.sha256), applies
[the driver changes](session.patch) in an isolated directory and checks
both recorded trials with [locked dependencies](node.lock). For fresh
participants and nodes, set `CKB_BIN` to the [pinned binary](../../node/ckb.rev)
and append `--fresh`. Trial directories remain under `FIBER_CACHE` or
`target`. Only public transaction and review records belong in the
evidence directories.
