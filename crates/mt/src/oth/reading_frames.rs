//! Finite and cyclic readings of positions in a generating stack.

use super::{DyadSpace, PcDyad, SequenceError};
use crate::quintal::PcChord;
use music_comp_discrete_maths::{cyclic::index_orbits, sequence::finite_groups};
use std::num::NonZeroUsize;

/// A generated dyad and its source note positions in traversal order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexedDyad {
    /// Positions in the generating stack.
    pub indices: [usize; 2],
    /// Unordered pitch classes at those positions.
    pub dyad: PcDyad,
}

/// One reading of a generating stack, with its boundaries and comparisons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingFrame {
    /// Generated dyads in traversal order.
    pub pairs: Vec<IndexedDyad>,
    /// Unpaired source positions in original order.
    pub leftovers: Vec<usize>,
    /// Chords for consecutive pairs, including failures. Cyclic frames close once.
    pub chords: Vec<Option<PcChord>>,
}

fn validate(pitches: &[u8]) -> Result<(), SequenceError> {
    for (index, &value) in pitches.iter().enumerate() {
        if value > 11 {
            return Err(SequenceError::Pitch { index, value });
        }
    }
    Ok(())
}

fn indexed(pitches: &[u8], indices: [usize; 2]) -> Result<IndexedDyad, SequenceError> {
    let dyad =
        PcDyad::new(indices.map(|i| pitches[i])).map_err(|_| SequenceError::Pair { indices })?;
    Ok(IndexedDyad { indices, dyad })
}

impl DyadSpace {
    fn frame(&self, pairs: Vec<IndexedDyad>, leftovers: Vec<usize>, cyclic: bool) -> ReadingFrame {
        let mut chords: Vec<_> = pairs
            .windows(2)
            .map(|p| self.chord(p[0].dyad, p[1].dyad))
            .collect();
        if cyclic {
            if let (Some(first), Some(last)) = (pairs.first(), pairs.last()) {
                chords.push(self.chord(last.dyad, first.dyad));
            }
        }
        ReadingFrame {
            pairs,
            leftovers,
            chords,
        }
    }

    /// Read both offsets of a finite stack without wrapping.
    ///
    /// # Errors
    /// Returns Pitch for the first out-of-range source pitch, including
    /// leftovers, or Pair for the first unformable pair in frame order.
    pub fn reading_frames(&self, pitches: &[u8]) -> Result<Vec<ReadingFrame>, SequenceError> {
        validate(pitches)?;
        let mut frames = Vec::new();
        for offset in 0..2 {
            let groups = finite_groups(
                pitches.len(),
                NonZeroUsize::new(2).expect("positive constant"),
                offset,
            );
            let pairs = groups
                .groups
                .into_iter()
                .map(|r| indexed(pitches, [r.start, r.start + 1]))
                .collect::<Result<Vec<_>, _>>()?;
            let leftovers = groups.leading.chain(groups.trailing).collect();
            frames.push(self.frame(pairs, leftovers, false));
        }
        Ok(frames)
    }

    /// Read each orbit of dyad starts under a cyclic two-position shift.
    ///
    /// # Errors
    /// Returns Pitch for the first out-of-range pitch, or Pair for the
    /// first unformable pair in orbit order.
    pub fn cyclic_reading_frames(
        &self,
        pitches: &[u8],
    ) -> Result<Vec<ReadingFrame>, SequenceError> {
        validate(pitches)?;
        let len = pitches.len();
        index_orbits(len, 2)
            .into_iter()
            .map(|orbit| {
                let pairs = orbit
                    .into_iter()
                    .map(|i| {
                        let next = if i == len - 1 { 0 } else { i + 1 };
                        indexed(pitches, [i, next])
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(self.frame(pairs, Vec::new(), true))
            })
            .collect()
    }
}
