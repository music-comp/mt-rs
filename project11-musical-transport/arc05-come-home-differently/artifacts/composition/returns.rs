//! Public return API checks against independent graph and physical oracles.
use super::*;
use std::collections::{BTreeMap, VecDeque};

fn edge(a: PcChord, b: PcChord) -> ([u8; 4], [u8; 4]) {
    if a.pcs() < b.pcs() {
        (a.pcs(), b.pcs())
    } else {
        (b.pcs(), a.pcs())
    }
}

fn reverse(root: PcChord, route: &[PcChord]) -> Vec<PcChord> {
    std::iter::once(root)
        .chain(route.iter().copied())
        .rev()
        .skip(1)
        .collect()
}

pub fn assembled_return(
    space: &VoicingSpace,
    connection: &HarmonicConnection<'_>,
    chord: PcChord,
    route: &[PcChord],
    input: [i64; 4],
    scalar: [i64; 4],
) -> Result<()> {
    let analysis = HarmonicReturn::new(connection);
    let registered = connection.registered()?;
    let checked = analysis.walk(chord, route)?;
    let opening = space.project_registered(input, StackKind::Quintal)?;
    let target = space.project_registered(scalar, StackKind::Quintal)?;
    assert_eq!(checked.map().apply(opening)?, target);
    assert_eq!(
        checked.play(&registered, input, StackKind::Quintal, None)?,
        scalar
    );
    assert_eq!(checked.map().inverse().apply(target)?, opening);
    let twice: Vec<_> = route.iter().chain(route.iter()).copied().collect();
    let double = analysis.walk(chord, &twice)?;
    for family in [StackKind::Quintal, StackKind::Quartal] {
        for state in space.states(chord, family)? {
            assert_eq!(
                double.map().apply(state)?,
                checked.map().apply(checked.map().apply(state)?)?
            );
        }
    }
    let back = analysis.walk(chord, &reverse(chord, route))?;
    assert_eq!(
        back.play(&registered, scalar, StackKind::Quintal, None)?,
        input
    );
    let four: Vec<_> = (0..4).flat_map(|_| route.iter().copied()).collect();
    let fourth = analysis.walk(chord, &four)?;
    assert_eq!(fourth.map().apply(opening)?, opening);
    assert_eq!(
        fourth.play(&registered, input, StackKind::Quintal, None)?,
        input.map(|p| p + 12)
    );
    println!(
        "Arc01 connector -> Arc02 scalar target -> Arc03 recovered state -> actual Arc04 connection -> Arc05 checked return/group: physical scalar target, inverse, finite identity after four laps with +12 signed register PASS"
    );
    Ok(())
}

fn successor_images(
    map: &music_comp_mt::oth::ReturnMap,
    space: &VoicingSpace,
    chord: PcChord,
) -> Result<[[u8; 4]; 2]> {
    let mut result = [[0; 4]; 2];
    for (f, family) in [StackKind::Quintal, StackKind::Quartal]
        .into_iter()
        .enumerate()
    {
        for native in 0..4 {
            let state = space.project_registered(representative(chord, family, native), family)?;
            let target = map.apply(state)?;
            let source_successor = if f == 0 { native } else { (4 - native) % 4 };
            let target_successor = if f == 0 {
                target.rank()
            } else {
                (4 - target.rank()) % 4
            };
            result[f][usize::from(source_successor)] = target_successor;
        }
    }
    Ok(result)
}

