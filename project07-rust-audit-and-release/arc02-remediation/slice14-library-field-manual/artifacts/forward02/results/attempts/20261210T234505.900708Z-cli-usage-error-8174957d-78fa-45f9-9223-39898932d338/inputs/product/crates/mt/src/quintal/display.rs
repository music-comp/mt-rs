//! Rendering helpers for `PcChord` — note-name strings used by the CLI,
//! the §6 paper formatter, and the upcoming `ai-music-theory` MCP wrapper.
//!
//! Two renderers, deliberately distinct:
//!
//! - [`render_chord_dashed`] — root chord form, ordered by the chord's
//!   `[6, 8]`-legal stack walk. For C-G-D-A this yields `"C–G–D–A"`. Use
//!   when you want the chord-as-quintal-stack identity.
//! - [`render_pcset_dashed`] — pitch-class-set form, ordered by ascending
//!   pc. For the same chord this yields `"C–D–G–A"`. Use when you want
//!   pcset identity (set-class comparison, sorted display).
//!
//! Spelling is sharps-only (matching the existing `pc_to_note_name`
//! convention used throughout the OTH CLI). Enharmonic spelling is a
//! separate concern and out of scope for these helpers.
//!
//! Both renderers accept any `PcChord` whose four pcs admit a `[6, 8]`
//! interval ordering — i.e. every chord in the base space. They will not
//! panic on any other in-space chord.

use super::PcChord;

/// Map a pitch class to its sharps-only note name (`0 → "C"`, `1 → "C#"`,
/// …, `11 → "B"`).
///
/// Wraps mod 12, so values ≥ 12 are normalised before lookup. Used by both
/// renderers in this module and by any caller that wants a single
/// note-name string for a single pc.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::pc_to_note_name;
///
/// assert_eq!(pc_to_note_name(0), "C");
/// assert_eq!(pc_to_note_name(11), "B");
/// assert_eq!(pc_to_note_name(13), "C#");  // wraps mod 12
/// ```
#[must_use]
pub fn pc_to_note_name(pc: u8) -> &'static str {
    match pc % 12 {
        0 => "C",
        1 => "C#",
        2 => "D",
        3 => "D#",
        4 => "E",
        5 => "F",
        6 => "F#",
        7 => "G",
        8 => "G#",
        9 => "A",
        10 => "A#",
        11 => "B",
        // Unreachable: `pc % 12` is always in 0..=11. Branch retained for
        // match exhaustiveness; exempt from the coverage gate.
        _ => unreachable!(),
    }
}

/// Render the chord as ascending dashed note names (e.g., `"C–D–G–A"` for
/// pcs `[0, 2, 7, 9]`). Use this when you want the **pitch-class-set**
/// identity — sorted display, set-class comparison, lex-stable output.
///
/// For the chord-as-quintal-stack identity (root form ordered by the
/// chord's `[6, 8]` stacking), use [`render_chord_dashed`] instead.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{render_pcset_dashed, PcChord};
///
/// let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
/// assert_eq!(render_pcset_dashed(&cgda), "C–D–G–A");
/// ```
#[must_use]
pub fn render_pcset_dashed(chord: &PcChord) -> String {
    chord
        .pcs()
        .iter()
        .map(|&pc| pc_to_note_name(pc))
        .collect::<Vec<_>>()
        .join("–")
}

/// Render a chord in canonical quintal stack order. Chords without a legal
/// quintal stack fall back to ascending pitch-class order.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{render_chord_dashed, PcChord};
/// let chord = PcChord::new([0, 2, 7, 9]).unwrap();
/// assert_eq!(render_chord_dashed(&chord), "C–G–D–A");
/// ```
///
/// For the pitch-class-set identity (ascending dashed note names), use
/// [`render_pcset_dashed`] instead.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{render_chord_dashed, PcChord};
///
/// let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
/// assert_eq!(render_chord_dashed(&cgda), "C–G–D–A");
///
/// let saddle = PcChord::new([0, 2, 6, 8]).unwrap();
/// assert_eq!(render_chord_dashed(&saddle), "C–F#–D–G#");
/// ```
///
/// [`BaseSpace`]: super::BaseSpace
#[must_use]
pub fn render_chord_dashed(chord: &PcChord) -> String {
    let Some(stack) = chord.quintal_stack() else {
        return render_pcset_dashed(chord);
    };
    stack
        .pitch_classes_in_stack_order()
        .iter()
        .map(|&pc| pc_to_note_name(pc))
        .collect::<Vec<_>>()
        .join("–")
}
