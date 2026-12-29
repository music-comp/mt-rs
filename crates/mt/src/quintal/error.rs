use std::error;
use std::fmt;

/// An error arising from quintal chord construction or validation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuintalError {
    /// A pitch class value was outside the valid range 0..=11.
    PitchClassOutOfRange(u8),
    /// Two or more input entries represent the same pitch class.
    DuplicatePitchClasses,
    /// The input slice had the wrong number of elements (expected 4).
    WrongCardinality(usize),
    /// A computed physical MIDI pitch is outside 0..=127.
    MidiPitchOutOfRange { voice: usize, pitch: i16 },
    /// MIDI pitches were not in strictly ascending order.
    NotAscending,
    /// The pitch-class chord has no legal quintal stacking.
    NoLegalStacking,
}

impl fmt::Display for QuintalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            QuintalError::PitchClassOutOfRange(pc) => {
                write!(f, "pitch class out of range: {} (must be 0..=11)", pc)
            }
            QuintalError::DuplicatePitchClasses => {
                write!(f, "duplicate pitch classes")
            }
            QuintalError::WrongCardinality(n) => {
                write!(f, "expected 4 pitch-class entries, got {}", n)
            }
            QuintalError::MidiPitchOutOfRange { voice, pitch } => write!(
                f,
                "MIDI pitch out of range at voice {}: {} (must be 0..=127)",
                voice, pitch
            ),
            QuintalError::NotAscending => {
                write!(f, "pitches must be in strictly ascending order")
            }
            QuintalError::NoLegalStacking => {
                write!(f, "pitch-class chord has no legal quintal stacking")
            }
        }
    }
}

impl error::Error for QuintalError {}
