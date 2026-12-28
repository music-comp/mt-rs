# Slice01 · Registered motion

28 December 2026 · [Plan](slice-plan.md) · [CC handoff](cc-prompt.md) · [CC return](artifacts/cc-return.md) · [Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Delivery

Luna’s implementation gives musicians an owned `scale::RegisteredScale`, explicit `chromatic_shift`, registered results and typed failures. Sol planned the slice, reviewed the diff and independently checked the contract. The coordinator integrated it on `uat/discrete-maths-0.2.0` at `f97ecc4ea15c2dd42a04fb4216e6299572131034`. The [archive pair](../artifacts/replay.md) pins the same staged 0.2.0 provider as Arc01.

## Disposition

- S1–S2. The [independent oracle](artifacts/oracle.rs) covers every nonempty collection, both directions, signed carry, aligned maps, composition and inversion. The [run](artifacts/oracle.txt) includes the Arc01 connector. The [extra sweep](../artifacts/alignments.txt) checks every ordered pair of collections at one alignment each.
- S3. Ordered tuples allow unsorted players and doubles. Endpoint operations check one player at a time. Playback first validates the complete starting tuple, then each supplied stop in order. A move up and back may fail in a restricted register even when its net movement is zero. Errors return no partial answer.
- S4–S5. Production scale math borrows the provider’s periodic scale. A strict scalar shift preserves the ascending order required by `VoicedChord`. The chord bridge checks MIDI range, while the general API preserves signed registers. The legacy helpers stay in place and agree across 495 reference chords.
- S6–S7. The [matrix](artifacts/matrix.txt), [package checks](../artifacts/replay.md) and CDC report record exact compiler and snapshot applicability. Fresh arc review covers the assembled public client.
- S8. The coordinator and CDC reconciled the submitted scope, source comparison, correction history and review records. All project rows remain open.

## Corrections and handoff

The first formatting run identified an unformatted test assertion. Luna formatted it and the clean checks supersede that observation. The example now derives the aligned pitches from the actual chord, the README example sits alongside Arc01’s and the ascending order argument is explicit at the checked conversion. Integration clarified mapping and playback error order in rustdoc and removed an extra blank line at the end of the README. No behavioural correction after submission or provider change was required.

For Arc03, a chord-derived rooted collection is a deliberate choice. Supply the intended collection and register explicitly and preserve the selected stack traversal. Keep arbitrary player order in the slice API when a strictly ascending MIDI chord cannot represent the input.
