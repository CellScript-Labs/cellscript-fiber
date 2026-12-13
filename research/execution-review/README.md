# Check the executed funding and commitment calls

One commitment Lock can sign two different messages. Partial and final
settlement use a raw transaction without CellDeps. Revocation gathers
two packed fields and appends the authorization context. The application
chooses the expected operation from the intended transition before running
the VM. The [checker integration](checked.rs) compares that expectation
with the arguments and return value at the admitted machine locations.

| Channel step | Lock | Site | Helper entry | Return | Blank exit | Signed exit |
|---|---|---:|---:|---:|---:|---:|
| Funding and second funding spend | Funding | 0 | 68828 | 66980 | 110 | 0 |
| Partial and final settlement | Commitment | 1 | 83648 | 79696 | 1 | 0 |
| Revocation | Commitment | 0 | 80904 | 68800 | 1 | 0 |

The raw check resolves the actual spent output, its data and the Lock hash.
For revocation, the checker compares spans for the first packed output and
its packed data, then the 28 Lock argument bytes and eight witness bytes.
Each call must agree with both the original observer and the generated SDK
on its selected message. The [comparison](check.mjs) checks the executable,
descriptor, digest, transaction, costs and exact call addresses.
A malformed header stops before hashing with exit 5. The trace contains
no call, and claiming the expected operation must fail.

## Two local CKB 0.207.0 trials

Each trial committed deployment, opening, five original spends and five
translated spends. Each rejected eight controls per implementation and
accepted two dependency reorder dry runs. The [earlier driver](../signer-preflight/)
still checks the original program and the translated Locks. Both assurance
modes produced the same Lock binaries and agreed on all fourteen wallet
requests per trial. The new VM comparison covers the five translated spends
before and after signing. Replaying a blank probe must reproduce its row.

| Evidence | First chain | Second chain |
|---|---|---|
| Signed transactions and node controls | [One](one/signed.json) | [Two](two/signed.json) |
| Generated SDK selections | [One](one/sites.json) | [Two](two/sites.json) |
| Blank Lock probes | [One](one/before.json) | [Two](two/before.json) |
| Signed Lock executions | [One](one/after.json) | [Two](two/after.json) |
| Checked calls | [One](one/vm.json) | [Two](two/vm.json) |
| Five blank Lock executions, cycles | 3,966,357 | 3,936,786 |
| Five signed Lock executions, cycles | 7,154,790 | 7,135,226 |

Blank probes run locally and cost no on-chain cycles. The numbers describe
the guest executions and exclude host verification. The observer relies on
the trusted VM and authenticated program bytes. Successful replay says
which messages these Locks computed. It cannot predict a future branch
that inspects the signature bytes. Ordinary verification and the pinned
upstream authorization program remain necessary.

## Reproduce

Use the [original build instructions](../authoring-v16/signed/) to prepare
the pinned dependencies and two reference ELF files. Set `REFERENCE_DIR`
to their directory if outside `target`. Use Rust 1.97.1, Node 22.18+,
the [pinned compiler](compiler.rev) and histories containing the
[controller](controller.rev) and its fixtures.

```sh
export CELLC=/absolute/path/to/cellc
research/execution-review/replay.sh /path/to/CellScript
```

The script checks [ten receipt hashes](receipts.sha256), rebuilds both
Locks and both SDKs, then reproduces the observations from the recorded
transactions. To repeat on two fresh development chains set `CKB_BIN`
to the [pinned executable](../../node/ckb.rev) and append `--fresh`.
New receipts stay under `FIBER_CACHE` or `target`.
