# Project08 · Arc03 · slice01-set-actions · Pitch-class sets and OTH group actions

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

Provider `b6241fabca5f9e50694f16feadda222c49e129ab` and adopter `abd53eab409beec4a2286da0177a7af9ea616a05`. Read the two Arc03 plans, corresponding project delivery sections and prior closes. The musical reference is unmodified mt-rs 0.7.3 at 2439924. Read the actual source at each pin. Preserve all public mt-rs signatures, ordering, validation, Serde and musical output. A shared pair has one implementation. Sophie alone mutates the checkouts. The registry and hosted gates remain separate.

## Migrate the finite set and action clients

Apply one mt-rs change against the independently checked provider above. Read the provider finite and cyclic modules and tests, the current set_class and quintal group, orbit, modes, base_space, types and quartal wrappers, their tests and Arc02 caller and CI notes. A sorted unique set has intentionally discarded order. Do not use it for voicings or for multiplicities. Preserve all public type names, fields, trait and Serde behaviour, matched errors and output order. Scope includes the local guide and .github/actions/discrete-maths/action.yml. Replace the old provider pin everywhere in both together. No manifest, lock, feature or version edits.

1. In set_class/mod.rs replace the general laws in PitchClassSet with CyclicSet at period twelve. Keep BTreeSet<u8> at the established boundary to preserve public Debug, derives and wire semantics. Reuse small crate-private adapters for canonical conversion. Retain direct native membership where an intermediate allocation would duplicate a set. Deserialisation must reject invalid bytes before reducing. Replace transpose and invert for every u8, normal order (span, complete left offsets, start), prime and counts. Retain the fixed six buckets, zero-fill missing positions and checked narrowing, and leave Forte lookup local. No legacy parallel zeroing.
2. Use the same provider actions for quintal/group.rs, including the full ascending orbit. Checked PcChord creation must preserve the distinct four-class invariant. Unnamed and symmetric sets remain valid. Share a single representative calculation between quintal/orbit.rs and quintal/modes.rs instead of maintaining two interval accumulators. Use the accepted prefix and projection operations on each representative recipe from zero. Keep the first matching declared orbit, labels and quartal aliases. Delegate the distinct rotation indices of orbit_modes to finite while keeping raw mode numbers and validation. Parent matching is in the next assignment.
3. In quintal/base_space.rs use combinations::<4>(12) then the original legality filter. Use single_exchange on the two sorted arrays after both legality checks. Apply the accepted canonical distance and keep the two musical one-semitone directions. Keep this hot path allocation-free for the exchange. Do not change graph storage, traversal, validation or presentation. No stack order or duality edits.
4. Give focused independent tests for every changed boundary and check existing real callers. Check all 4,096 subsets, all twelve shifts in both signs, raw extremes, 224 T/I representatives including the empty set, all 495 quartets and the 228 admitted sets, all 14 named orbits and symmetry, graph equality, malformed inputs and aliases. Keep small independent oracles and existing exhaustive tests. Avoid pathological repetition under coverage. Confirm changed pins, locked metadata and directly affected suites in an isolated export. Account for original authors, new law versus retained policy and remaining operations. No requirement to rerun Sophie's heavy delivery gates in CC scratch.

Sophie supplies the full old/new and archive comparisons, including the finite music probe, deployment action check, and the Arc02 gates. The following assignment may be prepared privately during independent review, conditional on revalidating this exact predecessor before application.

Handoff condition. The provider source and all manager gates are ready. Do not advance the adopter checkout until CDC confirms provider acceptance. No application of a patch from any other predecessor.

## Assignment history

- v1.0 · 2026-12-22. Sophie issued the initial assignment under the joint Arc03 authority.

- v1.1 · 2026-12-22. [Accepted locally](closing-report.md) at b6241fa and ed3680f after [independent review](cdc-verification.md).
