mod direct;

use music_comp_mt::{
    oth::{ActionError, ChordAction, DyadSpace, OthSymbol, PcDyad, SlotPairing, SlotPermutation},
    quintal::{PcChord, PcStack, StackKind},
};
use std::collections::BTreeSet;

fn map_id(map: ChordAction) -> usize {
    usize::from(map.offset()) + if map.is_inversion() { 12 } else { 0 }
}

fn main() {
    direct::verify_reference();
    let maps = ChordAction::all();
    assert_eq!(
        maps.iter().copied().map(map_id).collect::<Vec<_>>(),
        (0..24).collect::<Vec<_>>()
    );
    let all_sets = direct::all_sets();
    let catalogue = direct::catalogue();
    assert_eq!(
        ChordAction::catalogue()
            .iter()
            .map(PcChord::pcs)
            .collect::<Vec<_>>(),
        catalogue
    );
    for &raw in &all_sets {
        let chord = PcChord::new(raw).unwrap();
        let orbit: BTreeSet<_> = (0..24).map(|m| direct::set(m, raw)).collect();
        assert_eq!(
            ChordAction::orbit(chord)
                .iter()
                .map(PcChord::pcs)
                .collect::<Vec<_>>(),
            orbit.into_iter().collect::<Vec<_>>()
        );
        assert_eq!(
            ChordAction::stabilizer(chord)
                .into_iter()
                .map(map_id)
                .collect::<Vec<_>>(),
            direct::witnesses(raw, raw)
        );
        for &map in &maps {
            let i = map_id(map);
            assert_eq!(map.apply_chord(chord).pcs(), direct::set(i, raw));
            assert_eq!(map.apply_order(raw).unwrap(), direct::order(i, raw));
            let mut reversed = raw;
            reversed.reverse();
            assert_eq!(
                map.apply_order(reversed).unwrap(),
                direct::order(i, reversed)
            );
            assert_eq!(map.inverse().apply_chord(map.apply_chord(chord)), chord);
            for kind in [StackKind::Quintal, StackKind::Quartal] {
                for p in direct::permutations() {
                    if let Ok(stack) = PcStack::new(kind, p.map(|j| raw[j])) {
                        let image = map.apply_stack(stack);
                        assert_eq!(
                            image.pitch_classes_in_stack_order(),
                            direct::order(i, stack.pitch_classes_in_stack_order())
                        );
                        let image_kind = match (map.is_inversion(), kind) {
                            (false, k) => k,
                            (true, StackKind::Quintal) => StackKind::Quartal,
                            (true, StackKind::Quartal) => StackKind::Quintal,
                        };
                        assert_eq!(image.kind(), image_kind);
                    }
                }
            }
        }
    }
    let mut total = 0;
    for &from in &catalogue {
        for &to in &catalogue {
            let actual =
                ChordAction::transporters(PcChord::new(from).unwrap(), PcChord::new(to).unwrap());
            assert_eq!(
                actual.into_iter().map(map_id).collect::<Vec<_>>(),
                direct::witnesses(from, to)
            );
            total += 1;
        }
    }
    for &left in &maps {
        for &right in &maps {
            for x in 0..12 {
                let input = [x, (x + 1) % 12, (x + 3) % 12, (x + 6) % 12];
                assert_eq!(
                    left.compose(right).apply_order(input).unwrap(),
                    direct::order(map_id(left), direct::order(map_id(right), input))
                );
            }
        }
    }
    for n in [i32::MIN, i32::MAX, -25, -12, -1, 0, 12, 25] {
        assert_eq!(ChordAction::transpose(n).offset(), n.rem_euclid(12) as u8);
        assert_eq!(ChordAction::invert(n).offset(), n.rem_euclid(12) as u8);
    }
    for map in &maps {
        assert!(matches!(
            map.apply_order([0, 1, 2, 12]),
            Err(ActionError::Pitch(_))
        ));
        assert!(matches!(
            map.apply_order([0, 1, 1, 2]),
            Err(ActionError::Pitch(_))
        ));
    }
    let perms = direct::permutations();
    assert_eq!(
        SlotPermutation::all()
            .iter()
            .map(|p| p.images())
            .collect::<Vec<_>>(),
        perms
    );
    assert_eq!(SlotPairing::ALL.map(SlotPairing::slots), direct::PAIRINGS);
    assert_eq!(SlotPairing::FORMAL.slots(), direct::PAIRINGS[0]);
    for &p in &perms {
        let action = SlotPermutation::new(p).unwrap();
        for pairing in SlotPairing::ALL {
            assert_eq!(
                action.apply_pairing(pairing).slots(),
                direct::pair_image(p, pairing.slots())
            );
        }
        assert_eq!(action.compose(action.inverse()).images(), [0, 1, 2, 3]);
        for &q in &perms {
            assert_eq!(
                action.compose(SlotPermutation::new(q).unwrap()).images(),
                q.map(|i| p[i])
            );
        }
    }
    for a in SlotPairing::ALL {
        let stabilizer = SlotPermutation::stabilizer(a)
            .iter()
            .map(|p| p.images())
            .collect::<Vec<_>>();
        assert_eq!(
            stabilizer,
            perms
                .iter()
                .copied()
                .filter(|&p| direct::pair_image(p, a.slots()) == a.slots())
                .collect::<Vec<_>>()
        );
        for b in SlotPairing::ALL {
            assert_eq!(
                SlotPermutation::transporters(a, b)
                    .iter()
                    .map(|p| p.images())
                    .collect::<Vec<_>>(),
                perms
                    .iter()
                    .copied()
                    .filter(|&p| direct::pair_image(p, a.slots()) == b.slots())
                    .collect::<Vec<_>>()
            );
        }
    }
    let kernel = SlotPermutation::kernel()
        .iter()
        .map(|p| p.images())
        .collect::<Vec<_>>();
    assert_eq!(
        kernel,
        perms
            .iter()
            .copied()
            .filter(|&p| direct::PAIRINGS
                .iter()
                .all(|&a| direct::pair_image(p, a) == a))
            .collect::<Vec<_>>()
    );
    let image: BTreeSet<_> = perms
        .iter()
        .map(|&p| direct::PAIRINGS.map(|a| direct::pair_image(p, a)))
        .collect();
    assert_eq!(
        SlotPermutation::image()
            .iter()
            .map(|p| p.map(SlotPairing::slots))
            .collect::<BTreeSet<_>>(),
        image
    );
    for invalid in [[0, 0, 2, 3], [0, 1, 2, 4], [usize::MAX, 1, 2, 3]] {
        assert!(matches!(
            SlotPermutation::new(invalid),
            Err(ActionError::Slots(_))
        ));
    }
    let space = DyadSpace::new();
    let cg = PcDyad::new([0, 7]).unwrap();
    let eb = PcDyad::new([4, 11]).unwrap();
    let connectors = space.common_neighbours(cg, eb);
    assert_eq!(connectors.len(), 7);
    let connector = connectors
        .into_iter()
        .find(|&d| {
            let pure: Vec<_> = space
                .parents(d)
                .into_iter()
                .filter(|p| {
                    let gaps = p.stack().intervals_upward_mod12();
                    gaps == [7, 7, 7] || gaps == [5, 5, 5]
                })
                .collect();
            pure.len() == 2
                && [cg, eb].iter().all(|source| {
                    pure.iter().any(|p| {
                        source
                            .pcs()
                            .iter()
                            .all(|pc| p.stack().to_pc_chord().pcs().contains(pc))
                    })
                })
        })
        .unwrap();
    assert_eq!(connector.pcs(), [2, 9]);
    let chord = space.chord(cg, connector).unwrap();
    assert_eq!(chord.pcs(), [0, 2, 7, 9]);
    let symbol: OthSymbol = "C<5>".parse().unwrap();
    assert_eq!(symbol.stack().to_pc_chord(), chord);
    assert_eq!(
        ChordAction::stabilizer(chord),
        [ChordAction::transpose(0), ChordAction::invert(9)]
    );
    assert_eq!(
        ChordAction::invert(9)
            .apply_stack(chord.quintal_stack().unwrap())
            .pitch_classes_in_stack_order(),
        [9, 2, 7, 0]
    );
    assert_eq!(ChordAction::invert(9).apply_dyad(cg), connector);
    assert_eq!(ChordAction::invert(9).apply_dyad(connector), cg);
    println!("production comparison passed all 495 sets, every valid ordered stack in both directions, {} catalogue pairs, all products and inverses, signed extremes, invalid inputs, S4 actions and all 9 pairing transporters, connector data flow", total);
}
