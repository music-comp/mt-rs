//! Observe public routes. No second implementation of interval arithmetic.
use mt::{
    chord::{Chord, Number::*, Quality::*, Stack, StackStep},
    harmony::{diatonic_sevenths, diatonic_triads, DiatonicChord},
    note::{Note, Pitch},
    oth::{Dyad, OthSymbol, VoicingSpace},
    quartal::{from_stacked_fourths, from_stacked_fourths_voiced, quartal_root},
    quintal::{enumerate_all, quintal_root, PcStack},
    scale::{Direction, Mode::*, RegisteredScale, Scale, ScaleType},
};
use std::collections::BTreeSet;

fn named() {
    let c: Pitch = "C".parse().unwrap();
    let mut recipes = BTreeSet::new();
    let mut accepted = BTreeSet::new();
    let mut identified = BTreeSet::new();
    let mut pairs = 0;
    for q in [
        Major,
        Minor,
        Dominant,
        Augmented,
        Diminished,
        HalfDiminished,
        Suspended2,
        Suspended4,
    ] {
        for n in [Triad, Seventh, MajorSeventh, Ninth, Eleventh, Thirteenth] {
            let chord = Chord::new(c, q, n);
            let stack = chord.stack();
            let mut changed = Chord::default();
            changed.set_kind(q, n);
            let restored: Chord =
                serde_json::from_value(serde_json::to_value(&chord).unwrap()).unwrap();
            assert_eq!(restored.stack(), stack);
            assert_eq!(changed.stack(), stack);
            let gaps: Vec<_> = stack
                .steps()
                .iter()
                .map(|s| u8::try_from(s.semitones).unwrap())
                .collect();
            assert_eq!(
                gaps,
                chord
                    .intervals()
                    .iter()
                    .map(|i| i.semitone_count)
                    .collect::<Vec<_>>()
            );
            let pitches = stack.pitches().unwrap();
            let names = pitches
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            let by_gap = Chord::from_interval(c, &gaps);
            assert_eq!(
                Chord::from_string(&names).ok(),
                by_gap.clone().ok(),
                "{names}"
            );
            if let Ok(found) = by_gap {
                assert_eq!(found.stack(), stack);
                accepted.insert(gaps.clone());
            }
            if Chord::identify(&pitches)
                .iter()
                .any(|ch| ch.stack() == stack)
            {
                identified.insert(gaps.clone());
            }
            recipes.insert(gaps);
            pairs += 1;
        }
    }
    println!("{pairs} named C inputs, {} distinct semitone recipes, {} read back in order, {} recovered by identify with original root and recipe",recipes.len(),accepted.len(),identified.len());
    for gaps in recipes.difference(&accepted) {
        println!("unread {gaps:?}");
    }
    for gaps in accepted.difference(&identified) {
        println!("ordered only {gaps:?}");
    }
    let sus = Chord::new(c, Suspended4, Ninth);
    println!(
        "suspended fourth + ninth -> {:?}, Roman label {}",
        sus.stack().pitch_classes(),
        mt::analysis::roman_numeral(c, Ionian, &sus).unwrap().label
    );
    let ninth = Chord::new(c, Minor, Ninth);
    let names = "C Eb G Bb D";
    println!(
        "{names} -> {:?}, identify returns {} candidates",
        Chord::from_string(names),
        Chord::identify(&ninth.stack().pitches().unwrap()).len()
    );
    println!(
        "released 0.9.0 -> {:?}",
        baseline::chord::Chord::from_string(names)
    );
    let major = Chord::new(c, Major, Ninth);
    println!(
        "C major ninth ordered parse succeeds = {}, identify returns {} candidates",
        Chord::from_string("C E G B D").is_ok(),
        Chord::identify(&major.stack().pitches().unwrap()).len()
    );
    let jazz = "C<5>".parse::<OthSymbol>().unwrap().jazz();
    let parsed = Chord::from_regex(&jazz).unwrap();
    println!(
        "C<5> -> {jazz} -> {:?} {:?} {:?} inversion {}",
        parsed.root().to_string(),
        parsed.quality(),
        parsed.number(),
        parsed.inversion()
    );
}

