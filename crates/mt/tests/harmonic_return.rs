//! Independent physical checks for the closed-route model.

use music_comp_mt::{
    oth::{
        FixedIndexRegister, HarmonicConnection, HarmonicError, HarmonicReturn, HarmonicRule,
        LocalLabels, VoicingSpace,
    },
    quintal::{BaseSpace, PcChord, StackKind},
};
use std::collections::BTreeSet;

const FAMILIES: [StackKind; 2] = [StackKind::Quintal, StackKind::Quartal];

fn chord(pitches: [i64; 4]) -> PcChord {
    PcChord::new(pitches.map(|p| p.rem_euclid(12) as u8)).unwrap()
}

// The unique moving pitch supplies the signed semitone, independent of voices.
fn signed_edge(a: PcChord, b: PcChord) -> i64 {
    let removed: Vec<_> = a
        .pcs()
        .into_iter()
        .filter(|p| !b.pcs().contains(p))
        .collect();
    let added: Vec<_> = b
        .pcs()
        .into_iter()
        .filter(|p| !a.pcs().contains(p))
        .collect();
    assert_eq!((removed.len(), added.len()), (1, 1));
    match (i64::from(added[0]) - i64::from(removed[0])).rem_euclid(12) {
        1 => 1,
        11 => -1,
        x => panic!("unexpected edge {x}"),
    }
}

// Shift each player through the actual increasing periodic collection.
fn scalar(mut pitches: [i64; 4], pcs: [u8; 4], steps: i64) -> [i64; 4] {
    for _ in 0..steps.unsigned_abs() {
        for pitch in &mut pitches {
            loop {
                *pitch += steps.signum();
                if pcs.contains(&(pitch.rem_euclid(12) as u8)) {
                    break;
                }
            }
        }
    }
    pitches
}

fn edge_set(edges: Vec<(PcChord, PcChord)>) -> BTreeSet<(PcChord, PcChord)> {
    edges
        .into_iter()
        .map(|(a, b)| (a.min(b), a.max(b)))
        .collect()
}

#[test]
fn all_fundamental_returns_under_two_trees_and_rules() {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let roots = [space.chords()[0], space.chords()[227]];
    for rule in [HarmonicRule::CommonTone, HarmonicRule::FixedIndex] {
        let connection = HarmonicConnection::new(&base, &space, rule).unwrap();
        let registered = match rule {
            HarmonicRule::CommonTone => connection.registered().unwrap(),
            HarmonicRule::FixedIndex => connection
                .registered_with(FixedIndexRegister::NormalizedBass)
                .unwrap(),
        };
        let returns = HarmonicReturn::new(&connection);
        let trees = roots.map(|root| returns.tree(root, 100).unwrap());
        assert_ne!(edge_set(trees[0].edges()), edge_set(trees[1].edges()));
        for tree in &trees {
            assert_eq!(tree.cycle_count(), 373);
            assert!(tree.tree_edges_are_identity().unwrap());
            let framed = tree.framed().unwrap();
            for (a, b) in tree.edges() {
                for family in FAMILIES {
                    assert_eq!(framed.edge_images(a, b, family).unwrap(), [0, 1, 2, 3]);
                    assert_eq!(framed.edge_images(b, a, family).unwrap(), [0, 1, 2, 3]);
                }
            }
            let group = tree.elements();
            assert_eq!(
                group.len(),
                if rule == HarmonicRule::CommonTone {
                    4
                } else {
                    1
                }
            );
            let mut observed = BTreeSet::new();
            for i in 0..tree.cycle_count() {
                let walk = tree.walk(i).unwrap();
                let mut from = walk.root();
                let mut sum = 0;
                for &to in walk.destinations() {
                    sum += signed_edge(from, to);
                    from = to;
                }
                assert_eq!(from, walk.root());
                assert_eq!(sum % 12, 0);
                let local = framed.walk(walk.root(), walk.destinations()).unwrap();
                for family in FAMILIES {
                    let states = space.states(walk.root(), family).unwrap();
                    let mut images = Vec::new();
                    for state in states {
                        let opening = state.normalized().map(|p| p + 48);
                        let expected = if rule == HarmonicRule::CommonTone {
                            scalar(opening, walk.root().pcs(), sum / 12)
                        } else {
                            opening
                        };
                        let actual = walk.play(&registered, opening, family, None).unwrap();
                        assert_eq!(actual, expected);
                        let predicted = space.project_registered(expected, family).unwrap();
                        assert_eq!(walk.map().apply(state).unwrap(), predicted);
                        images.push((state.successor_rank(), predicted.successor_rank()));
                    }
                    for (source, target) in images {
                        assert_eq!(local.images(family)[usize::from(source)], target);
                    }
                    let image = walk.map().images(family).map(|s| s.successor_rank());
                    observed.insert((family == StackKind::Quartal, image));
                }
                let reverse = walk
                    .destinations()
                    .iter()
                    .rev()
                    .skip(1)
                    .copied()
                    .chain(std::iter::once(walk.root()))
                    .collect::<Vec<_>>();
                let inverse = returns.walk(walk.root(), &reverse).unwrap();
                assert_eq!(inverse.map(), &walk.map().inverse());
                assert!(group.contains(walk.map()));
            }
            assert!(!observed.is_empty());
            for member in group {
                let successor_images = |family| {
                    let mut states = member.images(family);
                    let sources = space.states(member.root(), family).unwrap();
                    let mut images = [0; 4];
                    for (source, target) in sources.into_iter().zip(states.iter_mut()) {
                        images[usize::from(source.successor_rank())] = target.successor_rank();
                    }
                    images
                };
                let q = successor_images(StackKind::Quintal);
                let r = successor_images(StackKind::Quartal);
                assert_eq!(q, r);
            }
        }
    }
}

