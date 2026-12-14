# Maintaining Fiber Scripts

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-fiber/blob/73123c2e2067aaf7d9c86a20b47bb68da82c67d9/docs/HANDOVER.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

1. Start from a clean clone. Run `./scripts/check.sh` at the repository root and retain the selected commit, Rust and LLVM versions, and test output. The compiler is fetched at [compiler.rev](../compiler.rev). The reference protocol is recorded in [upstream.rev](../upstream.rev).
2. For a change in reference behavior, inspect [the original entry](https://github.com/nervosnetwork/fiber-scripts/blob/6bfcebfb62f2eee2af2cec881eaa795595268c58/contracts/funding-lock/src/main.rs), its callers, serialization and linked dependencies. Record the new provenance separately. Keep the old commit and fixtures reachable. Rebuild the original and reproduce prior verdicts before attributing a delta to the compiler.
3. Review the generated metadata, EffectFacts, proof obligations, ELF hash and deployment identities. Put protocol improvements on a distinct change path with their own acceptance cases. Never silently regenerate expected results to pass CI.
4. Before any migration, check the exact deployed Lock and Type identities, data encoding, argument lengths, witness fields, code dependencies and live Cell selection. Require both Developer and Architect acceptance and signed transactions on a pinned local CKB node. Neither mainnet deployment nor replacement is authorized here.
5. Keep [feedback](../CELLSCRIPT_FEEDBACK.md), [evidence](EQUIVALENCE.md), original notices, author history and unresolved items with the repository. Any access grant, transfer or change in long-term ownership requires authorization from both parties.

## Composition to validate

Keep funding and commitment transactions separate. Resolve channel state and dependency identities before selecting the witness representation. Do not let an ordinary transaction signature substitute for the channel signing digest.

This is a design constraint for future ProtocolBundle and Recipe replay. No signed bundle or cross-protocol composition is claimed.

## Release blockers

Repeat `./scripts/upstream.sh native` and track the 12 [failing error assertions](COMMITMENT.md). Keep the diagnostic action outside any deployment plan. Run [the fresh signed trial](SIGNED_NODE.md) before and after changing a pin. Review both Lock identities in pre-signed transactions and their successors. Preserve old signing domains, scripts and dependencies for outstanding channels. The local fixture does not establish compatibility with live channels or the off-chain node. Confirm permission for any redistribution of upstream material separately.
