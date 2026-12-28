//! Musical comparison of physical harmonic series with 12-EDO.

use std::fmt;

use music_comp_discrete_maths::logarithmic::{EqualDivision, LogarithmicError};

use super::{AcousticsError, HarmonicSeries, DEFAULT_PARTIALS};
use crate::note::{checked_midi_pitch, midi_name, parse_registered_note, sound_name, NoteError};

/// Options for a checked harmonic analysis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HarmonicOptions {
    /// Inclusive maximum partial, counting the fundamental as one.
    pub max_partial: u32,
    /// Frequency of A4 in Hz.
    pub reference_pitch: f64,
    /// Request conventional A4 = 440 MIDI projections at alternate tunings.
    pub with_midi: bool,
}

impl Default for HarmonicOptions {
    fn default() -> Self {
        Self {
            max_partial: DEFAULT_PARTIALS,
            reference_pitch: 440.0,
            with_midi: false,
        }
    }
}

/// A rejected harmonic comparison.
#[derive(Debug)]
#[non_exhaustive]
pub enum AnalysisError {
    /// The written input is invalid.
    Note(NoteError),
    /// The physical series could not be constructed.
    Series(AcousticsError),
    /// A reference pitch must be finite and positive.
    InvalidReference,
    /// A frequency or comparison level could not be represented.
    Grid(LogarithmicError),
    /// The written note's frequency is outside the positive finite range.
    UnrepresentableFrequency,
}

impl fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Note(e) => write!(f, "invalid note: {e}"),
            Self::Series(e) => write!(f, "invalid harmonic series: {e}"),
            Self::InvalidReference => f.write_str("reference pitch must be finite and positive"),
            Self::Grid(e) => write!(f, "comparison grid: {e}"),
            Self::UnrepresentableFrequency => {
                f.write_str("note frequency is outside the positive finite Hz range")
            }
        }
    }
}

impl std::error::Error for AnalysisError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Note(e) => Some(e),
            Self::Series(e) => Some(e),
            Self::Grid(e) => Some(e),
            _ => None,
        }
    }
}

/// Fundamental input and its realised physical frequency.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Fundamental {
    /// Original written pitch spelling, absent for raw Hz.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub name: Option<String>,
    /// Signed written octave, absent for raw Hz.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub octave: Option<i32>,
    /// Physical frequency in Hz.
    pub frequency_hz: f64,
}

/// Reference used for comparison.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Tuning {
    /// Reference note name.
    pub reference_note: String,
    /// Reference frequency in Hz.
    pub reference_frequency_hz: f64,
    /// Temperament identifier.
    pub temperament: String,
}

/// Metadata for one analysis.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct HarmonicMetadata {
    /// Structured output schema version.
    pub schema_version: u32,
    /// Original input and physical frequency.
    pub fundamental: Fundamental,
    /// Selected comparison tuning.
    pub tuning: Tuning,
    /// Inclusive maximum partial.
    pub max_partial: u32,
    /// Whether the MIDI projection was requested or enabled automatically.
    pub midi_included: bool,
}

/// Exact octave-reduced ratio of a partial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ReducedRatio {
    /// Coprime numerator.
    pub numerator: u64,
    /// Coprime denominator.
    pub denominator: u64,
}

/// A comparison note with canonical sharp spelling.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ComparisonNote {
    /// Pitch class name, using Unicode sharps.
    pub name: String,
    /// Signed octave.
    pub octave: i32,
    /// Frequency of this note in the selected tuning.
    pub frequency_hz: f64,
}

/// Conventional A4 = 440 MIDI projection of a physical partial.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MidiProjection {
    /// MIDI number in 0 through 127.
    pub number: u8,
    /// Registered name, using Unicode sharps.
    pub name: String,
    /// Signed cents relative to the conventional MIDI note.
    pub deviation_cents: f64,
}

/// One physical partial and its musical comparison.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct HarmonicRow {
    /// Partial number, starting at one.
    pub partial: u32,
    /// Unquantised physical frequency in Hz.
    pub frequency_hz: f64,
    /// Exact octave-reduced ratio.
    pub reduced_ratio: ReducedRatio,
    /// Nearest note in the selected tuning.
    pub note: ComparisonNote,
    /// Outer None means disabled, Some(None) means outside MIDI range, and
    /// Some(Some(projection)) means an available MIDI note.
    ///
    /// ```
    /// use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions};
    /// let result = HarmonicAnalysis::from_frequency(110.0, HarmonicOptions::default())?;
    /// assert_eq!(result.series[0].midi.as_ref().unwrap().as_ref().unwrap().number, 45);
    /// # Ok::<(), music_comp_mt::acoustics::AnalysisError>(())
    /// ```
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub midi: Option<Option<MidiProjection>>,
    /// Signed cents relative to the selected comparison note.
    pub deviation_cents: f64,
}

