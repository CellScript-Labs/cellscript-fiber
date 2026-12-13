# Review the exact funded Lock in a signed ProtocolBundle

This is a host replay of the [two existing chain trials](../typed-signing/).
It adds no transactions to the node count. Each trial includes five
committed translated spends and one successful dependency reorder dry run.
The [first](one.json) and [second](two.json) records preserve transaction
and witness identities, signer messages, resolved field commitments and
a separate operation binding for each assurance mode.

[The driver](driver.patch) materializes each signed transaction twice.
The independent bundle is admitted against the artifact, metadata,
lowering record and source map. The compiled bundle is checked against
the source and its own admission hash. Both must reproduce the exact
signed bytes and satisfy the Recipe. The [additional checks](binding.rs)
authenticate the matching builder and bind its operation to the
admitted Lock Script, deployment and prior output.

* Funding and settlement use the typed raw projection. Changing input
  data without changing the OutPoint fails. Reordered dependencies leave
  the digest intact and change the bundle and operation bindings.
* Revocation uses the packed site. Its two transaction spans and local
  suffix must produce the exact bytes described by four independent
  field reads. Reversed fields, a changed version byte and the wrong
  operation kind fail. The two descriptors differ because their read
  descriptions differ.
* Swapping the assurance manifests or using an out-of-range index fails.
  Every result must match the [pinned revision](fixtures.rev) for the
  Lock hash, packed hash, selected instruction, descriptor, ordered
  updates and independently verified digest.

Bundle identity can change with the source path. The Rust check rebuilds
each archived and local operation binding from its own bundle hash, the
network, mode, signed bytes, field review and typed operation. It uses
the declared field order of the typed record. A sorted JSON object does
not reproduce that encoding. Only the current checkout has fresh local
bundle admission. [The comparison](compare.mjs) checks uniqueness and
compares all path-independent fields. The application selects the
transition. Signature verification, external auth and node outcomes
remain separate obligations in the original trials.

## Reproduce

Use Rust 1.97.1, Node 22 and a full Git checkout. Run
`./scripts/prepare.sh --node` for the pinned auth dependency. Build
`cellc` in a separate checkout at [compiler.rev](compiler.rev). Supply
Git clones with that revision and the [CKB SDK pin](../mixed-bundle/sdk.rev).

```sh
export CELLC=/absolute/path/to/cellc
research/lock-bindings/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The script exports the fixtures and the two dependency trees into a
temporary directory, replays both trials and compares all twelve rows.
No RPC endpoint or wallet key is used in this replay.
