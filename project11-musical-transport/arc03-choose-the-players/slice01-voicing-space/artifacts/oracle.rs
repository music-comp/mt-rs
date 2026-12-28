use music_comp_mt::{
    oth::{DyadSequence, DyadSpace, PcDyad, VoicingError, VoicingSpace},
    quartal::{quartal_inversion_cycle, quartal_root},
    quintal::{
        PcChord, PcStack, StackKind, VoicedChord, enumerate_all, inversion_cycle, quintal_root,
    },
    scale::RegisteredScale,
};

// Independent oracle: walk actual semitones until meeting the next supplied
// member. No provider or production coordinate/rank calculation is imported.
fn adjacent(mut pitch: i64, pcs: [u8; 4], sign: i64) -> i64 {
    loop {
        pitch += sign;
        if pcs.contains(&(pitch.rem_euclid(12) as u8)) {
            return pitch;
        }
    }
}
fn steps(mut pitches: [i64; 4], pcs: [u8; 4], delta: i64) -> [i64; 4] {
    for _ in 0..delta.unsigned_abs() {
        pitches = pitches.map(|p| adjacent(p, pcs, delta.signum()));
    }
    pitches
}
fn normalized(pitches: [i64; 4]) -> [i64; 4] {
    let octave = pitches[0].div_euclid(12) * 12;
    pitches.map(|p| p - octave)
}
fn stack_pitches(stack: PcStack, octave: i64) -> [i64; 4] {
    let pcs = stack.pitch_classes_in_stack_order();
    let mut out = [0; 4];
    out[0] = 12 * (octave + 1) + i64::from(pcs[0]);
    for i in 1..4 {
        out[i] = out[i - 1] + i64::from((pcs[i] + 12 - pcs[i - 1]) % 12);
    }
    out
}
fn family_root(chord: PcChord, family: StackKind) -> [i64; 4] {
    match family {
        StackKind::Quintal => quintal_root(&chord, 3).unwrap().pitches().map(i64::from),
        StackKind::Quartal => quartal_root(&chord, 3).unwrap().pitches().map(i64::from),
    }
}

