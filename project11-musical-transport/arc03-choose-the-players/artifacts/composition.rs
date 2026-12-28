//! Independent assembled Arc03 client. All musical calls import mt only.
//! The oracle walks physical semitones; it does not import provider arithmetic.
use music_comp_mt::{
    oth::{ChordAction, DyadSequence, DyadSpace, PcDyad, VoicingError, VoicingSpace},
    quartal::quartal_root,
    quintal::{PcChord, PcStack, StackKind, VoicedChord, enumerate_all, quintal_root},
    scale::RegisteredScale,
};
use std::collections::BTreeSet;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn walk(pcs: [u8; 4], mut pitch: i64, steps: i64) -> i64 {
    for _ in 0..steps.unsigned_abs() {
        loop {
            pitch += steps.signum();
            if pcs.contains(&(pitch.rem_euclid(12) as u8)) {
                break;
            }
        }
    }
    pitch
}

fn move_players(pcs: [u8; 4], voices: [i64; 4], steps: i64) -> [i64; 4] {
    voices.map(|pitch| walk(pcs, pitch, steps))
}

fn common_octave(a: [i64; 4], b: [i64; 4]) -> bool {
    let delta = b[0] - a[0];
    delta % 12 == 0 && (0..4).all(|i| b[i] - a[i] == delta)
}

fn normalize(mut voices: [i64; 4]) -> [i64; 4] {
    while voices[0] < 0 {
        voices = voices.map(|p| p + 12);
    }
    while voices[0] >= 12 {
        voices = voices.map(|p| p - 12);
    }
    voices
}

fn root_for(chord: PcChord, family: StackKind) -> [i64; 4] {
    let mut order = reference_stack(chord.pcs(), false);
    if family == StackKind::Quartal {
        order.reverse();
    }
    sound_order(order, 48 + i64::from(order[0]))
}

fn expected_state(chord: PcChord, family: StackKind, native: usize) -> [i64; 4] {
    let direction = if family == StackKind::Quintal { 1 } else { -1 };
    move_players(
        chord.pcs(),
        root_for(chord, family),
        direction * native as i64,
    )
}

fn predicted_member(catalogue: &[PcChord], voices: [i64; 4], family: StackKind) -> bool {
    let pcs = voices.map(|p| p.rem_euclid(12) as u8);
    let Ok(chord) = PcChord::new(pcs) else {
        return false;
    };
    catalogue.contains(&chord)
        && (0..4).any(|rank| common_octave(expected_state(chord, family, rank), voices))
}

// Construct physical ascending pitches from a preserved traversal by scanning
// upwards one semitone at a time for the next requested pitch class.
fn sound_order(order: [u8; 4], bottom: i64) -> [i64; 4] {
    assert_eq!(bottom.rem_euclid(12), i64::from(order[0]));
    let mut result = [bottom; 4];
    for i in 1..4 {
        result[i] = result[i - 1] + 1;
        while result[i].rem_euclid(12) != i64::from(order[i]) {
            result[i] += 1;
        }
    }
    result
}

// Independently enumerate the 24 player orders, choosing the first whose
// directed gaps meet the musical stack rule. No PcStack selection is used.
fn reference_stack(pcs: [u8; 4], quartal: bool) -> [u8; 4] {
    *reference_stacks(pcs, quartal)
        .first()
        .expect("catalogue has a legal stack")
}

fn reference_stacks(pcs: [u8; 4], quartal: bool) -> Vec<[u8; 4]> {
    let mut found = Vec::new();
    for &a in &pcs {
        for &b in &pcs {
            for &c in &pcs {
                for &d in &pcs {
                    let order = [a, b, c, d];
                    if order.into_iter().collect::<BTreeSet<_>>().len() != 4 {
                        continue;
                    }
                    let physical = sound_order(order, i64::from(a));
                    let allowed = if quartal { 4..=6 } else { 6..=8 };
                    if physical
                        .windows(2)
                        .all(|v| allowed.contains(&(v[1] - v[0])))
                    {
                        found.push(order);
                    }
                }
            }
        }
    }
    found
}