pub fn exhaustive_returns(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let catalogue = enumerate_all();
    assert_eq!(catalogue.len(), 228);
    let mut all_edges = BTreeSet::new();
    for (i, &a) in catalogue.iter().enumerate() {
        for &b in &catalogue[i + 1..] {
            if step(a, b).is_some() {
                all_edges.insert(edge(a, b));
            }
        }
    }
    assert_eq!(all_edges.len(), 600);
    let roots = [PcChord::new([0, 2, 7, 9])?, catalogue[0]];
    assert_ne!(roots[0], roots[1]);
    let mut prior_tree = None;
    let mut tested = 0;
    let mut physical_stops = 0;
    let mut signed_values = BTreeSet::new();
    for rule in [HarmonicRule::CommonTone, HarmonicRule::FixedIndex] {
        let connection = HarmonicConnection::new(base, space, rule)?;
        let registered = if rule == HarmonicRule::CommonTone {
            connection.registered()?
        } else {
            connection.registered_with(FixedIndexRegister::NormalizedBass)?
        };
        let analysis = HarmonicReturn::new(&connection);
        for root in roots {
            let tree = analysis.tree(root, 8)?;
            assert_eq!(tree.root(), root);
            assert_eq!(tree.cycle_count(), 373);
            assert!(tree.tree_edges_are_identity()?);
            let framed = tree.framed()?;
            let forest = tree.edges();
            assert_eq!(forest.len(), 227);
            let tree_edges: BTreeSet<_> = forest.iter().map(|&(a, b)| edge(a, b)).collect();
            assert_eq!(tree_edges.len(), 227);
            assert!(tree_edges.is_subset(&all_edges));
            for &(a, b) in &forest {
                for family in [StackKind::Quintal, StackKind::Quartal] {
                    assert_eq!(framed.edge_images(a, b, family)?, [0, 1, 2, 3]);
                    assert_eq!(framed.edge_images(b, a, family)?, [0, 1, 2, 3]);
                }
            }
            if rule == HarmonicRule::CommonTone {
                if let Some(first) = &prior_tree {
                    assert_ne!(first, &tree_edges);
                } else {
                    prior_tree = Some(tree_edges.clone());
                }
            }
            // Independently recover root paths from the undirected public forest.
            let mut paths = BTreeMap::from([(root.pcs(), vec![root])]);
            let mut queue = VecDeque::from([root]);
            while let Some(a) = queue.pop_front() {
                for &(left, right) in &forest {
                    let b = if left == a {
                        right
                    } else if right == a {
                        left
                    } else {
                        continue;
                    };
                    if paths.contains_key(&b.pcs()) {
                        continue;
                    }
                    let mut path = paths[&a.pcs()].clone();
                    path.push(b);
                    paths.insert(b.pcs(), path);
                    queue.push_back(b);
                }
            }
            assert_eq!(paths.len(), 228);
            let non_tree: BTreeSet<_> = all_edges.difference(&tree_edges).copied().collect();
            assert_eq!(non_tree.len(), 373);
            let mut seen = BTreeSet::new();
            let mut actual_group = BTreeSet::new();
            for map in tree.elements() {
                actual_group.insert(successor_images(map, space, root)?);
            }
            let expected_group: BTreeSet<_> = (0..if rule == HarmonicRule::CommonTone {
                4
            } else {
                1
            })
                .map(|k| {
                    [
                        std::array::from_fn(|r| ((r + k) % 4) as u8),
                        std::array::from_fn(|r| ((r + k) % 4) as u8),
                    ]
                })
                .collect();
            assert_eq!(actual_group, expected_group);
            let identity = analysis.walk(root, &[])?;
            for family in [StackKind::Quintal, StackKind::Quartal] {
                for native in 0..4 {
                    let p = representative(root, family, native).map(|x| x + 48);
                    let state = space.project_registered(p, family)?;
                    assert_eq!(identity.map().apply(state)?, state);
                    assert_eq!(identity.play(&registered, p, family, None)?, p);
                }
            }
            for cycle in 0..373 {
                let closed = tree.walk(cycle)?;
                let route = closed.destinations();
                assert_eq!(route.last(), Some(&root));
                let full: Vec<_> = std::iter::once(root).chain(route.iter().copied()).collect();
                let extra: Vec<_> = full
                    .windows(2)
                    .map(|w| edge(w[0], w[1]))
                    .filter(|e| !tree_edges.contains(e))
                    .collect();
                assert_eq!(extra.len(), 1);
                let &(a, b) = extra.first().unwrap();
                assert!(non_tree.contains(&(a, b)));
                assert!(seen.insert((a, b)));
                let mut reconstructed = paths[&a].clone();
                reconstructed.push(PcChord::new(b)?);
                reconstructed.extend(paths[&b].iter().rev().skip(1).copied());
                let expected_route = &reconstructed[1..];
                assert!(route == expected_route || route == reverse(root, expected_route));
                let sum: i64 = full.windows(2).map(|w| step(w[0], w[1]).unwrap().2).sum();
                assert_eq!(sum.rem_euclid(12), 0);
                signed_values.insert(sum);
                let shift = if rule == HarmonicRule::CommonTone {
                    (sum / 12).rem_euclid(4)
                } else {
                    0
                };
                let images = successor_images(closed.map(), space, root)?;
                assert_eq!(
                    images,
                    [std::array::from_fn(|r| ((r as i64 + shift) % 4) as u8); 2]
                );
                let backwards = analysis.walk(root, &reverse(root, route))?;
                for family in [StackKind::Quintal, StackKind::Quartal] {
                    for native in 0..4 {
                        let p = representative(root, family, native).map(|x| x + 48);
                        let mut expected = p;
                        let mut current = root;
                        for &target in route {
                            expected = oracle_route(current, &[target], expected, family, rule);
                            current = target;
                            physical_stops += 1;
                        }
                        let state = space.project_registered(p, family)?;
                        let target = space.project_registered(expected, family)?;
                        assert_eq!(closed.map().apply(state)?, target);
                        assert_eq!(closed.map().inverse().apply(target)?, state);
                        assert_eq!(backwards.map().apply(target)?, state);
                        assert_eq!(closed.play(&registered, p, family, None)?, expected);
                        assert_eq!(backwards.play(&registered, expected, family, None)?, p);
                        tested += 1;
                    }
                }
                let tree_local = framed.walk(root, route)?;
                // Root tree frame is identity; tree coordinates preserve a based return.
                for (f, family) in [StackKind::Quintal, StackKind::Quartal]
                    .into_iter()
                    .enumerate()
                {
                    assert_eq!(tree_local.images(family), images[f]);
                }
            }
            assert_eq!(seen, non_tree);
            assert!(tree.walk(373).is_err());
            assert!(analysis.tree(root, 0).is_err());
            println!(
                "root {:?}, {rule:?}: independent 228-vertex/600-edge graph, 227-edge tree, all 373 reconstructed loops, 8 states, signed predictions, reverse, physical playback, exact group and tree frames PASS",
                root.pcs()
            );
        }
    }
    assert_eq!(tested, 11936);
    println!(
        "Arc05 exhaustive: {tested} state/loop/rule/root cases, {physical_stops} independent forward physical stops, signed sums {signed_values:?}; genuinely different tree edge sets PASS"
    );
    coordinates_and_boundaries(space, base)?;
    Ok(())
}

