use crate::quintal::PcChord;

use super::types::QuartalIntervalStructure;

/// Return the upward modular intervals of the dual of a chord's selected
/// canonical quintal stack.
///
/// This uses [`PcChord::quartal_stack_from_quintal`], preserving that named
/// root/order policy. These are pitch-class stack steps, not physical MIDI
/// gaps or a re-rooted, independently selected quartal traversal.
pub fn pc_chord_quartal_intervals(chord: &PcChord) -> Option<QuartalIntervalStructure> {
    let [a, b, c] = chord.quartal_stack_from_quintal()?.intervals_upward_mod12();
    Some(QuartalIntervalStructure(a, b, c))
}
