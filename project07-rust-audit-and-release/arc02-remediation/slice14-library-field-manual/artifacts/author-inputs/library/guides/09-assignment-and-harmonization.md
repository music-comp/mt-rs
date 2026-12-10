# Assign voices and rank OTH harmonizations

> Unissued Root promotion draft against the accepted c0 protected API. All four programs remain UNRUN here; actual accepted13 source/workflow and full14 proof are still required. This private author material is not product delivery or acceptance.

## Two tasks with different input domains

| Task | API | Input/output meaning |
| --- | --- | --- |
| Match arbitrary symbolic voices by least total movement | `voice_leading::minimal_movement` | Equal-length Note slices; signed sound and original spelling/index identity |
| Measure movement between two physical four-voice chords | `voice_leading::min_voiced_chord_l1` | Valid ascending MIDI VoicedChords; minimum assignment cost as u32 |
| Find selected OTH progressions whose top voice follows a melody | `harmonize::harmonize_melody` | Checked target sequence, finite selected candidate layers, ranked validated progressions |
| Validate an already chosen physical OTH progression | `harmonize::Harmonization::new` | Any nonempty legal ascending OTH voicings, with costs derived from the actual sequence |

These operations do not return a complete stylistic judgment. Generic minimum assignment can permute input voices; an instrument-specific voice identity, forbidden leap or counterpoint constraint needs its own model. OTH ranking optimizes the defined movement metric over the selected candidate policy, not every possible spacing of every possible chord.

## Generic assignment keeps spelling and original source order

`minimal_movement(&[Note], &[Note]) -> Result<VoiceLeading, VoiceLeadingError>` compares full signed `Note::absolute_semitones`. MIDI conversion is unnecessary. It sorts each side by `(sound, original index)`, pairs equal ranks, then returns movements in ORIGINAL `from` order. Equal-sound spellings remain distinct objects. There can be several minimum-cost assignments; this rank/index rule chooses one deterministically.

For sorted x≤y and u≤v, uncrossing gives |x−u|+|y−v|≤|x−v|+|y−u|. Repeated uncrossing establishes the one-dimensional rank assignment optimum. The implementation uses O(n log n) time and O(n) extra storage, rather than enumerating arbitrary voice permutations. Each signed movement is i16 and the checked absolute total is u64.

This complete default-feature example puts the inputs in deliberately different orders:

```rust
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::voice_leading::{minimal_movement, VoiceLeadingError};

fn note(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let from = [note(NoteLetter::G, 0, 4), note(NoteLetter::C, 0, 4), note(NoteLetter::E, 0, 4)];
    let to = [note(NoteLetter::F, 0, 4), note(NoteLetter::A, 0, 4), note(NoteLetter::C, 0, 4)];
    let result = minimal_movement(&from, &to)?;
    assert_eq!(result.total_distance, 3);
    assert_eq!(result.movements.iter().map(|m| m.semitones).collect::<Vec<_>>(), [2, 0, 1]);
    assert_eq!(result.movements[0].from, from[0]);
    assert_eq!(result.movements[0].to, to[1]);
    assert_eq!(result.movements[1].to, to[2]);
    assert_eq!(result.movements[2].to, to[0]);

    let equal_from = [note(NoteLetter::C, 1, 4), note(NoteLetter::D, -1, 4)];
    let equal_to = [note(NoteLetter::D, -1, 4), note(NoteLetter::C, 1, 4)];
    let tied = minimal_movement(&equal_from, &equal_to)?;
    assert_eq!(tied.total_distance, 0);
    assert_eq!(tied.movements[0].to, equal_to[0]);
    assert_eq!(tied.movements[1].to, equal_to[1]);
    assert_eq!(minimal_movement(&[], &[])?.total_distance, 0);
    assert_eq!(minimal_movement(&from, &to[..2]), Err(VoiceLeadingError::LengthMismatch { from: 3, to: 2 }));
    Ok(())
}
```

