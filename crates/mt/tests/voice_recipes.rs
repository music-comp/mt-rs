use music_comp_mt::{
    chord::{
        Chord, Construction, HarmonicSystem, Number, Quality, Recipe, RecipeError, StackError,
        StackStep as S, Voice,
    },
    figured_bass::{self, Figure},
    harmony::{diatonic_sevenths, diatonic_triads},
    note::{Note, Notes, Pitch},
    oth::{DyadPair, JazzStyle, OthSymbol},
    quintal::{enumerate_all, PcChord},
    scale::Mode,
};

fn p(s: &str) -> Pitch {
    s.parse().unwrap()
}
fn note(s: &str) -> Note {
    Note::new(p(s), 4)
}
fn start(s: &str) -> Voice {
    Voice::Start(note(s))
}
fn from(i: usize, s: S) -> Voice {
    Voice::from_voice(i, s)
}

#[test]
fn one_observation_three_distinct_recipes() {
    let chain = Chord::new(p("C"), Quality::Major, Number::MajorSeventh).recipe(4);
    let fifths = Recipe::new([
        start("C"),
        start("E"),
        from(0, S::fifth(7)),
        from(1, S::fifth(7)),
    ])
    .unwrap();
    let pairs = Recipe::new([
        start("C"),
        from(0, S::third(4)),
        start("G"),
        from(2, S::third(4)),
    ])
    .unwrap();
    let observed = ["C", "E", "G", "B"].map(note);
    assert_eq!(pairs.construction(), chain.construction());
    assert_ne!(pairs, chain);
    assert_eq!(fifths.construction(), Some(Construction::Quintal));
    assert!(pairs.as_stack().is_none());
    assert!(fifths.as_stack().is_none());
    assert_eq!(chain.as_stack().unwrap().1, 4);
    for (recipe, answer) in [
        (chain, ["C#", "E#", "G#", "B#"]),
        (fifths, ["C#", "E", "G#", "B"]),
        (pairs, ["C#", "E#", "G", "B"]),
    ] {
        assert_eq!(recipe.notes().unwrap(), observed);
        assert_eq!(recipe.system(), None);
        assert_eq!(PcChord::try_from(&recipe).unwrap().pcs(), [0, 4, 7, 11]);
        let moved = recipe.with_start(0, note("C#")).unwrap();
        assert_eq!(moved.notes().unwrap(), answer.map(note));
        assert_eq!(moved.with_start(0, note("C")).unwrap(), recipe);
    }
}

#[test]
fn branching_crossings_revisits_and_invalid_instructions() {
    assert_eq!(Recipe::new([]), Err(RecipeError::Empty));
    for voice in [1, 2, usize::MAX] {
        assert_eq!(
            Recipe::new([start("E"), from(voice, S::third(4))]),
            Err(RecipeError::Reference { position: 1, voice })
        );
    }
    let r = Recipe::new([
        start("E"),
        from(0, S::new(-2, -4)),
        from(0, S::third(3)),
        from(1, S::new(7, 12)),
        start("G"),
    ])
    .unwrap();
    assert_eq!(
        r.notes().unwrap(),
        [
            note("E"),
            note("C"),
            note("G"),
            Note::new(p("C"), 5),
            note("G")
        ]
    );
    assert_eq!(r.construction(), Some(Construction::Mixed));
    assert_eq!(r.cardinality(), 3);
    assert_eq!(r.with_start(1, note("D")), Err(RecipeError::NotStart(1)));
    assert_eq!(r.with_start(6, note("D")), Err(RecipeError::NotStart(6)));
    assert!(r.as_stack().is_none());
    let single = Recipe::new([start("B")]).unwrap();
    assert_eq!(single.construction(), None);
    assert!(single.as_stack().is_none());
    let outside =
        Recipe::new([Voice::Start(Note::new(p("C"), 0)), from(0, S::new(-1, -1))]).unwrap();
    assert_eq!(outside.pitch_classes(), [0, 11]);
    assert!(matches!(outside.notes(), Err(StackError::Note(_))));
    let overflow = Recipe::new([start("D"), start("C"), from(1, S::new(0, 128))]).unwrap();
    assert!(matches!(
        overflow.notes(),
        Err(StackError::Accidental { index: 0, .. })
    ));
}

#[test]
fn same_bass_and_independent_dyads_keep_their_sources() {
    let pair: DyadPair = "C[5]|E[5]".parse().unwrap();
    let r = pair.recipe([3, 4]);
    assert_eq!(r.system(), Some(&HarmonicSystem::OpenToneHarmony));
    assert_eq!(
        r.notes().unwrap(),
        [
            Note::new(p("C"), 3),
            Note::new(p("G"), 3),
            note("E"),
            note("B")
        ]
    );
    assert_eq!(
        r.with_start(2, note("F")).unwrap().pitch_classes(),
        [0, 7, 5, 0]
    );
    assert!(r.as_stack().is_none());
    let figures = [vec![
        Figure {
            interval: 6,
            accidental: 0,
        },
        Figure {
            interval: 4,
            accidental: 0,
        },
    ]];
    let bass = [Note::new(p("G"), 3)];
    let recipes = figured_bass::recipes(&bass, &figures, p("C"), Mode::Ionian).unwrap();
    let fan = &recipes[0];
    assert_eq!(
        fan.voices(),
        [
            Voice::Start(bass[0].clone()),
            from(0, S::fourth(5)),
            from(0, S::new(5, 9))
        ]
    );
    assert_eq!(
        fan.notes().unwrap(),
        [bass[0].clone(), note("C"), note("E")]
    );
    assert_eq!(
        fan.with_start(0, Note::new(p("A"), 3))
            .unwrap()
            .pitches()
            .unwrap(),
        ["A", "D", "F#"].map(p)
    );
    assert!(fan.as_stack().is_none());
}

