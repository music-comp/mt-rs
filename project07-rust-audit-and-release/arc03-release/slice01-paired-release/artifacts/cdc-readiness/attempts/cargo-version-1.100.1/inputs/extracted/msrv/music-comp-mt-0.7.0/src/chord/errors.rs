use crate::note::NoteError;
use std::error;
use std::fmt;

/// An error while parsing a chord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChordError {
    /// A chord expression did not match the accepted grammar.
    InvalidRegex,
    /// A named note in the chord was invalid.
    InvalidNote(String),
    /// The supplied interval pattern has no named chord kind.
    UnknownIntervalPattern(Vec<u8>),
    /// Chord-note production failed.
    Note(NoteError),
}

impl fmt::Display for ChordError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ChordError::InvalidRegex => write!(f, "invalid regex"),
            ChordError::InvalidNote(note) => write!(f, "invalid note: {}", note),
            ChordError::UnknownIntervalPattern(intervals) => {
                write!(f, "unknown chord interval pattern: {:?}", intervals)
            }
            ChordError::Note(error) => write!(f, "{}", error),
        }
    }
}

impl error::Error for ChordError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Note(error) => Some(error),
            _ => None,
        }
    }
}

impl From<NoteError> for ChordError {
    fn from(error: NoteError) -> Self {
        ChordError::Note(error)
    }
}

impl From<regex::Error> for ChordError {
    fn from(_: regex::Error) -> Self {
        ChordError::InvalidRegex
    }
}
