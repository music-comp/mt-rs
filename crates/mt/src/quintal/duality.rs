//! Quintal interval-structure reversal and pitch-class fiber checks.
//!
//! [`crate::quintal::PcStack::dual`] reverses an ordered pitch-class traversal
//! and switches to its complementary interval domain. The raw
//! [`reverse_interval_structure`] helper only reverses tuple order; it does
//! not perform stack duality. The fiber check compares pitch-class-set
//! projections, not equality of finite MIDI voicings.

use super::base_space::BaseSpace;
use super::fiber::{inversion_cycle, t_minus1};
use super::orbit::{classify_orbit, Orbit};
use super::types::{IntervalStructure, VoicedChord};

/// Reverse an interval structure: `(a, b, c)` becomes `(c, b, a)`.
///
/// This is an involution: applying it twice returns the original structure.
/// It is a raw same-kind tuple operation; stack duality also complements each
/// upward modular step when changing the stack kind.
pub fn reverse_interval_structure(is: &IntervalStructure) -> IntervalStructure {
    IntervalStructure(is.2, is.1, is.0)
}

/// Compare the pitch-class projections of the `t1` and `t_minus1` cycles.
///
/// The check compares the four sets in order `[inv0, inv3, inv2, inv1]`.
/// It does not assert equality of absolute MIDI tuples or compare ordered
/// physical gaps. Returns `true` when these pitch-class projections agree.
pub fn t1_reversal_equivalence(chord: &VoicedChord) -> bool {
    let t1_cycle = inversion_cycle(chord);

    // Compute t_minus1 cycle from the same starting chord.
    let tm1 = t_minus1(chord);
    let tm2 = t_minus1(&tm1);
    let tm3 = t_minus1(&tm2);

    // Get pc sets for t1 cycle.
    let t1_pcs: Vec<_> = t1_cycle
        .iter()
        .map(|inv| inv.to_pc_chord().unwrap())
        .collect();

    // Get pc sets for t_minus1 cycle.
    let tm_pcs = [
        chord.to_pc_chord().unwrap(),
        tm1.to_pc_chord().unwrap(),
        tm2.to_pc_chord().unwrap(),
        tm3.to_pc_chord().unwrap(),
    ];

    // t_minus1 cycle should be [inv0, inv3, inv2, inv1] in pc terms.
    tm_pcs[0] == t1_pcs[0]
        && tm_pcs[1] == t1_pcs[3]
        && tm_pcs[2] == t1_pcs[2]
        && tm_pcs[3] == t1_pcs[1]
}

/// Check if an orbit is self-dual: its interval structure reversed
/// belongs to the same T/I orbit.
///
/// This checks whether reversing the representative's raw quintal interval
/// tuple has a member in the same T/I orbit. It is a same-kind orbit property;
/// it does not complement intervals into quartal steps.
pub fn orbit_self_duality(orb: &Orbit, space: &BaseSpace) -> bool {
    let rep_is = orb.representative();
    let reversed_is = reverse_interval_structure(&rep_is);

    // If the interval structure is palindromic, it is trivially self-dual.
    if rep_is == reversed_is {
        return true;
    }

    // Find a chord with the reversed interval structure among legal chords.
    for &chord in space.chords() {
        if let Some(is) = chord.interval_structure() {
            if is == reversed_is {
                // Check if this chord is in the same T/I orbit.
                if classify_orbit(&chord) == Some(*orb) {
                    return true;
                }
            }
        }
    }

    false
}

/// Verify that all 14 orbits are self-dual.
///
/// This checks the same-kind T/I reversal property for every orbit.
pub fn verify_all_orbits_self_dual(space: &BaseSpace) -> bool {
    Orbit::all()
        .iter()
        .all(|orb| orbit_self_duality(orb, space))
}
