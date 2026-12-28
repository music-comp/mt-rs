//! Registered motion in an explicitly anchored pitch-class collection.

use std::ops::RangeInclusive;

use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};

use crate::quintal::VoicedChord;

pub use music_comp_discrete_maths::traversal::{
    RegisteredMove, ScaleError as DegreeError, VoiceError as VoiceMotionError,
};

/// Errors in constructing or applying a registered musical scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RegisteredScaleError {
    /// Pitch classes must be in 0..12.
    #[error("pitch class {0} is outside 0..12")]
    PitchClass(u8),
    /// A collection must not contain a pitch class twice.
    #[error("duplicate pitch class {0}")]
    Duplicate(u8),
    /// A degree operation failed.
    #[error(transparent)]
    Degree(#[from] DegreeError),
    /// An ordered voice operation failed.
    #[error(transparent)]
    Voices(#[from] VoiceMotionError),
}

/// A nonempty pitch-class collection with an explicit registered degree zero.
///
/// ```
/// use music_comp_mt::scale::RegisteredScale;
/// let scale = RegisteredScale::new([0, 2, 7, 9], 48)?;
/// let next = scale.shift(55, 1)?;
/// assert_eq!((next.coordinate, next.carry), (57, 0));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Input pitch classes are a set, supplied in any order. The anchor can be in
/// any signed register and must be a member of the collection. Degrees follow
/// ascending semitones, wrapping at the octave. Voice slots are never sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredScale {
    set: CyclicSet,
    origin: i64,
}

impl RegisteredScale {
    /// Construct a scale from distinct pitch classes and a registered origin.
    ///
    /// # Errors
    /// Rejects out-of-range or duplicate classes, an empty set, and a nonmember
    /// origin.
    pub fn new(
        pcs: impl IntoIterator<Item = u8>,
        origin: i64,
    ) -> Result<Self, RegisteredScaleError> {
        let mut points = Vec::new();
        for pc in pcs {
            if pc >= 12 {
                return Err(RegisteredScaleError::PitchClass(pc));
            }
            if points.contains(&u32::from(pc)) {
                return Err(RegisteredScaleError::Duplicate(pc));
            }
            points.push(u32::from(pc));
        }
        let set = CyclicSet::new(12, points).expect("twelve is a positive period");
        PeriodicScale::new(&set, origin)?;
        Ok(Self { set, origin })
    }

    /// The registered pitch assigned degree zero.
    #[must_use]
    pub fn origin(&self) -> i64 {
        self.origin
    }

    /// The pitch classes in ascending set order.
    #[must_use]
    pub fn pitch_classes(&self) -> Vec<u8> {
        self.set.points().iter().map(|&pc| pc as u8).collect()
    }

    fn provider(&self) -> PeriodicScale<'_> {
        PeriodicScale::new(&self.set, self.origin).expect("validated scale origin")
    }

    /// Move one member by signed degrees, reporting its octave carry.
    ///
    /// # Errors
    /// Returns an error for a nonmember or an unrepresentable destination.
    pub fn shift(&self, pitch: i64, degrees: i64) -> Result<RegisteredMove, RegisteredScaleError> {
        Ok(self.provider().shift(pitch, degrees)?)
    }

    /// Map a member to an equally sized collection using the two origins.
    ///
    /// If the pitch is degree k relative to this scale's origin, the destination
    /// is degree k + `degrees` relative to the target origin. Raising only the
    /// target origin by twelve raises the answer by one octave. Carry counts
    /// crossed C boundaries, even when the origins are on other pitch classes.
    ///
    /// # Errors
    /// Rejects unequal sizes, nonmembers and unrepresentable destinations.
    pub fn map_to(
        &self,
        target: &Self,
        pitch: i64,
        degrees: i64,
    ) -> Result<RegisteredMove, RegisteredScaleError> {
        Ok(self.provider().map_to(target.provider(), pitch, degrees)?)
    }

    /// Shift ordered voices, checking optional inclusive bounds on input and
    /// endpoint only. Repeated voices are retained.
    ///
    /// # Errors
    /// Returns the first failing voice or invalid bounds without partial output.
    pub fn shift_voices(
        &self,
        voices: &[i64],
        degrees: i64,
        bounds: Option<RangeInclusive<i64>>,
    ) -> Result<Vec<RegisteredMove>, RegisteredScaleError> {
        self.map_voices(self, voices, degrees, bounds)
    }

    /// Map ordered voices between aligned scales. Bounds apply to both endpoints.
    ///
    /// # Errors
    /// Checks scale compatibility and bounds before examining voices in order.
    /// Returns no partial output on failure.
    pub fn map_voices(
        &self,
        target: &Self,
        voices: &[i64],
        degrees: i64,
        bounds: Option<RangeInclusive<i64>>,
    ) -> Result<Vec<RegisteredMove>, RegisteredScaleError> {
        Ok(self
            .provider()
            .map_voices(target.provider(), voices, degrees, bounds)?)
    }

    /// Play each supplied signed degree step in order, checking bounds at every
    /// stop. Results contain the stops after each step, with carry relative to
    /// the preceding stop. An empty sequence still validates the starting voices.
    ///
    /// # Errors
    /// Checks the full starting tuple before the first move, then each stop in
    /// time order. Within a stop the first failing slot wins. An error returns
    /// no partial sequence.
    pub fn played_steps(
        &self,
        voices: &[i64],
        steps: &[i64],
        bounds: Option<RangeInclusive<i64>>,
    ) -> Result<Vec<Vec<RegisteredMove>>, RegisteredScaleError> {
        self.shift_voices(voices, 0, bounds.clone())?;
        let mut current = voices.to_vec();
        let mut stops = Vec::with_capacity(steps.len());
        for &step in steps {
            let moved = self.shift_voices(&current, step, bounds.clone())?;
            current = moved.iter().map(|m| m.coordinate).collect();
            stops.push(moved);
        }
        Ok(stops)
    }

    /// Shift the four physical MIDI voices of a chord, preserving their slots.
    ///
    /// # Errors
    /// Returns the first nonmember or MIDI-range failure.
    pub fn shift_chord(
        &self,
        chord: &VoicedChord,
        degrees: i64,
    ) -> Result<VoicedChord, RegisteredScaleError> {
        // A scalar shift is strictly increasing on members, so the validated
        // MIDI destinations retain the chord’s strict ascending order.
        let moves = self.shift_voices(&chord.pitches().map(i64::from), degrees, Some(0..=127))?;
        Ok(
            VoicedChord::new(std::array::from_fn(|i| moves[i].coordinate as u8))
                .expect("validated MIDI bounds"),
        )
    }
}

/// Move a registered pitch chromatically by signed semitones, independently of
/// collection membership. Carry is the change in MIDI octave number (C at 0).
///
/// # Errors
/// Returns overflow if the destination cannot be represented as an i64.
pub fn chromatic_shift(pitch: i64, semitones: i64) -> Result<RegisteredMove, RegisteredScaleError> {
    let coordinate = pitch.checked_add(semitones).ok_or(DegreeError::Overflow)?;
    let carry = i128::from(coordinate.div_euclid(12)) - i128::from(pitch.div_euclid(12));
    Ok(RegisteredMove { coordinate, carry })
}
