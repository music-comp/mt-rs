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
    use music_comp_discrete_maths::optimisation::{rank_assignment, AssignmentError};

    let source: Vec<_> = from
        .iter()
        .map(|n| i64::from(n.absolute_semitones()))
        .collect();
    let target: Vec<_> = to
        .iter()
        .map(|n| i64::from(n.absolute_semitones()))
        .collect();
    let assignment = rank_assignment(&source, &target).map_err(|error| match error {
        AssignmentError::LengthMismatch { from, to } => {
            VoiceLeadingError::LengthMismatch { from, to }
        }
        AssignmentError::CostOverflow => VoiceLeadingError::DistanceOverflow,
    })?;
    let movements = assignment
        .target_indices()
        .iter()
        .enumerate()
        .map(|(i, &j)| {
            // Note coordinates bound their signed difference to ±3326.
            let semitones = to[j].absolute_semitones() - from[i].absolute_semitones();
            VoiceMovement {
                from: from[i].clone(),
                to: to[j].clone(),
                semitones,
            }
        })
        .collect();
    Ok(VoiceLeading {
        movements,
        total_distance: assignment.total_cost(),
    })
}
