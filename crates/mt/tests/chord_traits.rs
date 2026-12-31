use music_comp_mt::{
    chord::{Chord, PitchContent, Recipe, ToRecipe},
    figured_bass::{self, Figure},
    harmony::{diatonic_triads, pivot_chords},
    note::{Note, Notes, Pitch},
    oth::{Dyad, DyadPair, OthReading, OthSymbol, PcDyad, VoicingSpace},
    quartal::QuartalVoicedChord,
    quintal::{ChordScale, OthStackError, PcChord, PcStack, VoicedChord},
    scale::Mode::Ionian,
};

fn pitch(s: &str) -> Pitch {
    s.parse().unwrap()
}

fn edit<T: ToRecipe + ?Sized>(source: &T, register: T::Register) -> Recipe {
    let recipe = source.to_recipe(register);
    assert!(source.same_content(&recipe));
    recipe.with_start(0, Note::new(pitch("D"), 4)).unwrap()
}

#[test]
fn inspect_and_replay_across_distinct_top_level_types() {
    let c = pitch("C");
    let mut chord = Chord::default();
    chord.set_octave(3);
    chord.set_inversion(1);
    let degree = &diatonic_triads(c, Ionian)[0];
    let pivots = pivot_chords(c, Ionian, pitch("G"), Ionian);
    let pivot = pivots.iter().find(|p| p.same_content(&chord)).unwrap();
    let stored: &Recipe = chord.as_ref();
    assert_eq!(stored.notes().unwrap()[0], Note::new(c, 3));
    assert_eq!(chord.notes().unwrap()[0], Note::new(pitch("E"), 3));
    assert!(std::ptr::eq(degree.as_ref(), degree.chord.as_ref()));
    assert!(std::ptr::eq(pivot.as_ref(), pivot.chord.as_ref()));
    assert_eq!(edit(stored, ()), edit(&chord, 4));
    let fifths: OthSymbol = "C<5>".parse().unwrap();
    let reading = OthReading::Stack(fifths);
    let pc = fifths.stack();
    let origin = VoicingSpace::new().origin_from_stack(pc, 3).unwrap();
    let objects: [&dyn ToRecipe<Register = u8>; 8] = [
        &chord,
        degree,
        pivot,
        &chord.stack(),
        &fifths,
        &pc,
        &reading,
        &origin,
    ];
    for (i, item) in objects.into_iter().enumerate() {
        let moved = edit(item, 4);
        assert_eq!(
            moved.pitches().unwrap()[1],
            if i < 4 { pitch("F#") } else { pitch("A") }
        );
        assert_eq!(Notes::notes(&moved).unwrap(), moved.notes().unwrap());
    }
    assert!(origin.state().same_content(&fifths));
    assert_eq!(OthSymbol::try_from(&fifths.to_recipe(4)).unwrap(), fifths);
    assert_eq!(PcStack::try_from(&fifths.to_recipe(4)).unwrap(), pc);
}

#[test]
fn independent_sources_survive_a_content_match() {
    let dyad: Dyad = "C[5]".parse().unwrap();
    assert!(PcDyad::from(dyad).same_content(&dyad));
    assert_eq!(Dyad::try_from(&dyad.to_recipe(4)).unwrap(), dyad);
    let pair: DyadPair = "C[5]|D[5]".parse().unwrap();
    let fifths: OthSymbol = "C<5>".parse().unwrap();
    let paired = pair.to_recipe([3, 4]);
    assert!(paired.same_content(&fifths));
    assert_eq!(paired.notes().unwrap()[2], Note::new(pitch("D"), 4));
    assert_eq!(
        PcChord::try_from(&paired).unwrap(),
        fifths.stack().to_pc_chord()
    );
    assert_eq!(PcStack::try_from(&paired), Err(OthStackError::NotChain));
    assert_eq!(OthSymbol::try_from(&paired), Err(OthStackError::NotChain));
    assert_eq!(OthReading::Dyads(pair).to_recipe(3), pair.to_recipe([3, 3]));
    assert_ne!(edit(&pair, [3, 4]), edit(&fifths, 4));
}

#[test]
fn observations_need_no_surrogate_generator() {
    let actual = VoicedChord::new([0, 4, 7, 12]).unwrap();
    let quartal = QuartalVoicedChord::from_voiced(actual);
    let figured = figured_bass::realize(
        &[Note::new(pitch("C"), 4)],
        &[Vec::<Figure>::new()],
        pitch("C"),
        Ionian,
    )
    .unwrap();
    let items: [&dyn PitchContent; 5] = [
        &actual,
        &quartal,
        &figured[0],
        &Chord::default(),
        &actual.pitch_class_set(),
    ];
    for item in items {
        assert!(item.same_content(&actual));
        assert_eq!(item.cardinality(), 3);
    }
    let scale = ChordScale::new([0, 2, 7, 9]).unwrap();
    assert!(scale.same_content(&"C<5>".parse::<OthSymbol>().unwrap()));
}
