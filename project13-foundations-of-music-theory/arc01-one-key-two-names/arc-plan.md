---
arc: arc01-one-key-two-names
version: '1.5'
status: accepted
---

# Arc01 · One key, two names

[Project](../project-plan.md) · [Study](../teaching-study.md) · [Provider M1](../mathematics.md) · [Ledger](ledger.md)

The [kickoff assessment](slice01-read-and-compare/artifacts/readiness.md) records the original baseline. Both increments now run together at `a1f49957`. See the [composition and handoff](closing-report.md) and the [complete lesson output](slice02-find-the-boundary/artifacts/lesson.txt).

## First useful result

A Rust user can enter B3, C♭4 and F4, inspect spelling, written octave, pitch class and signed sound, and say what a MIDI conversion would discard. They can distinguish an invalid name from a valid sound outside the MIDI range. Deliver that result as a runnable lesson and a checked public contract. Use existing functions wherever they suffice.

## Baseline and design

[Pitch](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/note/pitch.rs) carries letter and accidental. [Note and RegisteredNote](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/note/mod.rs) have different octave domains. `Note` has a u8 octave. `parse_registered_note` accepts a signed i16 octave and reports it in an i32 field. `parse_midi_pitch` checks MIDI range separately. `Note::midi_pitch` requires the midi feature. A rendering that prints only a pitch loses the written octave.

A planning check against the published 0.9.0 crate used a temporary Rust consumer with default features on 31 December 2026. It preserved the entered names Cb and C♭ at written octave 4, both sounding at 59. B♯3 and C4 gave 60. C♭−1 and G♯9 gave signed coordinates −1 and 128 and MIDI range errors. B–F and C♭–F measured as diminished fifth and augmented fourth, but both returned diminished fifth from `Interval::invert`. These are author observations for planning. Reproduce against the chosen implementation revision at intake. Arc02 owns the inversion discrepancy.

## Increments

[Slice01](slice01-read-and-compare/cdc-verification.md) passed independent review at `fccdcf6d`. The [second assignment](slice02-find-the-boundary/cc-prompt.md) builds on that result. The provider covers the opening behaviour. Carry the printed double flat into Arc03 with the input caveat in the [teaching study](../teaching-study.md).

1. **Read and compare.** Start at the [0.9.0 source](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/note/mod.rs) and M1. Compare complete note input with pitch-only input. Preserve the entered token where promised, distinguish ASCII from Unicode spelling and keep enharmonic equality separate from equal registered sound. Deliver a small example provisionally called `one_key_two_names` and public contract tests. Identify every general operation in the touched paths and tests. Migrate any missing capability upstream first.
2. **Find the boundary.** Extend the same lesson with signed octaves, malformed input, both MIDI edges and the B♯2 variation. Use Slice01’s comparison and existing MIDI checks. Demonstrate an explicit failure when a signed written octave cannot fit `Note`. Ensure users can obtain the answer without a lossy cast or a second parser. Review the need for an additive checked conversion only if the public route is inadequate.

Both increments include their own docs, package replay and review. Preserve existing parsing aliases, error categories, serde contracts and feature availability. General arithmetic, including boundary oracles, belongs upstream. Use literal musical examples for independent client checks.

## Handoff

Arc02 needs the checked spelled endpoints, signed registers and stated conversion limits. Neither new interval semantics nor changes to recognition, tuning, score time or CLI grammar belong here. Use `feature/one-key-two-names` from `80f6dccb` and the [commissioned roles](../project-plan.md#delivery-and-acceptance). Keep any independent Arc00 findings visible and assess their effect on the lesson before integration.

## Version History

- 1.0 · 31 December 2026 · Proposed the opening comparison and two increments.
- 1.1 · 31 December 2026 · Recorded the proposed working baseline and readiness checks.
- 1.2 · 31 December 2026 · Opened work on the first lesson at Duncan’s direction.
- 1.3 · 31 December 2026 · Recorded the first independent pass and opened the boundary comparison.
- 1.4 · 31 December 2026 · Integrated signed-octave and MIDI checks in the same lesson. Checked conversion through the existing public types suffices. Recorded the packaged replay and Arc02 handoff.
- 1.5 · 31 December 2026 · Duncan accepted both increments for `release/0.10.x` and commissioned Arc02.
