//! Checked chord-scale and Tymoczko inversion operations.
//!
//! Chord-scale PCs are stored as a sorted set with four indexed cyclic steps;
//! they are distinct from an ordered stack traversal. Each finite successor
//! or predecessor step acts on every stored physical voice. An inversion
//! cycle contains the root and its next three results, or returns the first
//! required MIDI-range/projection error without a partial cycle.

use super::types::{PcChord, VoicedChord};
use super::QuintalError;

/// A canonical pitch-class set and its indexed cyclic steps around one octave.
///
/// `pcs` is sorted set data; `steps[i]` is the positive modular distance from
/// `pcs[i]` to the next PC, wrapping from the last PC back to the first.
/// Consequently the four steps sum to twelve and are not an ordered stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ChordScale {
    pcs: [u8; 4],
    steps: [u8; 4],
}

impl ChordScale {
    /// Build a chord scale from four pitch classes, canonicalizing their order.
    ///
    /// # Examples
    ///
    /// ```
    /// use music_comp_mt::quintal::ChordScale;
    ///
    /// let scale = ChordScale::new([9, 0, 7, 2])?;
    /// assert_eq!(scale.pcs(), [0, 2, 7, 9]);
    /// assert_eq!(scale.steps(), [2, 5, 2, 3]);
    /// # Ok::<(), music_comp_mt::quintal::QuintalError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`QuintalError::PitchClassOutOfRange`] for a value above 11 or
    /// [`QuintalError::DuplicatePitchClasses`] when two values are equal.
    ///
    pub fn new(pcs: [u8; 4]) -> Result<Self, QuintalError> {
        let chord = PcChord::new(pcs)?;
        let pcs = chord.pcs();
        let steps = chord.cyclic_steps();
        Ok(Self { pcs, steps })
    }

    /// Return the canonical sorted pitch-class set.
    ///
    /// This order is set order; it does not retain an input stack traversal.
    #[must_use]
    pub fn pcs(&self) -> [u8; 4] {
        self.pcs
    }

    /// Return each indexed positive step to the next PC, including the wrap.
    ///
    /// The four values sum to twelve.
    #[must_use]
    pub fn steps(&self) -> [u8; 4] {
        self.steps
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ChordScale {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            pcs: [u8; 4],
            steps: [u8; 4],
        }
        let wire = <Wire as serde::Deserialize>::deserialize(deserializer)?;
        let scale = ChordScale::new(wire.pcs).map_err(serde::de::Error::custom)?;
        if scale.pcs != wire.pcs || scale.steps != wire.steps {
            return Err(serde::de::Error::custom(
                "chord-scale steps do not match pitch classes",
            ));
        }
        Ok(scale)
    }
}

/// Derive a canonical chord scale from the four voices' pitch classes.
///
/// This operation projects physical voices to a four-distinct-PC set; generic
/// physical chords with repeated pitch classes remain valid but cannot project.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{chord_scale, VoicedChord};
///
/// let chord = VoicedChord::new([48, 55, 62, 69])?;
/// assert_eq!(chord_scale(&chord)?.steps(), [2, 5, 2, 3]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`QuintalError::DuplicatePitchClasses`] when two voices have the
/// same pitch class.
///
pub fn chord_scale(chord: &VoicedChord) -> Result<ChordScale, QuintalError> {
    ChordScale::new(chord.pitch_classes_in_voice_order())
}

fn step_for(chord: &VoicedChord, upward: bool) -> Result<[i16; 4], QuintalError> {
    use music_comp_discrete_maths::geometry::lift;
    use music_comp_discrete_maths::traversal::Direction;
    let direction = if upward {
        Direction::Forward
    } else {
        Direction::Backward
    };
    let lifted = lift(12, chord.pitches().map(i64::from), direction, 0..=127)
        .map_err(super::constructors::geometry_error)?;
    // The strict neighbour map on the periodic set preserves physical order.
    Ok(lifted.map(|pitch| i16::try_from(pitch).expect("MIDI pitch fits i16")))
}