The first movement is G4→A4, even though A4 is not the first destination input. The equal-sound example pairs original index0 with0 rather than preferring an identical spelling. Empty equal slices are valid; unequal lengths report exact counts. `DistanceOverflow` retains the checked-total failure contract. Symbolic Note's full domain bounds one difference to±3326, so narrowing movement to i8 would be wrong even when a tiny musical example fits.

`VoiceMovement` and `VoiceLeading` are passive public reports. Under serde their supplied semitone/total fields are preserved; deserialization does not recalculate them. For a trusted calculated report call the operation. This differs from the validated Harmonization model below.

## Physical movement and a checked progression

For any two valid ascending `VoicedChord` arrays, rank pairing is already their positional pairing. The fixed four-voice minimum-assignment function retains its bounded24-permutation implementation; its result equals `quintal::l1_distance` on these carriers. That equality depends on ascending physical inputs. Neither metric is the pitch-class graph's unweighted edge distance, nor a promise that a successor moves every voice by twelve semitones.

This default-feature program validates an already selected sequence:

```rust
use music_comp_mt::harmonize::{classify_trajectory, Harmonization, HarmonizationError, Trajectory};
use music_comp_mt::quintal::VoicedChord;
use music_comp_mt::voice_leading::min_voiced_chord_l1;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let a = VoicedChord::new([48, 55, 62, 69])?;
    let b = VoicedChord::new([50, 57, 64, 71])?;
    assert_eq!(min_voiced_chord_l1(&a, &b), 8);
    let progression = Harmonization::new(vec![a, b, a])?;
    assert_eq!(progression.chords(), &[a, b, a]);
    assert_eq!(progression.per_step_movements(), &[8, 8]);
    assert_eq!(progression.total_movement(), 16u64);
    assert_eq!(classify_trajectory(&progression), Trajectory::Traverse);
    assert!(matches!(Harmonization::new(vec![]), Err(HarmonizationError::EmptyProgression)));

    let wider = VoicedChord::new([48, 55, 74, 81])?;
    assert!(Harmonization::new(vec![wider]).is_ok());
    let non_oth = VoicedChord::new([60, 61, 62, 63])?;
    assert!(matches!(Harmonization::new(vec![a, non_oth]), Err(HarmonizationError::NotOthChord { position: 1 })));
    Ok(())
}
```

Harmonization accepts arbitrary ascending spacings of legal OTH sets, including the wider example; selected-cycle membership is unnecessary. It first rejects an empty sequence, then validates every chord's PC projection and OTH classification in input order. A strictly ascending carrier may still duplicate a PC in another octave, so carrier construction alone is not sufficient. After validation, unchanged four-voice edge costs are u32; a checked u64 sum derives the total. The overflow position names the destination chord (first edge position1).

Chords and both caches are private. `chords()` borrows `&[VoicedChord]`, `per_step_movements()` borrows `&[u32]`, and `total_movement()` returns u64. Reconstruct through `new` to change a progression, rather than editing a dependent cache. `HarmonizationError` distinguishes EmptyProgression, Projection with position/typed QuintalError, NotOthChord with position and MovementOverflow with position. Both public harmonization error families are non-exhaustive; downstream exhaustive matching needs a fallback.

## Melody targets are validated before search

`MelodyInput::Pitches` contains raw absolute MIDI requests0..127. `PitchClasses` contains0..11, with a scientific `melody_octave`. `HarmonizeOptions` defaults to top_voice_offset−12, melody_octave5, Both and k10. Thus default PCs[0,4,7] target physical tops[60,64,67]. Absolute input[72,76,79] with the same default offset gives the same targets; octave is unused for absolute input.

Validation has a deliberate order: empty input error; ALL raw values in input order; ALL signed target calculations in input order; then a valid k0 request returns an empty result without constructing candidates. For PCs the target is12×(octave+1)+pc+offset; absolute input uses pitch+offset. A later bad raw value outranks an earlier target underflow. Invalid raw absolute132 cannot be rescued by offset−12, whereas valid PC0 at octave10 with offset−12 produces target120. A valid target may have no playable selected chord; only k>0 searches and reports the first empty layer.

