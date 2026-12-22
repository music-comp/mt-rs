//! Quintal interval-structure reversal and pitch-class fiber checks.
//!
//! [`crate::quintal::PcStack::dual`] reverses an ordered pitch-class traversal
//! and switches to its complementary interval domain. The raw
//! [`reverse_interval_structure`] helper only reverses tuple order; it does
//! not perform stack duality. Fiber reversal checks compare checked physical
//! tuples, including the uniform octave relation between opposite directions.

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
    let mut steps = [is.0, is.1, is.2];
    steps.reverse();
    let [a, b, c] = steps;
    IntervalStructure(a, b, c)
}

/// Verify the physical tuple relation between the required finite `t1` and `t_minus1` cycles.
///
/// It compares `D[0] == U[0]` and, for `k` from 1 through 3, compares each
/// voice in `D[k]` with the corresponding voice in `U[4-k]` lowered by twelve
/// semitones. It does not construct either unused fourth step.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{t1_reversal_equivalence, VoicedChord};
///
/// let root = VoicedChord::new([48, 55, 62, 69])?;
/// assert!(t1_reversal_equivalence(&root)?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns the first range or duplicate-pitch-class error from a required
/// member of either four-element cycle.
///
pub fn t1_reversal_equivalence(chord: &VoicedChord) -> Result<bool, super::QuintalError> {
    let up = inversion_cycle(chord)?;
    let mut down = [*chord; 4];
    for k in 1..4 {
        down[k] = t_minus1(&down[k - 1])?;
    }
    Ok(physical_reversal_matches(&up, &down))
}

fn physical_reversal_matches(up: &[VoicedChord; 4], down: &[VoicedChord; 4]) -> bool {
    use music_comp_discrete_maths::traversal::uniform_shift;
    if uniform_shift(
        &up[0].pitches().map(i64::from),
        &down[0].pitches().map(i64::from),
    ) != Some(0)
    {
        return false;
    }
    for k in 1..4 {
        let expected = up[4 - k].pitches().map(i64::from);
        let actual = down[k].pitches().map(i64::from);
        if uniform_shift(&expected, &actual) != Some(-12) {
            return false;
        }
    }
    true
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

#[cfg(test)]
mod tests {
    use super::physical_reversal_matches;
    use crate::quintal::{inversion_cycle, t_minus1, VoicedChord};

    #[test]
    fn same_pitch_class_projection_does_not_satisfy_physical_relation() {
        let root = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let up = inversion_cycle(&root).unwrap();
        let mut down = [root; 4];
        for k in 1..4 {
            down[k] = t_minus1(&down[k - 1]).unwrap();
        }
        let wrong = VoicedChord::new([57, 62, 72, 79]).unwrap();
        assert_eq!(wrong.to_pc_chord(), down[1].to_pc_chord());
        assert_ne!(wrong.pitches(), down[1].pitches());
        down[1] = wrong;
        assert!(!physical_reversal_matches(&up, &down));
    }
}