/// Move every physical voice to its successor pitch class in the cyclic scale.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{t1, VoicedChord};
///
/// let root = VoicedChord::new([48, 55, 62, 69])?;
/// assert_eq!(t1(&root)?.pitches(), [50, 57, 67, 72]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`QuintalError::DuplicatePitchClasses`] when the scale projection
/// is not four-distinct-PC, or [`QuintalError::MidiPitchOutOfRange`] for the
/// first computed voice outside MIDI 0..=127. No result is returned in part.
///
pub fn t1(chord: &VoicedChord) -> Result<VoicedChord, QuintalError> {
    VoicedChord::from_signed(step_for(chord, true)?)
}

/// Move every physical voice to its predecessor pitch class in the cyclic scale.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{t_minus1, VoicedChord};
///
/// let root = VoicedChord::new([48, 55, 62, 69])?;
/// assert_eq!(t_minus1(&root)?.pitches(), [45, 50, 60, 67]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`QuintalError::DuplicatePitchClasses`] when the scale projection
/// is not four-distinct-PC, or [`QuintalError::MidiPitchOutOfRange`] for the
/// first computed voice outside MIDI 0..=127. The borrowed input is unchanged.
///
pub fn t_minus1(chord: &VoicedChord) -> Result<VoicedChord, QuintalError> {
    VoicedChord::from_signed(step_for(chord, false)?)
}

/// Return the root and its next three checked successor inversions.
///
/// The fixed array contains all four elements or the first finite-operation
/// error; this is not a wrapped fifth element or an octave-shifted root.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{inversion_cycle, VoicedChord};
///
/// let root = VoicedChord::new([48, 55, 62, 69])?;
/// assert_eq!(inversion_cycle(&root)?[3].pitches(), [57, 62, 72, 79]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns the first [`QuintalError::DuplicatePitchClasses`] or
/// [`QuintalError::MidiPitchOutOfRange`] from a required successor step.
///
pub fn inversion_cycle(chord: &VoicedChord) -> Result<[VoicedChord; 4], QuintalError> {
    inversion_cycle_in_direction(chord, true)
}

// Only the three requested destinations are evaluated, in order.
pub(crate) fn inversion_cycle_in_direction(
    chord: &VoicedChord,
    upward: bool,
) -> Result<[VoicedChord; 4], QuintalError> {
    use music_comp_discrete_maths::traversal::Direction;
    let direction = if upward {
        Direction::Forward
    } else {
        Direction::Backward
    };
    let trace = music_comp_discrete_maths::geometry::lift_steps(
        12,
        chord.pitches().map(i64::from),
        direction,
        0..=127,
        3,
    )
    .map_err(|failure| super::constructors::geometry_error(failure.error))?;
    let mut states = [*chord; 4];
    for (state, pitches) in states.iter_mut().zip(trace) {
        // Strict successor/predecessor preserves physical order.
        *state = VoicedChord::from_signed(pitches.map(|pitch| pitch as i16))?;
    }
    Ok(states)
}

/// Project the physical voices to their canonical four-PC set.
///
/// # Errors
///
/// Returns [`QuintalError::DuplicatePitchClasses`] when multiple voices reduce
/// to the same pitch class.
pub fn project(chord: &VoicedChord) -> Result<PcChord, QuintalError> {
    chord.to_pc_chord()
}

/// Measure the total absolute MIDI movement between corresponding voices.
pub fn l1_distance(a: &VoicedChord, b: &VoicedChord) -> u32 {
    let a = a.pitches().map(i64::from);
    let b = b.pitches().map(i64::from);
    let distance = music_comp_discrete_maths::optimisation::positional_l1(&a, &b)
        .expect("four MIDI voices have equal lengths and a total at most 508");
    u32::try_from(distance).expect("four MIDI voices have a total at most 508")
}
