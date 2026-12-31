use music_comp_mt::{
    chord::{
        Chord, Construction, HarmonicSystem, Number, Quality, Stack, StackError, StackStep as S,
    },
    harmony::diatonic_sevenths,
    note::{Note, Notes, Pitch},
    oth::{Dyad, DyadPair, OthSymbol},
    quintal::{enumerate_all, OthStackError, PcChord, PcStack},
    scale::Mode,
};
use std::num::NonZeroUsize;

fn p(name: &str) -> Pitch {
    name.parse().unwrap()
}

#[test]
fn same_sound_different_constructions() {
    let third = Stack::dyad(p("C"), S::third(4)).unwrap();
    let fourth = Stack::dyad(p("C"), S::fourth(4)).unwrap();
    let raw = Stack::dyad(p("C"), S::chromatic(4)).unwrap();
    assert_eq!(third.pitches().unwrap(), ["C", "E"].map(p));
    assert_eq!(fourth.pitches().unwrap(), ["C", "Fb"].map(p));
    assert_eq!(raw.construction(), Construction::Chromatic);
    assert_eq!(third.pitch_class_set(), fourth.pitch_class_set());
    assert_ne!(third, fourth);
    assert_eq!(Dyad::try_from(&third), Err(OthStackError::Family));
    assert_eq!(Dyad::try_from(&raw), Err(OthStackError::Family));
    let dyad = Dyad::try_from(&fourth).unwrap();
    assert_eq!(dyad.ascii(), "C[4 b2]");
    assert_eq!(
        dyad.stack(),
        fourth.with_system(HarmonicSystem::OpenToneHarmony)
    );
    assert_eq!(
        Stack::dyad(p("C"), S::new(1, 2)).unwrap().construction(),
        Construction::Secundal
    );
}

#[test]
fn system_is_independent_of_size_and_family() {
    let chord = Chord::new(p("C"), Quality::Major, Number::MajorSeventh);
    let stack = chord.stack();
    assert_eq!(stack.system(), None);
    assert_eq!(stack.construction(), Construction::Tertian);
    assert_eq!(stack.cardinality(), 4);
    let classical = stack.clone().with_system(HarmonicSystem::CommonPractice);
    let jazz = stack.clone().with_system(HarmonicSystem::Named {
        name: "Seventh-chord study".into(),
        basic_cardinality: NonZeroUsize::new(4),
    });
    assert_ne!(classical, jazz);
    assert_eq!(classical.system().unwrap().basic_cardinality(), Some(3));
    assert_eq!(jazz.system().unwrap().basic_cardinality(), Some(4));
    assert_eq!(classical.pitches(), jazz.pitches());
    let claimed = stack.with_system(HarmonicSystem::OpenToneHarmony);
    assert_eq!(OthSymbol::try_from(&claimed), Err(OthStackError::Family));
    assert!(!PcChord::try_from(&claimed).unwrap().is_legal());
    let pair: DyadPair = "C[5]|E[5]".parse().unwrap();
    assert_eq!(pair.lineages().len(), 7);
}

#[test]
fn cardinality_is_distinct_classes_even_with_octave_and_unison() {
    let c = p("C");
    assert_eq!(Stack::new(c, []), Err(StackError::Empty));
    assert_eq!(
        Stack::generate(c, 0, |_, _| unreachable!()),
        Err(StackError::Empty)
    );
    assert_eq!(
        Stack::dyad(c, S::new(7, 12)),
        Err(StackError::Cardinality {
            expected: 2,
            actual: 1
        })
    );
    let doubled = [S::third(4), S::third(3), S::fourth(5)];
    assert_eq!(
        Stack::tetrad(c, doubled),
        Err(StackError::Cardinality {
            expected: 4,
            actual: 3
        })
    );
    let stack = Stack::new(c, doubled)
        .unwrap()
        .require_cardinality(3)
        .unwrap();
    assert_eq!(stack.pitch_classes(), [0, 4, 7, 0]);
    assert_eq!(
        stack
            .notes(4)
            .unwrap()
            .iter()
            .map(Note::absolute_semitones)
            .collect::<Vec<_>>(),
        [60, 64, 67, 72]
    );
    let more = Stack::new(c, [S::third(4), S::third(3), S::third(4), S::new(0, 0)]).unwrap();
    assert_eq!(PcChord::try_from(&more).unwrap().pcs(), [0, 4, 7, 11]);
    assert!(matches!(
        PcStack::try_from(&more),
        Err(OthStackError::Length { .. })
    ));
}

