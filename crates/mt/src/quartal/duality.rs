//! Quartal-direction fiber check and shared raw orbit utilities.
//!
//! Pitch-class stack duality reverses the ordered traversal and complements
//! each upward modular step. This module also re-exports the quintal
//! same-kind interval-tuple reversal and orbit property; neither operation
//! claims equality of finite MIDI voicings.

use super::types::QuartalVoicedChord;
use crate::quintal;

/// Compare pitch-class projections of the quartal (`t_minus1`) and quintal
/// (`t1`) cycles in reverse order.
///
/// This delegates to [`crate::quintal::t1_reversal_equivalence`], which checks
/// only projected sets. It does not establish equality of finite MIDI tuples
/// or physical intervals.
pub fn t_quartal_reversal_equivalence(chord: &QuartalVoicedChord) -> bool {
    quintal::t1_reversal_equivalence(&chord.0)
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
