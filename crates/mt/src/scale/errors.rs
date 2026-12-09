use crate::interval::IntervalError;
use crate::note::NoteError;
use crate::scale::{Mode, ScaleType};
use std::error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScaleError {
    /// A scale interval recipe could not be constructed.
    InvalidInterval,
    /// No mode was recognized in a scale expression.
    ModeFromRegex,
    /// A scale expression did not match the accepted grammar.
    InvalidRegex,
    /// A named mode is not valid for this scale type.
    IncompatibleMode { scale_type: ScaleType, mode: Mode },
    /// Scale-note production failed.
    Note(NoteError),
}

impl fmt::Display for ScaleError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ScaleError::InvalidInterval => {
                write!(f, "cannot determine scale intervals")
            }
            ScaleError::ModeFromRegex => write!(f, "cannot determine mode"),
            ScaleError::InvalidRegex => write!(f, "invalid scale regex"),
            ScaleError::IncompatibleMode { scale_type, mode } => {
                write!(
                    f,
                    "mode {} is incompatible with scale type {}",
                    mode, scale_type
                )
            }
            ScaleError::Note(error) => write!(f, "{}", error),
        }
    }
}

impl error::Error for ScaleError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Note(error) => Some(error),
            _ => None,
        }
    }
}

impl From<regex::Error> for ScaleError {
    fn from(_: regex::Error) -> Self {
        ScaleError::ModeFromRegex
    }
}

impl From<NoteError> for ScaleError {
    fn from(error: NoteError) -> Self {
        ScaleError::Note(error)
    }
}

impl From<IntervalError> for ScaleError {
    fn from(_: IntervalError) -> Self {
        ScaleError::InvalidInterval
    }
}
