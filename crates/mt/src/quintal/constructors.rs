//! Constructors that build voiced chords from abstract PcChord + octave.

use super::error::QuintalError;
use super::types::{PcChord, VoicedChord};

// All callers supply a MIDI root or a signed scientific octave (i8).
// Even three maximum byte steps fit in i16 for those roots.
pub(crate) fn physical_stack(root: i16, steps: [u8; 3]) -> [i16; 4] {
    let points =
        music_comp_discrete_maths::traversal::integrate(i64::from(root), steps.map(i64::from))
            .expect("bounded physical stack");
    let [a, b, c] = points.map(|p| i16::try_from(p).expect("bounded physical pitch"));
    [root, a, b, c]
}

// Map bounded provider placement failures into the existing musical error.
pub(crate) fn geometry_error(
    error: music_comp_discrete_maths::geometry::GeometryError,
) -> QuintalError {
    use music_comp_discrete_maths::geometry::GeometryError;
    match error {
        GeometryError::OutOfBounds { index, coordinate } => QuintalError::MidiPitchOutOfRange {
            voice: index,
            pitch: i16::try_from(coordinate).expect("bounded scientific octave fits i16"),
        },
        GeometryError::Cycle(_) => QuintalError::DuplicatePitchClasses,
        _ => unreachable!("valid anchor and MIDI bounds"),
    }
}

pub(crate) fn placed_stack(root: i16, steps: [u8; 3]) -> Result<VoicedChord, QuintalError> {
    let template = physical_stack(0, steps).map(i64::from);
    let pitches = music_comp_discrete_maths::geometry::align(template, 0, i64::from(root), 0..=127)
        .map_err(geometry_error)?;
    VoicedChord::from_signed(pitches.map(|p| p as i16))
}

// Both perspectives derive their representative from the quintal traversal.
pub(crate) fn pc_chord_to_voiced(chord: &PcChord) -> Option<VoicedChord> {
    let steps = chord.interval_structure()?.intervals();
    for start_pc in chord.pcs() {
        let pitches = physical_stack(48 + i16::from(start_pc), steps);
        if let Ok(voiced) = VoicedChord::from_signed(pitches) {
            if voiced.to_pc_chord().ok() == Some(*chord) {
                return Some(voiced);
            }
        }
    }
    None
}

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
    placed_stack(bottom_midi, is.intervals())
}