fn composition_input() -> Result<(PcChord, VoicedChord, VoicedChord)> {
    let dyads = DyadSpace::new();
    let first = PcDyad::new([0, 7])?;
    let second = PcDyad::new([4, 11])?;
    let connectors = dyads.connectors(&DyadSequence::new([first, second]), [0, 1])?;
    assert_eq!(connectors.len(), 7);
    let chosen: Vec<_> = connectors
        .iter()
        .filter(|c| c.lineage.pure_count() == 2)
        .collect();
    assert_eq!(chosen.len(), 1);
    let shared = PcDyad::new(chosen[0].lineage.shared)?;
    assert_eq!(shared.pcs(), [2, 9]);
    let chord = dyads
        .chord(first, shared)
        .ok_or("missing selected parent chord")?;
    let stack = chosen[0]
        .lineage
        .parents
        .iter()
        .map(|p| p.stack())
        .find(|stack| stack.to_pc_chord() == chord)
        .ok_or("missing actual parent stack")?;
    let inversion = ChordAction::invert(9);
    assert_eq!(
        ChordAction::stabilizer(chord),
        [ChordAction::transpose(0), inversion]
    );
    let transformed = inversion.apply_stack(stack);
    let mut reversed = stack.pitch_classes_in_stack_order();
    reversed.reverse();
    assert_eq!(transformed.pitch_classes_in_stack_order(), reversed);
    assert_eq!(transformed.to_pc_chord(), chord);
    let physical = sound_order(stack.pitch_classes_in_stack_order(), 48);
    let opening = VoicedChord::new(physical.map(|p| u8::try_from(p).unwrap()))?;
    let scalar = RegisteredScale::new(chord.pcs(), physical[0])?;
    let next = scalar.shift_chord(&opening, 1)?;
    assert_eq!(
        next.pitches().map(i64::from),
        move_players(chord.pcs(), physical, 1)
    );
    assert_eq!(opening.pitches(), [48, 55, 62, 69]);
    assert_eq!(next.pitches(), [50, 57, 67, 72]);
    Ok((chord, opening, next))
}

fn roots() -> Result<()> {
    let catalogue = enumerate_all();
    let space = VoicingSpace::new();
    assert_eq!(catalogue.len(), 228);
    let mut independent_root_differences = 0;
    let mut traversals = [0; 2];
    let mut populations = [[0; 3]; 2];
    for chord in catalogue {
        let q = reference_stack(chord.pcs(), false);
        let independent = reference_stack(chord.pcs(), true);
        let mut dual = q;
        dual.reverse();
        assert_eq!(
            chord
                .quintal_stack()
                .unwrap()
                .pitch_classes_in_stack_order(),
            q
        );
        assert_eq!(
            chord
                .quartal_stack()
                .unwrap()
                .pitch_classes_in_stack_order(),
            independent
        );
        assert_eq!(
            chord
                .quartal_stack_from_quintal()
                .unwrap()
                .pitch_classes_in_stack_order(),
            dual
        );
        independent_root_differences += usize::from(independent != dual);
        assert_eq!(
            quintal_root(&chord, 3)?.pitches().map(i64::from),
            sound_order(q, 48 + i64::from(q[0]))
        );
        assert_eq!(
            quartal_root(&chord, 3)?.pitches().map(i64::from),
            sound_order(dual, 48 + i64::from(dual[0]))
        );
        assert_eq!(
            PcStack::new(StackKind::Quintal, q)?.dual().to_pc_chord(),
            chord
        );
        for (index, family) in [StackKind::Quintal, StackKind::Quartal]
            .into_iter()
            .enumerate()
        {
            let orders = reference_stacks(chord.pcs(), family == StackKind::Quartal);
            populations[index][orders.len()] += 1;
            for order in orders {
                let stack = PcStack::new(family, order)?;
                let origin = space.origin_from_stack(stack, -2)?;
                let expected = sound_order(order, -12 + i64::from(order[0]));
                assert_eq!(origin.stack(), stack);
                assert_eq!(origin.pitches(), expected);
                assert_eq!(space.realize(origin.state(), expected[0])?, expected);
                traversals[index] += 1;
            }
        }
    }
    assert_eq!(independent_root_differences, 13);
    assert_eq!(traversals, [252, 252]);
    assert_eq!(populations, [[0, 204, 24], [0, 204, 24]]);
    assert!(common_octave([48, 55, 62, 69], [60, 67, 74, 81]));
    assert!(!common_octave([48, 55, 62, 69], [48, 55, 62, 81]));
    println!(
        "228 independently selected root/dual checks; 13 independent quartal differences PASS"
    );
    println!(
        "504 independent explicit stack origins: each family 252 traversals, 204 unique-root + 24 alternate-root chords PASS"
    );
    Ok(())
}

