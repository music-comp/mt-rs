# Advanced studies

These focused API studies cover tasks beyond the [runnable programs](examples.md).
Use the project from [Getting started](getting-started.md). Replace
`src/main.rs` with one program and run `cargo run`. Most programs check
their answers with assertions and finish quietly when the answers agree.

| Question | Study |
|---|---|
| How do I spell and read a chord? | [Notes and scales](#notes-and-scales) · [Figured bass](#figured-bass) · [Symbolic notation](#symbolic-notation) |
| Which voice should move to which note? | [Voice assignment](#voice-assignment) · [Ranked harmonizations](#ranked-harmonizations) |
| How can I relate two chords? | [Functional harmony](#functional-harmony) · [Neo-Riemannian transformations](#neo-riemannian-transformations) |
| What survives transposition or inversion? | [Pitch-class sets](#pitch-class-sets) · [Finite classification](#finite-classification) |
| How do I hear the order of an OTH stack? | [Stack and sounding order](#stack-and-sounding-order) · [OTH modes](#oth-modes) · [Ordered inversion](#ordered-inversion) |
| How do I specify a voicing? | [Altered stack symbols](#altered-stack-symbols) · [Lead sheets and MIDI voicing](#lead-sheets-and-midi-voicing) |
| What can move while C and G stay put? | [Moving over a held dyad](#moving-over-a-held-dyad) · [A bounded route](#a-bounded-route) |
| Which harmonies can a pair of notes suggest? | [Dyads across time](#dyads-across-time) · [Borrowed dyads](#borrowed-dyads) |

## Notes and scales

Read chord notes and a diatonic scale in traversal order. The repeated tonic completes the octave.

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    let chord_notes = chord.notes()?;
    assert_eq!(chord_notes.len(), 3);
    assert_eq!(chord.pitch_classes_in_chord_order(), [0, 4, 7]);
    chord.set_octave(5);
    assert_eq!(chord.octave(), 5);
    assert_eq!(chord.root(), Pitch::from(C));

    let mut scale = Scale::new(
        ScaleType::Diatonic,
        Pitch::from(C),
        4,
        Some(Mode::Ionian),
        Direction::Ascending,
    )?;
    let scale_notes = scale.notes()?;
    assert_eq!(scale_notes.len(), 8);
    assert_eq!(
        scale.pitch_classes_in_traversal_order(),
        [0, 2, 4, 5, 7, 9, 11, 0]
    );
    scale.set_octave(5);
    assert_eq!(scale.octave(), 5);
    Ok(())
}
```

## Figured bass

Realize a complete 6/4 over G in C major. The upper voices are C4 and E4.

```rust
use music_comp_mt::figured_bass::{Figure, realize};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let bass = [Note::new(Pitch::new(NoteLetter::G, 0), 3)];
    let figures = vec![vec![
        Figure {
            interval: 6,
            accidental: 0,
        },
        Figure {
            interval: 4,
            accidental: 0,
        },
    ]];
    let result = realize(&bass, &figures, Pitch::new(NoteLetter::C, 0), Mode::Ionian)?;
    assert_eq!(result[0].bass, bass[0]);
    assert_eq!(
        result[0].upper_voices,
        [
            Note::new(Pitch::new(NoteLetter::C, 0), 4),
            Note::new(Pitch::new(NoteLetter::E, 0), 4),
        ]
    );
    assert_eq!(
        result[0]
            .upper_voices
            .iter()
            .map(Note::absolute_semitones)
            .collect::<Vec<_>>(),
        [60, 64]
    );
    Ok(())
}
```

## Symbolic notation

Parse a chord with Unicode accidentals and a major seventh. The space in `C sus2` distinguishes a suspended chord from a sharp root.

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch};
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = Chord::from_regex(" C♯ minor major seventh ")?;
    assert_eq!(chord.root(), Pitch::from_str("C#")?);
    assert_eq!(chord.quality(), Quality::Minor);
    assert_eq!(chord.number(), Number::MajorSeventh);
    let notes = chord.notes()?;
    assert_eq!(
        notes
            .iter()
            .map(|note| note.pitch.to_string())
            .collect::<Vec<_>>(),
        ["C#", "E", "G#", "B#"]
    );

    let major_seventh = Chord::from_regex("C Major Seventh")?;
    assert_eq!(major_seventh.quality(), Quality::Major);
    assert_eq!(major_seventh.number(), Number::Seventh);
    Ok(())
}
```

## Voice assignment

Match two spelled notes by sounding distance. The result preserves source order and reports unequal voice counts as an error.

```rust
use music_comp_mt::note::{
    Note,
    NoteLetter::{C, D},
    Pitch,
};
use music_comp_mt::voice_leading::{VoiceLeadingError, minimal_movement};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let from = [
        Note::new(Pitch::new(C, 0), 4),
        Note::new(Pitch::new(C, 1), 4),
    ];
    let to = [
        Note::new(Pitch::new(D, 1), 4),
        Note::new(Pitch::new(D, 0), 4),
    ];
    let result = minimal_movement(&from, &to)?;
    let total: u64 = result.total_distance;
    let first_movement: i16 = result.movements[0].semitones;
    assert_eq!(total, 4);
    assert_eq!(first_movement, 2);
    assert_eq!(result.movements[0].to, to[1]);
    assert_eq!(result.movements[1].to, to[0]);
    assert!(matches!(
        minimal_movement(&from, &to[..1]),
        Err(VoiceLeadingError::LengthMismatch { from: 2, to: 1 })
    ));
    Ok(())
}
```

## Ranked harmonizations

Request two results across both OTH perspectives and inspect the top voice at the second melody position.

```rust
use music_comp_mt::harmonize::{
    DualityScope, HarmonizeOptions, MelodyInput, harmonize_melody,
};

fn main() {
    let options = HarmonizeOptions {
        top_voice_offset: 0,
        duality: DualityScope::Both,
        k: 2,
        ..HarmonizeOptions::default()
    };
    let paths = harmonize_melody(MelodyInput::Pitches(vec![60, 64]), options).unwrap();
    assert_eq!(paths.len(), 2);
    assert_eq!(paths[0].chords()[1].pitches()[3], 64);
}
```

## Functional harmony

Find a dominant seventh, a secondary dominant and shared chords between two keys.

```rust
use music_comp_mt::analysis;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::harmony;
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::Mode;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // Diatonic chords in C major
    let chords = harmony::diatonic_triads(Pitch::from(C), Mode::Ionian);
    assert_eq!(chords.len(), 7);

    // Roman numeral analysis
    let g7 = Chord::new(Pitch::from(G), Quality::Dominant, Number::Seventh);
    let rn = analysis::roman_numeral(Pitch::from(C), Mode::Ionian, &g7)
        .ok_or("G7 should have a Roman-numeral label in C Ionian")?;
    assert_eq!(rn.label, "V7");

    // Secondary dominant detection
    let d_major = Chord::new(Pitch::from(D), Quality::Major, Number::Triad);
    let sd = analysis::secondary_dominant(Pitch::from(C), Mode::Ionian, &d_major)
        .ok_or("D major should be recognized as V/V in C Ionian")?;
    assert_eq!(sd.label, "V/V");

    // Pivot chords between C major and G major
    let pivots = harmony::pivot_chords(
        Pitch::from(C),
        Mode::Ionian,
        Pitch::from(G),
        Mode::Ionian,
    );
    assert!(!pivots.is_empty()); // C major and G major share pivot chords.
    Ok(())
}
```

## Neo-Riemannian transformations

Compare parallel and relative transformations, then follow a chain of operations.

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::neo_riemannian::{NROperation, transform, transform_chain};
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let c_major = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);

    // P (Parallel): C major → C minor
    let c_minor = transform(&c_major, NROperation::P)?;

    // R (Relative): C major → A minor
    let a_minor = transform(&c_major, NROperation::R)?;

    // Chain operations: C major → P → R → L
    let path =
        transform_chain(&c_major, &[NROperation::P, NROperation::R, NROperation::L])?;
    assert_eq!(c_minor.root(), Pitch::from(C));
    assert_eq!(a_minor.root(), Pitch::from(A));
    assert_eq!(path.len(), 4);
    Ok(())
}
```

## Pitch-class sets

Compare normal and prime forms and interval vectors. Inversion equivalence changes the prime form.

```rust
use music_comp_mt::set_class::PitchClassSet;

fn main() {
    let major_triad = PitchClassSet::new(&[0, 4, 7]);
    assert_eq!(major_triad.normal_form(), vec![0, 4, 7]);
    assert_eq!(major_triad.prime_form(), vec![0, 3, 7]);
    assert_eq!(major_triad.forte_number(), Some("3-11".to_string()));
    assert_eq!(major_triad.interval_vector(), [0, 0, 1, 1, 1, 0]);

    let wrapped = PitchClassSet::new(&[1, 4, 8, 9]);
    assert_eq!(wrapped.normal_form(), vec![8, 9, 1, 4]);
    assert_eq!(wrapped.prime_form(), vec![0, 1, 5, 8]);
    assert_eq!(wrapped.forte_number(), Some("4-20".to_string()));

    let deeper_tie = PitchClassSet::new(&[0, 1, 5, 6, 8]);
    assert_eq!(deeper_tie.normal_form(), vec![5, 6, 8, 0, 1]);

    // Transpose and invert
    let transposed = major_triad.transpose(5); // T_5
    let inverted = major_triad.invert(0); // I_0
    assert_eq!(transposed, PitchClassSet::new(&[0, 5, 9]));
    assert_eq!(inverted, PitchClassSet::new(&[0, 5, 8]));
}
```

## Finite classification

An inversion can fix a pitch-class set while reversing its ordered traversal.

```rust
use music_comp_mt::quintal::{Orbit, PcChord, classify_all, invert_transpose};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let set = PcChord::new([0, 7, 2, 9])?;
    assert_eq!(invert_transpose(&set, 9), set);
    let unrecognized = PcChord::new([0, 1, 2, 3])?;
    let groups = classify_all(&[set, unrecognized, set]);
    assert_eq!(groups[&Orbit::Q777], [set, set]);
    Ok(())
}
```

## Stack and sounding order

Keep a quintal traversal separate from the sorted set and from registered pitches.

```rust
use music_comp_mt::quartal::QuartalVoicedChord;
use music_comp_mt::quintal::{PcChord, PcStack, StackKind, VoicedChord};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let set = PcChord::new([0, 2, 7, 9])?;
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    assert_eq!(set.pcs(), [0, 2, 7, 9]);
    assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
    assert_eq!(stack.to_pc_chord(), set);
    assert_eq!(
        set.quartal_stack_from_quintal()
            .ok_or("C-G-D-A has a selected quartal dual")?,
        stack.dual()
    );
    // An MCP `chord_notes` field that means stack order uses the ordered stack,
    // not `set.pcs()` (which remains ascending set data).
    let chord_notes: Vec<_> = stack
        .pitch_classes_in_stack_order()
        .into_iter()
        .map(music_comp_mt::quintal::pc_to_note_name)
        .collect();
    assert_eq!(chord_notes, ["C", "G", "D", "A"]);

    let voiced = VoicedChord::new([48, 55, 62, 69])?;
    assert_eq!(voiced.adjacent_intervals_upward(), [7, 7, 7]);
    let quartal_direction = QuartalVoicedChord::from_voiced(voiced);
    assert_eq!(quartal_direction.adjacent_intervals_upward(), [7, 7, 7]);
    Ok(())
}
```

## OTH modes

Rotate the step sequence and find a containing parent scale.

```rust
use music_comp_mt::quintal::{
    Orbit, StepVocabularyCluster, all_modes, orbit_modes, orbit_step_sequence,
    parent_scales, step_vocabulary_cluster, verify_fiber_mode_connection,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Step sequence: chromatic intervals between sorted PCs of orbit representative
    let summit_steps = orbit_step_sequence(&Orbit::Q777);
    assert_eq!(summit_steps, [2, 5, 2, 3]); // from {C, D, G, A}

    // Modes: cyclic rotations of the step sequence
    let om = orbit_modes(&Orbit::Q777);
    assert_eq!(om.distinct_count(), 4); // 4 distinct rotations
    assert_eq!(om.modes()[0].steps(), [2, 5, 2, 3]); // M1
    assert_eq!(om.modes()[1].steps(), [5, 2, 3, 2]); // M2

    // Step-vocabulary clusters (provisional grouping by step-size membership)
    assert_eq!(
        step_vocabulary_cluster(&Orbit::Q777),
        StepVocabularyCluster::NoSemitoneNoTritone
    );

    // 52 total distinct modes across all 14 orbits
    // (2 T₆-symmetric orbits have 2 modes each, rest have 4)
    let total: usize = all_modes().iter().map(|om| om.modes().len()).sum();
    assert_eq!(total, 52);

    // Parent-scale analysis: which traditional scales contain the orbit's PC set?
    let scales = parent_scales(&[0, 2, 7, 9])?; // Summit PCs; malformed sets return ParentScaleError
    let pentatonic = scales.iter().find(|s| {
        s.scale_type() == music_comp_mt::scale::ScaleType::PentatonicMajor
            && s.root() == 0
    });
    assert!(pentatonic.is_some());
    let coverage = pentatonic
        .ok_or("C-G-D-A should be contained in C major pentatonic")?
        .coverage_ratio();
    assert_eq!(coverage, (4, 5)); // 4 of 5 notes

    // Fiber-mode connection: mode rotation = projection of t₁ fiber action
    verify_fiber_mode_connection()?;
    Ok(())
}
```

## Ordered inversion

The next scalar step preserves voice identities even when their pitch classes rotate.

```rust
use music_comp_mt::quintal::{VoicedChord, t1};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = VoicedChord::new([48, 55, 62, 69])?;
    let ordered_successors = t1(&root)?;
    assert_eq!(ordered_successors.pitches(), [50, 57, 67, 72]);
    assert_eq!(
        ordered_successors.pitch_classes_in_voice_order(),
        [2, 9, 7, 0]
    );
    Ok(())
}
```

## Altered stack symbols

Parse an altered stack and change its bass while retaining its interval structure.

```rust
use music_comp_mt::oth::OthSymbol;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord: OthSymbol = "C<5 b3 b4>/Ab".parse()?;
    assert_eq!(chord.to_string(), "C⟨5 ♭3 ♭4⟩/A♭");
    assert_eq!(chord.interval_name(), "<7,6,7>");
    let open = chord.with_bass(0)?; // C in the bass
    assert_eq!(open.voicing(3)?.pitches(), [48, 55, 61, 68]); // C3 G3 D♭4 A♭4
    assert_eq!(open.interval_name(), chord.interval_name());
    Ok(())
}
```

## Lead sheets and MIDI voicing

Compare jazz readings of one OTH stack and recover its symbol from a registered voicing.

```rust
use music_comp_mt::oth::{JazzStyle, OthSymbol};
use music_comp_mt::quintal::{PcStack, StackKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stack = PcStack::from_intervals(StackKind::Quintal, 0, [7, 7, 7])?;
    let name = OthSymbol::from(stack).with_bass(7)?;
    assert_eq!(name, "C<5>/G".parse()?);
    assert_eq!(name.to_string(), "C⟨5⟩/G");
    assert_eq!(name.interval_name(), "<7,7,7>");
    assert_eq!(name.jazz(), "D7sus4/G");
    assert_eq!(name.jazz_with(JazzStyle::BassAsRoot), "Gsus4(add9)");
    assert_eq!(name.jazz_with(JazzStyle::PreserveRoot), "C6/9(no3)/G");
    let voices = name.voicing(3)?; // bass in scientific octave 3
    assert_eq!(voices.pitches(), [55, 60, 69, 74]);
    assert_eq!(OthSymbol::try_from(voices)?, name);
    Ok(())
}
```

## Moving over a held dyad

Find the shortest paths for two moving voices while C–G remains held.

```rust
use music_comp_mt::oth::{DyadSpace, PcDyad};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = DyadSpace::default();
    let cg = PcDyad::new([0, 7])?;
    let start = PcDyad::new([2, 9])?;
    let finish = PcDyad::new([6, 11])?;
    let held = space.holding(cg);
    let paths = held.shortest_paths(start, finish)?;
    assert_eq!(paths.len(), 8);
    assert!(paths.iter().all(|path| path.len() == 7));
    assert_eq!(
        held.separators_between(start, finish)?,
        [PcDyad::new([5, 10])?]
    );

    // Sustain C3 and G3 (MIDI 48 and 55). Move the upper voices.
    let upper = [[2, 9], [3, 9], [4, 9], [5, 9], [5, 10], [5, 11], [6, 11]];
    let route: Vec<_> = upper
        .into_iter()
        .map(PcDyad::new)
        .collect::<Result<_, _>>()?;
    assert!(paths.contains(&route));
    for partner in route {
        let chord = space.chord(cg, partner).unwrap();
        let [a, b] = partner.pcs();
        let voiced_midi = [48, 55, 60 + a, 60 + b];
        assert!(voiced_midi.iter().all(|p| chord.pcs().contains(&(p % 12))));
        println!("{voiced_midi:?}");
    }
    Ok(())
}
```

## A bounded route

Search for a specified registered arrival with an ascending policy and inclusive MIDI bounds.

```rust
use music_comp_mt::{
    oth::{
        HarmonicConnection, HarmonicRule, RouteDirection, RoutePolicy, VoicingSpace,
    },
    quintal::{BaseSpace, StackKind},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    let policy = RoutePolicy {
        direction: RouteDirection::Ascending,
        bounds: Some(0..=127),
        limit: 100_000,
    };
    let route = registered
        .shortest_route(
            [48, 55, 62, 69],
            [50, 57, 67, 72],
            StackKind::Quintal,
            &policy,
        )?
        .expect("reachable");
    assert_eq!(route.edges(), 12);
    assert_eq!(route.trace().pitches().last(), Some(&[50, 57, 67, 72]));
    Ok(())
}
```

## Dyads across time

Compare adjacent dyads with observations two attacks apart.

```rust
use music_comp_mt::oth::{DyadSequence, DyadSpace, PcDyad};
use std::num::NonZeroUsize;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sequence = DyadSequence::new([
        PcDyad::new([2, 9])?,
        PcDyad::new([9, 4])?,
        PcDyad::new([4, 11])?,
        PcDyad::new([11, 6])?,
    ]);
    let space = DyadSpace::default();
    assert!(
        space
            .implied_chords(&sequence)
            .iter()
            .all(|r| r.chord.is_none())
    );
    let alternate = space.at_stride(&sequence, NonZeroUsize::new(2).unwrap());
    assert_eq!(alternate.len(), 2);
    assert!(alternate.iter().all(|r| r.is_pure()));
    Ok(())
}
```

## Borrowed dyads

Parse two fourths and inspect their possible shared parent dyads.

```rust
use music_comp_mt::oth::DyadPair;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pair: DyadPair = "G[4]|B[4]".parse()?;
    assert_eq!(pair.jazz(), "Cmaj7/G");
    let paths = pair.lineages();
    assert_eq!(paths.len(), 7);
    assert_eq!(paths[0].shared, [2, 9]); // D and A
    assert_eq!(paths[0].parents.map(|s| s.ascii()), ["C<5>", "D<5>"]);
    Ok(())
}
```