fn main() {
    let space = VoicingSpace::new();
    let chords = enumerate_all();
    assert_eq!(chords.len(), 228);
    assert_eq!(space.chords(), chords);
    let origins = space.origins();
    assert_eq!(origins.len(), 456);
    let (mut fibres, mut states_count, mut relative_count) = (0, 0, 0);
    let (mut common_octaves, mut single_octaves, mut root_differences, mut traversals) =
        (0, 0, 0, 0);
    let mut alternate_successor = [0; 4];
    for (chord_index, &chord) in chords.iter().enumerate() {
        for family in [StackKind::Quintal, StackKind::Quartal] {
            fibres += 1;
            let states = space.states(chord, family).unwrap();
            let root = family_root(chord, family);
            let sign = if family == StackKind::Quintal { 1 } else { -1 };
            let expected: [[i64; 4]; 4] = std::array::from_fn(|rank| {
                normalized(steps(root, chord.pcs(), rank as i64 * sign))
            });
            let other_family = if family == StackKind::Quintal {
                StackKind::Quartal
            } else {
                StackKind::Quintal
            };
            for (rank, &state) in states.iter().enumerate() {
                states_count += 1;
                assert_eq!(state.chord(), chord);
                assert_eq!(space.project_chord(state).unwrap(), chord);
                assert_eq!(state.family(), family);
                assert_eq!(state.rank(), rank as u8);
                let successor = if family == StackKind::Quintal {
                    rank
                } else {
                    (4 - rank) % 4
                };
                assert_eq!(state.successor_rank(), successor as u8);
                assert_eq!(state.normalized(), expected[rank]);
                let mut degree = 0;
                let mut sounding = expected[rank][0];
                let mut degree_pattern = [0; 4];
                for (slot, &pitch) in expected[rank].iter().enumerate() {
                    while sounding < pitch {
                        sounding = adjacent(sounding, chord.pcs(), 1);
                        degree += 1;
                    }
                    assert_eq!(sounding, pitch);
                    degree_pattern[slot] = degree;
                }
                let expected_pattern = if family == StackKind::Quintal {
                    [0, 2, 5, 7]
                } else {
                    [0, 2, 3, 5]
                };
                assert_eq!(degree_pattern, expected_pattern);
                assert_eq!(
                    space.project_registered(expected[rank], family).unwrap(),
                    state
                );
                assert!(
                    space
                        .project_registered(expected[rank], other_family)
                        .is_err()
                );
                let placed = space.place(state, (expected[rank][0] + 48) as u8).unwrap();
                assert_eq!(space.project(&placed, family).unwrap(), state);
                let registered = placed.pitches().map(i64::from);
                for octave in [-120, -24, -12, 0, 12, 24, 120] {
                    let shifted = registered.map(|p| p + octave);
                    assert_eq!(space.project_registered(shifted, family).unwrap(), state);
                    assert_eq!(space.realize(state, shifted[0]).unwrap(), shifted);
                    common_octaves += 1;
                }
                for player in 0..4 {
                    for octave in [-12, 12] {
                        let mut shifted = registered;
                        shifted[player] += octave;
                        let expected_member =
                            expected.iter().position(|&e| e == normalized(shifted));
                        let actual = space.project_registered(shifted, family);
                        match expected_member {
                            Some(index) => assert_eq!(actual.unwrap(), states[index]),
                            None => assert!(
                                actual.is_err(),
                                "single octave accepted {chord:?} {family:?} {rank} {player}"
                            ),
                        }
                        single_octaves += 1;
                    }
                }
                for (target_rank, &target) in states.iter().enumerate() {
                    let target_successor = if family == StackKind::Quintal {
                        target_rank
                    } else {
                        (4 - target_rank) % 4
                    };
                    let expected_delta = ((target_successor + 4 - successor) % 4) as u8;
                    let delta = space.relative(state, target).unwrap();
                    assert_eq!(delta, expected_delta);
                    assert_eq!(space.apply(state, i64::from(delta)).unwrap(), target);
                    // A different zero recovers exactly the same ordered sounds.
                    let sounds = space.realize(target, target.normalized()[0] + 72).unwrap();
                    assert_eq!(
                        space
                            .realize(space.apply(state, delta.into()).unwrap(), sounds[0])
                            .unwrap(),
                        sounds
                    );
                    relative_count += 1;
                }
                for delta in [-9, -4, -1, 0, 1, 4, 9, i64::MIN, i64::MAX] {
                    let successor_target =
                        (successor as i64 + delta.rem_euclid(4)).rem_euclid(4) as usize;
                    let native_target = if family == StackKind::Quintal {
                        successor_target
                    } else {
                        (4 - successor_target) % 4
                    };
                    assert_eq!(space.apply(state, delta).unwrap(), states[native_target]);
                }
                for delta in -5..=5 {
                    let recovered = space.recover(&placed, family, delta).unwrap();
                    assert_eq!(
                        recovered.pitches().map(i64::from),
                        steps(registered, chord.pcs(), delta)
                    );
                }
                assert!(matches!(
                    space.relative(state, space.states(chord, other_family).unwrap()[0]),
                    Err(VoicingError::DifferentFibre)
                ));
                let foreign = space
                    .states(chords[(chord_index + 1) % chords.len()], family)
                    .unwrap()[0];
                assert!(matches!(
                    space.relative(state, foreign),
                    Err(VoicingError::DifferentFibre)
                ));
                assert!(space.realize(state, state.normalized()[0] + 1).is_err());
            }
            // Preserve legacy native numbering and physical inversion semantics.
            let legacy: [[i64; 4]; 4] = if family == StackKind::Quintal {
                inversion_cycle(&quintal_root(&chord, 3).unwrap())
                    .unwrap()
                    .map(|v| v.pitches().map(i64::from))
            } else {
                quartal_inversion_cycle(&quartal_root(&chord, 3).unwrap())
                    .unwrap()
                    .map(|v| v.pitches().map(i64::from))
            };
            for rank in 0..4 {
                assert_eq!(normalized(legacy[rank]), expected[rank]);
            }
            let pcs = chord.pcs();
            for a in 0..4 {
                for b in 0..4 {
                    for c in 0..4 {
                        for d in 0..4 {
                            if [a, b, c, d]
                                .iter()
                                .copied()
                                .collect::<std::collections::BTreeSet<_>>()
                                .len()
                                != 4
                            {
                                continue;
                            }
                            if let Ok(stack) =
                                PcStack::new(family, [pcs[a], pcs[b], pcs[c], pcs[d]])
                            {
                                let physical = stack_pitches(stack, 3);
                                let origin = space.origin_from_stack(stack, 3).unwrap();
                                assert_eq!(origin.stack(), stack);
                                assert_eq!(origin.pitches(), physical);
                                assert_eq!(
                                    space.project_registered(physical, family).unwrap(),
                                    origin.state()
                                );
                                assert_eq!(
                                    space.realize(origin.state(), physical[0]).unwrap(),
                                    physical
                                );
                                traversals += 1;
                            }
                        }
                    }
                }
            }
        }
        let independent = chord.quartal_stack().unwrap();
        let dual = chord.quartal_stack_from_quintal().unwrap();
        assert_eq!(dual, chord.quintal_stack().unwrap().dual());
        let independent_origin = space.origin_from_stack(independent, 3).unwrap();
        assert_eq!(independent_origin.stack(), independent);
        if independent != dual {
            root_differences += 1;
            alternate_successor[independent_origin.state().successor_rank() as usize] += 1;
            assert_ne!(independent_origin.state().rank(), 0);
        }
    }
    assert_eq!((fibres, states_count, relative_count), (456, 1824, 7296));
    assert_eq!(root_differences, 13);
    assert_eq!(traversals, 504);
    assert_eq!(alternate_successor, [0, 2, 9, 2]);
    println!(
        "catalogue=228 fibres={fibres} states={states_count} within_family_moves={relative_count}"
    );
    println!(
        "common_octave_checks={common_octaves} single_player_octave_checks={single_octaves} independent_root_differences={root_differences} alternate_successor_histogram={alternate_successor:?} legal_traversals={traversals}"
    );
    println!("relative_degree_patterns_checked=1824 quintal=[0,2,5,7] quartal=[0,2,3,5]");
    invalid_and_boundaries(&space);
    composition(&space);
}

