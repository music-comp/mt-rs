//! Derive the connector and hear its two pitch-class readings.

use music_comp_mt::oth::{
    ChordAction, DyadSequence, DyadSpace, PcDyad, SlotPairing, SlotPermutation,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = DyadSpace::new();
    let cg = PcDyad::new([0, 7])?;
    let eb = PcDyad::new([4, 11])?;
    let events = DyadSequence::new([cg, eb]);
    let connectors = space.connectors(&events, [0, 1])?;
    assert_eq!(connectors.len(), 7);
    // Count the pure parents of these two completions, not every parent of a candidate dyad.
    let mut pure = connectors
        .iter()
        .filter(|link| link.lineage.pure_count() == 2);
    let bridge = pure.next().ok_or("missing pure connector")?.lineage;
    assert!(pure.next().is_none());
    let da = PcDyad::new(bridge.shared)?;
    assert_eq!(da.pcs(), [2, 9]);
    let [symbol, other] = bridge.parents;
    let chord = space.chord(cg, da).ok_or("missing formal edge")?;
    assert_eq!(symbol.stack().to_pc_chord(), chord);
    assert_eq!(space.chord(da, eb), Some(other.stack().to_pc_chord()));
    let stack = symbol.stack();
    let inversion = ChordAction::invert(9);
    assert_eq!(
        ChordAction::stabilizer(chord),
        [ChordAction::transpose(0), inversion]
    );
    let entered = stack.pitch_classes_in_stack_order();
    let transformed = inversion.apply_stack(stack).pitch_classes_in_stack_order();
    assert_eq!(entered, [0, 7, 2, 9]);
    assert_eq!(transformed, [9, 2, 7, 0]);
    assert_eq!(inversion.apply_dyad(cg), da);
    assert_eq!(inversion.apply_dyad(da), cg);
    println!("Connectors lead to {symbol}, with set {:?}", chord.pcs());
    println!("T0 and I9 fix the set. I9 takes {entered:?} to {transformed:?}.");
    println!("The two dyads exchange places and each reverses its entered order.");

    let formal = SlotPairing::FORMAL;
    println!("Formal pairing {:?}", formal.slots());
    println!(
        "Its stabilizer has {} elements, the kernel has {}, and the image has {}.",
        SlotPermutation::stabilizer(formal).len(),
        SlotPermutation::kernel().len(),
        SlotPermutation::image().len()
    );
    Ok(())
}
