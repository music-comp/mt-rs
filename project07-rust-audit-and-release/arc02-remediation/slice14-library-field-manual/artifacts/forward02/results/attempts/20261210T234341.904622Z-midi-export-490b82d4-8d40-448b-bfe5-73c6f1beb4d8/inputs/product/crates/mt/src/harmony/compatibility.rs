use crate::chord::Chord;
use crate::note::Pitch;
use crate::scale::{Mode, Scale};

/// Find all scales whose pitch-class set contains all chord tones.
/// Results sorted by scale size (smallest first).
pub fn compatible_scales(chord: &Chord) -> Vec<(Pitch, Mode)> {
    let chord_pitches: Vec<Pitch> = chord
        .pitch_classes_in_chord_order()
        .into_iter()
        .map(Pitch::from_u8)
        .collect();
    Scale::identify(&chord_pitches)
}
