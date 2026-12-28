use music_comp_mt::oth::{
    ActionError, ChordAction, DyadSpace, OthSymbol, PcDyad, SlotPairing, SlotPermutation,
};
use music_comp_mt::quintal::{PcChord, StackKind};
use std::collections::{BTreeMap, BTreeSet};

fn point(inversion: bool, offset: i32, pc: u8) -> u8 {
    (offset as i64
        + if inversion {
            -i64::from(pc)
        } else {
            i64::from(pc)
        })
    .rem_euclid(12) as u8
}

fn direct_legal(pcs: [u8; 4]) -> bool {
    for first in 0..4 {
        for second in 0..4 {
            if second == first {
                continue;
            }
            for third in 0..4 {
                if third == first || third == second {
                    continue;
                }
                let fourth = 6 - first - second - third;
                let order = [first, second, third, fourth];
                if order
                    .windows(2)
                    .all(|pair| (6..=8).contains(&((pcs[pair[1]] + 12 - pcs[pair[0]]) % 12)))
                {
                    return true;
                }
            }
        }
    }
    false
}

fn pair_image(images: [usize; 4], pairing: SlotPairing) -> [[usize; 2]; 2] {
    let mut pairs = pairing.slots().map(|pair| {
        let mut result = pair.map(|i| images[i]);
        result.sort_unstable();
        result
    });
    pairs.sort_unstable();
    pairs
}

fn composer() {
    let space = DyadSpace::new();
    let cg = PcDyad::new([0, 7]).unwrap();
    let eb = PcDyad::new([4, 11]).unwrap();
    let candidates = space.common_neighbours(cg, eb);
    assert_eq!(candidates.len(), 7);
    let pure = |a, b| {
        space
            .chord(a, b)
            .unwrap()
            .quintal_stack()
            .unwrap()
            .intervals_upward_mod12()
            == [7; 3]
    };
    let chosen = candidates
        .into_iter()
        .filter(|&d| pure(cg, d) && pure(eb, d))
        .collect::<Vec<_>>();
    assert_eq!(chosen.len(), 1);
    let connector = chosen[0];
    assert_eq!(connector.pcs(), [2, 9]);
    let chord = space.chord(cg, connector).unwrap();
    let stack = chord.quintal_stack().unwrap();
    let symbol = OthSymbol::from(stack);
    assert_eq!(symbol.ascii(), "C<5>");
    let entered = stack.pitch_classes_in_stack_order();
    assert_eq!(entered, [0, 7, 2, 9]);
    let witnesses = ChordAction::stabilizer(chord);
    assert_eq!(
        witnesses,
        [ChordAction::transpose(0), ChordAction::invert(9)]
    );
    let symmetry = witnesses.into_iter().find(|a| a.is_inversion()).unwrap();
    let transformed = symmetry.apply_order(entered).unwrap();
    let mut reversed = entered;
    reversed.reverse();
    assert_eq!(transformed, reversed);
    assert_eq!(symmetry.apply_chord(chord), chord);
    assert_eq!(symmetry.apply_dyad(cg), connector);
    assert_eq!(symmetry.apply_dyad(connector), cg);
    assert_eq!(transformed[..2], [entered[3], entered[2]]);
    assert_eq!(transformed[2..], [entered[1], entered[0]]);
    assert_eq!(symmetry.apply_stack(stack).kind(), StackKind::Quartal);
    assert_eq!(
        symmetry.apply_stack(stack).pitch_classes_in_stack_order(),
        transformed
    );
    let reversal = SlotPermutation::new([3, 2, 1, 0]).unwrap();
    assert_eq!(
        reversal.apply_pairing(SlotPairing::FORMAL),
        SlotPairing::FORMAL
    );
    assert_eq!(SlotPairing::FORMAL.slots(), [[0, 1], [2, 3]]);
    let second = space.chord(connector, eb).unwrap().quintal_stack().unwrap();
    let second_order = second.pitch_classes_in_stack_order();
    assert_eq!(second_order, [2, 9, 4, 11]);
    let mut second_reversed = second_order;
    second_reversed.reverse();
    let second_inverted = symmetry.apply_order(second_order).unwrap();
    assert_eq!(second_inverted, [7, 0, 5, 10]);
    assert_eq!(second_reversed, [11, 4, 9, 2]);
    assert_ne!(second_inverted, second_reversed);
    println!(
        "composer passed seven connectors, two pure parents, derived {}, {:?}, {:?}",
        symbol, entered, transformed
    );
}