#[test]
fn generated_steps_can_respond_to_previous_spelling() {
    let line = Stack::generate(p("C"), 4, |index, previous| {
        match (index, previous.to_string().as_str()) {
            (0, "C") => S::new(1, 2),
            (1, "D") => S::fifth(7),
            (2, "A") => S::new(-2, -4),
            (3, "F") => S::new(8, 14),
            _ => panic!("unexpected generator input"),
        }
    })
    .unwrap();
    assert_eq!(line.construction(), Construction::Mixed);
    assert_eq!(line.cardinality(), 5);
    assert_eq!(
        line.notes(3).unwrap(),
        [
            Note::new(p("C"), 3),
            Note::new(p("D"), 3),
            Note::new(p("A"), 3),
            Note::new(p("F"), 3),
            Note::new(p("G"), 4),
        ]
    );
    let down = Stack::triad(p("C"), [S::new(-2, -3), S::new(-2, -4)]).unwrap();
    assert_eq!(down.pitches().unwrap(), ["C", "A", "F"].map(p));
    assert_eq!(down.construction(), Construction::Tertian);
    assert!(matches!(down.notes(0), Err(StackError::Note(_))));
    let up = Stack::dyad(p("Cb"), S::third(3)).unwrap();
    assert_eq!(
        up.notes(4).unwrap(),
        [Note::new(p("Cb"), 4), Note::new(p("Ebb"), 4)]
    );
    assert!(matches!(
        Stack::new(p("C"), [S::new(7, 12)]).unwrap().notes(255),
        Err(StackError::Note(_))
    ));
    let invalid = Stack::new(p("C"), [S::new(0, 128)]).unwrap();
    assert_eq!(
        invalid.pitches(),
        Err(StackError::Accidental {
            index: 0,
            alteration: 128
        })
    );
    assert_eq!(invalid.pitch_classes(), [0, 8]);
}

#[test]
fn construction_and_admissible_reordering_are_different_questions() {
    let thirds = Stack::tetrad(p("D"), [3, 4, 3].map(S::third)).unwrap();
    let fifths = Stack::tetrad(p("D"), [7, 8, 7].map(S::fifth)).unwrap();
    assert_eq!(thirds.pitches().unwrap(), ["D", "F", "A", "C"].map(p));
    assert_eq!(
        thirds.on(p("F")).pitches().unwrap(),
        ["F", "Ab", "C", "Eb"].map(p)
    );
    assert_eq!(fifths.pitches().unwrap(), ["D", "A", "E#", "B#"].map(p));
    assert_eq!(thirds.pitch_class_set(), fifths.pitch_class_set());
    assert_eq!(PcStack::try_from(&thirds), Err(OthStackError::Family));
    assert_eq!(
        PcChord::try_from(&thirds).unwrap().quintal_stack(),
        Some(PcStack::try_from(&fifths).unwrap())
    );
    let raw = Stack::new(p("D"), [7, 20, 7].map(S::fifth)).unwrap();
    assert_eq!(raw.pitch_classes(), fifths.pitch_classes());
    assert!(matches!(
        PcStack::try_from(&raw),
        Err(OthStackError::Step { index: 1, .. })
    ));
    let back = Stack::new(p("D"), [S::new(-4, 7); 3]).unwrap();
    assert_eq!(PcStack::try_from(&back), Err(OthStackError::Family));
    let repeated = Stack::new(p("C"), [S::fourth(4); 3]).unwrap();
    assert!(matches!(
        PcStack::try_from(&repeated),
        Err(OthStackError::Invalid(_))
    ));
}

