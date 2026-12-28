//! Public checks of the finite and registered harmonic connections.

use music_comp_mt::{
    oth::{FixedIndexRegister, HarmonicConnection, HarmonicError, HarmonicRule, VoicingSpace},
    quintal::{BaseSpace, PcChord, StackKind, VoicedChord},
};

fn pcs(pitches: [i64; 4]) -> PcChord {
    PcChord::new(pitches.map(|p| p.rem_euclid(12) as u8)).unwrap()
}

#[test]
fn every_directed_edge_agrees_with_independent_voice_motion() {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    for rule in [HarmonicRule::CommonTone, HarmonicRule::FixedIndex] {
        let connection = HarmonicConnection::new(&base, &space, rule).unwrap();
        let registered = match rule {
            HarmonicRule::CommonTone => connection.registered().unwrap(),
            HarmonicRule::FixedIndex => {
                assert!(matches!(
                    connection.registered(),
                    Err(HarmonicError::RegisterPolicyRequired)
                ));
                connection
                    .registered_with(FixedIndexRegister::NormalizedBass)
                    .unwrap()
            }
        };
        let mut cases = 0;
        let mut unequal_offsets = false;
        for (a, b) in base.arcs() {
            let (source, target) = (base.chords()[a], base.chords()[b]);
            let mut carries = Vec::new();
            for family in [StackKind::Quintal, StackKind::Quartal] {
                for state in space.states(source, family).unwrap() {
                    cases += 1;
                    let initial = state.normalized();
                    let finite = connection.trace(state, &[target]).unwrap();
                    let final_state = finite.states()[1];
                    assert_eq!(final_state.chord(), target);
                    assert_eq!(final_state.family(), family);
                    let expected = match rule {
                        HarmonicRule::CommonTone => {
                            let mut expected = initial;
                            let removed = (0..4)
                                .find(|&i| {
                                    !target.pcs().contains(&(initial[i].rem_euclid(12) as u8))
                                })
                                .unwrap();
                            let added = target
                                .pcs()
                                .into_iter()
                                .find(|pc| !source.pcs().contains(pc))
                                .unwrap();
                            let distance = (i64::from(added) - initial[removed]).rem_euclid(12);
                            assert!(distance == 1 || distance == 11);
                            expected[removed] += if distance == 1 { 1 } else { -1 };
                            expected
                        }
                        HarmonicRule::FixedIndex => {
                            assert_eq!(state.rank(), final_state.rank());
                            final_state.normalized()
                        }
                    };
                    let trace = registered.trace(initial, family, &[target], None).unwrap();
                    assert_eq!(trace.pitches(), [initial, expected]);
                    assert_eq!(pcs(expected), target);
                    assert_eq!(
                        space.project_registered(expected, family).unwrap(),
                        final_state
                    );
                    let back = registered.trace(expected, family, &[source], None).unwrap();
                    assert_eq!(back.pitches(), [expected, initial]);
                    let shifted = initial.map(|p| p + 24);
                    let shifted_expected = expected.map(|p| p + 24);
                    assert_eq!(
                        registered
                            .trace(shifted, family, &[target], None)
                            .unwrap()
                            .pitches(),
                        [shifted, shifted_expected]
                    );
                    assert_eq!(
                        connection.trace(final_state, &[source]).unwrap().states()[1],
                        state
                    );
                    carries.push(expected[0].div_euclid(12));
                }
            }
            unequal_offsets |= carries.iter().any(|&n| n != carries[0]);
        }
        assert_eq!(cases, 9600);
        if rule == HarmonicRule::CommonTone {
            assert!(unequal_offsets, "some edges must have rank-dependent carry");
        }
    }
}