fn pitches() {
    let actions = ChordAction::all();
    let expected = (0..12)
        .map(ChordAction::transpose)
        .chain((0..12).map(ChordAction::invert))
        .collect::<Vec<_>>();
    assert_eq!(actions, expected);
    for (index, action) in actions.iter().enumerate() {
        assert_eq!(action.is_inversion(), index >= 12);
        assert_eq!(action.offset(), (index % 12) as u8);
    }
    let mut all = Vec::new();
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    all.push(PcChord::new([a, b, c, d]).unwrap());
                }
            }
        }
    }
    assert_eq!(all.len(), 495);
    let catalogue = ChordAction::catalogue();
    assert_eq!(
        catalogue,
        all.iter()
            .copied()
            .filter(|chord| direct_legal(chord.pcs()))
            .collect::<Vec<_>>()
    );
    assert_eq!(catalogue.len(), 228);
    for &chord in &all {
        assert_eq!(chord.is_legal(), direct_legal(chord.pcs()));
        let mut expected_orbit = BTreeSet::new();
        for &action in &actions {
            let pcs = chord.pcs();
            let oracle = pcs.map(|pc| point(action.is_inversion(), i32::from(action.offset()), pc));
            assert_eq!(action.apply_order(pcs).unwrap(), oracle);
            let target = PcChord::new(oracle).unwrap();
            assert_eq!(action.apply_chord(chord), target);
            expected_orbit.insert(target);
        }
        let orbit = expected_orbit.into_iter().collect::<Vec<_>>();
        assert_eq!(ChordAction::orbit(chord), orbit);
        for &target in &orbit {
            let expected = actions
                .iter()
                .copied()
                .filter(|a| {
                    PcChord::new(
                        chord
                            .pcs()
                            .map(|pc| point(a.is_inversion(), i32::from(a.offset()), pc)),
                    )
                    .unwrap()
                        == target
                })
                .collect::<Vec<_>>();
            assert_eq!(ChordAction::transporters(chord, target), expected);
        }
        if let Some(&unreachable) = all.iter().find(|candidate| !orbit.contains(candidate)) {
            assert!(ChordAction::transporters(chord, unreachable).is_empty());
        }
        assert_eq!(
            ChordAction::stabilizer(chord),
            actions
                .iter()
                .copied()
                .filter(|a| a.apply_chord(chord) == chord)
                .collect::<Vec<_>>()
        );
    }
    let mut multiplicities = BTreeMap::new();
    let mut witnesses = 0;
    let mut orbit_reps = BTreeSet::new();
    for &from in &catalogue {
        orbit_reps.insert(ChordAction::orbit(from)[0]);
        for &to in &catalogue {
            let expected = actions
                .iter()
                .copied()
                .filter(|a| {
                    let transformed = from
                        .pcs()
                        .map(|pc| point(a.is_inversion(), i32::from(a.offset()), pc));
                    PcChord::new(transformed).unwrap() == to
                })
                .collect::<Vec<_>>();
            assert_eq!(ChordAction::transporters(from, to), expected);
            witnesses += expected.len();
            *multiplicities.entry(expected.len()).or_insert(0usize) += 1;
        }
    }
    assert_eq!(orbit_reps.len(), 14);
    assert_eq!(witnesses, 5472);
    assert_eq!(
        multiplicities,
        BTreeMap::from([(0, 47592), (1, 3456), (2, 864), (4, 72)])
    );
    for &left in &actions {
        assert_eq!(left.compose(left.inverse()), ChordAction::transpose(0));
        assert_eq!(left.inverse().compose(left), ChordAction::transpose(0));
        for &right in &actions {
            let product = left.compose(right);
            for pc in 0..12 {
                assert_eq!(
                    point(product.is_inversion(), i32::from(product.offset()), pc),
                    point(
                        left.is_inversion(),
                        i32::from(left.offset()),
                        point(right.is_inversion(), i32::from(right.offset()), pc)
                    )
                );
            }
        }
    }
    assert_ne!(
        ChordAction::transpose(1).compose(ChordAction::invert(0)),
        ChordAction::invert(0).compose(ChordAction::transpose(1))
    );
    for extreme in [i32::MIN, i32::MAX, -25, -12, 0, 12, 25] {
        for action in [
            ChordAction::transpose(extreme),
            ChordAction::invert(extreme),
        ] {
            assert_eq!(action.offset(), extreme.rem_euclid(12) as u8);
            assert_eq!(
                action.apply_order([0, 7, 2, 9]).unwrap(),
                [0, 7, 2, 9].map(|pc| point(action.is_inversion(), extreme, pc))
            );
        }
    }
    for &action in &actions {
        for slot in 0..4 {
            for bad in [12, 255] {
                let mut raw = [0, 7, 2, 9];
                raw[slot] = bad;
                assert!(matches!(
                    action.apply_order(raw),
                    Err(ActionError::Pitch(_))
                ));
            }
            for other in 0..4 {
                if slot != other {
                    let mut raw = [0, 7, 2, 9];
                    raw[slot] = raw[other];
                    assert!(matches!(
                        action.apply_order(raw),
                        Err(ActionError::Pitch(_))
                    ));
                }
            }
        }
    }
    let mut policy_differences = 0;
    for &chord in &catalogue {
        let quintal = chord.quintal_stack().unwrap();
        let quartal = chord.quartal_stack().unwrap();
        let selected_dual = quintal.dual();
        policy_differences += usize::from(quartal != selected_dual);
        for stack in [quintal, quartal, selected_dual] {
            for &action in &actions {
                let image = action.apply_stack(stack);
                assert_eq!(
                    image.pitch_classes_in_stack_order(),
                    stack.pitch_classes_in_stack_order().map(|pc| point(
                        action.is_inversion(),
                        i32::from(action.offset()),
                        pc
                    ))
                );
                assert_eq!(image.to_pc_chord(), action.apply_chord(chord));
                assert_eq!(
                    action.apply_stack(image.dual()),
                    action.compose(action).apply_stack(stack.dual())
                );
                assert_eq!(action.apply_stack(stack.dual()), image.dual());
                assert_eq!(action.inverse().apply_stack(image), stack);
                assert_eq!(
                    image.kind(),
                    if action.is_inversion() {
                        match stack.kind() {
                            StackKind::Quintal => StackKind::Quartal,
                            StackKind::Quartal => StackKind::Quintal,
                        }
                    } else {
                        stack.kind()
                    }
                );
            }
        }
    }
    assert_eq!(policy_differences, 13);
    for dyad in DyadSpace::new().dyads() {
        for &action in &actions {
            assert_eq!(
                action.apply_dyad(*dyad),
                PcDyad::new(dyad.pcs().map(|pc| point(
                    action.is_inversion(),
                    i32::from(action.offset()),
                    pc
                )))
                .unwrap()
            );
            assert_eq!(action.inverse().apply_dyad(action.apply_dyad(*dyad)), *dyad);
        }
    }
    println!("pitch checks passed 495 sets, 11880 images, 51984 catalogue pairs, 5472 witnesses, 14 orbits, 576 products, 13 policy differences");
}