#[test]
fn across_major_keys_five_of_seven_sevenths_admit_an_oth_stack() {
    for key in [
        "C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
    ] {
        let readings = diatonic_sevenths(p(key), Mode::Ionian)
            .into_iter()
            .map(|degree| {
                let stack = degree.chord.stack();
                assert_eq!(stack.construction(), Construction::Tertian);
                PcChord::try_from(&stack).unwrap().is_legal()
            })
            .collect::<Vec<_>>();
        assert_eq!(
            readings,
            [false, true, true, false, true, true, true],
            "{key}"
        );
    }
}

#[test]
fn all_selected_oth_stacks_preserve_order_and_context() {
    for set in enumerate_all() {
        let fifths = set.quintal_stack().unwrap();
        for order in [fifths, fifths.dual(), set.quartal_stack().unwrap()] {
            let symbol = OthSymbol::from(order);
            let recipe = symbol.recipe();
            assert_eq!(recipe.system(), Some(&HarmonicSystem::OpenToneHarmony));
            assert_eq!(recipe.pitch_classes(), order.pitch_classes_in_stack_order());
            assert_eq!(OthSymbol::try_from(&recipe).unwrap(), symbol);
            assert_eq!(
                recipe
                    .notes(3)
                    .unwrap()
                    .iter()
                    .map(Note::absolute_semitones)
                    .collect::<Vec<_>>(),
                symbol.voicing(3).unwrap().pitches().map(i16::from)
            );
        }
    }
    let symbol: OthSymbol = "Db<5>/Ab".parse().unwrap();
    let original = OthSymbol::try_from(&symbol.recipe()).unwrap();
    assert_eq!(original.root(), p("Db"));
    assert_eq!(original.bass(), p("Db"));
    assert_eq!(symbol.bass(), p("Ab"));
}

#[test]
fn named_chords_share_the_recipe_but_keep_inversion_and_legacy_spelling() {
    let mut c = Chord::default();
    assert_eq!(
        c.stack(),
        Stack::triad(p("C"), [4, 3].map(S::third)).unwrap()
    );
    c.set_inversion(1);
    assert_eq!(c.stack().pitches().unwrap(), ["C", "E", "G"].map(p));
    assert_eq!(c.pitch_classes_in_chord_order(), [4, 7, 0]);
    c.set_kind(Quality::Suspended2, Number::Seventh);
    assert_eq!(c.stack().construction(), Construction::Mixed);
    assert_eq!(c.stack().pitches().unwrap(), ["C", "D", "G", "Bb"].map(p));
    c.set_kind(Quality::Suspended4, Number::Triad);
    assert_eq!(c.stack().pitches().unwrap(), ["C", "F", "G"].map(p));
    let sharp = Chord::new(p("G#"), Quality::Major, Number::Triad);
    assert_eq!(sharp.stack().pitches().unwrap(), ["G#", "B#", "D#"].map(p));
    let dim = Chord::new(p("C"), Quality::Diminished, Number::Seventh);
    assert_eq!(
        dim.stack().pitches().unwrap(),
        ["C", "Eb", "Gb", "Bbb"].map(p)
    );
    assert_eq!(dim.notes().unwrap()[3].pitch, p("A"));
}

#[cfg(feature = "serde")]
#[test]
fn roundtrip_rechecks_nonempty_recipe() {
    let stack =
        Stack::triad(p("C"), [S::fifth(7); 2])
            .unwrap()
            .with_system(HarmonicSystem::Named {
                name: "study".into(),
                basic_cardinality: None,
            });
    let mut value = serde_json::to_value(&stack).unwrap();
    assert_eq!(
        serde_json::from_value::<Stack>(value.clone()).unwrap(),
        stack
    );
    value["steps"] = serde_json::json!([]);
    assert!(serde_json::from_value::<Stack>(value).is_err());
}
