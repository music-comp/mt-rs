//! The ideal harmonic series, expressed in hertz and exact octave ratios.
//!
//! Partial 1 is the fundamental. The physical frequencies do not depend on
//! note names, temperament or MIDI.

use std::{fmt, num::NonZeroU32};

use music_comp_discrete_maths::ratio::{multiples, PositiveRatio};

/// Number of partials returned by default, including the fundamental.
pub const DEFAULT_PARTIALS: u32 = 16;

/// Maximum number of rows in an eager series.
///
/// This resource limit bounds row storage to approximately 2 MiB. It is not
/// an acoustic limit.
pub const MAX_PARTIALS: u32 = 65_536;

/// An invalid harmonic-series request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AcousticsError {
    /// The fundamental is not finite and strictly positive.
    InvalidFundamental,
    /// At least the fundamental must be requested.
    ZeroPartials,
    /// The requested number of partials exceeds [`MAX_PARTIALS`].
    TooManyPartials {
        /// The requested inclusive maximum.
        requested: u32,
    },
    /// A requested frequency cannot be represented as a finite `f64`.
    FrequencyOverflow,
}

impl fmt::Display for AcousticsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFundamental => {
                f.write_str("fundamental must be finite and positive in Hz")
            }
            Self::ZeroPartials => f.write_str("at least one partial is required"),
            Self::TooManyPartials { requested } => {
                write!(
                    f,
                    "requested {requested} partials, maximum is {MAX_PARTIALS}"
                )
            }
            Self::FrequencyOverflow => {
                f.write_str("a partial frequency exceeds the finite Hz range")
            }
        }
    }
}

impl std::error::Error for AcousticsError {}

/// One registered partial of an ideal harmonic series.
///
/// The number retains register even when two partials share an octave ratio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Partial {
    number: u32,
    frequency_hz: f64,
    reduced_ratio: (u64, u64),
}

impl Partial {
    /// Return the positive partial number, with the fundamental numbered 1.
    #[must_use]
    pub fn number(self) -> u32 {
        self.number
    }

    /// Return the physical frequency in Hz, without pitch quantisation.
    #[must_use]
    pub fn frequency_hz(self) -> f64 {
        self.frequency_hz
    }

    /// Return the exact octave-reduced numerator and denominator.
    #[must_use]
    pub fn reduced_ratio(self) -> (u64, u64) {
        self.reduced_ratio
    }
}

/// An owned, ordered series of physical partials.
///
/// # Examples
///
/// ```
/// use music_comp_mt::acoustics::HarmonicSeries;
/// let series = HarmonicSeries::with_default(110.0)?;
/// let seventh = series.partials()[6];
/// assert_eq!(seventh.number(), 7);
/// assert_eq!(seventh.frequency_hz(), 770.0);
/// assert_eq!(seventh.reduced_ratio(), (7, 4));
/// # Ok::<(), music_comp_mt::acoustics::AcousticsError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct HarmonicSeries {
    fundamental_hz: f64,
    partials: Vec<Partial>,
}

impl HarmonicSeries {
    /// Construct the first `max_partial` partials, including the fundamental.
    ///
    /// Frequencies are in Hz and retain the supplied off-grid fundamental.
    /// The eager result is limited to [`MAX_PARTIALS`] rows.
    ///
    /// # Errors
    ///
    /// Checks the fundamental first, then the count (1 through
    /// [`MAX_PARTIALS`]), then the largest product. Returns
    /// [`AcousticsError::FrequencyOverflow`] if that product is not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use music_comp_mt::acoustics::HarmonicSeries;
    /// let series = HarmonicSeries::new(256.25, 3)?;
    /// assert_eq!(series.partials()[2].reduced_ratio(), (3, 2));
    /// # Ok::<(), music_comp_mt::acoustics::AcousticsError>(())
    /// ```
    pub fn new(fundamental_hz: f64, max_partial: u32) -> Result<Self, AcousticsError> {
        if !fundamental_hz.is_finite() || fundamental_hz <= 0.0 {
            return Err(AcousticsError::InvalidFundamental);
        }
        if max_partial == 0 {
            return Err(AcousticsError::ZeroPartials);
        }
        if max_partial > MAX_PARTIALS {
            return Err(AcousticsError::TooManyPartials {
                requested: max_partial,
            });
        }
        let multiples = multiples(fundamental_hz, max_partial)
            .map_err(|_| AcousticsError::FrequencyOverflow)?;
        let partials = multiples
            .map(|(number, frequency_hz)| {
                // The provider's iterator starts at one and never yields zero.
                let nonzero = NonZeroU32::new(number).expect("positive provider index");
                let ratio = PositiveRatio::octave(nonzero).ratio();
                Partial {
                    number,
                    frequency_hz,
                    reduced_ratio: (ratio.numerator(), ratio.denominator()),
                }
            })
            .collect();
        Ok(Self {
            fundamental_hz,
            partials,
        })
    }

    /// Construct [`DEFAULT_PARTIALS`] partials.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid fundamental or a nonfinite product.
    pub fn with_default(fundamental_hz: f64) -> Result<Self, AcousticsError> {
        Self::new(fundamental_hz, DEFAULT_PARTIALS)
    }

    /// Return the supplied fundamental in Hz.
    #[must_use]
    pub fn fundamental_hz(&self) -> f64 {
        self.fundamental_hz
    }

    /// Borrow the partials in increasing number order.
    #[must_use]
    pub fn partials(&self) -> &[Partial] {
        &self.partials
    }
}

mod comparison;
pub use comparison::*;

mod periodic;
pub use periodic::*;