fn coordinates_and_boundaries(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let root = PcChord::new([0, 2, 7, 9])?;
    // Closed reference itinerary supplied locally and read only by the independent oracle.
    let text = include_str!("four_returns_walk.txt");
    let route: Vec<_> = text
        .lines()
        .filter_map(|line| {
            let (_, tail) = line.split_once('[')?;
            let (notes, _) = tail.split_once(']')?;
            let p: Vec<u8> = notes
                .split(',')
                .map(|s| (s.trim().parse::<i64>().unwrap().rem_euclid(12)) as u8)
                .collect();
            Some(PcChord::new(p.try_into().ok()?).unwrap())
        })
        .take(13)
        .skip(1)
        .collect();
    let c = HarmonicConnection::new(base, space, HarmonicRule::CommonTone)?;
    let f = HarmonicConnection::new(base, space, HarmonicRule::FixedIndex)?;
    let registered = c.registered()?;
    let fixed = f.registered_with(FixedIndexRegister::NormalizedBass)?;
    let a = HarmonicReturn::new(&c);
    let checked = a.walk(root, &route)?;
    let q = [1, 2, 0, 3];
    let qi = [2, 0, 1, 3];
    let labels = [LocalLabels {
        chord: root,
        quintal: q,
        quartal: q,
    }];
    let frame = a.reframe(&labels)?;
    let local = frame.walk(root, &route)?;
    let p = successor_images(checked.map(), space, root)?;
    for (index, family) in [StackKind::Quintal, StackKind::Quartal]
        .into_iter()
        .enumerate()
    {
        let correct: [u8; 4] =
            std::array::from_fn(|r| q[usize::from(p[index][usize::from(qi[r])])]);
        let wrong: [u8; 4] = std::array::from_fn(|r| qi[usize::from(p[index][usize::from(q[r])])]);
        assert_ne!(correct, wrong);
        assert_eq!(local.images(family), correct);
    }
    let middle = route[4];
    let extras = a
        .reframe(&[
            LocalLabels {
                chord: root,
                quintal: q,
                quartal: q,
            },
            LocalLabels {
                chord: middle,
                quintal: [3, 0, 2, 1],
                quartal: [0, 3, 1, 2],
            },
        ])?
        .walk(root, &route)?;
    assert_eq!(extras, local);
    // Check the whole directed edge formula in arbitrary labels, separately
    // from based-loop conjugation and without production edge maps as oracle.
    let other = [3, 0, 2, 1];
    let other_q = [0, 3, 1, 2];
    let frame2 = a.reframe(&[
        labels[0],
        LocalLabels {
            chord: middle,
            quintal: other,
            quartal: other_q,
        },
    ])?;
    let label_at = |chord: PcChord, family: StackKind| {
        if chord == root {
            q
        } else if chord == middle {
            if family == StackKind::Quintal {
                other
            } else {
                other_q
            }
        } else {
            [0, 1, 2, 3]
        }
    };
    let mut frame_edges = 0;
    for &from in base.chords() {
        for &to in base.chords() {
            if step(from, to).is_none() {
                continue;
            }
            for family in [StackKind::Quintal, StackKind::Quartal] {
                let left = label_at(from, family);
                let right = label_at(to, family);
                let mut expected = [0; 4];
                for successor in 0..4u8 {
                    let native = if family == StackKind::Quintal {
                        successor
                    } else {
                        (4 - successor) % 4
                    };
                    let pitches = representative(from, family, native);
                    let target = space.project_registered(physical(from, to, pitches), family)?;
                    let target_successor = if family == StackKind::Quintal {
                        target.rank()
                    } else {
                        (4 - target.rank()) % 4
                    };
                    expected[usize::from(left[usize::from(successor)])] =
                        right[usize::from(target_successor)];
                }
                assert_eq!(frame2.edge_images(from, to, family)?, expected);
                frame_edges += 1;
            }
        }
    }
    assert_eq!(frame_edges, 2400);
    let opening = [48, 55, 62, 69];
    let arrival = checked.play(&registered, opening, StackKind::Quintal, None)?;
    assert_eq!(arrival, [50, 57, 67, 72]);
    assert_eq!(
        checked.play(&registered, opening, StackKind::Quintal, None)?,
        arrival
    );
    assert!(
        checked
            .play(&fixed, opening, StackKind::Quintal, None)
            .is_err()
    );
    assert!(
        c.registered_with(FixedIndexRegister::NormalizedBass)
            .is_err()
    );
    assert!(f.registered().is_err());
    assert!(
        checked
            .play(&registered, opening, StackKind::Quartal, None)
            .is_err()
    );
    assert!(
        checked
            .play(&registered, [48, 55, 62, 81], StackKind::Quintal, None)
            .is_err()
    );
    assert!(
        checked
            .play(&registered, opening, StackKind::Quintal, Some(49..=100))
            .is_err()
    );
    let invalid_bounds = std::ops::RangeInclusive::new(90, 0);
    assert!(
        checked
            .play(
                &registered,
                opening,
                StackKind::Quintal,
                Some(invalid_bounds)
            )
            .is_err()
    );
    let out_and_back: Vec<_> = route.iter().copied().chain(reverse(root, &route)).collect();
    let closed_retrace = a.walk(root, &out_and_back)?;
    assert_eq!(
        closed_retrace.play(&registered, opening, StackKind::Quintal, None)?,
        opening
    );
    assert!(
        matches!(closed_retrace.play(&registered,opening,StackKind::Quintal,Some(48..=69)),Err(HarmonicError::Bounds{stop,..}) if stop>0)
    );
    assert!(a.walk(root, &route[..11]).is_err());
    assert!(a.walk(root, &[root]).is_err());
    let outside = PcChord::new([0, 1, 2, 3])?;
    assert!(a.walk(outside, &[]).is_err());
    assert!(a.walk(root, &[outside, root]).is_err());
    let wrong = space.project_registered(
        representative(route[0], StackKind::Quintal, 0),
        StackKind::Quintal,
    )?;
    assert!(checked.map().apply(wrong).is_err());
    assert!(
        checked
            .play(
                &registered,
                representative(route[0], StackKind::Quintal, 0),
                StackKind::Quintal,
                None
            )
            .is_err()
    );
    for bad in [[0, 0, 2, 3], [0, 1, 2, 4], [255, 1, 2, 3]] {
        assert!(
            a.reframe(&[LocalLabels {
                chord: root,
                quintal: bad,
                quartal: q
            }])
            .is_err()
        );
    }
    let label = LocalLabels {
        chord: root,
        quintal: q,
        quartal: q,
    };
    assert!(a.reframe(&[label, label]).is_err());
    assert!(
        a.reframe(&[LocalLabels {
            chord: outside,
            quintal: q,
            quartal: q
        }])
        .is_err()
    );
    assert!(a.reframe(&[])?.walk(root, &route[..11]).is_err());
    println!(
        "Arc05 coordinate/boundary: 2400 directed/family reframed edge equations, order-three noncommuting old-to-new conjugation differs from inverse convention in both families; interior labels cancel, registered players unchanged; rule/root/family/policy/labels/open/nonedge/unknown/opening/intermediate/inverted bounds rejection PASS"
    );
    Ok(())
}
