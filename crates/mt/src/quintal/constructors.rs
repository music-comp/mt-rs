//! Constructors that build voiced chords from abstract PcChord + octave.

use super::error::QuintalError;
use super::types::{PcChord, VoicedChord};

/// Build the canonical quintal-root [`VoicedChord`] for a [`PcChord`].
///
/// The bottom voice is placed at scientific MIDI pitch
/// `12 * (base_octave + 1) + bottom_pc`, where `bottom_pc` is the first pitch
/// class in the chord's selected quintal stack. Thus octave `4` places C at
/// MIDI 60, and octave `-1` covers MIDI pitches 0 through 11. Intervals are
/// stacked upward from the selected bottom pitch class.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{quintal_root, PcChord};
///
/// let chord = PcChord::new([0, 2, 7, 9]).unwrap();
/// let voiced = quintal_root(&chord, 4).unwrap();
/// assert_eq!(voiced.pitches(), [60, 67, 74, 81]);
/// assert_eq!(quintal_root(&chord, -1).unwrap().pitches(), [0, 7, 14, 21]);
/// ```
///
/// # Errors
///
/// Returns [`QuintalError::NoLegalStacking`] if the PcChord has no legal
/// quintal interval structure, or [`QuintalError::MidiPitchOutOfRange`] if a
/// computed physical pitch is outside MIDI 0..=127. The reported voice and
/// pitch identify the first invalid computed value; the signed scientific
/// octave and selected stacking are not changed to force success.
///
pub fn quintal_root(pc_chord: &PcChord, base_octave: i8) -> Result<VoicedChord, QuintalError> {
    let (ordered, is) = pc_chord
        .legal_quintal_stacking()
        .ok_or(QuintalError::NoLegalStacking)?;

    let bottom_midi = 12i16 * (i16::from(base_octave) + 1) + i16::from(ordered[0]);
    let pitches = [
        bottom_midi,
        bottom_midi + i16::from(is.0),
        bottom_midi + i16::from(is.0) + i16::from(is.1),
        bottom_midi + i16::from(is.0) + i16::from(is.1) + i16::from(is.2),
    ];
    VoicedChord::from_signed(pitches)
}
