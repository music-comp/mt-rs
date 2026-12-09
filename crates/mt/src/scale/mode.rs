use crate::scale::errors::ScaleError;
use crate::scale::errors::ScaleError::ModeFromRegex;
use crate::scale::mode::Mode::*;
use regex::{Match, Regex};
use std::sync::LazyLock;
use strum_macros::{Display, EnumIter};

static MODE_REGEXES: LazyLock<Vec<(Regex, Mode)>> = LazyLock::new(|| {
    vec![
        (
            Regex::new(r"^\s*((?:M\s+|M$|(?i)maj|major|ionian))").unwrap(),
            Ionian,
        ),
        (
            Regex::new(r"(?i)(har minor|harmonicminor|harmonic\s+minor)").unwrap(),
            HarmonicMinor,
        ),
        (
            Regex::new(r"(?i)(mel minor|melodicminor|melodic\s+minor)").unwrap(),
            MelodicMinor,
        ),
        (
            Regex::new(r"(?i)(pentatonic\s+major|pentatonic\s+maj|pent\s+maj|pent\s+major)")
                .unwrap(),
            PentatonicMajor,
        ),
        (
            Regex::new(r"(?i)(pentatonic\s+minor|pentatonic\s+min|pent\s+min|pent\s+minor)")
                .unwrap(),
            PentatonicMinor,
        ),
        (Regex::new(r"(?i)(blues)").unwrap(), Blues),
        (Regex::new(r"(?i)(chromatic)").unwrap(), Chromatic),
        (
            Regex::new(r"(?i)(whole\s+tone|wholetone)").unwrap(),
            WholeTone,
        ),
        (
            Regex::new(r"^\s*((?:m\s+|m$|(?i)min|minor|aeolian))").unwrap(),
            Aeolian,
        ),
        (Regex::new(r"(?i)^\s*((?:dorian))").unwrap(), Dorian),
        (Regex::new(r"(?i)^\s*((?:locrian))").unwrap(), Locrian),
        (Regex::new(r"(?i)^\s*((?:mixolydian))").unwrap(), Mixolydian),
        (Regex::new(r"(?i)^\s*((?:phrygian))").unwrap(), Phrygian),
        (Regex::new(r"(?i)^\s*((?:lydian))").unwrap(), Lydian),
    ]
});

/// The mode of a scale.
#[derive(Display, Debug, Clone, Copy, EnumIter, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Mode {
    /// Also known as a major scale.
    Ionian,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    /// Also known as a natural minor scale.
    Aeolian,
    Locrian,
    HarmonicMinor,
    MelodicMinor,
    PentatonicMajor,
    PentatonicMinor,
    Blues,
    Chromatic,
    WholeTone,
}

impl Mode {
    /// Parse a scale mode from a string, preserving the existing search and priority rules.
    ///
    /// The returned match borrows from `string`; its byte range indexes that exact input.
    /// Diatonic names are recognized at the beginning after optional whitespace, while the
    /// existing searches for other scale types retain their unanchored behavior.
    ///
    /// # Errors
    ///
    /// Returns [`ScaleError::ModeFromRegex`] when no
    /// supported mode is recognized.
    pub fn from_regex(string: &str) -> Result<(Self, Match<'_>), ScaleError> {
        let input = string.trim_end();
        for (regex, mode_enum) in &*MODE_REGEXES {
            let mode = regex.captures(input).and_then(|captures| captures.get(1));

            if let Some(mode_match) = mode {
                return Ok((*mode_enum, mode_match));
            };
        }

        Err(ModeFromRegex)
    }

    /// Get whether the mode is diatonic (not harmonic or melodic minor).
    pub fn is_diatonic(self) -> bool {
        !matches!(
            self,
            Self::HarmonicMinor
                | Self::MelodicMinor
                | Self::PentatonicMajor
                | Self::PentatonicMinor
                | Self::Blues
                | Self::Chromatic
                | Self::WholeTone
        )
    }
}