fn slots() {
    let mut oracle = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let images = [a, b, c, d];
                    let valid = images.into_iter().collect::<BTreeSet<_>>().len() == 4;
                    match SlotPermutation::new(images) {
                        Ok(p) => {
                            assert!(valid);
                            oracle.push(p);
                        }
                        Err(ActionError::Slots(given)) => {
                            assert!(!valid);
                            assert_eq!(given, images);
                        }
                        Err(error) => panic!("wrong slot error {error:?}"),
                    }
                }
            }
        }
    }
    assert_eq!(oracle.len(), 24);
    assert_eq!(SlotPermutation::all(), oracle);
    for bad in [[0, 1, 2, 4], [usize::MAX, 1, 2, 3]] {
        assert_eq!(SlotPermutation::new(bad), Err(ActionError::Slots(bad)));
    }
    let mut image = BTreeSet::new();
    let mut kernel = Vec::new();
    for &p in &oracle {
        let induced = SlotPairing::ALL.map(|pairing| {
            let expected = pair_image(p.images(), pairing);
            let actual = p.apply_pairing(pairing);
            assert_eq!(actual.slots(), expected);
            actual
        });
        image.insert(induced);
        if induced == SlotPairing::ALL {
            kernel.push(p);
        }
        let inverse = p.inverse().images();
        for i in 0..4 {
            assert_eq!(p.images()[inverse[i]], i);
        }
        for &q in &oracle {
            assert_eq!(p.compose(q).images(), q.images().map(|i| p.images()[i]));
            for pairing in SlotPairing::ALL {
                assert_eq!(
                    p.compose(q).apply_pairing(pairing),
                    p.apply_pairing(q.apply_pairing(pairing))
                );
            }
        }
    }
    assert_eq!(kernel.len(), 4);
    assert_eq!(SlotPermutation::kernel(), kernel);
    assert_eq!(image.len(), 6);
    assert_eq!(
        SlotPermutation::image(),
        image.into_iter().collect::<Vec<_>>()
    );
    for from in SlotPairing::ALL {
        let stabilizer = oracle
            .iter()
            .copied()
            .filter(|p| pair_image(p.images(), from) == from.slots())
            .collect::<Vec<_>>();
        assert_eq!(stabilizer.len(), 8);
        assert_eq!(SlotPermutation::stabilizer(from), stabilizer);
        for to in SlotPairing::ALL {
            let expected = oracle
                .iter()
                .copied()
                .filter(|p| pair_image(p.images(), from) == to.slots())
                .collect::<Vec<_>>();
            assert_eq!(expected.len(), 8);
            assert_eq!(SlotPermutation::transporters(from, to), expected);
        }
    }
    let a = SlotPermutation::new([1, 0, 2, 3]).unwrap();
    let b = SlotPermutation::new([1, 2, 0, 3]).unwrap();
    assert_ne!(a.compose(b), b.compose(a));
    assert_ne!(
        a.compose(b).apply_pairing(SlotPairing::FORMAL),
        b.compose(a).apply_pairing(SlotPairing::FORMAL)
    );
    println!("slot checks passed 256 in-range constructor inputs, 24 permutations, 72 relabellings, 576 products, 9 complete transporters, kernel 4, image 6");
}

