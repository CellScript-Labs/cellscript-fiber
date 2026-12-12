# CellScript feedback · Fiber Scripts

## Evidence boundary · High · Open

Run `./scripts/check.sh` for [12 funding](docs/funding.json) and [40 commitment](docs/commitments.json) comparisons plus the [eight framing checks](docs/measurements.json). The [pinned signed trial](docs/SIGNED_NODE.md) covers opening, joint commitments, split payout and revocation. Developer and Architect assurance products, live HTLC and token transitions and off-chain integration remain open.

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Dynamic EXEC index display · Medium · Diagnostic candidate

[Unfiled issue candidate and four-project comparison](docs/ISSUE_EXEC_INDEX.md)

On compiler 1f465296 inspect `target/artifacts/funding.elf.meta.json` after running `./scripts/check.sh`. The claim text says `exec-process-replacement:CellDep#0`. Its structured index provenance correctly says `kind = dynamic` and `binding = selected`. The [funding tests](tests/support/funding.rs) select the same verifier at indexes 0, 1 and 2. The string can mislead reviewers who read it as a fixed dependency. A generic renderer should display the dynamic binding and reserve literal positions for statically known indexes. The structured record and real EXEC results agree.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

## Lock error compatibility · High · Open

With 1f465296 run `./scripts/check.sh` then `./scripts/upstream.sh native`. Only 7/19 tests pass. One funding and eleven commitment tests halt on the expected rejection number. The 52 selected acceptance decisions agree, including 29 rejections. Four funding cases (BadPrefix, Short, Long, MissingAuth) and all 22 commitment rejections differ numerically. The [old funding report](https://github.com/CellScript-Labs/cellscript-fiber/blob/73c9b45536160a9310c75a0a8914bfbbc3f0f3fe/docs/funding.json) preserves the earlier result. The [new register](docs/ISSUE_LOCK_EXITS.md) separates source-level false from failed SPAWN/WAIT and links the cross-project SDK candidate.

## Binding diagnostics · Low · Open

On 1f465296 use a scratch copy of [the commitment package](commitment/Cell.toml). Change `scope = "helper:revoke"` to `scope = "action:unlock"` and rebuild with the same strict policy after refreshing the scratch lock. The missing exact declaration correctly fails with E2113. During initial authoring the diagnostic named `helper:revoke` but reported line 0, column 0. A span pointing at the trusted call and the available manifest entries would shorten debugging. Keep the exact scope requirement. Both verifier declarations are now bound to private helpers and checked at build time.

## Assignment syntax · Low · Authoring limitation

On 1f465296 replace `records = records - 1;` in [the validator](commitment/src/main.cell) with `records -= 1;`. The parser reports an unexpected `=` in an expression. `+=` works in the same loop. A diagnostic naming the unsupported operator and the explicit assignment would clarify the grammar. The implementation uses ordinary subtraction. No changed arithmetic semantics are requested.

## Parent stack growth · Medium · Measurement

On 1f465296 run `./scripts/check.sh` and inspect [the revocation comparison](docs/commitments.json) and [funding](docs/funding.json). Maximum observed parent stack displacement grows from 3,776 to 17,472 bytes on commitment and from 2,576 to 5,072 on funding. The maxima include all recorded cases. The native validator should avoid retaining unnecessary scratch storage across helpers. Evaluate generic frame lifetime analysis against identical fixtures and separately measure the external child. This comparison with Rust does not establish a regression from an earlier compiler.

## Dynamic EXEC follow-up · 2026-12-12

Local compiler change `79b5b531c` renders `CellDep#$selected` in the obligation and ProofPlan. That intermediate build still emitted zero in the numeric projection. A separate VM-only consumer compiled `funding` with fail-closed code generation denied, validated each result and checked the strict proof report. All selected ELF bytes matched the pinned compiler. The change affects review metadata and can change verification identities. The issue remains open on the public pin.

Local compiler `5ee88b677` removes that projection. Metadata schema 80 requires `provenance.index` in every runtime access and uses provenance v2. The independent checker rejects schema 79, a missing selector and a reintroduced top-level `index`. Rebuild proof records and metadata-bound bundles on upgrade. The same VM-only checks passed again with byte-identical ELF output. The public compiler pin and archived evidence remain unchanged.

## Commitment Lock compiler comparison · Medium · 2026-12-12

[Reproduction, measurements and replay files](docs/development-040/README.md) cover 40 paired cases. Expected stable verdicts and bounded resource costs on identical sources. Compared with `1f465296`, both local development builds `3ebcd53b` and `5ee88b677` preserved every exit but changed the program and its costs. The two development executables match each other byte for byte. The smaller ELF reduces the sum of group cycles but eight cases use more cycles and the maximum touched page count grows by one 4 KiB page. Compare parent memory layout and the specific cases before changing a budget. The public fixtures remain pinned. Their exact cost snapshots reject the development output.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 11 application transactions and 12 slots, including 0 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## ProtocolBundle witness encoding · High for SDK composition · 2026-12-12

With [the pinned compiler](compiler.rev) at `1f465296`, run `cargo test --locked --test witness committed_witness_layouts -- --exact` after dependency preparation. Inspect `/cellscript/close/tx/witnesses/0` in [the signed receipt](docs/signed.json). Expect the builder to preserve the original 157-byte payload. The commitment Lock reads a protocol-specific witness at the first group input. Preserve its own witness layout and signing procedure.

The [SDK signing evidence](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/protocol_bundle.rs#L1170) requires a canonical `WitnessArgs` at each position. In [the local corpus](docs/witness.json), only 1 of 11 application transactions has a complete vector that round-trips through that codec. The [test](tests/witness.rs) verifies 2 standard tables, 0 raw empty slots and 10 other payloads outside the table codec. The decoder check measures representation only. The [signed study](docs/SIGNED_NODE.md) checks execution.

The [shared issue candidate](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) proposes explicit encoding and byte ownership before signing. Keep the current checks on standard tables and require every unassigned byte to stay fixed. Do not infer a protocol from a decoding failure.