fn diatonic() {
    let mut count = 0;
    for tonic in 0..12 {
        for mode in [
            Ionian, Dorian, Phrygian, Lydian, Mixolydian, Aeolian, Locrian,
        ] {
            let start = Pitch::from_u8(tonic);
            let scale = Scale::new(
                ScaleType::from_mode(mode),
                start,
                4,
                Some(mode),
                Direction::Ascending,
            )
            .unwrap();
            let pcs = scale.pitch_classes_in_traversal_order();
            let registered =
                RegisteredScale::new(pcs.iter().copied().take(7), i64::from(tonic)).unwrap();
            for (degrees, chords) in [
                (&[0, 2, 4][..], diatonic_triads(start, mode)),
                (&[0, 2, 4, 6][..], diatonic_sevenths(start, mode)),
            ] {
                assert_eq!(chords.len(), 7);
                for (pc, d) in pcs.iter().zip(chords) {
                    let observed = d.chord.stack();
                    assert_eq!(observed.root().as_u8(), *pc);
                    let root = i64::from(Note::new(d.root, 4).absolute_semitones());
                    let expected: Vec<_> = degrees
                        .iter()
                        .map(|&degree| registered.shift(root, degree).unwrap().coordinate)
                        .collect();
                    let actual: Vec<_> = observed
                        .notes(4)
                        .unwrap()
                        .iter()
                        .map(|n| i64::from(n.absolute_semitones()))
                        .collect();
                    assert_eq!(actual, expected, "{start} {mode} {}", d.degree);
                    let gaps: Vec<_> = observed
                        .steps()
                        .iter()
                        .map(|s| u8::try_from(s.semitones).unwrap())
                        .collect();
                    assert_eq!(
                        Chord::from_interval(d.root, &gaps).unwrap().stack(),
                        observed
                    );
                    count += 1;
                }
            }
        }
    }
    println!("{count} diatonic results readable by recipe and matching registered alternate scale degrees");
    let mut wire = serde_json::to_value(&diatonic_triads("C".parse().unwrap(), Ionian)[0]).unwrap();
    wire["quality"] = serde_json::to_value(Minor).unwrap();
    if let Ok(report) = serde_json::from_value::<DiatonicChord>(wire) {
        println!(
            "edited report accepted with {:?} outside, {:?} inside",
            report.quality,
            report.chord.quality()
        );
    }
}

fn oth() {
    let space = VoicingSpace::new();
    let mut count = 0;
    for set in enumerate_all() {
        let q = set.quintal_stack().unwrap();
        for (order, voiced) in [
            (q, quintal_root(&set, 3).unwrap().pitches()),
            (q.dual(), quartal_root(&set, 3).unwrap().pitches()),
        ] {
            let symbol = OthSymbol::from(order);
            let recipe = symbol.recipe();
            assert_eq!(PcStack::try_from(&recipe).unwrap(), order);
            let abs: Vec<_> = recipe
                .notes(3)
                .unwrap()
                .iter()
                .map(Note::absolute_semitones)
                .collect();
            assert_eq!(abs, voiced.map(i16::from));
            assert_eq!(symbol.voicing(3).unwrap().pitches(), voiced);
            assert_eq!(
                space.origin_from_stack(order, 3).unwrap().pitches(),
                voiced.map(i64::from)
            );
            count += 1;
        }
    }
    println!("{count} selected open voicings agree at octave 3");
    let steps = [4, 4, 4];
    let voiced = from_stacked_fourths_voiced(60, &steps).unwrap();
    let stack = Stack::new(
        "C".parse().unwrap(),
        steps.map(|s| StackStep::fourth(s.into())),
    )
    .unwrap();
    assert_eq!(
        stack.pitch_classes(),
        voiced.as_voiced().pitch_classes_in_voice_order()
    );
    println!(
        "fourths {steps:?} -> {:?}, cardinality {}, set result {:?}",
        voiced.pitches(),
        stack.cardinality(),
        from_stacked_fourths(0, &steps)
    );
    let spelled = ["C", "E"].map(|s| s.parse::<Pitch>().unwrap());
    let inferred = Dyad::from_pitch_order(spelled).unwrap();
    let third = Stack::dyad(spelled[0], StackStep::third(4)).unwrap();
    println!(
        "C E as OTH input -> {}, explicit third -> {:?}",
        inferred.ascii(),
        Dyad::try_from(&third)
    );
}

fn main() {
    named();
    diatonic();
    oth();
}
