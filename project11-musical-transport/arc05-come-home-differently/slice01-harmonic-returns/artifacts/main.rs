mod oracle;
use music_comp_mt::{
    oth::{
        DyadSequence, DyadSpace, FixedIndexRegister, HarmonicConnection, HarmonicError,
        HarmonicReturn, HarmonicRule, LocalLabels, PcDyad, ReturnMap, VoicingSpace,
    },
    quintal::{BaseSpace, PcChord, StackKind, VoicedChord},
    scale::RegisteredScale,
};
use oracle::*;
use std::collections::BTreeSet;

fn map_array(map: &ReturnMap, space: &VoicingSpace) -> [usize; 8] {
    std::array::from_fn(|i| {
        let family = if i < 4 {
            StackKind::Quintal
        } else {
            StackKind::Quartal
        };
        let input = representative(map.root(), family, i % 4);
        let output = map
            .apply(space.project_registered(input, family).unwrap())
            .unwrap();
        (i / 4) * 4 + rank_of(map.root(), family, output.normalized())
    })
}
fn frames(base: &BaseSpace) -> Vec<LocalLabels> {
    base.chords()
        .iter()
        .enumerate()
        .map(|(i, &chord)| {
            let q = [1, 2, 0, 3];
            let r = [0, 2, 3, 1];
            LocalLabels {
                chord,
                quintal: if i % 2 == 0 { q } else { r },
                quartal: if i % 3 == 0 { r } else { q },
            }
        })
        .collect()
}
fn labels_array(label: LocalLabels) -> [usize; 8] {
    std::array::from_fn(|i| {
        if i < 4 {
            usize::from(label.quintal[i])
        } else {
            4 + usize::from(label.quartal[i - 4])
        }
    })
}

// Test-call conveniences only: all validation and arithmetic still run through
// the public production constructors. They do not produce expected answers.
trait PlayViaConnection {
    fn play_with_connection(
        &self,
        connection: &HarmonicConnection<'_>,
        start: [i64; 4],
        family: StackKind,
        policy: Option<FixedIndexRegister>,
        bounds: Option<std::ops::RangeInclusive<i64>>,
    ) -> Result<[i64; 4], HarmonicError>;
}
impl PlayViaConnection for music_comp_mt::oth::ClosedHarmonicWalk {
    fn play_with_connection(
        &self,
        connection: &HarmonicConnection<'_>,
        start: [i64; 4],
        family: StackKind,
        policy: Option<FixedIndexRegister>,
        bounds: Option<std::ops::RangeInclusive<i64>>,
    ) -> Result<[i64; 4], HarmonicError> {
        let registered = match policy {
            None => connection.registered()?,
            Some(p) => connection.registered_with(p)?,
        };
        self.play(&registered, start, family, bounds)
    }
}
trait ReturnLocalWalk {
    fn local_walk(
        &self,
        root: PcChord,
        destinations: &[PcChord],
        labels: &[LocalLabels],
    ) -> Result<music_comp_mt::oth::LocalReturnMap, HarmonicError>;
}
impl ReturnLocalWalk for HarmonicReturn<'_, '_> {
    fn local_walk(
        &self,
        root: PcChord,
        destinations: &[PcChord],
        labels: &[LocalLabels],
    ) -> Result<music_comp_mt::oth::LocalReturnMap, HarmonicError> {
        self.reframe(labels)?.walk(root, destinations)
    }
}
trait TreeLocalWalk {
    fn local_walk(
        &self,
        destinations: &[PcChord],
    ) -> Result<music_comp_mt::oth::LocalReturnMap, HarmonicError>;
}
impl TreeLocalWalk for music_comp_mt::oth::ReturnTree<'_, '_> {
    fn local_walk(
        &self,
        destinations: &[PcChord],
    ) -> Result<music_comp_mt::oth::LocalReturnMap, HarmonicError> {
        self.framed()?.walk(self.root(), destinations)
    }
}