This complete default-feature program demonstrates finite selection and precedence:

```rust
use music_comp_mt::harmonize::{harmonize_melody, DualityScope, HarmonizeError, HarmonizeOptions, MelodyInput};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let quartal = harmonize_melody(MelodyInput::Pitches(vec![14]), HarmonizeOptions {
        top_voice_offset: 0, duality: DualityScope::QuartalOnly, k: 200, ..Default::default()
    })?;
    assert_eq!(quartal.len(), 31);
    assert_eq!(quartal[0].chords()[0].pitches(), [0, 4, 6, 14]);
    assert!(matches!(harmonize_melody(MelodyInput::Pitches(vec![14]), HarmonizeOptions {
        top_voice_offset: 0, duality: DualityScope::QuintalOnly, k: 200, ..Default::default()
    }), Err(HarmonizeError::NoCandidatesForPosition { position: 0, top_midi: 14 })));
    assert!(matches!(harmonize_melody(MelodyInput::Pitches(vec![0, 128]), HarmonizeOptions {
        top_voice_offset: -1, k: 0, ..Default::default()
    }), Err(HarmonizeError::InvalidMidiPitch { position: 1, pitch: 128 })));
    assert!(harmonize_melody(MelodyInput::PitchClasses(vec![0]), HarmonizeOptions {
        melody_octave: 10, top_voice_offset: -12, k: 0, ..Default::default()
    })?.is_empty());
    assert!(matches!(harmonize_melody(MelodyInput::Pitches(vec![0]), HarmonizeOptions {
        top_voice_offset: 0, k: 1, ..Default::default()
    }), Err(HarmonizeError::NoCandidatesForPosition { position: 0, top_midi: 0 })));
    Ok(())
}
```

## Selected candidates, finite absence and equal-cost paths

Candidates follow canonical sorted-set traversal. For each containing set the selected quintal cycle precedes the paired derived-quartal cycle when both are requested. These are selected policies, explained in [sets and stacks](05-oth-sets-and-stacks.md); this is not a search of every independent quartal root or arbitrary MIDI spacing. A selected inversion is shifted so its top matches the exact target. If a valid matching translation puts any voice outside0..127, that recipe is absent; it does not abort the layer. A genuine checked root/cycle/carrier/mismatch error remains typed and positioned. The implementation does not retry another recipe, clamp a voice or silently change register.

Abstract maxima are76 candidates per perspective or152 together; finite low targets reduce that population. At target14 there are0 quintal and31 quartal candidates. From target23 upward the selected counts reach76/76/152. Candidate counts alone do not describe tuple order, which matters for tied paths. A harmonic result's ascending MIDI voice PCs can differ from its named stack traversal and from a normalized sorted-PC mode.

Top-K dynamic programming ranks total movement ascending. Equal costs use colexicographic candidate-index order: compare the last melody position first, then move backwards. For the same cost, index path[1,0,0] precedes[0,0,1]. Indices refer to each layer's surviving canonical candidate list, so finite omissions preserve survivor order. Do not replace stable recurrence/final sorts with arbitrary hash iteration or forward-lex ordering.

For targets[60,64,67], offset0, QuintalOnly, the full76³ population has438,976 paths; its first25 have cost14. A short public example may request only k3, but the repository's independent full-path oracle establishes those rankings and tie identities. The path space and requested k govern actual work and memory; choose them for the task rather than treating a small illustrative melody as a bound on application resource use.

`classify_trajectory` classifies OTH orbit-degree trends as Ascent/Descent/Traverse/Mixed. It does not classify the top melody's physical direction; transposed versions of one orbit can give Traverse, as in A–B–A above. `match_functional_pathways` finds contiguous canonical region sequences, allowing overlaps. Region names and matched pathways are model vocabulary, not evidence that a progression satisfies every stylistic or perceptual criterion. [Modes and functional views](07-oth-modes-and-functional-views.md) owns those distinctions.

## Strict result wire versus lossless diagnostic wire