#[test]
fn local_labels_conjugate_and_validate() {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone).unwrap();
    let returns = HarmonicReturn::new(&connection);
    let root = space.chords()[0];
    let tree = returns.tree(root, 4).unwrap();
    let labels = LocalLabels {
        chord: root,
        quintal: [1, 2, 0, 3],
        quartal: [1, 2, 0, 3],
    };
    let framed = returns.reframe(&[labels]).unwrap();
    let original = returns.reframe(&[]).unwrap();
    let (a, b) = tree.edges().into_iter().find(|(a, _)| *a == root).unwrap();
    let original_edge = original.edge_images(a, b, StackKind::Quintal).unwrap();
    let relabelled_edge = framed.edge_images(a, b, StackKind::Quintal).unwrap();
    for i in 0..4 {
        assert_eq!(
            relabelled_edge[usize::from(labels.quintal[i])],
            original_edge[i]
        );
    }
    let reverse = framed.edge_images(b, a, StackKind::Quintal).unwrap();
    for (i, &image) in reverse.iter().enumerate() {
        assert_eq!(
            image,
            labels.quintal[usize::from(original.edge_images(b, a, StackKind::Quintal).unwrap()[i])]
        );
    }
    let walk = (0..tree.cycle_count())
        .map(|i| tree.walk(i).unwrap())
        .find(|w| {
            w.map()
                .images(StackKind::Quintal)
                .map(|s| s.successor_rank())
                == [1, 2, 3, 0]
        })
        .unwrap();
    let map = framed.walk(root, walk.destinations()).unwrap();
    let q = labels.quintal;
    let mut inverse = [0; 4];
    for (i, &v) in q.iter().enumerate() {
        inverse[usize::from(v)] = i as u8;
    }
    let p: [u8; 4] = [1, 2, 3, 0];
    let correct = std::array::from_fn(|i| q[usize::from(p[usize::from(inverse[i])])]);
    let wrong: [u8; 4] = std::array::from_fn(|i| inverse[usize::from(p[usize::from(q[i])])]);
    assert_ne!(correct, wrong);
    assert_eq!(map.images(StackKind::Quintal), correct);
    assert_eq!(map.images(StackKind::Quartal), correct);
    assert!(matches!(
        returns.reframe(&[labels, labels]),
        Err(HarmonicError::DuplicateLabels(_))
    ));
    let invalid = LocalLabels {
        quintal: [0, 1, 1, 3],
        ..labels
    };
    assert!(matches!(
        returns.reframe(&[invalid]),
        Err(HarmonicError::InvalidLabels { .. })
    ));
    let invalid = LocalLabels {
        quartal: [0, 1, 2, 255],
        ..labels
    };
    assert!(matches!(
        returns.reframe(&[invalid]),
        Err(HarmonicError::InvalidLabels { .. })
    ));
    assert!(returns.tree(root, 3).is_err());
    assert!(returns.tree(root, 0).is_err());
    assert!(tree.walk(373).is_err());
}

#[test]
fn four_returns_and_invalid_routes() {
    let lap: [[i64; 4]; 13] = [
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
    ];
    // Four Returns, Duncan McGreggor and Sofie, staged discrete-maths walk.txt.
    let mut route = lap[1..].iter().copied().map(chord).collect::<Vec<_>>();
    let root = chord(lap[0]);
    // The last tuple has the same pitch classes as the opening.
    assert_eq!(route.last(), Some(&root));
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone).unwrap();
    let fixed = HarmonicConnection::new(&base, &space, HarmonicRule::FixedIndex).unwrap();
    let registered = connection.registered().unwrap();
    let fixed_registered = fixed
        .registered_with(FixedIndexRegister::NormalizedBass)
        .unwrap();
    let returns = HarmonicReturn::new(&connection);
    let walk = returns.walk(root, &route).unwrap();
    assert_eq!(
        walk.play(&registered, lap[0], FAMILIES[0], Some(0..=127))
            .unwrap(),
        lap[12]
    );
    assert!(matches!(
        walk.play(&fixed_registered, lap[0], FAMILIES[0], None),
        Err(HarmonicError::RuleMismatch)
    ));
    assert!(walk
        .play(&registered, lap[0], FAMILIES[0], Some(48..=71))
        .is_err());
    assert!(returns.walk(root, &route[..11]).is_err());
    assert!(returns.walk(root, &[root]).is_err());
    assert!(returns.walk(root, &[chord([0, 1, 2, 3])]).is_err());
    assert_eq!(
        returns
            .walk(root, &[])
            .unwrap()
            .play(&registered, lap[0], FAMILIES[0], None)
            .unwrap(),
        lap[0]
    );
    route.reverse();
    route.remove(0);
    route.push(root);
    let reverse = returns.walk(root, &route).unwrap();
    assert_eq!(
        reverse
            .play(&registered, lap[12], FAMILIES[0], None)
            .unwrap(),
        lap[0]
    );
    let mut pitches = lap[0];
    let forward = lap[1..].iter().copied().map(chord).collect::<Vec<_>>();
    for _ in 0..4 {
        pitches = returns
            .walk(root, &forward)
            .unwrap()
            .play(&registered, pitches, FAMILIES[0], None)
            .unwrap();
    }
    assert_eq!(pitches, lap[0].map(|p| p + 12));
    let fixed_walk = HarmonicReturn::new(&fixed).walk(root, &forward).unwrap();
    assert_eq!(
        fixed_walk
            .play(&fixed_registered, lap[0], FAMILIES[0], None)
            .unwrap(),
        lap[0]
    );
    assert!(connection
        .registered_with(FixedIndexRegister::NormalizedBass)
        .is_err());
    assert!(fixed.registered().is_err());
}
