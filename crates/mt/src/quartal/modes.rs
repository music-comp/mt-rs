//! Quartal-native mode computation.
//!
//! Modes use the orbit representative's sorted pitch-class set to derive cyclic
//! scale-step rotations normalized to C. They do not represent quartal stack
//! traversal order or physical MIDI voice order. This module provides a
//! quartal-native API that accepts `QuartalOrbit` and delegates to `quintal::modes`.

use super::QuartalOrbit;
use crate::quintal::modes::{orbit_modes, OrbitModes};

/// Compute modes for a quartal orbit, natively.
///
/// Returns the same normalized-C modal snapshot as its mapped quintal orbit.
///
/// The returned arrays describe sorted-set scale gaps and cumulative normalized-C
/// pitch classes. They do not select a quartal stack traversal or describe physical
/// MIDI pitch direction; use the stack and voicing APIs for those contracts.
pub fn quartal_orbit_modes(orbit: &QuartalOrbit) -> OrbitModes {
    orbit_modes(&orbit.to_quintal())
}
