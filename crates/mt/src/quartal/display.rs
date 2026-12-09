//! Quartal-perspective rendering helpers — symmetric counterpart to
//! [`crate::quintal::display`].
//!
//! Two perspectives, two stack walks. [`render_quartal_chord_dashed`] walks
//! a [`PcChord`]'s pcs by [4,5,6]-legal forward intervals; the quintal
//! counterpart [`crate::quintal::render_chord_dashed`] uses [6,7,8]. Both
//! render the same chord, but in different stacking orders.
//!
//! Set-class identity (ascending-pc dashed form) is perspective-invariant;
//! [`render_pcset_dashed`] is re-exported as-is, alongside the spelling
//! helper [`pc_to_note_name`].

use crate::quintal::PcChord;

use super::types::QuartalIntervalStructure;

// Re-exports of perspective-invariant utilities.

/// Spell a pitch class as a sharps-only note name.
///
/// Re-exported from [`crate::quintal::pc_to_note_name`].
pub use crate::quintal::pc_to_note_name;

/// Render a chord as ascending dashed note names.
///
/// Re-exported from [`crate::quintal::render_pcset_dashed`].
/// The pitch-class-set form is perspective-invariant — both quartal and
/// quintal callers see the same string for the same chord.
pub use crate::quintal::render_pcset_dashed;

/// Render a chord in canonical quartal stack order. Chords without a legal
/// quartal stack fall back to ascending pitch-class order.
#[must_use]
pub fn render_quartal_chord_dashed(chord: &PcChord) -> String {
    let Some(stack) = chord.quartal_stack() else {
        return render_pcset_dashed(chord);
    };
    stack
        .pitch_classes_in_stack_order()
        .iter()
        .map(|&pc| pc_to_note_name(pc))
        .collect::<Vec<_>>()
        .join("–")
}

/// Render a [`QuartalIntervalStructure`] as dashed semitone counts.
///
/// `(5, 5, 5) → "5–5–5"`, `(6, 4, 6) → "6–4–6"`, `(5, 5, 4) → "5–5–4"`.
/// Used in narrative documents and table outputs where the quartal IS
/// should appear as a single readable cell.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{render_quartal_is, QuartalIntervalStructure};
///
/// assert_eq!(
///     render_quartal_is(&QuartalIntervalStructure(5, 5, 5)),
///     "5–5–5"
/// );
/// assert_eq!(
///     render_quartal_is(&QuartalIntervalStructure(5, 5, 4)),
///     "5–5–4"
/// );
/// ```
#[must_use]
pub fn render_quartal_is(is: &QuartalIntervalStructure) -> String {
    format!("{}–{}–{}", is.0, is.1, is.2)
}
