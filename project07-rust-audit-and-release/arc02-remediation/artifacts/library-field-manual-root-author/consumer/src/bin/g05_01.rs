use music_comp_mt::quintal::{PcChord, PcStack, StackKind, VoicedChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let set = PcChord::new([9, 0, 7, 2])?;
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    assert_eq!(set.pcs(), [0, 2, 7, 9]);
    assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
    assert_eq!(stack.intervals_upward_mod12(), [7, 7, 7]);
    assert_eq!(stack.to_pc_chord(), set);
    let dual = stack.dual();
    assert_eq!(dual.kind(), StackKind::Quartal);
    assert_eq!(dual.pitch_classes_in_stack_order(), [9, 2, 7, 0]);
    assert_eq!(dual.intervals_upward_mod12(), [5, 5, 5]);
    assert_eq!(dual.to_pc_chord(), set);
    let physical = VoicedChord::new([48, 55, 62, 69])?;
    assert_eq!(physical.to_pc_chord()?, set);
    assert_eq!(physical.pitch_classes_in_voice_order(), [0, 7, 2, 9]);
    assert_eq!(physical.pitches_descending(), [69, 62, 55, 48]);
    assert_eq!(physical.signed_intervals_descending(), [-7, -7, -7]);
    let altered = PcStack::from_intervals(StackKind::Quintal, 0, [6, 7, 8])?;
    assert_eq!(altered.pitch_classes_in_stack_order(), [0, 6, 1, 9]);
    assert_eq!(altered.dual().intervals_upward_mod12(), [4, 5, 6]);
    let asymmetric = PcStack::from_intervals(StackKind::Quintal, 0, [7, 7, 8])?;
    assert_eq!(asymmetric.dual().intervals_upward_mod12(), [4, 5, 5]);
    let c_fourths = PcStack::from_intervals(StackKind::Quartal, 0, [5, 5, 5])?;
    assert_eq!(c_fourths.pitch_classes_in_stack_order(), [0, 5, 10, 3]);
    assert_eq!(c_fourths.to_pc_chord().pcs(), [0, 3, 5, 10]);
    assert_ne!(c_fourths.to_pc_chord(), set);
    Ok(())
}
