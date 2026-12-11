use std::error::Error;
use music_comp_mt::quintal::{PcChord, PcStack, StackKind, VoicedChord};
use music_comp_mt::quartal::QuartalVoicedChord;

fn main() -> Result<(), Box<dyn Error>> {
let set = PcChord::new([0, 2, 7, 9])?;
let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
assert_eq!(set.pcs(), [0, 2, 7, 9]);
assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
assert_eq!(stack.to_pc_chord(), set);
assert_eq!(
    set.quartal_stack_from_quintal()
        .ok_or("C-G-D-A has a selected quartal dual")?,
    stack.dual()
);
// An MCP `chord_notes` field that means stack order uses the ordered stack,
// not `set.pcs()` (which remains ascending set data).
let chord_notes: Vec<_> = stack
    .pitch_classes_in_stack_order()
    .into_iter()
    .map(music_comp_mt::quintal::pc_to_note_name)
    .collect();
assert_eq!(chord_notes, ["C", "G", "D", "A"]);

let voiced = VoicedChord::new([48, 55, 62, 69])?;
assert_eq!(voiced.adjacent_intervals_upward(), [7, 7, 7]);
let quartal_direction = QuartalVoicedChord::from_voiced(voiced);
assert_eq!(quartal_direction.adjacent_intervals_upward(), [7, 7, 7]);
Ok(())
}
