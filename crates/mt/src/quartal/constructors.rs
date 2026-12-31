//! Quartal-native constructors for building chords from stacked fourths.
//!
//! These functions let you think in quartal terms (root + fourths upward)
//! rather than converting from quintal voicings after the fact.

use crate::quintal::{BaseSpace, PcChord};

use super::conversion::pc_chord_quartal_intervals;
use super::error::QuartalError;
use super::types::{QuartalIntervalStructure, QuartalVoicedChord};

/// Build a [`PcChord`] by stacking fourths upward from a root pitch class.
///
/// The three upward steps must each span 4, 5 or 6 semitones and visit
/// four distinct pitch classes. The result is sorted. To keep stack
/// order, use [`super::PcStack::from_intervals`] with [`super::StackKind::Quartal`].
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::from_stacked_fourths;
///
/// // Ordered PCs [9,2,7,0] project to sorted set [0,2,7,9]
/// let chord = from_stacked_fourths(9, &[5, 5, 5]).unwrap();
/// assert_eq!(chord.pcs(), [0, 2, 7, 9]);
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
    for &step in intervals {
        if !(4..=6).contains(&step) {
            return Err(QuartalError::IllegalInterval(step));
        }
    }
    let steps: [u8; 3] = intervals.try_into().expect("validated interval count");
    let stack =
        crate::quintal::PcStack::from_intervals(crate::quintal::StackKind::Quartal, root_pc, steps)
            .map_err(|error| match error {
                crate::quintal::StackError::DuplicatePitchClasses => {
                    QuartalError::DuplicatePitchClasses
                }
                other => QuartalError::StackValidation(other),
            })?;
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
/// [`QuartalError::IllegalInterval`] if an interval is outside {4, 5, 6}, or
/// [`QuartalError::MidiPitchOutOfRange`] for the first computed voice outside
/// MIDI 0..=127. The absolute root is retained; it is not octave-shifted.
pub fn from_stacked_fourths_voiced(
    root_pitch: u8,
    intervals: &[u8],
) -> Result<QuartalVoicedChord, QuartalError> {
    if intervals.len() != 3 {
        return Err(QuartalError::WrongIntervalCount(intervals.len()));
    }
    for &step in intervals {
        if !(4..=6).contains(&step) {
            return Err(QuartalError::IllegalInterval(step));
        }
    }
    let gaps: [u8; 3] = intervals.try_into().expect("validated interval count");
    let voiced = crate::quintal::placed_stack(
        i16::from(root_pitch),
        gaps.map(|s| crate::quintal::StackKind::Quartal.step(s)),
    )?;
    Ok(QuartalVoicedChord::from_voiced(voiced))
}

/// Return the pitch-class set of a tetrad built in perfect fourths.
///
/// The [`PcChord`] retains neither the root nor the order of the stack.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::pure_quartal_tetrad;
///
/// // Ordered PCs [0,5,10,3] project to sorted set [0,3,5,10]
/// let chord = pure_quartal_tetrad(0);
/// assert_eq!(chord.pcs(), [0, 3, 5, 10]);
/// ```
///
/// # Panics
///
/// Panics if `root_pc > 11`. Use [`from_stacked_fourths`] for fallible
/// construction.
pub fn pure_quartal_tetrad(root_pc: u8) -> PcChord {
    from_stacked_fourths(root_pc, &[5, 5, 5]).expect("a quartal tetrad requires root_pc in 0..=11")
}

/// Compatibility name for [`pure_quartal_tetrad`]. Returns a sorted [`PcChord`].
///
/// # Panics
///
/// Panics if `root_pc > 11`.
pub use pure_quartal_tetrad as pure_quartal_stack;

/// Build the quartal-root [`QuartalVoicedChord`] derived from a [`PcChord`]'s
/// selected quintal stack.
///
/// The returned physical MIDI voices ascend from the selected quintal stack's
/// final PC in the reversed, complementary modular steps. `base_octave` is a
/// signed scientific octave: the bottom voice is `12 * (base_octave + 1)` plus
/// its selected pitch class. Thus octave `4` places C at MIDI 60, and octave
/// `-1` covers MIDI pitches 0 through 11.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{quartal_root, PcChord};
///
/// let chord = PcChord::new([0, 2, 7, 9]).unwrap();
/// let voiced = quartal_root(&chord, 4).unwrap();
/// assert_eq!(voiced.pitches(), [69, 74, 79, 84]);
/// assert_eq!(quartal_root(&chord, -1).unwrap().pitches(), [9, 14, 19, 24]);
/// ```
///
/// # Errors
///
/// Returns [`QuartalError::NoLegalStacking`] if the PcChord has no legal
/// quintal stacking (from which the quartal stacking is derived), or
/// [`QuartalError::MidiPitchOutOfRange`] for the first computed voice outside
/// MIDI 0..=127. The selected stack and scientific octave are preserved.
///
pub fn quartal_root(
    pc_chord: &PcChord,
    base_octave: i8,
) -> Result<QuartalVoicedChord, QuartalError> {
    let stack = pc_chord
        .quartal_stack_from_quintal()
        .ok_or(QuartalError::NoLegalStacking)?;

    let quartal_bottom_pc = stack.pitch_classes_in_stack_order()[0];
    let steps = stack.steps();
    let root_midi = 12i16 * (i16::from(base_octave) + 1) + i16::from(quartal_bottom_pc);
    let voiced = crate::quintal::placed_stack(root_midi, steps)?;
    Ok(QuartalVoicedChord::from_voiced(voiced))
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
/// use music_comp_mt::quartal::{pure_quartal_tetrad, quartal_neighbors, BaseSpace};
///
/// let space = BaseSpace::new();
/// let chord = pure_quartal_tetrad(0);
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
