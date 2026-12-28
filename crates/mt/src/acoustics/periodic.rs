//! Comparison with caller-supplied periodic tunings.

use std::fmt;

use music_comp_discrete_maths::logarithmic::{LogarithmicError, PeriodicGrid};

use super::{HarmonicSeries, Partial};

/// A rejected periodic tuning or comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeriodicError {
    /// The label count must match the number of degrees.
    LabelCount {
        /// Number of ratios supplied.
        degrees: usize,
        /// Number of labels supplied.
        labels: usize,
    },
    /// The underlying grid rejected the parameters or frequency.
    Grid(LogarithmicError),
}

impl fmt::Display for PeriodicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LabelCount { degrees, labels } => {
                write!(
                    f,
                    "{degrees} degrees require {degrees} labels, got {labels}"
                )
            }
            Self::Grid(error) => write!(f, "periodic grid: {error}"),
        }
    }
}

impl std::error::Error for PeriodicError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Grid(error) => Some(error),
            Self::LabelCount { .. } => None,
        }
    }
}

/// A caller-labelled periodic tuning for comparing physical partials.
///
/// Labels identify degrees within a period. The signed period is reported
/// separately and need not correspond to a musical octave.
///
/// # Examples
/// ```
/// use music_comp_mt::acoustics::{HarmonicSeries, PeriodicTuning};
/// let tuning = PeriodicTuning::new(100.0, 2.0, &[1.0, 1.5], &["root", "fifth"])?;
/// let rows = tuning.compare(&HarmonicSeries::new(76.0, 2).unwrap())?;
/// assert_eq!(rows[0].frequency_hz, 75.0);
/// assert_eq!(rows[0].period_index, -1);
/// # Ok::<(), music_comp_mt::acoustics::PeriodicError>(())
/// ```
#[derive(Debug, Clone)]
pub struct PeriodicTuning {
    grid: PeriodicGrid,
    labels: Vec<String>,
}

/// One physical partial and its nearest labelled periodic level.
#[derive(Debug, Clone, PartialEq)]
pub struct PeriodicRow {
    /// Original physical partial, including its exact octave-reduced ratio.
    pub partial: Partial,
    /// Zero-based degree in the supplied table.
    pub degree: usize,
    /// Signed period containing the degree.
    pub period_index: i32,
    /// Flattened registered index.
    pub index: i32,
    /// Caller-supplied label for the degree.
    pub label: String,
    /// Selected grid frequency in Hz.
    pub frequency_hz: f64,
    /// Signed cents from the selected level to the physical partial.
    pub deviation_cents: f64,
}

impl PeriodicTuning {
    /// Validate and own a periodic grid and one label per degree.
    ///
    /// # Errors
    /// Returns a grid error for invalid frequencies or ratios, or a label
    /// count error when the table and labels have different lengths.
    pub fn new(
        anchor_hz: f64,
        period: f64,
        ratios: &[f64],
        labels: &[&str],
    ) -> Result<Self, PeriodicError> {
        let grid = PeriodicGrid::new(anchor_hz, period, ratios).map_err(PeriodicError::Grid)?;
        if labels.len() != grid.degree_count() {
            return Err(PeriodicError::LabelCount {
                degrees: grid.degree_count(),
                labels: labels.len(),
            });
        }
        Ok(Self {
            grid,
            labels: labels.iter().map(|label| (*label).to_owned()).collect(),
        })
    }

    /// Compare every partial in its original order.
    ///
    /// # Errors
    /// Returns a grid error if a level cannot be resolved or represented.
    pub fn compare(&self, series: &HarmonicSeries) -> Result<Vec<PeriodicRow>, PeriodicError> {
        series
            .partials()
            .iter()
            .map(|&partial| {
                let nearest = self
                    .grid
                    .nearest(partial.frequency_hz())
                    .map_err(PeriodicError::Grid)?;
                Ok(PeriodicRow {
                    partial,
                    degree: nearest.degree(),
                    period_index: nearest.period_index(),
                    index: nearest.index(),
                    label: self.labels[nearest.degree()].clone(),
                    frequency_hz: nearest.value(),
                    deviation_cents: 1200.0 * nearest.log2_error(),
                })
            })
            .collect()
    }
}
