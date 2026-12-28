# Slice01 · Harmonic connection

28 December 2026 · [Plan](slice-plan.md) · [Assignment](cc-prompt.md) · [CC return](artifacts/cc-return.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Integrated delivery

The coordinator integrated Luna’s seven-file increment as `04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8` on `uat/discrete-maths-0.2.0` with [staged discrete-maths](../artifacts/replay.md) at `7d2507691a6cfa6af33d0adceab5d98521df3576`. Sol’s [frozen snapshot](artifacts/final-snapshot-comparison.txt) agrees on all 226 tracked files.

- S1–S2. The [independent client](artifacts/main.rs) and [separate physical model](artifacts/oracle.rs) check 9,600 directed cases under each rule, both selected families and the explicit normalized-bass policy. A fixed-index choice is sufficient for the finite trace. Its sounding route needs an explicit register policy.
- S3–S5. [Results](artifacts/oracle.txt) include 67,200 shifted round trips, 53,760 two-step compositions and 19,200 signed extreme cases per rule. The destination comparison takes the lower halfway arrival to the higher one. Four laps preserve all 49 stops including the opening and end twelve semitones higher in each part. Invalid joins, nonedges, incompatible inputs, missing policy, bounds and overflow fail without partial results.
- S6. `BaseSpace` supplies its existing graph, `VoicingSpace` its eight-state chord projection and the [provider](artifacts/provider-inspection.txt) the finite connection and integer lift. Musical rules and presentation stay in mt-rs. The [original DM-08 witness](../artifacts/representatives.txt) and Arc03 agree on the actual pitches in every case.
- S7–S8. All 46 [matrix records](artifacts/matrix.txt) passed. Both extracted [packages](artifacts/package-inspection.txt) agree with the reviewed source. See the separate [coordinator replay](../artifacts/replay.md) for the installed CLI, acoustics and public clients.
- S9. The [CDC review](cdc-verification.md) reconciles the CC return and the final pair. The fresh reviewer owns the separate [arc assessment](../cdc-verification.md).

## Findings and handoff

The coordinator asked for accessible return types, reuse of the provider’s widened placement through `VoicingSpace::realize`, a concrete reversible B♭ example and MIDI checks at intermediate stops. The draft’s attempt to reject [48,55,62,70] would have rejected a valid altered chord. The final regression accepts it and rejects a single-player octave change. A draft lookup treating a Result as an Option was fixed before freeze.

Sol’s independent client initially combined two different legacy root wrappers in one match expression. Extracting pitches in each arm resolved the client compile error. No production change followed. Preserve the two directions of comparison and the representative convention for future work. The project and its release remain open.