#[test]
fn every_named_recipe_is_readable_in_both_directions() {
    use Number::*;
    use Quality::*;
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
            for root in ["C", "F#", "Bb", "Cb"] {
                let chord = Chord::new(p(root), q, n);
                let recipe = chord.recipe(4);
                let (stack, octave) = recipe.as_stack().unwrap();
                assert_eq!(stack.recipe(octave), recipe);
                let mut pitches = recipe.pitches().unwrap();
                let ordered = pitches
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" ");
                assert_eq!(
                    Chord::from_string(&ordered).unwrap().recipe(4),
                    recipe,
                    "{ordered}"
                );
                for _ in 0..pitches.len() {
                    let matches = Chord::identify(&pitches);
                    assert!(
                        matches.iter().any(|ch| ch.recipe(4) == recipe
                            && ch.pitch_classes_in_chord_order()[0] == pitches[0].as_u8()),
                        "{ordered}"
                    );
                    pitches.rotate_left(1);
                }
            }
        }
    }
    let mut chord = Chord::default();
    chord.set_root(p("Eb"));
    chord.set_octave(3);
    chord.set_kind(Minor, Ninth);
    assert_eq!(chord.notes().unwrap(), chord.recipe(3).notes().unwrap());
    let sus = Chord::new(p("C"), Suspended4, Ninth);
    assert_eq!(sus.number(), Ninth);
    assert_eq!(sus.realised_number(), Triad);
    assert_eq!(mt_roman(&sus), "I");
}

fn mt_roman(chord: &Chord) -> String {
    music_comp_mt::analysis::roman_numeral(p("C"), Mode::Ionian, chord)
        .unwrap()
        .label
}

#[test]
fn scale_thirds_remain_the_generating_recipe() {
    use Mode::*;
    for mode in [
        Ionian, Dorian, Phrygian, Lydian, Mixolydian, Aeolian, Locrian,
    ] {
        for pc in 0..12 {
            let root = Pitch::from_u8(pc);
            for chords in [diatonic_triads(root, mode), diatonic_sevenths(root, mode)] {
                assert_eq!(chords.len(), 7);
                for dc in chords {
                    let recipe = dc.chord.recipe(4);
                    assert_eq!(recipe.construction(), Some(Construction::Tertian));
                    assert_eq!(recipe.as_stack().unwrap().0, dc.chord.stack());
                }
            }
        }
    }
}

#[test]
fn compact_labels_are_exact_or_rejected() {
    let c: OthSymbol = "C<5>".parse().unwrap();
    let symbol = c.jazz();
    assert_eq!(symbol, "D7sus4/C");
    let chord = Chord::from_regex(&symbol).unwrap();
    assert_eq!(chord.pitch_classes_in_chord_order(), [0, 2, 7, 9]);
    assert_eq!(chord, Chord::from_jazz(&symbol).unwrap());
    for bad in [
        "C7sus4/B",
        "C7sus4junk",
        "C6/9(no3)",
        "Cmaj7(#11,no3)",
        "Cadd9",
    ] {
        assert!(Chord::from_jazz(bad).is_err(), "{bad}");
        assert!(Chord::from_regex(bad).is_err(), "{bad}");
    }
    for set in enumerate_all() {
        let order = set.quintal_stack().unwrap();
        for stack in [order, order.dual(), set.quartal_stack().unwrap()] {
            let name = OthSymbol::from(stack);
            assert_eq!(name.voice_recipe(3).as_stack(), Some((name.recipe(), 3)));
            for bass in set.pcs() {
                let symbol = name.with_bass(bass).unwrap();
                for style in [
                    JazzStyle::Suspended,
                    JazzStyle::PreserveRoot,
                    JazzStyle::BassAsRoot,
                ] {
                    let label = symbol.jazz_with(style);
                    let result = Chord::from_jazz(&label);
                    assert_eq!(
                        Chord::from_regex(&label).ok(),
                        result.clone().ok(),
                        "{label}"
                    );
                    if let Ok(c) = result {
                        assert_eq!(PcChord::try_from(&c.recipe(4)).unwrap(), set, "{label}");
                        assert_eq!(c.pitch_classes_in_chord_order()[0], bass, "{label}");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_preserves_context_and_validates_voice_sources() {
    use music_comp_mt::chord::Stack;
    use serde_json::{from_value, json, to_value};
    let r = Stack::dyad(p("C"), S::fifth(7))
        .unwrap()
        .with_system(HarmonicSystem::OpenToneHarmony)
        .recipe(3);
    let mut value = to_value(&r).unwrap();
    assert_eq!(from_value::<Recipe>(value.clone()).unwrap(), r);
    value["voices"][1]["From"]["voice"] = json!(1);
    assert!(from_value::<Recipe>(value).is_err());
    let mut report = to_value(&diatonic_triads(p("C"), Mode::Ionian)[0]).unwrap();
    assert_eq!(report["chord"]["root"], report["root"]);
    assert!(report["chord"].get("stack").is_none());
    report["quality"] = json!("Minor");
    assert!(from_value::<music_comp_mt::harmony::DiatonicChord>(report).is_err());
}
