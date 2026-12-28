mod oracle;

use music_comp_mt::{
    oth::{
        DyadSequence, DyadSpace, FixedIndexRegister, HarmonicConnection, HarmonicError,
        HarmonicRule, PcDyad, VoicingSpace,
    },
    quintal::{BaseSpace, PcChord, StackKind, VoicedChord},
    scale::RegisteredScale,
};
use oracle::{ROUTE, common_tone, is_edge, native_rank, normalized, play, representative};
use std::collections::BTreeSet;

fn main() {
    let base = BaseSpace::new();
    let voicings = VoicingSpace::new();
    assert_eq!(base.len(), 228);
    let actual: BTreeSet<_> = base.arcs().collect();
    let mut expected = BTreeSet::new();
    for (a, &source) in base.chords().iter().enumerate() {
        for (b, &target) in base.chords().iter().enumerate() {
            if is_edge(source, target) {
                expected.insert((a, b));
            }
        }
    }
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 1200);
    println!("catalogue=228 independently_derived_undirected_edges=600 directed_edges=1200");
    for rule in [HarmonicRule::CommonTone, HarmonicRule::FixedIndex] {
        exhaustive(&base, &voicings, rule);
    }
    composition(&base, &voicings);
    boundaries(&base, &voicings);
}

fn exhaustive(base: &BaseSpace, voicings: &VoicingSpace, rule: HarmonicRule) {
    let finite = HarmonicConnection::new(base, voicings, rule).unwrap();
    let registered = match rule {
        HarmonicRule::CommonTone => {
            assert!(matches!(
                finite.registered_with(FixedIndexRegister::NormalizedBass),
                Err(HarmonicError::UnexpectedRegisterPolicy)
            ));
            finite.registered().unwrap()
        }
        HarmonicRule::FixedIndex => {
            assert!(matches!(
                finite.registered(),
                Err(HarmonicError::RegisterPolicyRequired)
            ));
            finite
                .registered_with(FixedIndexRegister::NormalizedBass)
                .unwrap()
        }
    };
    let (mut cases, mut shifted, mut compositions, mut rank_dependent_edges) = (0, 0, 0, 0);
    for (from, to) in base.arcs() {
        let source = base.chords()[from];
        let target = base.chords()[to];
        let mut edge_offsets = BTreeSet::new();
        for family in [StackKind::Quintal, StackKind::Quartal] {
            for successor in 0..4 {
                let start = representative(source, family, successor);
                let state = voicings.project_registered(start, family).unwrap();
                assert_eq!(state.successor_rank(), successor as u8);
                assert_eq!(state.rank(), native_rank(family, successor));
                let next = match rule {
                    HarmonicRule::CommonTone => common_tone(start, source, target),
                    HarmonicRule::FixedIndex => representative(target, family, successor),
                };
                let next_state = voicings.project_registered(next, family).unwrap();
                let normalized_target = normalized(next);
                let offset = (next[0] - normalized_target[0]) / 12;
                edge_offsets.insert(offset);
                let trace = finite.trace(state, &[target]).unwrap();
                assert_eq!(trace.states(), [state, next_state]);
                assert_eq!(
                    registered
                        .trace(start, family, &[target], None)
                        .unwrap()
                        .pitches(),
                    [start, next]
                );
                assert_eq!(
                    finite.trace(next_state, &[source]).unwrap().states(),
                    [next_state, state]
                );
                // This reverses at the *destination* rank. It catches negating
                // the offset at the original source rank instead.
                let reverse_expected = start.map(|p| p - 12 * offset);
                let reverse = registered
                    .trace(normalized_target, family, &[source], None)
                    .unwrap();
                assert_eq!(reverse.pitches(), [normalized_target, reverse_expected]);
                if rule == HarmonicRule::FixedIndex {
                    assert_eq!(state.rank(), next_state.rank());
                    assert_eq!(offset, 0);
                }
                for octave in [-1200, -24, -12, 0, 12, 24, 1200] {
                    let input = start.map(|p| p + octave);
                    let output = next.map(|p| p + octave);
                    let result = registered.trace(input, family, &[target], None).unwrap();
                    assert_eq!(result.pitches(), [input, output]);
                    assert_eq!(
                        registered
                            .trace(output, family, &[source], None)
                            .unwrap()
                            .pitches(),
                        [output, input]
                    );
                    assert_eq!(
                        registered
                            .trace(input, family, &[], None)
                            .unwrap()
                            .pitches(),
                        [input]
                    );
                    shifted += 1;
                }
                for &after in base.neighbors(&target).unwrap() {
                    let last_chord = base.chords()[after];
                    let last = match rule {
                        HarmonicRule::CommonTone => common_tone(next, target, last_chord),
                        HarmonicRule::FixedIndex => representative(last_chord, family, successor),
                    };
                    let joined = finite
                        .join(source, &[target], target, &[last_chord])
                        .unwrap();
                    assert_eq!(joined, [target, last_chord]);
                    let pair = registered.trace(start, family, &joined, None).unwrap();
                    assert_eq!(pair.pitches(), [start, next, last]);
                    let second = registered.trace(next, family, &[last_chord], None).unwrap();
                    assert_eq!(*second.pitches().last().unwrap(), last);
                    let last_state = voicings.project_registered(last, family).unwrap();
                    assert_eq!(
                        finite.trace(state, &joined).unwrap().states(),
                        [state, next_state, last_state]
                    );
                    compositions += 1;
                }
                cases += 1;
            }
        }
        if edge_offsets.len() > 1 {
            rank_dependent_edges += 1;
        }
    }
    assert_eq!(cases, 9600);
    assert_eq!(shifted, 67200);
    if rule == HarmonicRule::CommonTone {
        assert!(rank_dependent_edges > 0);
    } else {
        assert_eq!(rank_dependent_edges, 0);
    }
    println!(
        "{rule:?}: directed_representative_cases={cases} shifted_roundtrips={shifted} two_step_compositions={compositions} rank_dependent_directed_edges={rank_dependent_edges}"
    );
}

