# Fiber implementation policy

The Grand Translation Programme uses native reimplementation with semantic equivalence as the default. The [current implementation](../funding/src/main.cell) and its [signed evidence](SIGNED_NODE.md) retain their measured scope. Reusing an older encoding in an interoperability test does not broaden that scope.

## What to compare

Compare the funded channel, commitment transition, delay, revocation and HTLC branches under the same participants, amounts and deadlines. Include token settlements, invalid signatures and competing failure conditions.

Start with one business request and resolved input state. Map each deployment, build and sign independently, and compare acceptance, required authority, asset conservation and destinations, live successors and rejected transitions. Record unmatched cases and intentional protocol changes separately. Retain the upstream reference suite. Use exact numeric exits, client behavior, signing digests and wire bytes as acceptance criteria where an interface explicitly promises them.

## Interoperation boundary

The [commitment Lock](../commitment/src/main.cell), funding Lock, node clients and external authentication program share an existing wire contract. Retain the exact signed message, group positions and verifier identity for live channels. Test any new signing profile on separately funded channels. Keep the 19-test error compatibility trial separate.

Use typed CellScript entries and generated builders for new deployments. Select the native CSARG or CSPOL profile when the entry needs it. Keep ordinary Lock arguments and state-derived checks free of artificial witness fields. A deployed participant may supply its own bytes. Preserve slot order, empty slots and extras. Declare the codec and authorized edits explicitly.

Resolve group heads against the proposed transaction before signing. If a native field conflicts with an external whole-slot format, check whether the protocol permits a different order and whether the resulting Cell can be spent later. Re-evaluate every signature affected by a change. Use a different entry only when both the actual executable and authorization contract permit it. Reject incompatible layouts. Splitting a transaction needs separate approval and loses atomicity.

The [two-owner Co-Build example](https://github.com/CellScript-Labs/cellscript-cobuild/blob/b6193d6cbd96a90a421d0d40a0239efa633f5a27/docs/MIXED_INPUT.md) demonstrates why an external participant may share an input with a native Type and still constrain its position. That result is specific to the signed fixture.

## Evidence required for each new profile

Record the exact upstream and compiler revisions, source, ELF and deployment identities. Separate ProofPlan obligations, inferred EffectFacts, generated SDK checks, Recipe placement, compiled-source admission and independent artifact checks from actual transaction execution. State which programs remain external. Compare cycles per group, ELF bytes, code capacity, stack, touched pages and source complexity separately. Do not attribute changed protocol work to compiler optimizations.

See the [witness inventory](WITNESS.md), [scope and limits](EQUIVALENCE.md) and [feedback register](../CELLSCRIPT_FEEDBACK.md).
