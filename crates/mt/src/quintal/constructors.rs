//! Constructors that build voiced chords from abstract PcChord + octave.

use super::error::QuintalError;
use super::types::{PcChord, VoicedChord};

/// Build the canonical quintal-root [`VoicedChord`] for a [`PcChord`].
///
/// The bottom voice is placed at MIDI pitch `12 * base_octave + bottom_pc`,
/// where `bottom_pc` is the first pitch class in the chord's selected quintal
/// stack. Here `base_octave` is a MIDI block index: it multiplies by 12 and
/// is distinct from scientific note-octave labels (where C4 is MIDI 60).
/// Intervals are stacked upward from there.
///
/// # Errors
///
/// Returns [`QuintalError::NoLegalStacking`] if the PcChord has no legal
/// quintal interval structure, or [`QuintalError::MidiPitchOutOfRange`] if a
/// computed physical pitch is outside MIDI 0..=127. The reported voice and
/// pitch identify the first invalid computed value; the requested MIDI block
/// and selected stacking are not changed to force success.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{quintal_root, PcChord};
///
/// let chord = PcChord::new([0, 2, 7, 9]).unwrap();
/// let voiced = quintal_root(&chord, 4).unwrap();
/// assert_eq!(voiced.pitches(), [48, 55, 62, 69]);
/// ```
pub fn quintal_root(pc_chord: &PcChord, base_octave: u8) -> Result<VoicedChord, QuintalError> {
    let (ordered, is) = pc_chord
        .legal_quintal_stacking()
        .ok_or(QuintalError::NoLegalStacking)?;

    let bottom_midi = 12i16 * i16::from(base_octave) + i16::from(ordered[0]);
    let pitches = [
        bottom_midi,
        bottom_midi + i16::from(is.0),
        bottom_midi + i16::from(is.0) + i16::from(is.1),
        bottom_midi + i16::from(is.0) + i16::from(is.1) + i16::from(is.2),
    ];
    VoicedChord::from_signed(pitches)
}
