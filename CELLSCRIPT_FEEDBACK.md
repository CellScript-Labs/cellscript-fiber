# CellScript feedback · Fiber Scripts

## Evidence boundary · High · Open

Run `./scripts/check.sh` to reproduce the [12 signed funding pairs](docs/funding.json) and [8 earlier envelope checks](docs/measurements.json). The commitment Lock, full lifecycle, both assurance modes and pinned node execution remain open.

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Dynamic EXEC index display · Medium · Diagnostic candidate

[Unfiled issue candidate and four-project comparison](docs/ISSUE_EXEC_INDEX.md)

On compiler 1f465296 inspect `target/artifacts/funding.elf.meta.json` after running `./scripts/check.sh`. The claim text says `exec-process-replacement:CellDep#0`. Its structured index provenance correctly says `kind = dynamic` and `binding = selected`. The [funding tests](tests/support/funding.rs) select the same verifier at indexes 0, 1 and 2. The string can mislead reviewers who read it as a fixed dependency. A generic renderer should display the dynamic binding and reserve literal positions for statically known indexes. The structured record and real EXEC results agree.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/funding.json) for the [translated entry](funding/src/main.cell). For example, `BadPrefix` returns 7 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 12 verdicts agree, but 4 of 7 rejections have different numbers. The signer and external auth program have their own error conventions. Check which generation ran.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 7 | `BadPrefix` | 7 | 5 |
| 8 | `Short` | 6 | 5 |
| 9 | `Long` | 6 | 5 |
| 12 | `MissingAuth` | 8 | 5 |
