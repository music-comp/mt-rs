//! Quartal-direction fiber check and shared raw orbit utilities.
//!
//! Pitch-class stack duality reverses the ordered traversal and complements
//! each upward modular step. This module also re-exports the quintal
//! same-kind interval-tuple reversal and orbit property; neither operation
//! claims equality of finite MIDI voicings.

use super::types::QuartalVoicedChord;
use crate::quintal;

/// Verify the physical tuple relation between the checked quartal and quintal directions.
///
/// This delegates to the quintal physical tuple checker and preserves its
/// result and error value through the quartal error conversion.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{t_quartal_reversal_equivalence, QuartalVoicedChord};
///
/// let root = QuartalVoicedChord::new([48, 55, 62, 69])?;
/// assert!(t_quartal_reversal_equivalence(&root)?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns the first range or duplicate-pitch-class error from a required
/// member of either four-element cycle.
///
pub fn t_quartal_reversal_equivalence(
    chord: &QuartalVoicedChord,
) -> Result<bool, super::QuartalError> {
    quintal::t1_reversal_equivalence(chord.as_voiced()).map_err(Into::into)
}

// Re-export the shared same-kind interval reversal and T/I orbit property.

/// Reverse an [`crate::quintal::IntervalStructure`]: `(a, b, c) → (c, b, a)`.
///
/// Re-exported from [`crate::quintal::reverse_interval_structure`].
pub use crate::quintal::reverse_interval_structure;

/// Check same-kind T/I orbit membership under raw interval-tuple reversal.
///
/// Re-exported from [`crate::quintal::orbit_self_duality`].
pub use crate::quintal::orbit_self_duality;

/// Verify that all 14 orbits are self-dual.
///
/// Re-exported from [`crate::quintal::verify_all_orbits_self_dual`].
pub use crate::quintal::verify_all_orbits_self_dual;
