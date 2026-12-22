# Arc02 · slice03 · Harmonizer inputs and composition

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

Complete Arc02 in crates/mt/src/harmonize/candidates.rs and focused tests. Trace target validation and pitch-class projection across canonicalize_melody, candidate generation for both families, shift_to_top and final ranked results. Reuse the existing crate-private pitch-class translation for the target and voiced top coordinates when this removes repeated arithmetic. Keep a simple primitive remainder only if it adds no second implementation and explain the decision. Translate the voiced chord by a signed delta without wrapping physical MIDI values. Preserve the i16 intermediate, the full input-validation pass before placement, error position and payload, Ok(None) for physically impossible matching placements, deterministic order, ties and movement. Preserve valid sounding MIDI zero. Keep canonicalization's linear octave bias and bounded addition local. No new provider interfaces, public API or ranking changes.

Reconcile all foundational residuals in the agreed scope against current and inherited trees. Leave graph, assignment, template searches and OTH-specific actions to their later owners. Only tests may use independent arithmetic oracles. Source scope may include a small private shared note adapter if necessary. Inspect and report existing tests and covered production paths. Sophie owns the cross-arc count and final assembly.

Provider 26ec9b1324bb46d7b75e04ee8e090bcf60278e9c and mt-rs b55770c35c800b6e02af5812bd18c48e1e220f7b. Counterpart at `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/planning/project01-extract-general-maths/arc02-coordinates-and-intervals/slice05-harmonizer-and-composition`. Project08 owns the adopter patch.

Exercise all 128 legal targets, wrong pitch classes, invalid targets, underflow, high register, valid matches in both families, and the full invalid u8 range with exact errors. Include a MIDI melody and an equivalent pitch-class melody, k=0, alternatives, ranking, ties, voice movement and typed validation order. Use targeted locked tests, existing suites and real public outputs. Provide independent expected placements without calling the code under test to build the oracle. Avoid heavy enumeration in instrumented tests when a bounded direct helper test suffices. Sophie runs both native and staged proof including full OTH, dyad and coordinate transcripts, Four Returns and the unpatched gate. CDC independently verifies the final assembly.

Sophie owns application and the Git indexes. CC returns a proposed report. CDC verifies every row independently and writes a retrospective. Record scope findings and resolutions before dependent work. Keep necessary reusable proof under artifacts/ in the owning slice.

## Integration boundary

The harmonizer consumes the accepted signed translation law. Preparation in a separate export can overlap the preceding interval verification. Before applying the patch, require that reviewed dependency and the exact adopter predecessor remain valid. Recheck affected evidence if either changes. Final acceptance requires every preceding gate and a new review of the complete composition.

## Assignment history

2026-12-22 · Sophie prepared the initial handoff for dispatch with the planning revisions. Preserve this prompt. Issue numbered refinements only on findings.