fn independent_edge_map(source: PcChord, target: PcChord, rule: HarmonicRule) -> [usize; 8] {
    std::array::from_fn(|i| {
        let family = if i < 4 {
            StackKind::Quintal
        } else {
            StackKind::Quartal
        };
        let rank = i % 4;
        let output = if rule == HarmonicRule::CommonTone {
            common_tone(representative(source, family, rank), source, target)
        } else {
            representative(target, family, rank)
        };
        (i / 4) * 4 + rank_of(target, family, output)
    })
}
fn framed_edges(
    base: &BaseSpace,
    returns: &HarmonicReturn<'_, '_>,
    labels: &[LocalLabels],
    rule: HarmonicRule,
) {
    let framed = returns.reframe(labels).unwrap();
    let mut count = 0;
    for (a, &source) in base.chords().iter().enumerate() {
        for (b, &target) in base.chords().iter().enumerate() {
            if !is_edge(source, target) {
                continue;
            }
            let expected = perm_compose(
                labels_array(labels[b]),
                perm_compose(
                    independent_edge_map(source, target, rule),
                    perm_inverse(labels_array(labels[a])),
                ),
            );
            for (f, family) in [StackKind::Quintal, StackKind::Quartal]
                .into_iter()
                .enumerate()
            {
                assert_eq!(
                    framed
                        .edge_images(source, target, family)
                        .unwrap()
                        .map(usize::from),
                    std::array::from_fn(|i| expected[f * 4 + i] - f * 4)
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 2400);
    println!("{rule:?} independently_conjugated_directed_family_edges={count}");
}

fn independently_check_tree_frames(
    base: &BaseSpace,
    returns: &HarmonicReturn<'_, '_>,
    tree: &music_comp_mt::oth::ReturnTree<'_, '_>,
    oracle_tree: &Tree,
    rule: HarmonicRule,
) {
    let mut labels = vec![];
    for vertex in 0..base.len() {
        let route: Vec<_> = oracle_tree
            .stem(vertex)
            .into_iter()
            .map(|i| base.chords()[i])
            .collect();
        let mut q = [[0u8; 4]; 2];
        for (f, family) in [StackKind::Quintal, StackKind::Quartal]
            .into_iter()
            .enumerate()
        {
            for rank in 0..4 {
                let input = representative(route[0], family, rank);
                let output = if rule == HarmonicRule::CommonTone {
                    *play(input, &route).last().unwrap()
                } else {
                    representative(base.chords()[vertex], family, rank)
                };
                let target = rank_of(base.chords()[vertex], family, output);
                q[f][target] = rank as u8;
            }
        }
        labels.push(LocalLabels {
            chord: base.chords()[vertex],
            quintal: q[0],
            quartal: q[1],
        });
    }
    let independent = returns.reframe(&labels).unwrap();
    let actual = tree.framed().unwrap();
    let mut checked = 0;
    for (a, b) in base.arcs() {
        let from = base.chords()[a];
        let to = base.chords()[b];
        let expected = perm_compose(
            labels_array(labels[b]),
            perm_compose(
                independent_edge_map(from, to, rule),
                perm_inverse(labels_array(labels[a])),
            ),
        );
        for (f, family) in [StackKind::Quintal, StackKind::Quartal]
            .into_iter()
            .enumerate()
        {
            let images = actual.edge_images(from, to, family).unwrap();
            assert_eq!(images, independent.edge_images(from, to, family).unwrap());
            assert_eq!(
                images.map(usize::from),
                std::array::from_fn(|i| expected[f * 4 + i] - f * 4)
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 2400);
    println!(
        "root={} rule={rule:?} independent_stem_frame_directed_family_edges={checked}",
        oracle_tree.root
    );
}

fn main() {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let graph = graph(base.chords());
    assert_eq!(graph.len(), 228);
    assert_eq!(graph.iter().map(Vec::len).sum::<usize>(), 1200);
    let expected_arcs: BTreeSet<_> = graph
        .iter()
        .enumerate()
        .flat_map(|(a, ns)| ns.iter().map(move |&b| (a, b)))
        .collect();
    assert_eq!(base.arcs().collect::<BTreeSet<_>>(), expected_arcs);
    let trees = [tree(&graph, 0), tree(&graph, 227)];
    assert_ne!(trees[0].edges, trees[1].edges);
    let labels = frames(&base);
    let mut populations = 0;
    let mut steps = 0;
    let mut local_maps = 0;
    let mut played = 0;
    for rule in [HarmonicRule::CommonTone, HarmonicRule::FixedIndex] {
        let finite = HarmonicConnection::new(&base, &space, rule).unwrap();
        let returns = HarmonicReturn::new(&finite);
        framed_edges(&base, &returns, &labels, rule);
        let registered = match rule {
            HarmonicRule::CommonTone => finite.registered().unwrap(),
            HarmonicRule::FixedIndex => finite
                .registered_with(FixedIndexRegister::NormalizedBass)
                .unwrap(),
        };
        let policy = if rule == HarmonicRule::FixedIndex {
            Some(FixedIndexRegister::NormalizedBass)
        } else {
            None
        };
        for t in &trees {
            let root = base.chords()[t.root];
            let tree = returns.tree(root, 4).unwrap();
            assert_eq!(tree.root(), root);
            assert_eq!(tree.cycle_count(), 373);
            independently_check_tree_frames(&base, &returns, &tree, t, rule);
            assert!(tree.tree_edges_are_identity().unwrap());
            let tree_frame = tree.framed().unwrap();
            for (a, b) in tree.edges() {
                for family in [StackKind::Quintal, StackKind::Quartal] {
                    assert_eq!(tree_frame.edge_images(a, b, family).unwrap(), [0, 1, 2, 3]);
                    assert_eq!(tree_frame.edge_images(b, a, family).unwrap(), [0, 1, 2, 3]);
                }
            }
            assert!(tree.walk(373).is_err());
            let actual_edges: BTreeSet<_> = tree
                .edges()
                .into_iter()
                .map(|(a, b)| {
                    let a = base.chords().iter().position(|&c| c == a).unwrap();
                    let b = base.chords().iter().position(|&c| c == b).unwrap();
                    (a.min(b), a.max(b))
                })
                .collect();
            assert_eq!(actual_edges, t.edges);
            let mut generators = BTreeSet::new();
            let mut nonzero = 0;
            let mut sums = BTreeSet::new();
            for j in 0..373 {
                let indices = t.walk(j);
                let route: Vec<_> = indices.iter().map(|&i| base.chords()[i]).collect();
                let destinations = &route[1..];
                let sum = signed_sum(&route);
                assert_eq!(sum % 12, 0);
                sums.insert(sum);
                if sum != 0 {
                    nonzero += 1;
                }
                let predicted = (sum / 12).rem_euclid(4) as usize;
                let walk = tree.walk(j).unwrap();
                assert_eq!(walk.root(), root);
                assert_eq!(walk.destinations(), destinations);
                let direct = returns.walk(root, destinations).unwrap();
                assert_eq!(walk.map(), direct.map());
                let mut permutation = [0; 8];
                for (f, family) in [StackKind::Quintal, StackKind::Quartal]
                    .into_iter()
                    .enumerate()
                {
                    for rank in 0..4 {
                        let input = representative(root, family, rank).map(|p| p + 48);
                        let expected = if rule == HarmonicRule::CommonTone {
                            play(input, &route)
                        } else {
                            route
                                .iter()
                                .map(|&c| representative(c, family, rank).map(|p| p + 48))
                                .collect()
                        };
                        assert_eq!(
                            registered
                                .trace(input, family, destinations, None)
                                .unwrap()
                                .pitches(),
                            expected
                        );
                        let output = *expected.last().unwrap();
                        let endrank = rank_of(root, family, output);
                        let delta = if rule == HarmonicRule::CommonTone {
                            predicted
                        } else {
                            0
                        };
                        assert_eq!(endrank, (rank + delta) % 4);
                        let state = space.project_registered(input, family).unwrap();
                        let end = space.project_registered(output, family).unwrap();
                        assert_eq!(state.rank(), native_rank(family, rank));
                        assert_eq!(walk.map().apply(state).unwrap(), end);
                        assert_eq!(walk.map().inverse().apply(end).unwrap(), state);
                        assert_eq!(
                            *finite
                                .trace(state, destinations)
                                .unwrap()
                                .states()
                                .last()
                                .unwrap(),
                            end
                        );
                        let images = walk.map().images(family);
                        assert_eq!(images[usize::from(state.rank())], end);
                        permutation[f * 4 + rank] = f * 4 + endrank;
                        assert_eq!(
                            output.iter().sum::<i64>() - input.iter().sum::<i64>(),
                            if rule == HarmonicRule::CommonTone {
                                sum
                            } else {
                                0
                            }
                        );
                        for shift in [-24, 0, 24] {
                            assert_eq!(
                                walk.play_with_connection(
                                    &finite,
                                    input.map(|p| p + shift),
                                    family,
                                    policy,
                                    None
                                )
                                .unwrap(),
                                output.map(|p| p + shift)
                            );
                            played += 1;
                        }
                        let mut reverse = route.clone();
                        reverse.reverse();
                        assert_eq!(
                            *registered
                                .trace(output, family, &reverse[1..], None)
                                .unwrap()
                                .pitches()
                                .last()
                                .unwrap(),
                            input
                        );
                        populations += 1;
                        steps += destinations.len();
                    }
                }
                assert_eq!(map_array(walk.map(), &space), permutation);
                generators.insert(permutation);
                let local = returns.local_walk(root, destinations, &labels).unwrap();
                let q = labels_array(labels[t.root]);
                let conjugated = perm_compose(q, perm_compose(permutation, perm_inverse(q)));
                let tree_local = tree.local_walk(destinations).unwrap();
                for (f, family) in [StackKind::Quintal, StackKind::Quartal]
                    .into_iter()
                    .enumerate()
                {
                    assert_eq!(
                        local.images(family).map(usize::from),
                        std::array::from_fn(|i| conjugated[f * 4 + i] - f * 4)
                    );
                    assert_eq!(
                        tree_local.images(family).map(usize::from),
                        std::array::from_fn(|i| permutation[f * 4 + i] - f * 4)
                    );
                    local_maps += 1;
                }
            }
            let group = closure(&generators);
            let expected: BTreeSet<_> = if rule == HarmonicRule::CommonTone {
                (0..4).map(rotation).collect()
            } else {
                BTreeSet::from([rotation(0)])
            };
            assert_eq!(group, expected);
            let public_group: BTreeSet<_> = tree
                .elements()
                .iter()
                .map(|m| map_array(m, &space))
                .collect();
            assert_eq!(public_group, expected);
            assert_eq!(tree.elements().len(), expected.len());
            for a in tree.elements() {
                for b in tree.elements() {
                    assert!(
                        public_group
                            .contains(&perm_compose(map_array(a, &space), map_array(b, &space)))
                    );
                }
                assert!(public_group.contains(&map_array(&a.inverse(), &space)));
            }
            println!(
                "root={} rule={rule:?} cycles=373 tree_edges=227 signed_sums={sums:?} nonzero_cycles={nonzero} group_order={} exact_public_group=passed",
                t.root,
                group.len()
            );
        }
    }
    assert_eq!(populations, 11936);
    assert_eq!(played, 35808);
    assert_eq!(local_maps, 2984);
    println!(
        "physical_return_cases={populations} forward_steps={steps} shifted_closed_walk_plays={played} family_local_maps={local_maps} two_distinct_trees=passed"
    );
    composition(&base, &space);
    boundaries(&base, &space);
}

fn composition(base: &BaseSpace, space: &VoicingSpace) {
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
    let origin = space.origin_from_stack(stack, 3).unwrap();
    let opening = origin.pitches();
    assert_eq!(opening, [48, 55, 62, 69]);
    let voiced = VoicedChord::new(opening.map(|p| u8::try_from(p).unwrap())).unwrap();
    let scale = RegisteredScale::new(chord.pcs(), opening[0]).unwrap();
    let successor = scale.shift_chord(&voiced, 1).unwrap();
    let successor_state = space.project(&successor, stack.kind()).unwrap();
    assert_eq!(space.relative(origin.state(), successor_state).unwrap(), 1);
    let mut route: Vec<_> = ROUTE
        .into_iter()
        .map(|pcs| PcChord::new(pcs).unwrap())
        .collect();
    assert_eq!(route[0], chord);
    route[0] = chord;
    let finite = HarmonicConnection::new(base, space, HarmonicRule::CommonTone).unwrap();
    let returns = HarmonicReturn::new(&finite);
    let lap = returns.walk(chord, &route[1..]).unwrap();
    assert_eq!(lap.map().apply(origin.state()).unwrap(), successor_state);
    assert_eq!(
        lap.play_with_connection(&finite, opening, stack.kind(), None, None)
            .unwrap(),
        successor.pitches().map(i64::from)
    );
    let group = returns.tree(chord, 4).unwrap();
    assert_eq!(group.elements().len(), 4);
    assert!(
        group
            .elements()
            .iter()
            .any(|m| m.apply(origin.state()).unwrap() == successor_state)
    );
    let four: Vec<_> = route[1..].iter().copied().cycle().take(48).collect();
    let four_walk = returns.walk(chord, &four).unwrap();
    assert_eq!(
        four_walk.map().apply(origin.state()).unwrap(),
        origin.state()
    );
    let expected_route: Vec<_> = std::iter::once(chord).chain(four.iter().copied()).collect();
    let actual = finite
        .registered()
        .unwrap()
        .trace(opening, stack.kind(), &four, None)
        .unwrap();
    assert_eq!(actual.pitches(), play(opening, &expected_route));
    assert_eq!(actual.pitches().len(), 49);
    assert_eq!(
        four_walk
            .play_with_connection(&finite, opening, stack.kind(), None, None)
            .unwrap(),
        [60, 67, 74, 81]
    );
    for lap in 0..=4 {
        assert_eq!(actual.pitches()[lap * 12][0], [48, 50, 55, 57, 60][lap]);
    }
    // Full signed register remains observable from every family and rank.
    for family in [StackKind::Quintal, StackKind::Quartal] {
        for rank in 0..4 {
            let input = representative(chord, family, rank).map(|p| p + 48);
            assert_eq!(
                four_walk
                    .play_with_connection(&finite, input, family, None, None)
                    .unwrap(),
                input.map(|p| p + 12)
            );
        }
    }
    let q = [1, 2, 0, 3, 5, 6, 4, 7];
    let h = rotation(1);
    let expected = perm_compose(q, perm_compose(h, perm_inverse(q)));
    let reversed = perm_compose(perm_inverse(q), perm_compose(h, q));
    assert_ne!(expected, reversed);
    assert_eq!(perm_compose(q, perm_compose(q, q)), rotation(0));
    let label = LocalLabels {
        chord,
        quintal: [1, 2, 0, 3],
        quartal: [1, 2, 0, 3],
    };
    let local = returns
        .local_walk(chord, lap.destinations(), &[label])
        .unwrap();
    for (f, family) in [StackKind::Quintal, StackKind::Quartal]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            local.images(family).map(usize::from),
            std::array::from_fn(|i| expected[f * 4 + i] - f * 4)
        );
        assert_ne!(
            local.images(family).map(usize::from),
            std::array::from_fn(|i| reversed[f * 4 + i] - f * 4)
        );
    }
    assert_eq!(
        lap.play_with_connection(&finite, opening, stack.kind(), None, None)
            .unwrap(),
        successor.pitches().map(i64::from)
    );
    println!(
        "real_Arc01_to_05_flow=passed scalar_target_equals_return=passed four_laps=49_stops bass_C_D_G_A_C plus12_all_eight_representatives order_three_noncommuting_conjugation=passed physical_pitches_preserved=passed"
    );
}

fn boundaries(base: &BaseSpace, space: &VoicingSpace) {
    let finite = HarmonicConnection::new(base, space, HarmonicRule::CommonTone).unwrap();
    let fixed = HarmonicConnection::new(base, space, HarmonicRule::FixedIndex).unwrap();
    let returns = HarmonicReturn::new(&finite);
    let chord = PcChord::new([0, 2, 7, 9]).unwrap();
    let next = PcChord::new([0, 2, 7, 10]).unwrap();
    let outside = PcChord::new([0, 1, 2, 3]).unwrap();
    let nonedge = base
        .chords()
        .iter()
        .copied()
        .find(|&c| c != chord && !is_edge(c, chord))
        .unwrap();
    let opening = [48, 55, 62, 69];
    let family = StackKind::Quintal;
    let state = space.project_registered(opening, family).unwrap();
    assert!(returns.walk(outside, &[]).is_err());
    assert!(returns.walk(chord, &[outside]).is_err());
    assert!(returns.walk(chord, &[next]).is_err());
    assert!(returns.walk(chord, &[nonedge, chord]).is_err());
    assert!(returns.walk(chord, &[chord]).is_err());
    assert!(returns.tree(outside, 4).is_err());
    assert!(returns.tree(chord, 0).is_err());
    assert!(returns.tree(chord, 3).is_err());
    let id = returns.walk(chord, &[]).unwrap();
    assert_eq!(id.map().apply(state).unwrap(), state);
    assert_eq!(id.map().inverse(), *id.map());
    assert_eq!(
        id.play_with_connection(&finite, opening, family, None, Some(48..=69))
            .unwrap(),
        opening
    );
    assert!(
        id.play_with_connection(
            &fixed,
            opening,
            family,
            Some(FixedIndexRegister::NormalizedBass),
            None
        )
        .is_err()
    );
    assert!(
        id.play_with_connection(&finite, opening, StackKind::Quartal, None, None)
            .is_err()
    );
    assert!(
        id.play_with_connection(&finite, [48, 48, 62, 69], family, None, None)
            .is_err()
    );
    assert!(
        id.play_with_connection(&finite, [69, 62, 55, 48], family, None, None)
            .is_err()
    );
    assert!(matches!(
        id.play_with_connection(&finite, opening, family, None, Some(70..=40)),
        Err(HarmonicError::InvalidBounds)
    ));
    assert!(matches!(
        id.play_with_connection(&finite, opening, family, None, Some(49..=100)),
        Err(HarmonicError::Bounds {
            stop: 0,
            voice: 0,
            pitch: 48
        })
    ));
    assert!(matches!(
        id.play_with_connection(
            &finite,
            opening,
            family,
            Some(FixedIndexRegister::NormalizedBass),
            None
        ),
        Err(HarmonicError::UnexpectedRegisterPolicy)
    ));
    let other_state = space.project_registered([48, 55, 62, 70], family).unwrap();
    assert!(id.map().apply(other_state).is_err());
    assert!(
        id.play_with_connection(&finite, [48, 55, 62, 70], family, None, None)
            .is_err()
    );
    let looped = returns.walk(chord, &[next, chord]).unwrap();
    assert!(matches!(
        looped.play_with_connection(&finite, opening, family, None, Some(0..=69)),
        Err(HarmonicError::Bounds {
            stop: 1,
            voice: 3,
            pitch: 70
        })
    ));
    assert_eq!(
        looped
            .play_with_connection(&finite, opening, family, None, None)
            .unwrap(),
        opening
    );
    let fixed_returns = HarmonicReturn::new(&fixed);
    let fixed_id = fixed_returns.walk(chord, &[]).unwrap();
    assert!(matches!(
        fixed_id.play_with_connection(&fixed, opening, family, None, None),
        Err(HarmonicError::RegisterPolicyRequired)
    ));
    assert_eq!(
        fixed_id
            .play_with_connection(
                &fixed,
                opening,
                family,
                Some(FixedIndexRegister::NormalizedBass),
                None
            )
            .unwrap(),
        opening
    );
    assert_eq!(fixed_returns.tree(chord, 1).unwrap().elements().len(), 1);
    let valid = LocalLabels {
        chord,
        quintal: [1, 2, 0, 3],
        quartal: [1, 2, 0, 3],
    };
    let duplicate = [valid, valid];
    let outside_label = LocalLabels {
        chord: outside,
        ..valid
    };
    let bad = LocalLabels {
        quintal: [0, 0, 2, 3],
        ..valid
    };
    let range = LocalLabels {
        quartal: [0, 1, 2, 255],
        ..valid
    };
    assert!(returns.local_walk(chord, &[], &duplicate).is_err());
    assert!(returns.local_walk(chord, &[], &[outside_label]).is_err());
    assert!(returns.local_walk(chord, &[], &[bad]).is_err());
    assert!(returns.local_walk(chord, &[], &[range]).is_err());
    assert!(returns.local_walk(chord, &[next], &[valid]).is_err());
    assert_eq!(
        returns
            .local_walk(chord, &[], &[valid])
            .unwrap()
            .images(family),
        [0, 1, 2, 3]
    );
    let route: Vec<_> = ROUTE
        .into_iter()
        .map(|p| PcChord::new(p).unwrap())
        .collect();
    let lap = returns.walk(chord, &route[1..]).unwrap();
    let normalized = representative(chord, family, 0);
    let offset = (i128::from(i64::MAX) - i128::from(normalized[3])).div_euclid(12) * 12;
    let high = normalized.map(|p| i64::try_from(i128::from(p) + offset).unwrap());
    let four: Vec<_> = route[1..].iter().copied().cycle().take(48).collect();
    assert!(
        returns
            .walk(chord, &four)
            .unwrap()
            .play_with_connection(&finite, high, family, None, None)
            .is_err()
    );
    assert!(
        lap.play_with_connection(
            &fixed,
            opening,
            family,
            Some(FixedIndexRegister::NormalizedBass),
            None
        )
        .is_err()
    );
    println!(
        "invalid_chords_edges_open_walks_mismatched_roots_rules_frames_policies_bounds_overflow=passed empty_identity=passed"
    );
}