#[test]
fn routes_compare_at_the_destination_and_check_boundaries() {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone).unwrap();
    let registered = connection.registered().unwrap();
    assert!(matches!(
        connection.registered_with(FixedIndexRegister::NormalizedBass),
        Err(HarmonicError::UnexpectedRegisterPolicy)
    ));
    let lap = [
        [48, 55, 62, 69],
        [48, 55, 62, 70],
        [48, 56, 62, 70],
        [48, 56, 63, 70],
        [48, 56, 63, 71],
        [48, 56, 64, 71],
        [48, 56, 65, 71],
        [48, 56, 66, 71],
        [49, 56, 66, 71],
        [49, 56, 66, 72],
        [49, 57, 66, 72],
        [49, 57, 67, 72],
        [50, 57, 67, 72],
    ]
    .map(pcs);
    let f = &lap[1..=6];
    let b = lap[6..12].iter().rev().copied().collect::<Vec<_>>();
    let opening = [48, 55, 62, 69];
    let family = StackKind::Quintal;
    let state = space.project_registered(opening, family).unwrap();
    let fstate = *connection.trace(state, f).unwrap().states().last().unwrap();
    let bstate = *connection
        .trace(state, &b)
        .unwrap()
        .states()
        .last()
        .unwrap();
    let finite = connection.compare(lap[0], f, &b).unwrap();
    assert_eq!(finite.apply(&space, bstate).unwrap(), fstate);
    assert_eq!(finite.inverse().apply(&space, fstate).unwrap(), bstate);
    let compare = registered.compare(lap[0], f, &b).unwrap();
    let fp = *registered
        .trace(opening, family, f, None)
        .unwrap()
        .pitches()
        .last()
        .unwrap();
    let bp = *registered
        .trace(opening, family, &b, None)
        .unwrap()
        .pitches()
        .last()
        .unwrap();
    assert_eq!(fp, [48, 56, 65, 71]);
    assert_eq!(bp, [47, 53, 60, 68]);
    assert_eq!(compare.apply(&space, bp, family).unwrap(), fp);
    assert_eq!(
        compare
            .inverse()
            .unwrap()
            .apply(&space, fp, family)
            .unwrap(),
        bp
    );
    assert_eq!(
        compare.apply(&space, bp.map(|p| p + 12), family).unwrap(),
        fp.map(|p| p + 12)
    );
    assert!(compare.apply(&space, opening, family).is_err());
    assert!(connection.compare(lap[0], f, &[]).is_err());
    assert!(registered.compare(lap[0], f, &[]).is_err());
    assert!(connection.join(lap[0], f, lap[0], &b).is_err());
    assert!(connection.trace(state, &[lap[0]]).is_err());
    assert_eq!(
        connection.join(lap[0], f, lap[6], &lap[7..]).unwrap(),
        lap[1..]
    );
    assert_eq!(
        registered
            .trace(opening, family, &[], None)
            .unwrap()
            .pitches(),
        [opening]
    );
    assert!(matches!(
        registered.trace(opening, family, &[], Some(49..=127)),
        Err(HarmonicError::Bounds {
            stop: 0,
            voice: 0,
            ..
        })
    ));
    assert!(matches!(
        registered.trace(
            opening,
            family,
            &[],
            Some(std::ops::RangeInclusive::new(9, 1))
        ),
        Err(HarmonicError::InvalidBounds)
    ));
    assert!(registered
        .trace([48, 55, 62, 81], family, &[], None)
        .is_err());
    assert_eq!(
        registered
            .trace([48, 55, 62, 70], family, &[], None)
            .unwrap()
            .pitches(),
        [[48, 55, 62, 70]]
    );
    let high = VoicedChord::new([96, 103, 110, 117]).unwrap();
    let mut excursion = Vec::new();
    for _ in 0..4 {
        excursion.extend_from_slice(&lap[1..]);
    }
    for _ in 0..4 {
        excursion.extend(lap[..12].iter().rev().copied());
    }
    assert!(matches!(registered.trace_midi(&high, family, &excursion),
        Err(HarmonicError::Bounds { stop, .. }) if stop > 0));
    let unbounded = registered
        .trace(high.pitches().map(i64::from), family, &excursion, None)
        .unwrap();
    assert_eq!(
        unbounded.pitches().last().copied(),
        Some(high.pitches().map(i64::from))
    );
    let mut current = opening;
    for _ in 0..4 {
        current = *registered
            .trace(current, family, &lap[1..], None)
            .unwrap()
            .pitches()
            .last()
            .unwrap();
    }
    assert_eq!(current, [60, 67, 74, 81]);
}