fn composition(base: &BaseSpace, voicings: &VoicingSpace) {
    let dyads = DyadSpace::new();
    let first = PcDyad::new([0, 7]).unwrap();
    let second = PcDyad::new([4, 11]).unwrap();
    let connectors = dyads
        .connectors(&DyadSequence::new([first, second]), [0, 1])
        .unwrap();
    assert_eq!(connectors.len(), 7);
    let pure: Vec<_> = connectors
        .iter()
        .filter(|c| c.lineage.pure_count() == 2)
        .collect();
    assert_eq!(pure.len(), 1);
    let lineage = pure[0].lineage;
    let chord = dyads
        .chord(first, PcDyad::new(lineage.shared).unwrap())
        .unwrap();
    let stack = lineage.parents[0].stack();
    assert_eq!(stack.to_pc_chord(), chord);
    let origin = voicings.origin_from_stack(stack, 3).unwrap();
    let opening = origin.pitches();
    assert_eq!(opening, [48, 55, 62, 69]);
    let sounding = VoicedChord::new(opening.map(|p| u8::try_from(p).unwrap())).unwrap();
    let scalar = RegisteredScale::new(chord.pcs(), opening[0]).unwrap();
    let successor = scalar.shift_chord(&sounding, 1).unwrap();
    assert_eq!(successor.pitches(), [50, 57, 67, 72]);
    let successor_state = voicings.project(&successor, stack.kind()).unwrap();
    assert_eq!(
        voicings.relative(origin.state(), successor_state).unwrap(),
        1
    );
    let mut route: Vec<_> = ROUTE
        .into_iter()
        .map(|pcs| PcChord::new(pcs).unwrap())
        .collect();
    assert_eq!(route[0], chord);
    route[0] = chord; // Carry the actual connector-derived chord forward.
    let forward = route[1..=6].to_vec();
    let backward: Vec<_> = route[6..12].iter().rev().copied().collect();
    assert_eq!(forward.last(), backward.last());
    let connection = HarmonicConnection::new(base, voicings, HarmonicRule::CommonTone).unwrap();
    let registered = connection.registered().unwrap();
    let f = registered
        .trace(opening, stack.kind(), &forward, None)
        .unwrap();
    let b = registered
        .trace(opening, stack.kind(), &backward, None)
        .unwrap();
    let expected_f = play(opening, &route[..=6]);
    let mut reverse_route = vec![chord];
    reverse_route.extend_from_slice(&backward);
    assert_eq!(f.pitches(), expected_f);
    assert_eq!(b.pitches(), play(opening, &reverse_route));
    let f_end = *f.pitches().last().unwrap();
    let b_end = *b.pitches().last().unwrap();
    assert_eq!(f_end, [48, 56, 65, 71]);
    assert_eq!(b_end, [47, 53, 60, 68]);
    let compare = registered.compare(chord, &forward, &backward).unwrap();
    let swapped = registered.compare(chord, &backward, &forward).unwrap();
    let finite_compare = connection.compare(chord, &forward, &backward).unwrap();
    for shift in [-1200, -12, 0, 12, 1200] {
        let first_arrival = f_end.map(|p| p + shift);
        let second_arrival = b_end.map(|p| p + shift);
        assert_eq!(
            compare
                .apply(voicings, second_arrival, stack.kind())
                .unwrap(),
            first_arrival
        );
        assert_eq!(
            swapped
                .apply(voicings, first_arrival, stack.kind())
                .unwrap(),
            second_arrival
        );
        assert_eq!(
            compare
                .inverse()
                .unwrap()
                .apply(voicings, first_arrival, stack.kind())
                .unwrap(),
            second_arrival
        );
    }
    let f_state = voicings.project_registered(f_end, stack.kind()).unwrap();
    let b_state = voicings.project_registered(b_end, stack.kind()).unwrap();
    assert_eq!(finite_compare.apply(voicings, b_state).unwrap(), f_state);
    assert_eq!(
        finite_compare.inverse().apply(voicings, f_state).unwrap(),
        b_state
    );
    // Comparison must act on all destination states, not just the played one.
    for family in [StackKind::Quintal, StackKind::Quartal] {
        for rank in 0..4 {
            let input = representative(chord, family, rank).map(|p| p + 48);
            let f_arrival = *registered
                .trace(input, family, &forward, None)
                .unwrap()
                .pitches()
                .last()
                .unwrap();
            let b_arrival = *registered
                .trace(input, family, &backward, None)
                .unwrap()
                .pitches()
                .last()
                .unwrap();
            assert_eq!(
                compare.apply(voicings, b_arrival, family).unwrap(),
                f_arrival
            );
        }
    }
    let four_laps: Vec<_> = route[1..].iter().copied().cycle().take(48).collect();
    let actual = registered
        .trace(opening, stack.kind(), &four_laps, None)
        .unwrap();
    let mut expected_route = vec![chord];
    expected_route.extend_from_slice(&four_laps);
    assert_eq!(actual.pitches(), play(opening, &expected_route));
    assert_eq!(actual.pitches().len(), 49);
    assert_eq!(*actual.pitches().last().unwrap(), [60, 67, 74, 81]);
    assert_eq!(
        voicings
            .project_registered(*actual.pitches().last().unwrap(), stack.kind())
            .unwrap(),
        origin.state()
    );
    for lap in 0..=4 {
        assert_eq!(actual.pitches()[12 * lap][0], [48, 50, 55, 57, 60][lap]);
    }
    assert_eq!(
        registered
            .trace_midi(&sounding, stack.kind(), &four_laps)
            .unwrap(),
        actual
    );
    println!(
        "Arc01_connector_to_Arc02_successor_to_Arc03_origin_to_Arc04_routes=passed midpoint_F={f_end:?} midpoint_B={b_end:?} destination_second_to_first=passed four_laps=49_stops_plus12_per_player"
    );
}

