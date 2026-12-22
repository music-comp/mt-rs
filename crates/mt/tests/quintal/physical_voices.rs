use music_comp_mt::quintal::{
    inversion_cycle, t1, t1_reversal_equivalence, t_minus1, QuintalError, VoicedChord,
};

#[test]
fn three_required_advances_do_not_check_a_fourth() {
    let root = VoicedChord::new([96, 103, 110, 117]).unwrap();
    let cycle = inversion_cycle(&root).unwrap();
    assert_eq!(cycle[3].pitches(), [105, 110, 120, 127]);
    assert_eq!(
        t1(&cycle[3]),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 3,
            pitch: 129,
        })
    );
    assert!(t1_reversal_equivalence(&root).unwrap());
}

#[test]
fn projection_precedes_range_and_compound_gaps_are_physical() {
    let chord = VoicedChord::new([0, 12, 126, 127]).unwrap();
    assert_eq!(chord.pitch_classes_in_voice_order(), [0, 0, 6, 7]);
    assert_eq!(chord.interval_structure().intervals(), [12, 114, 1]);
    assert_eq!(chord.signed_intervals_descending(), [-1, -114, -12]);
    assert_eq!(t1(&chord), Err(QuintalError::DuplicatePitchClasses));
    assert_eq!(t_minus1(&chord), Err(QuintalError::DuplicatePitchClasses));
}

#[test]
fn direct_quartal_constructor_permits_repeated_pitch_classes() {
    let chord = music_comp_mt::quartal::from_stacked_fourths_voiced(60, &[6, 6, 6]).unwrap();
    assert_eq!(chord.pitches(), [60, 66, 72, 78]);
    assert_eq!(
        chord.as_voiced().to_pc_chord(),
        Err(QuintalError::DuplicatePitchClasses)
    );
}

#[test]
fn all_legal_sets_match_independent_cyclic_neighbour_oracle() {
    let space = music_comp_mt::quintal::BaseSpace::new();
    assert_eq!(space.chords().len(), 228);
    for chord in space.chords() {
        let root = VoicedChord::new(chord.pcs().map(|pc| 48 + pc)).unwrap();
        let cycle = inversion_cycle(&root).unwrap();
        let mut up = root;
        let mut down = root;
        for expected in cycle.iter().skip(1) {
            let oracle = |voiced: VoicedChord, forward: bool| {
                let pitches = voiced.pitches();
                let mut moved = pitches.map(|p| {
                    let pc = i16::from(p % 12);
                    let distance = (1..=12)
                        .find(|d| {
                            let target = if forward { pc + d } else { pc - d }.rem_euclid(12);
                            pitches.iter().any(|q| i16::from(q % 12) == target)
                        })
                        .unwrap();
                    i16::from(p) + if forward { distance } else { -distance }
                });
                moved.sort();
                moved.map(|p| u8::try_from(p).unwrap())
            };
            let expected_up = oracle(up, true);
            let expected_down = oracle(down, false);
            up = t1(&up).unwrap();
            down = t_minus1(&down).unwrap();
            assert_eq!(up.pitches(), expected_up);
            assert_eq!(down.pitches(), expected_down);
            assert_eq!(*expected, up);
        }
        assert!(t1_reversal_equivalence(&root).unwrap());
    }
}
