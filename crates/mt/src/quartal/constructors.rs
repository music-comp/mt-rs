//! Quartal-native constructors for building chords from stacked fourths.
//!
//! These functions let you think in quartal terms (root + fourths upward)
//! rather than converting from quintal voicings after the fact.

use crate::quintal::{BaseSpace, PcChord, PcStack, StackKind};

use super::conversion::pc_chord_quartal_intervals;
use super::error::QuartalError;
use super::types::{QuartalIntervalStructure, QuartalVoicedChord};

/// Build a [`PcChord`] by stacking fourths upward from a root pitch class.
///
/// Each interval must be in {4, 5, 6} (diminished, perfect, or augmented
/// fourth). Exactly 3 intervals are required to produce a 4-note chord.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::from_stacked_fourths;
///
/// // Ordered PCs [9,2,7,0] project to sorted set [0,2,7,9]
/// let chord = from_stacked_fourths(9, &[5, 5, 5]).unwrap();
/// assert_eq!(chord.pcs, [0, 2, 7, 9]);
/// ```
///
/// # Errors
///
/// Returns [`QuartalError::PitchClassOutOfRange`] if `root_pc > 11`,
/// [`QuartalError::WrongIntervalCount`] if the slice length is not 3,
/// [`QuartalError::IllegalInterval`] if any interval is outside {4, 5, 6},
/// or [`QuartalError::DuplicatePitchClasses`] if stacking produces
/// duplicate pitch classes mod 12.
pub fn from_stacked_fourths(root_pc: u8, intervals: &[u8]) -> Result<PcChord, QuartalError> {
    if root_pc > 11 {
        return Err(QuartalError::PitchClassOutOfRange(root_pc));
    }
    if intervals.len() != 3 {
        return Err(QuartalError::WrongIntervalCount(intervals.len()));
    }
    let stack = PcStack::from_intervals(
        StackKind::Quartal,
        root_pc,
        [intervals[0], intervals[1], intervals[2]],
    )?;
    Ok(stack.to_pc_chord())
}

/// Build a [`QuartalVoicedChord`] by stacking fourths upward from a root
/// MIDI pitch.
///
/// Each interval must be in {4, 5, 6} (diminished, perfect, or augmented
/// fourth). Exactly 3 intervals are required. The resulting pitches store
/// absolute MIDI values; their physical upward gaps equal the supplied
/// intervals.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::from_stacked_fourths_voiced;
///
/// // MIDI pitches [57, 62, 67, 72]
/// let chord = from_stacked_fourths_voiced(57, &[5, 5, 5]).unwrap();
/// assert_eq!(chord.pitches(), [57, 62, 67, 72]);
/// ```
///
/// # Errors
///
/// Returns [`QuartalError::WrongIntervalCount`] if the slice length is not 3,
/// or [`QuartalError::IllegalInterval`] if any interval is outside {4, 5, 6}.
pub fn from_stacked_fourths_voiced(
    root_pitch: u8,
    intervals: &[u8],
) -> Result<QuartalVoicedChord, QuartalError> {
    if intervals.len() != 3 {
        return Err(QuartalError::WrongIntervalCount(intervals.len()));
    }
    PcStack::from_intervals(
        StackKind::Quartal,
        root_pitch % 12,
        [intervals[0], intervals[1], intervals[2]],
    )?;

    let pitches = [
        root_pitch,
        root_pitch + intervals[0],
        root_pitch + intervals[0] + intervals[1],
        root_pitch + intervals[0] + intervals[1] + intervals[2],
    ];
    QuartalVoicedChord::new(pitches)
}

/// Build a [`PcChord`] from three stacked perfect fourths (5, 5, 5).
///
/// This is a convenience wrapper around [`from_stacked_fourths`] for the
/// most common quartal voicing.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::pure_quartal_stack;
///
/// // Ordered PCs [0,5,10,3] project to sorted set [0,3,5,10]
/// let chord = pure_quartal_stack(0);
/// assert_eq!(chord.pcs, [0, 3, 5, 10]);
/// ```
///
/// # Panics
///
/// Panics if `root_pc > 11`. Use [`from_stacked_fourths`] for fallible
/// construction.
pub fn pure_quartal_stack(root_pc: u8) -> PcChord {
    from_stacked_fourths(root_pc, &[5, 5, 5])
        .expect("pure_quartal_stack requires root_pc in 0..=11")
}

/// Build the quartal-root [`QuartalVoicedChord`] derived from a [`PcChord`]'s
/// selected quintal stack.
///
/// The returned physical MIDI voices ascend from the selected quintal stack's
/// final PC in the reversed, complementary modular steps. `base_octave` is a
/// MIDI block index multiplied by 12, not a scientific note-octave label
/// (where C4 is MIDI 60).
///
/// # Errors
///
/// Returns [`QuartalError::NoLegalStacking`] if the PcChord has no legal
/// quintal stacking (from which the quartal stacking is derived).
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{quartal_root, PcChord};
///
/// let chord = PcChord::new([0, 2, 7, 9]).unwrap();
/// let voiced = quartal_root(&chord, 4).unwrap();
/// assert_eq!(voiced.pitches(), [57, 62, 67, 72]);
/// ```
pub fn quartal_root(
    pc_chord: &PcChord,
    base_octave: u8,
) -> Result<QuartalVoicedChord, QuartalError> {
    let stack = pc_chord
        .quartal_stack_from_quintal()
        .ok_or(QuartalError::NoLegalStacking)?;

    let quartal_bottom_pc = stack.pitch_classes_in_stack_order()[0];
    let [qi1, qi2, qi3] = stack.intervals_upward_mod12();

    let root_midi = 12u16 * base_octave as u16 + quartal_bottom_pc as u16;
    from_stacked_fourths_voiced(root_midi as u8, &[qi1, qi2, qi3])
}

/// Return the neighbors of a chord in the base space, paired with their
/// quartal interval structures.
///
/// Each neighbor is returned as `(PcChord, Option<QuartalIntervalStructure>)`.
/// The quartal interval structure is `Some` for all legal quartal chords
/// (which all chords in the base space are).
///
/// Returns an empty `Vec` if the chord is not in the base space.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{pure_quartal_stack, quartal_neighbors, BaseSpace};
///
/// let space = BaseSpace::new();
/// let chord = pure_quartal_stack(0);
/// let neighbors = quartal_neighbors(&chord, &space);
/// assert!(!neighbors.is_empty());
/// ```
pub fn quartal_neighbors(
    chord: &PcChord,
    space: &BaseSpace,
) -> Vec<(PcChord, Option<QuartalIntervalStructure>)> {
    let mut result = Vec::new();
    if let Some(neighbor_indices) = space.neighbors(chord) {
        for &idx in neighbor_indices {
            let neighbor = space.chords()[idx];
            let qis = pc_chord_quartal_intervals(&neighbor);
            result.push((neighbor, qis));
        }
    }
    result
}
