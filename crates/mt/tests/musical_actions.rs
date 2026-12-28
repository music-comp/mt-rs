use music_comp_mt::oth::{
    ActionError, ChordAction, DyadSpace, PcDyad, SlotPairing, SlotPermutation,
};
use music_comp_mt::quintal::{PcChord, PcStack, StackKind};
use std::collections::{BTreeMap, BTreeSet};

fn image(action: ChordAction, pcs: [u8; 4]) -> [u8; 4] {
    let n = i32::from(action.offset());
    let mut result = pcs.map(|p| {
        let p = i32::from(p);
        (if action.is_inversion() { n - p } else { n + p }).rem_euclid(12) as u8
    });
    result.sort_unstable();
    result
}

#[test]
fn complete_pitch_action_matches_arithmetic() {
    let legal = ChordAction::catalogue();
    assert_eq!(legal.len(), 228);
    let actions = ChordAction::all();
    assert_eq!(actions.len(), 24);
    let mut orbits = BTreeSet::new();
    let mut multiplicities = BTreeMap::new();
    let mut witnesses = 0;
    for &from in &legal {
        let mut orbit = BTreeSet::new();
        let images: Vec<_> = actions.iter().map(|&a| image(a, from.pcs())).collect();
        for (&action, &expected) in actions.iter().zip(&images) {
            assert_eq!(action.apply_chord(from).pcs(), expected);
            orbit.insert(expected);
        }
        assert_eq!(
            ChordAction::orbit(from)
                .iter()
                .map(PcChord::pcs)
                .collect::<Vec<_>>(),
            orbit.iter().copied().collect::<Vec<_>>()
        );
        orbits.insert(*orbit.first().unwrap());
        for &to in &legal {
            let expected: Vec<_> = actions
                .iter()
                .zip(&images)
                .filter_map(|(&a, &pcs)| (pcs == to.pcs()).then_some(a))
                .collect();
            let actual = ChordAction::transporters(from, to);
            assert_eq!(actual, expected);
            *multiplicities.entry(actual.len()).or_insert(0) += 1;
            witnesses += actual.len();
        }
        assert_eq!(
            ChordAction::stabilizer(from),
            ChordAction::transporters(from, from)
        );
    }
    assert_eq!(orbits.len(), 14);
    assert_eq!(witnesses, 5472);
    assert_eq!(
        multiplicities,
        BTreeMap::from([(0, 47592), (1, 3456), (2, 864), (4, 72)])
    );
}

#[test]
fn every_four_class_set_and_group_product() {
    let actions = ChordAction::all();
    let mut count = 0;
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    let pcs = [a, b, c, d];
                    let chord = PcChord::new(pcs).unwrap();
                    for &action in &actions {
                        let expected = image(action, pcs);
                        assert_eq!(action.apply_chord(chord).pcs(), expected);
                        assert_eq!(
                            action.inverse().apply_chord(action.apply_chord(chord)),
                            chord
                        );
                    }
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 495);
    let probe = [9, 0, 7, 2];
    for &a in &actions {
        assert_eq!(a.compose(a.inverse()), ChordAction::transpose(0));
        for &b in &actions {
            let ordered = |action: ChordAction, pcs: [u8; 4]| {
                let n = i32::from(action.offset());
                pcs.map(|p| {
                    (if action.is_inversion() {
                        n - i32::from(p)
                    } else {
                        n + i32::from(p)
                    })
                    .rem_euclid(12) as u8
                })
            };
            assert_eq!(
                a.compose(b).apply_order(probe).unwrap(),
                ordered(a, ordered(b, probe))
            );
        }
    }
    assert_eq!(ChordAction::transpose(i32::MIN).offset(), 4);
    assert_eq!(ChordAction::invert(i32::MAX).offset(), 7);
    assert!(matches!(
        ChordAction::transpose(0).apply_order([0, 1, 2, 12]),
        Err(ActionError::Pitch(_))
    ));
    assert!(matches!(
        ChordAction::transpose(0).apply_order([0, 1, 2, 2]),
        Err(ActionError::Pitch(_))
    ));
    let non_oth = PcChord::new([0, 1, 2, 3]).unwrap();
    assert!(!non_oth.is_legal());
    assert!(!ChordAction::orbit(non_oth).is_empty());
    assert!(ChordAction::transporters(non_oth, PcChord::new([0, 1, 3, 7]).unwrap()).is_empty());
}