fn all_states_and_moves() -> Result<()> {
    let space = VoicingSpace::new();
    let catalogue = enumerate_all();
    assert_eq!(space.chords(), catalogue);
    assert_eq!(space.origins().len(), 456);
    let mut fibres = 0;
    let mut states_count = 0;
    let mut moves = 0;
    let mut common_shifts = 0;
    let mut player_octaves = 0;
    let mut altered_players = 0;
    let mut midi_placements = 0;
    let mut explicit_origins = 0;
    let mut changed_origin_ranks = 0;
    for chord in &catalogue {
        for family in [StackKind::Quintal, StackKind::Quartal] {
            let states = space.states(*chord, family)?;
            assert_eq!(
                states
                    .into_iter()
                    .collect::<std::collections::HashSet<_>>()
                    .len(),
                4
            );
            let selected_origin = space.origins()[fibres];
            assert_eq!(selected_origin, states[0]);
            fibres += 1;
            for (native, &state) in states.iter().enumerate() {
                let physical = expected_state(*chord, family, native);
                let successor = if family == StackKind::Quintal {
                    native
                } else {
                    (4 - native) % 4
                };
                assert_eq!(
                    (
                        state.chord(),
                        state.family(),
                        state.rank(),
                        state.successor_rank()
                    ),
                    (*chord, family, native as u8, successor as u8)
                );
                assert_eq!(state.normalized(), normalize(physical));
                assert_eq!(space.project_chord(state)?, *chord);
                assert_eq!(space.project_registered(physical, family)?, state);
                let midi = VoicedChord::new(physical.map(|p| u8::try_from(p).unwrap()))?;
                assert_eq!(space.project(&midi, family)?, state);
                assert_eq!(space.realize(state, physical[0])?, physical);
                assert_eq!(space.place(state, physical[0] as u8)?, midi);
                for shift in [-60, -12, 0, 12, 60] {
                    let shifted = physical.map(|p| p + shift);
                    assert_eq!(space.project_registered(shifted, family)?, state);
                    assert_eq!(space.realize(state, shifted[0])?, shifted);
                    common_shifts += 1;
                }
                let residue = i128::from(state.normalized()[0]);
                let low = i128::from(i64::MIN);
                let low_bass = low + (residue - low.rem_euclid(12)).rem_euclid(12);
                let span = i128::from(physical[3] - physical[0]);
                let high = i128::from(i64::MAX) - span;
                let high_bass = high - (high.rem_euclid(12) - residue).rem_euclid(12);
                for bass in [low_bass, high_bass] {
                    let expected = state
                        .normalized()
                        .map(|p| i64::try_from(i128::from(p) + bass - residue).unwrap());
                    assert_eq!(space.realize(state, i64::try_from(bass)?)?, expected);
                    assert_eq!(space.project_registered(expected, family)?, state);
                }
                for bass in 0_u8..=127 {
                    if i64::from(bass % 12) != state.normalized()[0] {
                        continue;
                    }
                    let physical_at_bass = physical.map(|p| p + i64::from(bass) - physical[0]);
                    let answer = space.place(state, bass);
                    if physical_at_bass.iter().all(|p| (0..=127).contains(p)) {
                        assert_eq!(answer?.pitches().map(i64::from), physical_at_bass);
                    } else {
                        assert!(matches!(answer, Err(VoicingError::Chord(_))));
                    }
                    midi_placements += 1;
                }
                assert!(matches!(
                    space.realize(state, physical[0] + 1),
                    Err(VoicingError::BassClass { .. })
                ));
                for player in 0..4 {
                    for offset in [-12, 12] {
                        let mut changed = physical;
                        changed[player] += offset;
                        for target_family in [StackKind::Quintal, StackKind::Quartal] {
                            assert_eq!(
                                space.project_registered(changed, target_family).is_ok(),
                                predicted_member(&catalogue, changed, target_family),
                                "one-player octave: {chord:?} {family:?} {native} {player} {offset} {target_family:?}"
                            );
                            player_octaves += 1;
                        }
                    }
                    for offset in [-1, 1] {
                        let mut changed = physical;
                        changed[player] += offset;
                        assert_eq!(
                            space.project_registered(changed, family).is_ok(),
                            predicted_member(&catalogue, changed, family),
                            "altered player: {chord:?} {family:?} {native} {player} {offset}"
                        );
                        altered_players += 1;
                    }
                }
                for (target_native, &target) in states.iter().enumerate() {
                    let target_successor = if family == StackKind::Quintal {
                        target_native
                    } else {
                        (4 - target_native) % 4
                    };
                    let signed = target_successor as i64 - successor as i64;
                    let relative = signed.rem_euclid(4) as u8;
                    assert_eq!(space.relative(state, target)?, relative);
                    for lift in [-8, -4, 0, 4, 8] {
                        assert_eq!(space.apply(state, signed + lift)?, target);
                    }
                    let recovered = space.recover(&midi, family, signed)?;
                    assert_eq!(
                        recovered.pitches().map(i64::from),
                        move_players(chord.pcs(), physical, signed)
                    );
                    assert_eq!(space.project(&recovered, family)?, target);
                    // Call this state zero and retain the target's exact bass:
                    // the finite relabelling and physical placement agree.
                    let desired = expected_state(*chord, family, target_native);
                    assert_eq!(
                        space.realize(space.apply(state, i64::from(relative))?, desired[0])?,
                        desired
                    );
                    moves += 1;
                }
                states_count += 1;
            }
            // Every legal traversal may explicitly become zero, including the
            // non-default quartal choices. Preserve its original ordered notes.
            let selected = if family == StackKind::Quintal {
                chord.quintal_stack().unwrap()
            } else {
                chord.quartal_stack().unwrap()
            };
            let supplied = space.origin_from_stack(selected, 2)?;
            let exact = sound_order(
                selected.pitch_classes_in_stack_order(),
                36 + i64::from(selected.pitch_classes_in_stack_order()[0]),
            );
            assert_eq!(supplied.stack(), selected);
            assert_eq!(supplied.pitches(), exact);
            assert_eq!(space.realize(supplied.state(), exact[0])?, exact);
            if family == StackKind::Quartal {
                let differs = selected != chord.quartal_stack_from_quintal().unwrap();
                assert_eq!(supplied.state().rank() != 0, differs);
                if differs {
                    changed_origin_ranks += 1;
                    if changed_origin_ranks == 1 {
                        println!(
                            "Nondefault explicit origin: {:?}, stack {:?}, native rank {}, notes {:?}",
                            chord.pcs(),
                            selected.pitch_classes_in_stack_order(),
                            supplied.state().rank(),
                            supplied.pitches()
                        );
                    }
                }
            }
            explicit_origins += 1;
        }
        let quintal = space.states(*chord, StackKind::Quintal)?[0];
        let quartal = space.states(*chord, StackKind::Quartal)?[0];
        assert!(matches!(
            space.relative(quintal, quartal),
            Err(VoicingError::DifferentFibre)
        ));
        assert!(matches!(
            space.project_registered(root_for(*chord, StackKind::Quintal), StackKind::Quartal),
            Err(VoicingError::OutsideFamily(_))
        ));
    }
    assert_eq!(
        (catalogue.len(), fibres, states_count, moves),
        (228, 456, 1824, 7296)
    );
    assert_eq!(changed_origin_ranks, 13);
    println!(
        "228 chords / {fibres} families / {states_count} states / {moves} relative moves PASS"
    );
    println!(
        "{common_shifts} signed common-octave checks; {player_octaves} individual-octave/family checks; {altered_players} altered-player checks PASS"
    );
    println!(
        "{midi_placements} MIDI placements/bounds and {explicit_origins} exact explicit origins ({changed_origin_ranks} nondefault ranks) PASS"
    );
    Ok(())
}

