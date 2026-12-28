# Arc04 · Take two routes

28 December 2026 · [Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [CDC retrospective](cdc-retrospective.md)

## What a player can do

Start at C3 G3 D4 A4. In six common-tone moves the quartet can rise to C3 A♭3 F4 B4 or descend to B2 F3 C4 A♭4. The pitch-class sets agree. Give the second quartet the instruction “up one degree of the chord” and it will play the first arrival exactly. The parts move by 1, 3, 5 and 3 semitones. Listen to the last two bars of [Six Each Way](artifacts/README.md).

The [six-step argument](artifacts/six-steps.md) shows why two equally long common-tone paths need at least six edges apiece to produce different registered arrivals over the same chord from a common registered start. Each edge contributes one signed semitone. One collective scalar step contributes twelve. The example reaches equality in all eight opening states.

## Decision

Accept Arc04 locally at `04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8` on `uat/discrete-maths-0.2.0` with staged discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`.

- **A1** — All nine [slice criteria](slice01-harmonic-connection/ledger.md) reconcile with the final [seven-file implementation](slice01-harmonic-connection/closing-report.md). The public API includes `HarmonicConnection`, finite and registered traces, comparisons and checked joins. The README and `harmonic_connection` example use public musical types.
- **A2** — [Independent physical checks](slice01-harmonic-connection/artifacts/oracle.txt) cover both directions of 600 edges under both rules, all eight states per chord, reversal at the destination rank, shifted tuples, compositions and failures. Fixed-index preserves native family rank. Playback requires an explicit policy. `NormalizedBass` preserves the octave coordinate while the actual bass can move.
- **A3** — A [fresh mt-only client](artifacts/composition.rs) derives the sextet’s D–A connector, carries it through the earlier musical APIs and applies the comparison at the common destination to recover the first arrival from the second. [Results](artifacts/composition.txt) cover shifted representatives, both families, swapped routes and mismatched endpoints.
- **A4** — The [historical witness](artifacts/representatives.txt) and [bass boundary check](artifacts/seam.txt) reconcile 290 directed edges with rank-dependent displacement in the old representatives and 100 in the new ones. Every one of the 9,600 registered moves agrees after changing coordinates. Four reference laps take the bass through C3 D3 G3 A3 C4 and all players up an octave.
- **A5** — Stable and Rust 1.91.0 passed the [full matrix](slice01-harmonic-connection/artifacts/matrix.txt) and [package rehearsal](artifacts/replay.md). No new dependency, graph, CLI change or provider repair was needed. The provider owns the validated finite connection and integer lift.

## Findings and handoff

The [slice report](slice01-harmonic-connection/closing-report.md) and [fresh verification](cdc-verification.md) separate development corrections from reviewer fixture errors. No open production finding remains. The fresh client’s catalogue argument makes the retained checker portable. The listening study uses a synthetic preview and makes no perceptual claim.

Carry MT11-07 and MT11-08, the register evidence for MT11-09 and compatibility evidence for MT11-14–16 into [project review](../ledger.md). Keep the representative convention explicit when comparing finite returns with actual register. Preserve the [release checks](../arc01-hear-a-symmetry/closing-report.md#release-checks-to-retain), including stock coverage after registry adoption. No later arc, formal project acceptance or release is implied.
