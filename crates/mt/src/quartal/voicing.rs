//! Quartal-direction operations on the shared cyclic chord-scale fiber.
//!
//! Each step applies the predecessor/successor scale step to every stored
//! voice through the quintal [`crate::quintal::t_minus1`] or
//! [`crate::quintal::t1`] operation. It is not a single top- or bottom-note
//! octave move. For a safe-register seed `r`, let
//! `U=[r,t1(r),t1²(r),t1³(r)]` and
//! `D=[r,t_minus1(r),t_minus1²(r),t_minus1³(r)]`. The arrays are related by
//! pitch-class projection: `D[0]=U[0]`, and for `k=1..3`, each voice in
//! `D[k]` equals the corresponding voice in `U[4-k]` minus 12. This is a
//! uniform-octave equivalence, not equality of finite MIDI tuples.
//!
//! The selected quintal-rooted and derived quartal-rooted cycles for a chord
//! are disjoint sets of finite voiced chords. Those eight selected
//! representatives do not enumerate every possible voicing of the pitch-class
//! set.

use crate::quintal;

use super::types::QuartalVoicedChord;

/// One step in the quartal direction (= `t_minus1` in quintal terms).
///
/// Each stored voice moves down by its predecessor step in the shared cyclic
/// chord scale; the operation does not move only the highest note.
pub fn t_quartal(chord: &QuartalVoicedChord) -> QuartalVoicedChord {
    QuartalVoicedChord(quintal::t_minus1(&chord.0))
}

/// One step in the reverse-quartal direction (= `t1` in quintal terms).
///
/// Each stored voice moves up by its successor step in the shared cyclic
/// chord scale; the operation does not move only the lowest note.
pub fn t_quartal_reverse(chord: &QuartalVoicedChord) -> QuartalVoicedChord {
    QuartalVoicedChord(quintal::t1(&chord.0))
}

/// Quartal inversion cycle: traversed via [`t_quartal`] (= `t_minus1`).
///
/// Returns `[chord, t_q(chord), t_q^2(chord), t_q^3(chord)]`.
///
/// From the same seed, the cycle has the same pitch-class projections as the
/// quintal cycle in reverse order; finite MIDI tuples differ by uniform octave
/// shifts. The selected quintal-rooted and derived quartal-rooted cycles (from
/// [`quintal_root`](crate::quintal::quintal_root) and
/// [`quartal_root`](crate::quartal::quartal_root)) are disjoint, but these
/// eight representatives do not enumerate every possible voicing of the
/// set.
pub fn quartal_inversion_cycle(chord: &QuartalVoicedChord) -> [QuartalVoicedChord; 4] {
    let inv0 = *chord;
    let inv1 = t_quartal(&inv0);
    let inv2 = t_quartal(&inv1);
    let inv3 = t_quartal(&inv2);
    [inv0, inv1, inv2, inv3]
}

/// L1 distances between consecutive quartal inversions, closing back to root.
///
/// Returns `[d(qinv0,qinv1), d(qinv1,qinv2), d(qinv2,qinv3), d(qinv3,qinv0)]`.
///
/// By the Universal L1 Law, these must be `[12, 12, 12, 36]` for every
/// legal quartal chord — the same pattern holds in both quintal and quartal
/// directions.
pub fn quartal_l1_distances(chord: &QuartalVoicedChord) -> [u32; 4] {
    let cycle = quartal_inversion_cycle(chord);
    [
        quintal::l1_distance(&cycle[0].0, &cycle[1].0),
        quintal::l1_distance(&cycle[1].0, &cycle[2].0),
        quintal::l1_distance(&cycle[2].0, &cycle[3].0),
        quintal::l1_distance(&cycle[3].0, &cycle[0].0),
    ]
}
