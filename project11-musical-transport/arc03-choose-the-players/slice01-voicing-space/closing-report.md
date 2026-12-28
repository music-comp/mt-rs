# Slice01 · Voicing space

28 December 2026 · [Plan](slice-plan.md) · [Assignment](cc-prompt.md) · [CC return](artifacts/cc-return.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Decision and handoff

The coordinator integrated Luna’s implementation at `d5015f2db839213179fa506d898fb026d529c8d8` on `uat/discrete-maths-0.2.0` with the [staged provider](../artifacts/replay.md). Sol independently compared the [review snapshot](artifacts/final-snapshot-comparison.txt) with that final commit, verified the musical surface and checked the two extracted packages.

- S1–S2. The [client](artifacts/oracle.rs) exercises both selected families, the complete relative movement table, changed origins and physical recovery. The 228 chords have 456 families and 1,824 states, with 7,296 ordered within-family pairs.
- S3–S4. [Independent results](artifacts/oracle.txt) cover shared octaves, individual changes, explicit stack identity, signed limits and all 504 legal traversals. Native quartal rank counts predecessors. The common relative coordinate counts successors. Preserve the bass or a signed move when exact sounding register matters.
- S5–S7. Generic geometry, projections, sections and torsors stay in the provider. mt-rs supplies musical identity and register choices. See the [matrix](artifacts/matrix.txt) and [package record](../artifacts/replay.md).
- S8. The proposed result, independent findings, scope and final commit have been reconciled. The fresh arc reviewer owns the separate composition check.

## Corrections

During initial review, the coordinator and CDC asked Luna to distinguish signed register from checked MIDI, demonstrate a changed origin across the octave seam, use the existing quartal root constructor and first section, and show an actual alternate quartal selection. The final example uses [0, 2, 6, 10] and identifies the independent traversal at native rank 3. A documentation marker was corrected before submission.

Sol’s first negative control changed A4 to B♭4 in the opening and expected rejection. That creates a valid altered quintal chord in a different fibre. The corrected client accepts the resulting chord and rejects a relative comparison with the original. No production repair followed from that reviewer error.

Pass both selected families, native and successor rank, the reference choice and physical pitches to subsequent design. Keep the chosen quintal dual distinct from independently selecting a quartal root. The [degree-pattern result](../artifacts/two-dyads.md) is useful as a reference for future transport checks. No later arc opened.