fn boundaries(base: &BaseSpace, space: &VoicingSpace) {
    let finite = HarmonicConnection::new(base, space, HarmonicRule::CommonTone).unwrap();
    let registered = finite.registered().unwrap();
    let chord = PcChord::new([0, 2, 7, 9]).unwrap();
    let next = PcChord::new([0, 2, 7, 10]).unwrap();
    let start = [48, 55, 62, 69];
    let family = StackKind::Quintal;
    let state = space.project_registered(start, family).unwrap();
    let outside = PcChord::new([0, 1, 2, 3]).unwrap();
    let nonadjacent = base
        .chords()
        .iter()
        .copied()
        .find(|&c| c != chord && !is_edge(chord, c))
        .unwrap();
    assert!(finite.trace(state, &[outside]).is_err());
    assert!(finite.trace(state, &[nonadjacent]).is_err());
    assert!(finite.trace(state, &[chord]).is_err());
    assert!(finite.join(chord, &[next], chord, &[]).is_err());
    assert_eq!(finite.join(chord, &[], chord, &[]).unwrap(), []);
    assert!(finite.compare(chord, &[next], &[]).is_err());
    assert!(registered.compare(chord, &[next], &[]).is_err());
    assert!(
        registered
            .trace(start, StackKind::Quartal, &[], None)
            .is_err()
    );
    assert!(
        registered
            .trace([48, 48, 62, 69], family, &[], None)
            .is_err()
    );
    assert!(
        registered
            .trace([69, 62, 55, 48], family, &[], None)
            .is_err()
    );
    assert!(matches!(
        registered.trace(start, family, &[], Some(70..=40)),
        Err(HarmonicError::InvalidBounds)
    ));
    assert!(matches!(
        registered.trace(start, family, &[], Some(49..=100)),
        Err(HarmonicError::Bounds {
            stop: 0,
            voice: 0,
            pitch: 48
        })
    ));
    assert!(matches!(
        registered.trace(start, family, &[next, chord], Some(0..=69)),
        Err(HarmonicError::Bounds {
            stop: 1,
            voice: 3,
            pitch: 70
        })
    ));
    assert_eq!(
        registered
            .trace(start, family, &[], Some(48..=69))
            .unwrap()
            .pitches(),
        [start]
    );
    let identity = registered.compare(chord, &[], &[]).unwrap();
    assert_eq!(identity.apply(space, start, family).unwrap(), start);
    assert!(identity.apply(space, [48, 55, 62, 70], family).is_err());
    let finite_identity = finite.compare(chord, &[], &[]).unwrap();
    assert_eq!(finite_identity.apply(space, state).unwrap(), state);
    assert!(
        finite_identity
            .apply(
                space,
                space.project_registered([48, 55, 62, 70], family).unwrap()
            )
            .is_err()
    );
    let mut overflows = 0;
    let mut midi_overflows = 0;
    for (a, b) in base.arcs() {
        let source = base.chords()[a];
        let target = base.chords()[b];
        for family in [StackKind::Quintal, StackKind::Quartal] {
            for rank in 0..4 {
                let normalized = representative(source, family, rank);
                for upper in [false, true] {
                    let boundary = if upper { i64::MAX } else { i64::MIN };
                    let anchor = if upper { normalized[3] } else { normalized[0] };
                    let offset = if upper {
                        (i128::from(boundary) - i128::from(anchor)).div_euclid(12) * 12
                    } else {
                        let gap = i128::from(boundary) - i128::from(anchor);
                        -(-gap).div_euclid(12) * 12
                    };
                    let input = normalized.map(|p| i64::try_from(i128::from(p) + offset).unwrap());
                    let source_only = source
                        .pcs()
                        .into_iter()
                        .find(|p| !target.pcs().contains(p))
                        .unwrap();
                    let target_only = target
                        .pcs()
                        .into_iter()
                        .find(|p| !source.pcs().contains(p))
                        .unwrap();
                    let delta = if (target_only + 12 - source_only) % 12 == 1 {
                        1
                    } else {
                        -1
                    };
                    let voice = input
                        .iter()
                        .position(|p| p.rem_euclid(12) == i64::from(source_only))
                        .unwrap();
                    let result = registered.trace(input, family, &[target], None);
                    match input[voice].checked_add(delta) {
                        None => {
                            assert!(result.is_err());
                            overflows += 1;
                        }
                        Some(pitch) => {
                            let mut expected = input;
                            expected[voice] = pitch;
                            assert_eq!(result.unwrap().pitches(), [input, expected]);
                        }
                    }
                }
                let top = normalized[3];
                if top.rem_euclid(12) == 7 {
                    let shift = 127 - top;
                    let input = normalized.map(|p| u8::try_from(p + shift).unwrap());
                    let expected = common_tone(input.map(i64::from), source, target);
                    let voiced = VoicedChord::new(input).unwrap();
                    let midi_result = registered.trace_midi(&voiced, family, &[target]);
                    if expected.iter().any(|p| !(0..=127).contains(p)) {
                        assert!(matches!(
                            midi_result,
                            Err(HarmonicError::Bounds { stop: 1, .. })
                        ));
                        midi_overflows += 1;
                    } else {
                        assert_eq!(
                            midi_result.unwrap().pitches(),
                            [input.map(i64::from), expected]
                        );
                    }
                }
            }
        }
    }
    assert!(overflows > 0);
    assert!(midi_overflows > 0);
    let fixed = HarmonicConnection::new(base, space, HarmonicRule::FixedIndex).unwrap();
    let fixed_registered = fixed
        .registered_with(FixedIndexRegister::NormalizedBass)
        .unwrap();
    let mut fixed_overflows = 0;
    for (a, b) in base.arcs() {
        let source = base.chords()[a];
        let target = base.chords()[b];
        for family in [StackKind::Quintal, StackKind::Quartal] {
            for rank in 0..4 {
                let source_normalized = representative(source, family, rank);
                let target_normalized = representative(target, family, rank);
                for upper in [false, true] {
                    let boundary = if upper { i64::MAX } else { i64::MIN };
                    let anchor = if upper {
                        source_normalized[3]
                    } else {
                        source_normalized[0]
                    };
                    let gap = i128::from(boundary) - i128::from(anchor);
                    let offset = if upper {
                        gap.div_euclid(12) * 12
                    } else {
                        -(-gap).div_euclid(12) * 12
                    };
                    let input =
                        source_normalized.map(|p| i64::try_from(i128::from(p) + offset).unwrap());
                    let output = target_normalized.map(|p| i64::try_from(i128::from(p) + offset));
                    let actual = fixed_registered.trace(input, family, &[target], None);
                    if output.iter().any(Result::is_err) {
                        assert!(actual.is_err());
                        fixed_overflows += 1;
                    } else {
                        assert_eq!(
                            actual.unwrap().pitches(),
                            [input, output.map(Result::unwrap)]
                        );
                    }
                }
            }
        }
    }
    assert!(fixed_overflows > 0);
    println!(
        "invalid_routes_joins_families_endpoints_policies_bounds=passed signed_extreme_edge_checks_per_rule=19200 common_overflow_rejections={overflows} fixed_overflow_rejections={fixed_overflows} midi_overflow_rejections={midi_overflows} unchanged_input={start:?}"
    );
}
