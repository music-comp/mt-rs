use music_comp_mt::{
    oth::{VoicingError, VoicingSpace},
    quintal::{PcChord, PcStack, StackKind, VoicedChord},
};

fn shift(mut pitches: [i64; 4], pcs: [u8; 4], steps: i64) -> [i64; 4] {
    for _ in 0..steps.unsigned_abs() {
        for p in &mut pitches {
            let delta = (1..=12)
                .find(|d| {
                    let next = if steps >= 0 { *p + d } else { *p - d };
                    pcs.contains(&(next.rem_euclid(12) as u8))
                })
                .unwrap();
            *p += if steps >= 0 { delta } else { -delta };
        }
    }
    pitches
}

fn normalize(mut pitches: [i64; 4]) -> [i64; 4] {
    let displacement = pitches[0].div_euclid(12) * 12;
    for p in &mut pitches {
        *p -= displacement;
    }
    pitches
}

#[test]
fn all_fibres_and_relative_moves() {
    let space = VoicingSpace::new();
    assert_eq!(space.chords().len(), 228);
    assert_eq!(space.origins().len(), 456);
    let mut moves = 0;
    for &chord in space.chords() {
        for family in [StackKind::Quintal, StackKind::Quartal] {
            let states = space.states(chord, family).unwrap();
            let root = space
                .realize(states[0], states[0].normalized()[0] + 48)
                .unwrap();
            for (rank, state) in states.iter().copied().enumerate() {
                assert_eq!(state.rank(), rank as u8);
                assert_eq!(space.project_chord(state).unwrap(), chord);
                let signed_rank = if family == StackKind::Quintal {
                    rank as i64
                } else {
                    -(rank as i64)
                };
                assert_eq!(
                    state.normalized(),
                    normalize(shift(root, chord.pcs(), signed_rank))
                );
                assert_eq!(
                    space
                        .project_registered(state.normalized(), family)
                        .unwrap(),
                    state
                );
                for octave in [-20, -1, 0, 1, 20] {
                    let shifted = state.normalized().map(|p| p + 12 * octave);
                    assert_eq!(space.project_registered(shifted, family).unwrap(), state);
                    assert_eq!(space.realize(state, shifted[0]).unwrap(), shifted);
                }
                for target in states {
                    let delta = space.relative(state, target).unwrap();
                    assert_eq!(space.apply(state, i64::from(delta)).unwrap(), target);
                    assert_eq!(space.apply(state, i64::from(delta) - 8).unwrap(), target);
                    let origin = space.realize(state, state.normalized()[0] + 48).unwrap();
                    let expected = shift(origin, chord.pcs(), i64::from(delta));
                    let midi = VoicedChord::new(origin.map(|p| p as u8)).unwrap();
                    assert_eq!(
                        space
                            .recover(&midi, family, i64::from(delta))
                            .unwrap()
                            .pitches(),
                        expected.map(|p| p as u8)
                    );
                    assert_eq!(space.project_registered(expected, family).unwrap(), target);
                    moves += 1;
                }
            }
        }
    }
    assert_eq!(moves, 7296);
}

#[test]
fn independent_and_alternate_stacks_preserve_their_identity() {
    let space = VoicingSpace::new();
    let mut differences = [0; 4];
    let mut count = 0;
    for &chord in space.chords() {
        let selected = chord.quartal_stack_from_quintal().unwrap();
        let independent = chord.quartal_stack().unwrap();
        let origin = space.origin_from_stack(independent, 4).unwrap();
        assert_eq!(origin.stack(), independent);
        assert_eq!(
            space
                .project_registered(origin.pitches(), StackKind::Quartal)
                .unwrap(),
            origin.state()
        );
        if selected != independent {
            differences[origin.state().successor_rank() as usize] += 1;
            count += 1;
        }
    }
    assert_eq!(count, 13);
    assert_eq!(differences, [0, 2, 9, 2]);
    // Test every legal traversal, including alternatives to the selected root.
    let mut traversals = [0; 2];
    for a in 0..12 {
        for b in 0..12 {
            for c in 0..12 {
                for d in 0..12 {
                    for (i, family) in [StackKind::Quintal, StackKind::Quartal]
                        .into_iter()
                        .enumerate()
                    {
                        if let Ok(stack) = PcStack::new(family, [a, b, c, d]) {
                            let origin = space.origin_from_stack(stack, -2).unwrap();
                            assert_eq!(origin.stack(), stack);
                            assert_eq!(origin.state().chord(), stack.to_pc_chord());
                            traversals[i] += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(traversals, [252, 252]);
}

#[test]
fn placement_checks_full_tuple_bounds_and_fibres() {
    let space = VoicingSpace::new();
    let chord = PcChord::new([0, 2, 7, 9]).unwrap();
    let q = space.states(chord, StackKind::Quintal).unwrap();
    let w = space.states(chord, StackKind::Quartal).unwrap();
    assert!(matches!(
        space.relative(q[0], w[0]),
        Err(VoicingError::DifferentFibre)
    ));
    assert!(matches!(
        space.realize(q[0], 1),
        Err(VoicingError::BassClass { .. })
    ));
    assert!(space
        .realize(
            q[0],
            i64::MAX - (i64::MAX - q[0].normalized()[0]).rem_euclid(12)
        )
        .is_err());
    assert!(space.place(q[0], 120).is_err());
    let root = space.place(q[0], 48).unwrap();
    assert_eq!(root.pitches(), [48, 55, 62, 69]);
    for slot in 0..4 {
        let mut changed = root.pitches().map(i64::from);
        changed[slot] += 12;
        assert!(space
            .project_registered(changed, StackKind::Quintal)
            .is_err());
    }
    assert!(space
        .project_registered([0, 0, 7, 9], StackKind::Quintal)
        .is_err());
    let outside = PcChord::new([0, 1, 2, 3]).unwrap();
    assert!(matches!(
        space.states(outside, StackKind::Quintal),
        Err(VoicingError::OutsideCatalogue(_))
    ));
    let octave = space.recover(&root, StackKind::Quintal, 4).unwrap();
    assert_eq!(octave.pitches(), [60, 67, 74, 81]);
    assert_eq!(space.project(&octave, StackKind::Quintal).unwrap(), q[0]);
    assert_eq!(
        space.recover(&octave, StackKind::Quintal, -4).unwrap(),
        root
    );
}
