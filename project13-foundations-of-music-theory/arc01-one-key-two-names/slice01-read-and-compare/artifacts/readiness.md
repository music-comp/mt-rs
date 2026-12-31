# Project13 kickoff assessment

[Opening arc](../../arc-plan.md) · [Arc01 checks](../../ledger.md) · [Arc00 review](../../../arc00-chord-stacks/ledger.md) · [Mathematics](../../../mathematics.md)

**31 December 2026 · Recommendation.** Begin the opening lesson on the local Arc00 result. Arrange independent replay of Arc00 alongside it. These are separate checks. The pitch lesson can proceed while the adoption of the chord and space APIs remains under review. No implementation assignment, integration or release decision is recorded by this assessment.

## What is ready

The proposed working baseline is mt-rs `80f6dccbbdc43b445b83660a1fa51fca8f7210b9` on feature/chord-stacks. Keep the published 0.9.0 package as the compatibility reference. Starting from the original release alone would omit Arc00. The note and interval directories are unchanged from `f5203814`. The local source tree was clean. Cargo resolved one registry copy of music-comp-discrete-maths 0.2.0.

The first study has a prediction, a musical answer, a variation and observable failures. Arc01 has two proposed increments. Arcs02–08 have outcomes and project acceptance checks. Detail each as its inputs become available. The later rhythm prerequisite does not affect the first five lessons. The discrete-maths Project06 ledger still records its score arithmetic and grouping work as open. Recheck those capabilities before Arc06 and preserve the dependency for timed parts and the final replay.

## Opening work

1. Read B3, Cb4, C♭4 and F4 through the public API. Distinguish token, letter and accidental, written octave, pitch class, absolute sound and checked MIDI. Ask the reader to predict what changes before revealing 59, 59, 59 and 65. Compare B♯3 and C4. Preserve B♯2 and the range and narrowing failures for the second increment.
2. Trace the existing `absolute_sound` and `sound_name` in `crates/mt/src/note/mod.rs`. The former combines written octave, letter and alteration. The latter uses local Euclidean remainder and division. Distinguish the musical choice of origin and spelling from general coordinate operations. Verify provider coverage, starting with `cyclic::translate_with_carry`. Any missing general operation goes upstream first. No need for a second parser or a new public type has been established.
3. Check the Tonal cases in A01-08 against public calls, including both names for MIDI 61. Keep the comparison separate from the decision to expand the API. Deliver the runnable `one_key_two_names` example, its contract tests and package replay. Leave written interval inversion to Arc02.

## Evidence at intake

Author ran the following checks against the proposed revision. Six default note tests, seven with MIDI and the spelling-preservation test passed. The MIDI run repeats the default cases. These checks establish a baseline. They do not satisfy the full lesson ledger or independent review.

```text
cargo tree --offline --locked -p music-comp-mt -i music-comp-discrete-maths
cargo test --offline --locked -p music-comp-mt --test tests note::test_note::
cargo test --offline --locked -p music-comp-mt --features midi --test tests note::test_note::
cargo test --offline --locked -p music-comp-mt --test harmonics_comparison written_and_raw_inputs_preserve_their_meaning
```
