use crate::quintal::VoicedChord;

use super::error::QuartalError;

/// Three positive upward modular pitch-class steps for a quartal stack.
///
/// A legal quartal [`crate::quintal::PcStack`] has each component in `{4, 5,
/// 6}`, the complements of quintal `{6, 7, 8}` steps. This tuple is not a
/// claim about descending physical MIDI gaps in a voiced chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuartalIntervalStructure(pub u8, pub u8, pub u8);

impl QuartalIntervalStructure {
    /// Create a new quartal interval structure from three interval values.
    pub fn new(a: u8, b: u8, c: u8) -> Self {
        QuartalIntervalStructure(a, b, c)
    }

    /// Returns `true` if each component is in {4, 5, 6}.
    pub fn is_legal(&self) -> bool {
        (4..=6).contains(&self.0) && (4..=6).contains(&self.1) && (4..=6).contains(&self.2)
    }

    /// Returns the three intervals as an array.
    pub fn intervals(&self) -> [u8; 3] {
        [self.0, self.1, self.2]
    }
}

/// A quartal perspective on four MIDI voices, which may share pitch classes.
///
/// This is a newtype wrapper around [`VoicedChord`] that marks a quartal
/// direction through the shared inversion fiber. It preserves the same
/// ascending MIDI pitches; it does not promise fourth-sized physical gaps or
/// impose root-stack legality on a fiber inversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QuartalVoicedChord(VoicedChord);

impl QuartalVoicedChord {
    /// Create a new quartal voiced chord from four MIDI pitches.
    ///
    /// The pitches must be in strictly ascending order.
    ///
    /// Values above MIDI 127 are rejected before checking voice order.
    ///
    /// # Errors
    ///
    /// Returns [`QuartalError::MidiPitchOutOfRange`] for the first voice above
    /// 127, or [`QuartalError::NotAscending`] when all values are in range but
    /// are not strictly ascending.
    pub fn new(pitches: [u8; 4]) -> Result<Self, QuartalError> {
        let vc = VoicedChord::new(pitches)?;
        Ok(QuartalVoicedChord(vc))
    }

    /// Wrap an existing physical voicing as a quartal-direction fiber value.
    ///
    /// This moves no pitches and does not assert that the voicing's gaps form
    /// a root-position stack of fourths.
    #[must_use]
    pub fn from_voiced(chord: VoicedChord) -> Self {
        Self(chord)
    }

    /// Extract the underlying generic physical voicing.
    #[must_use]
    pub fn into_voiced(self) -> VoicedChord {
        self.0
    }

    /// Returns the four MIDI pitches in ascending order.
    pub fn pitches(&self) -> [u8; 4] {
        self.0.pitches()
    }

    /// Return physical upward gaps in the underlying ascending MIDI voices.
    ///
    /// These gaps can fall outside `{4, 5, 6}` for nonroot fiber inversions.
    #[must_use]
    pub fn adjacent_intervals_upward(&self) -> [u8; 3] {
        self.0.adjacent_intervals_upward()
    }

    /// Convert to a pitch-class chord by reducing each pitch mod 12.
    ///
    /// # Errors
    ///
    /// Returns [`QuartalError::DuplicatePitchClasses`] if multiple stored
    /// voices reduce to the same pitch class.
    pub fn to_pc_chord(&self) -> Result<crate::quintal::PcChord, QuartalError> {
        self.0.to_pc_chord().map_err(QuartalError::from)
    }

    /// Returns a reference to the inner [`VoicedChord`].
    pub fn inner(&self) -> &VoicedChord {
        &self.0
    }

    /// Returns a reference to the inner [`VoicedChord`].
    pub fn as_voiced(&self) -> &VoicedChord {
        &self.0
    }
}