fn composition_and_errors() -> Result<()> {
    let space = VoicingSpace::new();
    let (chord, opening, next) = composition_input()?;
    let from = space.project(&opening, StackKind::Quintal)?;
    let to = space.project(&next, StackKind::Quintal)?;
    assert_eq!((from.rank(), to.rank()), (0, 1));
    assert_eq!(space.relative(from, to)?, 1);
    assert_eq!(space.apply(from, 1)?, to);
    assert_eq!(space.recover(&opening, StackKind::Quintal, 1)?, next);
    // Reorient with Arc02's actual answer as zero, then recover the actual
    // original player pitches using the signed inverse rather than a reset.
    assert_eq!(space.relative(to, from)?, 3);
    assert_eq!(space.apply(to, 3)?, from);
    assert_eq!(space.recover(&next, StackKind::Quintal, -1)?, opening);
    assert_eq!(
        space.realize(space.apply(to, 3)?, i64::from(opening.pitches()[0]))?,
        opening.pitches().map(i64::from)
    );
    let octave = space.recover(&opening, StackKind::Quintal, 4)?;
    assert_eq!(space.project(&octave, StackKind::Quintal)?, from);
    assert_eq!(octave.pitches(), [60, 67, 74, 81]);
    let foreign = enumerate_all().into_iter().find(|c| *c != chord).unwrap();
    assert!(matches!(
        space.relative(from, space.states(foreign, StackKind::Quintal)?[0]),
        Err(VoicingError::DifferentFibre)
    ));
    for tuple in [
        [48, 49, 50, 51],
        [48, 60, 62, 69],
        [55, 48, 62, 69],
        [48, 55, 62, 81],
    ] {
        assert!(space.project_registered(tuple, StackKind::Quintal).is_err());
    }
    let invalid = PcChord::new([0, 1, 2, 3])?;
    assert!(matches!(
        space.states(invalid, StackKind::Quintal),
        Err(VoicingError::OutsideCatalogue(_))
    ));
    assert!(
        space
            .recover(&VoicedChord::new([0, 7, 14, 21])?, StackKind::Quintal, -1)
            .is_err()
    );
    assert!(
        space
            .recover(&opening, StackKind::Quintal, i64::MAX)
            .is_err()
    );
    assert!(
        space
            .recover(&opening, StackKind::Quintal, i64::MIN)
            .is_err()
    );
    for steps in [i64::MIN, i64::MAX] {
        let target = space.apply(from, steps)?;
        assert_eq!(target.successor_rank(), steps.rem_euclid(4) as u8);
    }
    // Extreme registered coordinates must use checked arithmetic.
    assert!(
        space
            .realize(from, i64::MAX - i64::MAX.rem_euclid(12))
            .is_err()
    );
    assert!(
        space
            .project_registered([i64::MIN, 0, 7, i64::MAX], StackKind::Quintal)
            .is_err()
    );
    println!(
        "Actual Arc01 connector/action -> Arc02 motion -> Arc03 reorientation/register composition PASS"
    );
    println!(
        "Wrong chord/family, duplicate PCs, reordered players, out-of-family, bounds and signed overflow PASS"
    );
    Ok(())
}

fn main() -> Result<()> {
    roots()?;
    all_states_and_moves()?;
    composition_and_errors()?;
    println!("Fresh assembled Arc03 mt-only client PASS");
    Ok(())
}
