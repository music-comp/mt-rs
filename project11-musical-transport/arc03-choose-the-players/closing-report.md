# Arc03 · Choose the players

28 December 2026 · [Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [CDC retrospective](cdc-retrospective.md)

## Musical result

Play C3 G3 D4 A4. Take one scalar step to D3 A3 G4 C5 and call this second voicing zero. The four musicians can keep playing while the reference changes. From here, going back one step or forward three reaches the same finite state. The two performances are an octave apart. A caller who needs the exact sound must keep the bass or the signed displacement.

[Call This Zero](artifacts/README.md) takes this through the Arc01 connector and Arc02 scale into `oth::VoicingSpace`. The same question returns at bar 11, when a held chord is both the third native inversion of the paired quartal stack and the root of an independently selected quartal traversal.

## Decision

Accept Arc03 locally on `uat/discrete-maths-0.2.0` at `d5015f2db839213179fa506d898fb026d529c8d8` with staged discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`.

- **A1** — The [single slice](slice01-voicing-space/closing-report.md) delivered the public model, crate exports, tests, README and runnable example. Sol verified S1–S8. The fresh reviewer reconciled the final delivery with the extracted packages.
- **A2** — The [population check](artifacts/population.txt) covers 228 chords, 456 families and 1,824 states. Both projections agree with the existing catalogue. Within each family type 24 chords admit two legal roots. In 13 cases independently choosing the quartal root differs from taking the dual of the selected quintal root. An explicit origin preserves that distinction.
- **A3** — The [slice oracle](slice01-voicing-space/artifacts/oracle.txt) and [fresh client](artifacts/composition.txt) check all 7,296 ordered relative moves. Native quartal rank counts predecessors. A shared successor coordinate makes the reversal explicit.
- **A4** — The [composition client](artifacts/composition.rs) follows the first three arcs using the public library. Common octave changes preserve state. Individual changes, reordering, incompatible families, register limits and exact recovery are checked independently.
- **A5** — Both compiler matrices and the [package rehearsal](artifacts/replay.md) passed. The staged provider owns generic geometry, actions and fibres. The musical choice of families, origin and placement remains in mt-rs. No CLI, manifest or provider change was needed.

## A useful result for OTH

[Two dyads and the gap between them](artifacts/two-dyads.md) derives the two patterns 2–3–2 and 2–1–2 in degrees of the chord’s repeating four-note collection. A scalar successor exchanges the lower and upper dyads. Switching families at fixed bass leaves the lower dyad in place. The [graph check](artifacts/pairs.txt) connects every selected voicing to a formal `DyadSpace` edge and verifies 912 reversible switches. This is a result about the existing catalogue and registration conventions. Perceived harmonic function remains an open question.

## Findings and handoff

No production finding remains open. The [slice review](slice01-voicing-space/cdc-verification.md) records two corrections to reviewer setup and expectations, including a supposed invalid input that was a valid altered chord in another fibre. Keep this case as a reminder to test membership and comparability separately.

Carry MT11-06 and supporting MT11-14–16 evidence into [project review](../ledger.md). Preserve explicit origins, signed register and the distinction between native and successor directions when checking actual player movement along later edges. Keep [Arc01’s release checks](../arc01-hear-a-symmetry/closing-report.md#release-checks-to-retain), including stock coverage after registry adoption. The project remains active. Arc04, project acceptance and release remain ahead.
