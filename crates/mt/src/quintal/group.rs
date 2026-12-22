//! T/I group operations on quintal pitch-class chords.
//!
//! The T/I group consists of 24 operations: 12 transpositions T_0 through T_11
//! and 12 inversion-transpositions I_0 through I_11. These operations act on
//! pitch-class sets and preserve set cardinality.

use super::PcChord;
use crate::set_class::{cyclic_set, pitch_classes};

fn chord(set: music_comp_discrete_maths::finite::CyclicSet) -> PcChord {
    let points: [u8; 4] = pitch_classes(set.points())
        .try_into()
        .expect("four distinct pitch classes");
    PcChord::new(points).expect("canonical action preserves four distinct pitch classes")
}

/// Transpose all pitch classes by `n` semitones mod 12.
pub fn transpose(source: &PcChord, n: u8) -> PcChord {
    chord(cyclic_set(source.pcs()).translated(i64::from(n)))
}

/// Invert each pitch class about zero.
pub fn invert(source: &PcChord) -> PcChord {
    chord(cyclic_set(source.pcs()).reflected(0))
}

/// Apply inversion followed by transposition by `n`.
pub fn invert_transpose(source: &PcChord, n: u8) -> PcChord {
    chord(cyclic_set(source.pcs()).reflected(i64::from(n)))
}

/// Compute the sorted distinct T/I images of a chord.
pub fn orbit(source: &PcChord) -> Vec<PcChord> {
    cyclic_set(source.pcs())
        .orbit()
        .into_iter()
        .map(chord)
        .collect()
}