With the library serde feature and a consumer serde_json dependency, a Harmonization encodes exact fields in declaration order: chords, per_step_movements, total_movement. Decoding calls checked construction, recomputes the costs and requires exact supplied caches. Empty/non-OTH progressions, malformed carriers, missing/unknown/duplicate fields, out-of-width/wrong primitive numbers and wrong caches are rejected. This complete program includes the same-length/same-sum discriminator:

```rust
use music_comp_mt::harmonize::{Harmonization, HarmonizationError, HarmonizeError};
use music_comp_mt::quintal::QuintalError;
use std::error::Error;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let valid = r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]},{"pitches":[48,55,62,69]}],"per_step_movements":[8,8],"total_movement":16}"#;
    let value: Harmonization = serde_json::from_str(valid)?;
    assert_eq!(value.per_step_movements(), &[8, 8]);
    assert_eq!(serde_json::to_string(&value)?, valid);
    let forged = valid.replace("[8,8]", "[7,9]");
    assert!(serde_json::from_str::<Harmonization>(&forged).is_err());

    let diagnostic = HarmonizeError::InvalidHarmonization {
        source: HarmonizationError::Projection { position: 4, source: QuintalError::DuplicatePitchClasses }
    };
    let json = serde_json::to_string(&diagnostic)?;
    let decoded: HarmonizeError = serde_json::from_str(&json)?;
    let result_error = decoded.source().ok_or("missing outer source")?.downcast_ref::<HarmonizationError>().ok_or("wrong result-error source type")?;
    assert!(matches!(result_error, HarmonizationError::Projection { position: 4, source: QuintalError::DuplicatePitchClasses }));
    assert!(result_error.source().ok_or("missing projection source")?.is::<QuintalError>());
    Ok(())
}
```

Error DTOs preserve invalid values because reporting the original failure is their purpose. They do not become unchecked result constructors. Follow `Error::source()` on the actual decoded error to retain typed causes through Projection, QuintalOperation, QuartalOperation/StackValidation and InvalidHarmonization boundaries. Application callers can use standard boxed-error `?` without changing the library's concrete error return types.

## Maintenance map

The generic assignment owner is [voice_leading/mod.rs](../../../../crates/mt/src/voice_leading/mod.rs), with full symbolic/rank/tie/error tests in [test_voice_leading.rs](../../../../crates/mt/tests/voice_leading/test_voice_leading.rs). [min_l1.rs](../../../../crates/mt/src/voice_leading/min_l1.rs) owns the protected fixed24 matcher; [test_min_l1.rs](../../../../crates/mt/tests/voice_leading/test_min_l1.rs) compares exact positional and generic cases.

The harmonizer's [mod.rs](../../../../crates/mt/src/harmonize/mod.rs) owns public requests/options/errors/factory/wire/orchestration. [canonicalize.rs](../../../../crates/mt/src/harmonize/canonicalize.rs) owns two-pass target validation, [candidates.rs](../../../../crates/mt/src/harmonize/candidates.rs) finite selected placement and typed operations, [viterbi.rs](../../../../crates/mt/src/harmonize/viterbi.rs) checked cost/ordering/backpointers, and [functional.rs](../../../../crates/mt/src/harmonize/functional.rs) derived pathways/trajectory. Public integration/wire/error cases are in [test_harmonize.rs](../../../../crates/mt/tests/harmonize/test_harmonize.rs). The [harmonize_melody example](../../../../crates/mt/examples/harmonize_melody.rs) covers movement/functional sorting and MIDI export; its application/process policy is in [CLI and MIDI examples](11-cli-and-midi-examples.md).

When changing one stage, follow complete input ordering and the checked result boundary through callers. Preserve finite omission versus typed failure, the shared checked accumulation helper, exact stable colex ties and arbitrary legal-spacing factory acceptance. Meaningful proof includes full ordered candidate arrays and exact path identities, not only counts or monotone costs. Run the affected inline/public tests in both profiles, feature states and doc/README consumers; [maintenance](12-maintenance-and-release.md) explains full gates and evidence strength.