fn compatibility() {
    use music_comp_mt::acoustics::{AcousticsError, HarmonicSeries};
    use music_comp_mt::quartal::{t_quartal, t_quartal_reverse, QuartalVoicedChord};
    use music_comp_mt::quintal::{t1, t_minus1, VoicedChord};
    let symbol = "C<5>/A".parse::<OthSymbol>().unwrap();
    assert_eq!(symbol.voicing(3).unwrap().pitches(), [57, 62, 72, 79]);
    assert_eq!(symbol.jazz(), "D7sus4/A");
    let voiced = VoicedChord::new([48, 55, 62, 69]).unwrap();
    assert_eq!(OthSymbol::try_from(voiced).unwrap().ascii(), "C<5>");
    assert_eq!(t1(&voiced).unwrap().pitches(), [50, 57, 67, 72]);
    assert_eq!(t_minus1(&t1(&voiced).unwrap()).unwrap(), voiced);
    let quartal = QuartalVoicedChord::from_voiced(voiced);
    assert_eq!(
        t_quartal(&quartal).unwrap().as_voiced(),
        &t_minus1(&voiced).unwrap()
    );
    assert_eq!(
        t_quartal_reverse(&quartal).unwrap().as_voiced(),
        &t1(&voiced).unwrap()
    );
    let harmonics = HarmonicSeries::new(110.0, 16).unwrap();
    assert_eq!(harmonics.partials().len(), 16);
    assert_eq!(harmonics.partials()[2].frequency_hz(), 330.0);
    assert_eq!(harmonics.partials()[2].reduced_ratio(), (3, 2));
    assert_eq!(
        HarmonicSeries::new(0.0, 16),
        Err(AcousticsError::InvalidFundamental)
    );
    assert_eq!(DyadSpace::new().dyads().len(), 30);
    println!("packaged compatibility passed OTH parsing and identification, jazz, legacy quintal and quartal inversion calls, DyadSpace and integrated harmonics");
}

fn main() {
    composer();
    pitches();
    slots();
    compatibility();
    println!("independent packaged musical composition gate passed");
}
