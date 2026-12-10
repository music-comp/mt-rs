mod min_l1;

pub use min_l1::min_voiced_chord_l1;

use crate::note::Note;
use std::error::Error;
use std::fmt;

/// A single voice movement from one note to another.
///
/// This is a passive data record. Deserialization preserves its supplied
/// fields and does not rederive the movement from its notes.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VoiceMovement {
    pub from: Note,
    pub to: Note,
    /// Signed semitone distance (positive=up, negative=down).
    pub semitones: i16,
}

/// The result of a voice-leading calculation.
///
/// This is a passive data record. Deserialization preserves its supplied
/// movements and total; it does not recompute or validate their relationship.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VoiceLeading {
    pub movements: Vec<VoiceMovement>,
    /// Sum of absolute semitone movements across all voices.
    pub total_distance: u64,
}

/// A recoverable error from generic voice assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceLeadingError {
    /// The two note slices have different voice counts.
    LengthMismatch { from: usize, to: usize },
    /// The accumulated total distance exceeded `u64`.
    DistanceOverflow,
}

impl fmt::Display for VoiceLeadingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { from, to } => {
                write!(f, "voice counts differ: from {from}, to {to}")
            }
            Self::DistanceOverflow => write!(f, "voice-leading total distance exceeds u64"),
        }
    }
}

impl Error for VoiceLeadingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }
}

/// Find an exact minimum-cost assignment between equal-length note slices.
///
/// Notes are compared by their full signed [`Note::absolute_semitones`] sound
/// coordinate, without reducing to pitch class or requiring MIDI range. The
/// result is in the original `from` slice order and preserves the exact note
/// spellings. Ties are resolved by sorting each side lexicographically by
/// `(sound, original index)` and pairing equal ranks. This gives deterministic
/// output while retaining distinct enharmonic notes.
///
/// The one-dimensional absolute-distance optimum is obtained by rank pairing,
/// in `O(n log n)` time and `O(n)` additional storage. Movements use `i16` and
/// the checked sum uses `u64`.
///
/// # Errors
///
/// Returns [`VoiceLeadingError::LengthMismatch`] when the slice lengths
/// differ. Returns [`VoiceLeadingError::DistanceOverflow`] if the checked
/// total cannot be represented by `u64`.
pub fn minimal_movement(from: &[Note], to: &[Note]) -> Result<VoiceLeading, VoiceLeadingError> {
    if from.len() != to.len() {
        return Err(VoiceLeadingError::LengthMismatch {
            from: from.len(),
            to: to.len(),
        });
    }

    if from.is_empty() {
        return Ok(VoiceLeading {
            movements: Vec::new(),
            total_distance: 0,
        });
    }

    let mut source_ranks: Vec<(i16, usize)> = from
        .iter()
        .enumerate()
        .map(|(index, note)| (note.absolute_semitones(), index))
        .collect();
    let mut target_ranks: Vec<(i16, usize)> = to
        .iter()
        .enumerate()
        .map(|(index, note)| (note.absolute_semitones(), index))
        .collect();
    source_ranks.sort_unstable();
    target_ranks.sort_unstable();

    let mut assignments = vec![0usize; from.len()];
    for ((_, source_index), (_, target_index)) in source_ranks.into_iter().zip(target_ranks) {
        assignments[source_index] = target_index;
    }

    let mut movements = Vec::with_capacity(from.len());
    let mut total_distance = 0u64;
    for (source_index, &target_index) in assignments.iter().enumerate() {
        let source_sound = from[source_index].absolute_semitones();
        let target_sound = to[target_index].absolute_semitones();
        // The Note representation bounds every difference to ±3326.
        let semitones = target_sound - source_sound;
        total_distance = checked_add_distance(total_distance, semitones.unsigned_abs())?;
        movements.push(VoiceMovement {
            from: from[source_index].clone(),
            to: to[target_index].clone(),
            semitones,
        });
    }

    Ok(VoiceLeading {
        movements,
        total_distance,
    })
}

fn checked_add_distance(total: u64, distance: u16) -> Result<u64, VoiceLeadingError> {
    total
        .checked_add(u64::from(distance))
        .ok_or(VoiceLeadingError::DistanceOverflow)
}

#[cfg(test)]
mod tests {
    use super::{checked_add_distance, VoiceLeadingError};

    #[test]
    fn assignment_contract_checked_add_distance() {
        assert_eq!(checked_add_distance(u64::MAX - 1, 1), Ok(u64::MAX));
        assert_eq!(checked_add_distance(u64::MAX, 0), Ok(u64::MAX));
        assert_eq!(
            checked_add_distance(u64::MAX, 1),
            Err(VoiceLeadingError::DistanceOverflow)
        );
    }
}
