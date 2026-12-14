# CellScript feedback · Fiber Scripts

## Default build at [246a0694](compiler.rev)

52 paired numeric exits match, including 29 rejections. See the [VM measurements and replay](docs/DEFAULT.md). The parent commitment frame is still expensive. Use the generation records to separate parent memory, external authentication and process replacement.

## High · A zero range in a raw witness needs a trusted writer

At 41fb19f8 the [channel probes](research/execution-review/) could
observe the correct message but the application still assembled the
entire witness externally. Moving the funding signature one byte earlier
would change the aggregate key. Parsing the prefix as a WitnessArgs
table would also select the wrong field.

At CellScript [7ccba5e20](https://github.com/CellScript-Labs/CellScript/commit/7ccba5e205329d34b6e612d484cc3821e41f7c92),
the [raw session replay](research/raw-session/) requires an exclusive
Lock claim committing to a fixed reservation. Both SDKs recalculate the
declared schema and the one-byte displacement control. The application
still supplies the intended layout and checks each signature. Evidence
covers the three channel layouts on two local deployments.

## Measured · One commitment Lock selects two signing operations

At 4a38eb910 the [execution review](research/execution-review/) binds the
message expected by the wallet to the actual entry and return addresses.
Settlement uses raw site 1. Revocation uses packed site 0 in the same
program. Malformed headers reach neither site. Both local chains agree
with both generated SDKs on the five translated spends. The experiment
requires a trusted, complete VM trace and repeated checks with real seals.

## Conditional signing paths · High · Measured

At 4b653752c, replay [executed operations](research/executed-operations/).
The commitment Lock has two signing sites. Using index zero for every
request would select revocation for both settlements. The application
chooses the transition before signing. All twelve signed candidates match
the parent VM call and output, including two dry runs. Fourteen controls
fail before hashing. Two compute the expected digest and fail externally.
Wallet automation still needs an authenticated branch selection rule for
unseen inputs. Keep the explicit choice until such a rule is checked.

## Authoring v16 · Migration evidence

All 5 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

## Signing coverage differs from dependency binding · High · Verified interoperability boundary

Run [the two-mode replay](research/mixed-bundle/) at `c4a998a86`. Both generated Lock encoders return zero entry bytes. The original 112, 157 and 121 byte records survive intact. The funding A signature can be reused when the order of the two dependencies changes. The verifier moves from 1 to 0 with a different transaction hash. The manifest, deployment and fresh bundle need review for the new transaction. Both modes reject a stale raw commitment and an incorrect Lock projection. The [checks](research/mixed-bundle/check.mjs) also exercise dynamic EXEC selection under schema 80.

Preserve each signing domain explicitly and verify the actual external program. The digest of one raw slot cannot certify the remaining transaction. Automatic construction of a valid signature and general inference of its covered fields remain open. Retain the transaction ordering control for #144 and #145.

## Evidence boundary · High · Open

Run `./scripts/check.sh` for [12 funding](docs/funding.json) and [40 commitment](docs/commitments.json) comparisons plus the [eight framing checks](docs/measurements.json). The [pinned signed trial](docs/SIGNED_NODE.md) covers opening, joint commitments, split payout and revocation. Developer and Architect reproduce the six selected transactions on the separate pin above. Live HTLC and token transitions and off-chain integration remain open.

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

## 0.40 · Failure identities and propagation · High · Pilot verified, integration open

[Failure ABI #143](https://github.com/CellScript-Labs/CellScript/issues/143) tracks the common compiler work. Reproduce with [the archived trial](research/failure-abi/README.md) and `./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --candidate`. Compare `1f465296`, unannotated `72c1bc7fa` and mapped `9cd120e58`. The mapped Fiber native Locks matched **52/52 verdicts and numeric exits** in the original paired corpus. All 29 rejections agreed, up from 3/29 on the historical translation.

An invalid funding prefix returned 5 instead of 7. A stale commitment returned 5 instead of 17. Invalid settlement and revocation signatures stopped in the trusted adapter with 1 before a parent could assign 23. The direct guards restore the first two exits. Only a successful WAIT with nonzero child status maps to 23. Transport failure still terminates with 1. EXEC keeps its replacement semantics. Neither returning an integer from a Type entry nor catching an unverified result is required.

**Cost and scope · Medium · Open.** Both Locks retain their process effects and stack maxima. The funding ELF grew by 16 bytes and the commitment ELF by 72 bytes. Expressing guards as positive predicates instead of negated comparisons saved 112 and 1,416 bytes respectively. Group cycles include the selected verifier. Rebuilding the parent changes the signing digest, so differences in verifier work cannot be assigned solely to the guards. Per-generation code hashes, touched pages and stacks remain in the raw rows. The shared hex4 helper currently requires a single mapping across all mapped calls, with at most one mapped call per callable. Multiple verifier policies would need separately bound call sites. The checker validates the parent and the pinned dependency binding. It cannot prove the child cryptography. Child cycle totals are included in group totals without attributing them to a single generation. Keep [#85](https://github.com/CellScript-Labs/CellScript/issues/85) at three derived dimensions. Preserve [#88](https://github.com/CellScript-Labs/CellScript/issues/88) and test skipped failing operands and first-failure order under [#115](https://github.com/CellScript-Labs/CellScript/issues/115). The broader language issues retain their separate review criteria.

**Reproduction · Medium.** Cargo reused a mapped runner for an older git archive in a shared target directory. The unannotated DEX program then failed the candidate catalogue assertion. Every trial now isolates its build output and verifies the captured rows. On the compiler side, the schema 80 control still shipped schema 79 interface fixtures. Re-exporting the current identities on both compilers produced identical snapshots. The existing EffectFacts in all five interface vectors were unchanged. The two compilers also agreed on all eight stale scenario observations. Commit `788968d6f` synchronized those records with no change to any outcome or limit.

**ProofPlan · High · Corrected in the candidate.** The first prototype included user error names in the read set. Names such as `MultipleInputs` and `WitnessLenError` were misclassified as transaction reads by strict checking (PP0206). Failure proofs now reference the branch result. The original access proofs still cover the actual reads. Rebuild the two native packages in the trial to check 29 and 140 total proof records respectively.

## Helper scratch and per-case verifier cost · Medium · Measured, open

Run the [frame comparison](research/function-frames/) with compiler commits `62a06efd5` and `7d1388acf`. The target is smaller frames with unchanged authorization and no systematic execution penalty. Both parent ELFs shrink by 72 bytes. Peak Lock stack falls by 1,168 and 2,208 bytes. All 52 exits stay fixed. Group cycles rise on seven transactions. In KeepMiddle, 53,416 of the 53,440 additional cycles occur inside two invocations of the unchanged verifier. Six cases also show small positive deltas in the parent trace. Track instruction, synchronous syscall and remaining cycles separately across actual signing inputs. Preserve these increases in future cost reviews and retain per-generation measurements for external calls.

## Mapped Lock revalidation · Medium remaining cost · b52e7e278

Run [the current study](research/current/) with the unchanged upstream tests and signed controls. All 26 historical numeric mismatches are resolved in this corpus. The two signed multi-failure cases return 6 and 19 before launching the external verifier. A wrong participant alone and a damaged revocation seal each reach the child and return 23. Preserve these priorities in future optimizations. The original funding EXEC still delegates its exit to the verifier.

Against the same compiler's boolean control, mapped funding adds 16 ELF bytes and 144 parent cycles across 12 cases. Commitment adds 72 bytes and 8,260 parent cycles across 40. Neither peak parent stack changes. Keep the per-generation comparison when reducing guard and mapping costs. Child work changes with the signing digest. General multi-verifier policies and transport-fault coverage remain separate acceptance work.

## Dual-mode admission · compiler 48f9aa41b

The [paired SDK replay](research/dual-sdk/) checks the same frozen
transactions against compiled-source and independent admission. Earlier
driver assumptions must follow the measured entry and receipt pin.
The new replay checks both complete proof and effect digests and
preserves the native and external witness boundaries.

## P2 · Wallet coverage for funding and revocation

At compiler `758b09883`, generate a builder for either Lock. The
external review profiles cannot remove CellDeps and recompute the
RawTransaction header or stream an output with Lock args and a raw
version. An application must assemble these messages separately.

At `3ad953ee9`, run the [wallet checks](research/wallet-coverage/).
The ordered fields API matches 28 reference requests in each mode.
Two signed node runs include four dependency reorder dry runs and
four revocations. Keep independent coverage descriptors even when
wallets sign equal digests. The application must still check actual
dependency, verifier and signer identities before submission.

## Select distinct message operations in the same channel Lock

**High, checked at [e4e1b0984](research/typed-signing/compiler.rev).**
At [3ad953ee9](research/wallet-coverage/compiler.rev) the SDK could replay
the explicit field projection. The commitment artifact exposed its
revocation gather but omitted the raw operation used by settlement.
Taking the only advertised site for a partial settlement gives the
wrong digest. A wallet needs the operation identity and the actual
channel branch before signing.

Run [the typed replay](research/typed-signing/) to compare both generated
builders with the signed receipts. The new list preserves both operations
and rejects wrong-kind calls. Twenty projections and four revocations
match on the two chains. The application still authenticates the
transition, excluded dependencies and dynamic operands. The ledger
keeps original and translated code identities separate.

## Direct Lock materialization and signing evidence

**High, checked at [4b653752c](research/lock-bindings/compiler.rev).**
The prior builder lookup skipped direct Lock entries. A wallet could
compare a site from metadata but lacked its binding to the materialized
Lock group. Run [the operation replay](research/lock-bindings/) to
reproduce twelve signed rows in both assurance modes. The new adapter
checks the selected site against the authenticated manifest and the
actual resolved input. Revocation requires byte equality across different
read boundaries. Recompute the binding for each admitted bundle. A
typed operation must retain its declared serialization order.

## Select the active branch before signing

**High, tested at [97d7eacd5](research/signer-preflight/compiler.rev).**
A commitment Lock has both a packed and a raw signing operation. The
manifest alone cannot tell a wallet which one it will execute. In the
[preflight trials](research/signer-preflight/) the driver ran each
translated Lock with a blank signature before requesting the real one.
Ten executed digests and sites matched the final transactions. Each
bad header stopped before the digest. This costs an additional 225,400
to 1,196,496 simulated cycles per spend. Keep final verification separate
and recheck authorization when a protocol uses signature-dependent
branches. The driver establishes these paths only.
