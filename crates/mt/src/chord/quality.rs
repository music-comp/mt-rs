use crate::chord::errors::ChordError;
use regex::{Match, Regex};
use std::sync::LazyLock;
use strum_macros::Display;

static QUALITY_REGEXES: LazyLock<Vec<(Regex, Quality)>> = LazyLock::new(|| {
    use Quality::*;

    vec![
        (
            Regex::new(r"^\s*((?:M\s+|M$|(?i)maj|Maj|Major|major))").unwrap(),
            Major,
        ),
        (
            Regex::new(r"^\s*((?:m\s+|m$|(?i)min|Min|Minor|minor))").unwrap(),
            Minor,
        ),
        (Regex::new(r"(?i)^\s*((?:diminished))").unwrap(), Diminished),
        (Regex::new(r"(?i)^\s*((?:augmented))").unwrap(), Augmented),
        (
            Regex::new(r"(?i)^\s*((?:half\s*diminished|halfdiminished))").unwrap(),
            HalfDiminished,
        ),
        (Regex::new(r"(?i)^\s*((?:dominant))").unwrap(), Dominant),
        (
            Regex::new(r"(?i)^\s*((?:sus2\s+|sus2$|suspended2))").unwrap(),
            Suspended2,
        ),
        (
            Regex::new(r"(?i)^\s*((?:sus4\s+|sus4$|suspended4))").unwrap(),
            Suspended4,
        ),
    ]
});

/// The quality of a chord.
#[derive(Display, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Quality {
    Major,
    Minor,
    Diminished,
    Augmented,
    HalfDiminished,
    Dominant,
    Suspended2,
    Suspended4,
}

impl Quality {
    /// Parse a chord quality from the beginning of a string after optional leading whitespace.
    ///
    /// The optional match borrows from the original input, and its byte range indexes that exact
    /// string. Quality alternatives are tried in their existing order; an unrecognized quality
    /// returns Major with no match. Trim trailing whitespace from the prefix before searching,
    /// which preserves terminal `M`, `m`, `sus2`, and `sus4` forms.
    ///
    /// # Errors
    ///
    /// This method currently always returns `Ok`; unrecognized text uses the Major default.
    pub fn from_regex(string: &str) -> Result<(Self, Option<Match<'_>>), ChordError> {
        use Quality::*;
        let input = string.trim_end();

        for (regex, quality_enum) in &*QUALITY_REGEXES {
            let quality = regex.captures(input).and_then(|captures| captures.get(1));

            if let Some(quality_match) = quality {
                return Ok((*quality_enum, Some(quality_match)));
            };
        }

        Ok((Major, None))
    }
}