#[test]
fn connector_and_both_stack_kinds_keep_entered_positions() {
    let space = DyadSpace::new();
    let cg = PcDyad::new([0, 7]).unwrap();
    let eb = PcDyad::new([4, 11]).unwrap();
    let connectors = space.common_neighbours(cg, eb);
    assert_eq!(connectors.len(), 7);
    let da = connectors
        .into_iter()
        .find(|&d| {
            let pure: Vec<_> = space
                .parents(d)
                .into_iter()
                .filter(|s| matches!(s.stack().intervals_upward_mod12(), [7, 7, 7] | [5, 5, 5]))
                .collect();
            [cg, eb].into_iter().all(|source| {
                pure.iter().any(|s| {
                    source
                        .pcs()
                        .iter()
                        .all(|pc| s.stack().to_pc_chord().pcs().contains(pc))
                })
            })
        })
        .unwrap();
    assert_eq!(da.pcs(), [2, 9]);
    let chord = space.chord(cg, da).unwrap();
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9]).unwrap();
    let inv = ChordAction::invert(9);
    assert_eq!(chord.pcs(), [0, 2, 7, 9]);
    assert_eq!(
        ChordAction::stabilizer(chord),
        [ChordAction::transpose(0), inv]
    );
    assert_eq!(
        inv.apply_stack(stack).pitch_classes_in_stack_order(),
        [9, 2, 7, 0]
    );
    assert_eq!(inv.apply_stack(stack).kind(), StackKind::Quartal);
    assert_eq!(inv.apply_stack(inv.apply_stack(stack)), stack);
    assert_eq!(inv.apply_dyad(cg), da);
    assert_eq!(inv.apply_dyad(da), cg);
    for a in ChordAction::all() {
        for s in [stack, stack.dual()] {
            let t = a.apply_stack(s);
            assert_eq!(
                t.pitch_classes_in_stack_order(),
                a.apply_order(s.pitch_classes_in_stack_order()).unwrap()
            );
            assert_eq!(a.inverse().apply_stack(t), s);
        }
    }
}

// Pairings are represented independently by sets of unordered pairs of labels.
fn canonical(pairs: [[usize; 2]; 2]) -> [[usize; 2]; 2] {
    let mut result = pairs.map(|mut pair| {
        pair.sort();
        pair
    });
    result.sort();
    result
}

#[test]
fn slot_action_matches_direct_relabelling() {
    let mut expected = BTreeSet::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let p = [a, b, c, d];
                    if p.iter().copied().collect::<BTreeSet<_>>().len() == 4 {
                        expected.insert(p);
                    }
                }
            }
        }
    }
    let all = SlotPermutation::all();
    assert_eq!(
        all.iter().map(|p| p.images()).collect::<BTreeSet<_>>(),
        expected
    );
    let mut image_set = BTreeSet::new();
    let mut kernel = Vec::new();
    for &p in &all {
        let images = p.images();
        let mut induced = Vec::new();
        for from in SlotPairing::ALL {
            let relabelled = canonical(from.slots().map(|pair| pair.map(|i| images[i])));
            let to = SlotPairing::ALL
                .into_iter()
                .find(|t| t.slots() == relabelled)
                .unwrap();
            assert_eq!(p.apply_pairing(from), to);
            induced.push(to);
            for target in SlotPairing::ALL {
                assert_eq!(
                    SlotPermutation::transporters(from, target).contains(&p),
                    to == target
                );
            }
        }
        if induced == SlotPairing::ALL {
            kernel.push(p);
        }
        image_set.insert(induced);
        assert_eq!(p.compose(p.inverse()).images(), [0, 1, 2, 3]);
        for &q in &all {
            assert_eq!(p.compose(q).images(), q.images().map(|i| images[i]));
        }
    }
    assert_eq!(SlotPermutation::stabilizer(SlotPairing::FORMAL).len(), 8);
    assert_eq!(SlotPermutation::kernel(), kernel);
    assert_eq!(kernel.len(), 4);
    assert_eq!(SlotPermutation::image().len(), 6);
    assert_eq!(
        SlotPermutation::image()
            .into_iter()
            .map(Vec::from)
            .collect::<BTreeSet<_>>(),
        image_set
    );
    assert!(SlotPermutation::new([0, 1, 1, 3]).is_err());
    assert!(SlotPermutation::new([0, 1, 2, 4]).is_err());
    let swap = SlotPermutation::new([1, 0, 2, 3]).unwrap();
    let cycle = SlotPermutation::new([1, 2, 0, 3]).unwrap();
    assert_ne!(swap.compose(cycle), cycle.compose(swap));
}
