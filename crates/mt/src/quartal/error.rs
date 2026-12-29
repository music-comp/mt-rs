use std::error;
use std::fmt;

use crate::quintal::{QuintalError, StackError};

/// An error arising from quartal chord construction or validation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum QuartalError {
    /// An interval value was outside the legal quartal range {4, 5, 6}.
    IllegalInterval(u8),
    /// The wrong number of intervals was provided (expected 3).
    WrongIntervalCount(usize),
    /// MIDI pitches were not in strictly ascending order.
    NotAscending,
    /// The pitch class set contains duplicate values (mod 12).
    DuplicatePitchClasses,
    /// A pitch class value was outside the valid range 0..=11.
    PitchClassOutOfRange(u8),
    /// The pitch-class chord has no legal quartal stacking.
    NoLegalStacking,
    /// A computed physical MIDI pitch is outside 0..=127.
    MidiPitchOutOfRange { voice: usize, pitch: i16 },
    /// The input collection had the wrong number of values.
    WrongCardinality(usize),
    /// A checked generic stack operation failed.
    StackValidation(StackError),
}

impl fmt::Display for QuartalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            QuartalError::IllegalInterval(i) => {
                write!(f, "illegal quartal interval: {} (must be 4, 5, or 6)", i)
            }
            QuartalError::WrongIntervalCount(n) => {
                write!(f, "wrong interval count: expected 3, got {}", n)
            }
            QuartalError::NotAscending => {
                write!(f, "pitches must be in strictly ascending order")
            }
            QuartalError::DuplicatePitchClasses => {
                write!(f, "duplicate pitch classes")
            }
            QuartalError::PitchClassOutOfRange(pc) => {
                write!(f, "pitch class out of range: {} (must be 0..=11)", pc)
            }
            QuartalError::NoLegalStacking => {
                write!(f, "pitch-class chord has no legal quartal stacking")
            }
            QuartalError::MidiPitchOutOfRange { voice, pitch } => write!(
                f,
                "MIDI pitch out of range at voice {}: {} (must be 0..=127)",
                voice, pitch
            ),
            QuartalError::WrongCardinality(n) => {
                write!(f, "expected 4 pitch-class entries, got {}", n)
            }
            QuartalError::StackValidation(error) => write!(f, "stack validation failed: {error}"),
        }
    }
}

impl error::Error for QuartalError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::StackValidation(error) => Some(error),
            _ => None,
        }
    }
}

impl From<QuintalError> for QuartalError {
    fn from(e: QuintalError) -> Self {
        match e {
            QuintalError::PitchClassOutOfRange(pc) => QuartalError::PitchClassOutOfRange(pc),
            QuintalError::DuplicatePitchClasses => QuartalError::DuplicatePitchClasses,
            QuintalError::WrongCardinality(n) => QuartalError::WrongCardinality(n),
            QuintalError::MidiPitchOutOfRange { voice, pitch } => {
                QuartalError::MidiPitchOutOfRange { voice, pitch }
            }
            QuintalError::NotAscending => QuartalError::NotAscending,
            QuintalError::NoLegalStacking => QuartalError::NoLegalStacking,
        }
    }
}

impl From<StackError> for QuartalError {
    fn from(error: StackError) -> Self {
        Self::StackValidation(error)
    }
}
