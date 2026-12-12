# Fiber Lock frames and verifier costs

This experiment holds the [channel implementation](source.rev) fixed while changing the compiler's scratch space allocation. It uses the unannotated Lock sources. The [mapped Failure ABI experiment](../failure-abi/) has its own acceptance criteria. Each arm uses its actual deployment identity and signing rules.

| Lock | Cases | Accepted | ELF bytes | Peak parent stack bytes | Peak parent touched bytes | Total group cycles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Funding | 12 | 5 | 14,512 → 14,440 | 5,072 → 3,904 | 28,672 → 24,576 | 9,829,266 → 9,854,485 |
| Commitment | 40 | 18 | 53,760 → 53,688 | 16,832 → 14,624 | 81,920 → 77,824 | 35,007,064 → 34,876,732 |

All 52 Lock exits match across compilers, including 29 refusals. The upstream rows are identical across experiments. All verdicts match Rust. The historical differences in rejection numbers remain visible in the JSON. Parent stack records the largest observed stack pointer displacement. Page counts include touched guest pages. Each code Cell saves 72 CKB of occupied capacity with an unchanged deployment Lock. These are fixed fixture totals and maxima, with no throughput or production claim.

## Seven group cycle increases

The [measurement change](trace.patch) sums instruction cycles and synchronous syscall cycles by VM and generation. For funding the original auth executable replaces the Lock by EXEC. For commitment each SPAWN child is separate. Multiple children count separately. The residual is authoritative group cycles less the sum of the recorded costs. We keep it separate because the trace does not assign every cycle to an instruction.

| Case | Group delta | Parent | Auth, all invocations | Residual |
| --- | ---: | ---: | ---: | ---: |
| WrongDomain | +25,527 | −10 | +25,555 | −18 |
| FullSha | +19,058 | −48 | +19,124 | −18 |
| Expired | +3,824 | +30 | +3,812 | −18 |
| KeepFirst | +6,887 | −36 | +6,941 | −18 |
| KeepMiddle | +53,440 | +42 | +53,416 | −18 |
| HtlcToken | +4,640 | −36 | +4,694 | −18 |
| WrongKey | +4,643 | +26 | +4,635 | −18 |
| All 12 funding cases | +25,219 | −120 | +25,555 | −216 |
| All 40 commitment cases | −130,332 | −334 | −129,278 | −720 |

The seven increases each have changed signing and witness digests. Auth bytes, invocation counts, stacks and touched pages are unchanged per case. In KeepMiddle two invocations each add 26,708 cycles. The traces locate the cost. They do not establish a single causal instruction or an average cost across possible messages.

Parent work alone rises in six cases by 15–42 cycles, including BothHtlcs, ReceivedExpiry and HtlcAndParty where the group gets cheaper. The approval criterion of a per-case cycle improvement is unmet. Skipping the external verifier or retaining a signature after changing its message would invalidate the performance comparison.

## Reproduce

Use the [project prerequisites](../../README.md#reproduce), Node.js 22 or later, a full history of this project and a compiler checkout containing [control](control.rev) and [candidate](candidate.rev). Both compiler revisions are local research commits and may be unavailable publicly. The [harness update](../failure-abi/control.patch) adjusts Cargo and proof counts identically for both arms. Each run archives a clean source tree and uses a separate build directory. The harness checks strict proof coverage and independent artifact evidence, runs the original and translated groups twice, and requires exact agreement with the saved rows.

```sh
node research/function-frames/check.mjs
research/function-frames/replay.sh /path/to/CellScript
```

Public CI runs the first command and the normal public compiler suite. Use the second command for fresh development compiler and VM evidence. Inspect [funding control](control/funding.json), [funding candidate](candidate/funding.json), [commitment control](control/commitments.json) and [commitment candidate](candidate/commitments.json). Diagnostic Type entries remain separate from Lock measurements.
