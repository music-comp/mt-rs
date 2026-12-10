use crate::chord::errors::ChordError;
use regex::{Match, Regex};
use std::sync::LazyLock;
use strum_macros::Display;

static NUMBER_REGEXES: LazyLock<Vec<(Regex, Number)>> = LazyLock::new(|| {
    use Number::*;
    vec![
        (Regex::new("(?i)(triad)").unwrap(), Triad),
        // This must precede Seventh because its existing token contains that word.
        (Regex::new(r"(?i)(major\s*seventh)").unwrap(), MajorSeventh),
        (Regex::new("(?i)(seventh)").unwrap(), Seventh),
        (Regex::new("(?i)(ninth)").unwrap(), Ninth),
        (Regex::new("(?i)(eleventh)").unwrap(), Eleventh),
        (Regex::new("(?i)(thirteenth)").unwrap(), Thirteenth),
    ]
});

/// The superscript number after a chord.
#[derive(Display, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Number {
    Triad,
    Seventh,
    MajorSeventh,
    Ninth,
    Eleventh,
    Thirteenth,
}

impl Number {
    /// Parse a chord extension from anywhere in the supplied suffix.
    ///
    /// The returned optional match borrows from the supplied string and its byte range indexes
    /// that exact suffix. Existing alternatives are checked in priority order.
    ///
    /// # Errors
    ///
    /// Returns [`ChordError::InvalidRegex`] when no
    /// extension is recognized.
    pub fn from_regex(string: &str) -> Result<(Self, Option<Match<'_>>), ChordError> {
        for (regex, number_enum) in &*NUMBER_REGEXES {
            let mode = regex.find(string);

            if let Some(number_match) = mode {
                return Ok((*number_enum, Some(number_match)));
            };
        }

        Err(ChordError::InvalidRegex)
    }
}
