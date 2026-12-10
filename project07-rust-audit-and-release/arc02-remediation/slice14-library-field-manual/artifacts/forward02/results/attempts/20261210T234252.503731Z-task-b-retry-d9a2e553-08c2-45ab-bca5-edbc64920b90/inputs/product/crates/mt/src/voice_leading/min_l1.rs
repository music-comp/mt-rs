//! Optimal-assignment voice-leading distance for VoicedChords.

use crate::quintal::VoicedChord;

const PERMS: [[usize; 4]; 24] = [
    [0, 1, 2, 3],
    [0, 1, 3, 2],
    [0, 2, 1, 3],
    [0, 2, 3, 1],
    [0, 3, 1, 2],
    [0, 3, 2, 1],
    [1, 0, 2, 3],
    [1, 0, 3, 2],
    [1, 2, 0, 3],
    [1, 2, 3, 0],
    [1, 3, 0, 2],
    [1, 3, 2, 0],
    [2, 0, 1, 3],
    [2, 0, 3, 1],
    [2, 1, 0, 3],
    [2, 1, 3, 0],
    [2, 3, 0, 1],
    [2, 3, 1, 0],
    [3, 0, 1, 2],
    [3, 0, 2, 1],
    [3, 1, 0, 2],
    [3, 1, 2, 0],
    [3, 2, 0, 1],
    [3, 2, 1, 0],
];

/// Minimum voice-leading L1 distance between two 4-voice chords.
///
/// Finds the voice assignment (permutation) that minimizes the sum of
/// absolute semitone movements. Because both chords are stored in ascending
/// MIDI order, rank pairing is already optimal and this equals the positional
/// distance from [`crate::quintal::l1_distance`].
///
/// # Relation to `quintal::l1_distance`
///
/// [`crate::quintal::l1_distance`] matches voices by array position
/// (voice 0 to voice 0, etc.). For any two valid `VoicedChord` values, both
/// arrays are strictly ascending, so the one-dimensional uncrossing
/// inequality proves that this positional assignment has minimum total
/// absolute movement. This function retains its existing bounded 24-
/// permutation implementation.
pub fn min_voiced_chord_l1(a: &VoicedChord, b: &VoicedChord) -> u32 {
    let mut best = u32::MAX;
    for perm in &PERMS {
        let dist: u32 = (0..4)
            .map(|i| a.pitches()[i].abs_diff(b.pitches()[perm[i]]) as u32)
            .sum();
        if dist < best {
            best = dist;
        }
    }
    best
}
