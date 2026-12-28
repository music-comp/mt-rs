//! Hear a symmetry. An external library client with only music-comp-mt.
use music_comp_mt::oth::{
    ChordAction, DyadSequence, DyadSpace, OthSymbol, PcDyad, SlotPairing, SlotPermutation,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = DyadSpace::new();
    let cg = PcDyad::new([0, 7])?;
    let eb = PcDyad::new([4, 11])?;
    let events = DyadSequence::new([cg, eb]);
    let links = space.connectors(&events, [0, 1])?;
    assert_eq!(links.len(), 7);
    // A dyad can have two pure parents elsewhere in the graph.
    let mut anywhere = space
        .common_neighbours(cg, eb)
        .into_iter()
        .filter(|&d| {
            space
                .parents(d)
                .into_iter()
                .filter(|s| matches!(s.stack().intervals_upward_mod12(), [7, 7, 7] | [5, 5, 5]))
                .count()
                == 2
        })
        .map(|d| d.pcs())
        .collect::<Vec<_>>();
    anywhere.sort_unstable();
    assert_eq!(anywhere, [[1, 8], [2, 9], [3, 10]]);
    println!("Two pure parents anywhere in the graph: {anywhere:?}");
    let mut pure = links.iter().filter(|link| link.lineage.pure_count() == 2);
    let bridge = pure.next().ok_or("no pure connector")?.lineage;
    assert!(pure.next().is_none());
    let da = PcDyad::new(bridge.shared)?;
    assert_eq!(da.pcs(), [2, 9]);
    let [left, right] = bridge.parents;
    let stack = left.stack();
    let c = stack.to_pc_chord();
    let d = right.stack().to_pc_chord();
    assert_eq!(space.chord(cg, da), Some(c));
    assert_eq!(space.chord(da, eb), Some(d));
    assert_eq!(c.pcs(), [0, 2, 7, 9]);
    assert_eq!(left.ascii(), "C<5>");
    let [identity, mirror]: [_; 2] = ChordAction::stabilizer(c)
        .try_into()
        .map_err(|_| "unexpected stabilizer")?;
    assert_eq!(identity, ChordAction::transpose(0));
    assert_eq!(mirror, ChordAction::invert(9));
    let forward = identity.apply_stack(stack).pitch_classes_in_stack_order();
    let backward = mirror.apply_stack(stack).pitch_classes_in_stack_order();
    assert_eq!(forward, [0, 7, 2, 9]);
    assert_eq!(backward, [9, 2, 7, 0]);
    assert_eq!(mirror.apply_dyad(cg), da);
    assert_eq!(mirror.apply_dyad(da), cg);
    assert_eq!(mirror.apply_order(forward)?, backward);
    assert_eq!(mirror.apply_stack(stack).to_pc_chord(), c);
    assert_eq!(
        ChordAction::transporters(c, d),
        [ChordAction::transpose(2), ChordAction::invert(11)]
    );

    // Find the permutation that makes the original notes match this particular mirror.
    let reversal =
        SlotPermutation::new(forward.map(|pc| backward.iter().position(|&x| x == pc).unwrap()))?;
    assert_eq!(reversal.images(), [3, 2, 1, 0]);
    assert!(SlotPermutation::kernel().contains(&reversal));
    assert_eq!(
        reversal.apply_pairing(SlotPairing::FORMAL),
        SlotPairing::FORMAL
    );
    let transposed = ChordAction::transpose(2).apply_order(forward)?;
    let reversed = reversal.images().map(|slot| transposed[slot]);
    assert_ne!(mirror.apply_order(transposed)?, reversed);
    println!(
        "{} {} bridge {:?} from {} choices",
        left.ascii(),
        right.ascii(),
        da.pcs(),
        links.len()
    );
    println!("T0 {forward:?} I9 {backward:?}");
    println!(
        "On D: I9 {:?}, slot reversal {reversed:?}",
        mirror.apply_order(transposed)?
    );

    // Score rows use the opening and its I9 image on the same four MIDI keys.
    let keys = left.voicing(3)?.pitches();
    assert_eq!(keys, [48, 55, 62, 69]);
    let reflected = backward.map(|pc| *keys.iter().find(|&&m| m % 12 == pc).unwrap());
    let second = right.voicing(4)?.pitches();
    assert_eq!(second, [62, 69, 76, 83]);
    println!("keys {keys:?} {reflected:?} next {second:?}");
    let mut notes: Vec<u8> = keys.into_iter().chain(reflected).chain(second).collect();
    for pairing in SlotPairing::ALL {
        let ways = SlotPermutation::transporters(SlotPairing::FORMAL, pairing);
        assert_eq!(ways.len(), 8);
        assert!(
            ways.iter()
                .all(|p| p.apply_pairing(SlotPairing::FORMAL) == pairing)
        );
        notes.extend(pairing.slots().into_iter().flatten().map(|x| x as u8));
        println!(
            "pair {:?} formal {}",
            pairing.slots(),
            pairing == SlotPairing::FORMAL
        );
    }
    // Put the D stack in the cello register. For the I9 answer choose
    // an ascending quartal reading, an explicit arrangement decision.
    let d3 = right.voicing(3)?.pitches();
    assert_eq!(d3.map(|x| x % 12), transposed);
    let backwards_d = reversal.images().map(|slot| d3[slot]);
    let inverted_d = mirror.apply_order(transposed)?;
    let g3 = OthSymbol::from(mirror.apply_stack(right.stack()))
        .voicing(3)?
        .pitches();
    assert_eq!(g3.map(|x| x % 12), inverted_d);
    assert_eq!(g3, [55, 60, 65, 70]);
    notes.extend(d3);
    notes.extend(backwards_d);
    notes.extend(g3);
    if let Some(path) = std::env::args_os().nth(1) {
        std::fs::write(path, notes)?;
    }
    Ok(())
}