fn invalid_and_boundaries(space: &VoicingSpace) {
    let mut noncatalogue = 0;
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    let chord = PcChord::new([a, b, c, d]).unwrap();
                    if !chord.is_legal() {
                        for kind in [StackKind::Quintal, StackKind::Quartal] {
                            assert!(matches!(
                                space.states(chord, kind),
                                Err(VoicingError::OutsideCatalogue(_))
                            ));
                            assert!(
                                space
                                    .project_registered([a, b, c, d].map(i64::from), kind)
                                    .is_err()
                            );
                        }
                        noncatalogue += 1;
                    }
                }
            }
        }
    }
    assert_eq!(noncatalogue, 267);
    for tuple in [
        [0, 0, 7, 9],
        [0, 12, 7, 9],
        [9, 2, 7, 0],
        [0, 7, 14, 33],
        [i64::MIN, 0, 7, i64::MAX],
    ] {
        for family in [StackKind::Quintal, StackKind::Quartal] {
            assert!(
                space.project_registered(tuple, family).is_err(),
                "unexpected member {tuple:?} {family:?}"
            );
        }
    }
    let chord = PcChord::new([0, 2, 7, 9]).unwrap();
    let state = space.states(chord, StackKind::Quintal).unwrap()[0];
    // Altering the top class can produce another legal chord. Accept its true
    // projection, then reject a relative comparison with the original fibre.
    let altered = space
        .project_registered([48, 55, 62, 70], StackKind::Quintal)
        .unwrap();
    assert_eq!(altered.chord().pcs(), [0, 2, 7, 10]);
    assert!(matches!(
        space.relative(state, altered),
        Err(VoicingError::DifferentFibre)
    ));
    let near_min = i64::MIN + (state.normalized()[0] - i64::MIN.rem_euclid(12)).rem_euclid(12);
    let near_min_tuple = space.realize(state, near_min).unwrap();
    assert_eq!(
        space
            .project_registered(near_min_tuple, StackKind::Quintal)
            .unwrap(),
        state
    );
    let near_max = i64::MAX - (i64::MAX.rem_euclid(12) - state.normalized()[0]).rem_euclid(12);
    assert!(space.realize(state, near_max).is_err());
    assert!(space.place(state, 120).is_err());
    assert!(space.place(state, 128).is_err());
    let origin = space.place(state, 48).unwrap();
    assert!(
        space
            .recover(&origin, StackKind::Quintal, i64::MIN)
            .is_err()
    );
    assert!(
        space
            .recover(&origin, StackKind::Quintal, i64::MAX)
            .is_err()
    );
    println!(
        "noncatalogue_sets=267 signed_near_min_roundtrip=passed signed_max_overflow=passed malformed_and_midi_boundaries=passed"
    );
}

fn composition(voicings: &VoicingSpace) {
    let dyads = DyadSpace::new();
    let first = PcDyad::new([0, 7]).unwrap();
    let second = PcDyad::new([4, 11]).unwrap();
    let sequence = DyadSequence::new([first, second]);
    let connectors = dyads.connectors(&sequence, [0, 1]).unwrap();
    assert_eq!(connectors.len(), 7);
    let pure: Vec<_> = connectors
        .iter()
        .filter(|c| c.lineage.pure_count() == 2)
        .collect();
    assert_eq!(pure.len(), 1);
    let bridge = pure[0].lineage;
    let actual = dyads
        .chord(first, PcDyad::new(bridge.shared).unwrap())
        .unwrap();
    let supplied = bridge.parents[0].stack();
    assert_eq!(actual, supplied.to_pc_chord());
    let origin = voicings.origin_from_stack(supplied, 3).unwrap();
    let voices = VoicedChord::new(origin.pitches().map(|p| u8::try_from(p).unwrap())).unwrap();
    assert_eq!(voices.pitches(), [48, 55, 62, 69]);
    let scale = RegisteredScale::new(actual.pcs(), origin.pitches()[0]).unwrap();
    let next = scale.shift_chord(&voices, 1).unwrap();
    assert_eq!(next.pitches(), [50, 57, 67, 72]);
    let start_state = voicings.project(&voices, supplied.kind()).unwrap();
    let next_state = voicings.project(&next, supplied.kind()).unwrap();
    let delta = voicings.relative(next_state, start_state).unwrap();
    assert_eq!(delta, 3);
    assert_eq!(
        voicings
            .place(
                voicings.apply(next_state, delta.into()).unwrap(),
                voices.pitches()[0]
            )
            .unwrap(),
        voices
    );
    assert_eq!(
        voicings.recover(&next, supplied.kind(), -1).unwrap(),
        voices
    );
    println!(
        "Arc01_connector_to_Arc02_registered_motion_to_Arc03_changed_zero_exact_recovery=passed"
    );
}
