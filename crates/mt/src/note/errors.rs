use crate::note::Pitch;
use std::error;
use std::fmt;

/// An error caused when parsing a note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteError {
    /// The pitch text could not be parsed.
    InvalidPitch,
    /// The symbolic coordinate lies outside the MIDI range.
    MidiPitchOutOfRange { absolute_semitones: i32 },
    /// The selected spelling cannot represent the requested written coordinate.
    UnrepresentableNote {
        pitch: Pitch,
        absolute_semitones: i32,
    },
}

impl fmt::Display for NoteError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::InvalidPitch => write!(f, "invalid pitch class"),
            Self::MidiPitchOutOfRange { absolute_semitones } => {
                write!(
                    f,
                    "absolute semitone {} is outside MIDI range 0..=127",
                    absolute_semitones
                )
            }
            Self::UnrepresentableNote {
                pitch,
                absolute_semitones,
            } => write!(
                f,
                "pitch {} cannot represent absolute semitone {} in a written octave",
                pitch, absolute_semitones
            ),
        }
    }
}

impl error::Error for NoteError {}

impl From<regex::Error> for NoteError {
    fn from(_: regex::Error) -> Self {
        NoteError::InvalidPitch
    }
}
