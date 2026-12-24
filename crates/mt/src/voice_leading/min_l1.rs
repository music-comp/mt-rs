//! Optimal-assignment voice-leading distance for VoicedChords.

use crate::quintal::{l1_distance, VoicedChord};

/// Minimum voice-leading L1 distance between two four-voice chords.
///
/// Both carriers store ascending MIDI pitches. Uncrossing shows that
/// positional pairing attains the minimum absolute distance on these inputs.
/// The shared positional adapter computes the cost without changing registers.
pub fn min_voiced_chord_l1(a: &VoicedChord, b: &VoicedChord) -> u32 {
    l1_distance(a, b)
}