/// Ordered musical comparisons for a checked physical series.
///
/// ```
/// use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions};
/// let result = HarmonicAnalysis::from_note("A2", HarmonicOptions::default())?;
/// assert_eq!(result.series[6].reduced_ratio.numerator, 7);
/// assert_eq!(result.series[6].frequency_hz, 770.0);
/// # Ok::<(), music_comp_mt::acoustics::AnalysisError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct HarmonicAnalysis {
    /// Input and tuning metadata.
    pub metadata: HarmonicMetadata,
    /// All partials, in increasing number order.
    pub series: Vec<HarmonicRow>,
}

impl HarmonicAnalysis {
    /// Analyse a registered written note at the selected reference.
    ///
    /// # Errors
    /// Returns an error for invalid spelling, reference, count or frequency.
    pub fn from_note(name: &str, options: HarmonicOptions) -> Result<Self, AnalysisError> {
        let parsed = parse_registered_note(name).map_err(AnalysisError::Note)?;
        let grid = reference_grid(options.reference_pitch)?;
        let index = parsed
            .absolute_semitones
            .checked_sub(69)
            .ok_or(AnalysisError::UnrepresentableFrequency)?;
        let frequency_hz = grid
            .value(index)
            .map_err(|_| AnalysisError::UnrepresentableFrequency)?;
        let fundamental = Fundamental {
            name: Some(parsed.name),
            octave: Some(parsed.octave),
            frequency_hz,
        };
        Self::analyse(fundamental, options, grid)
    }

    /// Analyse a raw frequency without changing it when the reference changes.
    ///
    /// # Errors
    /// Returns an error for invalid frequency, reference, count or comparison.
    pub fn from_frequency(hz: f64, options: HarmonicOptions) -> Result<Self, AnalysisError> {
        let grid = reference_grid(options.reference_pitch)?;
        Self::analyse(
            Fundamental {
                name: None,
                octave: None,
                frequency_hz: hz,
            },
            options,
            grid,
        )
    }

    fn analyse(
        fundamental: Fundamental,
        options: HarmonicOptions,
        grid: EqualDivision,
    ) -> Result<Self, AnalysisError> {
        let physical = HarmonicSeries::new(fundamental.frequency_hz, options.max_partial)
            .map_err(AnalysisError::Series)?;
        let midi_included = options.reference_pitch == 440.0 || options.with_midi;
        let midi_grid = reference_grid(440.0)?;
        let mut series = Vec::with_capacity(physical.partials().len());
        for partial in physical.partials() {
            let frequency_hz = partial.frequency_hz();
            let nearest = grid.nearest(frequency_hz).map_err(AnalysisError::Grid)?;
            let absolute = nearest
                .index()
                .checked_add(69)
                .ok_or(AnalysisError::UnrepresentableFrequency)?;
            let (name, octave) = sound_name(absolute);
            let midi = if midi_included {
                let conventional = if options.reference_pitch == 440.0 {
                    nearest
                } else {
                    midi_grid
                        .nearest(frequency_hz)
                        .map_err(AnalysisError::Grid)?
                };
                let number = conventional
                    .index()
                    .checked_add(69)
                    .ok_or(AnalysisError::UnrepresentableFrequency)?;
                let projection = if let Ok(number) = checked_midi_pitch(number) {
                    Some(MidiProjection {
                        number,
                        name: midi_name(i32::from(number)).map_err(AnalysisError::Note)?,
                        deviation_cents: 1200.0 * conventional.log2_error(),
                    })
                } else {
                    None
                };
                Some(projection)
            } else {
                None
            };
            let (numerator, denominator) = partial.reduced_ratio();
            series.push(HarmonicRow {
                partial: partial.number(),
                frequency_hz,
                reduced_ratio: ReducedRatio {
                    numerator,
                    denominator,
                },
                note: ComparisonNote {
                    name,
                    octave,
                    frequency_hz: nearest.value(),
                },
                midi,
                deviation_cents: 1200.0 * nearest.log2_error(),
            });
        }
        Ok(Self {
            metadata: HarmonicMetadata {
                schema_version: 1,
                fundamental,
                tuning: Tuning {
                    reference_note: "A4".into(),
                    reference_frequency_hz: options.reference_pitch,
                    temperament: "12-edo".into(),
                },
                max_partial: options.max_partial,
                midi_included,
            },
            series,
        })
    }
}

fn reference_grid(reference: f64) -> Result<EqualDivision, AnalysisError> {
    if !reference.is_finite() || reference <= 0.0 {
        return Err(AnalysisError::InvalidReference);
    }
    EqualDivision::new(reference, 2.0, 12).map_err(AnalysisError::Grid)
}
