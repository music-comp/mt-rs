//! Scales.

mod errors;
mod mode;
mod registered;
mod scale_type;

pub use errors::ScaleError;
pub use mode::Mode;
pub use registered::{
    chromatic_shift, DegreeError, RegisteredMove, RegisteredScale, RegisteredScaleError,
    VoiceMotionError,
};
pub use scale_type::ScaleType;

use crate::interval::Interval;
use crate::note::{
    inclusive_interval_offsets, transpose_pitch_class, Note, NoteLetter, Notes, Pitch,
};
use strum_macros::Display;
use Mode::{Aeolian, Dorian, Ionian, Locrian, Lydian, Mixolydian, Phrygian};

/// The direction of the scale; up or down.
#[derive(Display, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Direction {
    Ascending,
    Descending,
}

/// A scale.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Scale {
    tonic: Pitch,
    octave: u8,
    scale_type: ScaleType,
    mode: Option<Mode>,
    intervals: Vec<Interval>,
    direction: Direction,
}

impl Scale {
    /// Return the tonic spelling.
    pub fn tonic(&self) -> Pitch {
        self.tonic
    }
    /// Return the written tonic octave.
    pub fn octave(&self) -> u8 {
        self.octave
    }
    /// Return the scale type.
    pub fn scale_type(&self) -> ScaleType {
        self.scale_type
    }
    /// Return the selected mode, when present.
    pub fn mode(&self) -> Option<Mode> {
        self.mode
    }
    /// Return the directed step recipe.
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }
    /// Return the scale traversal direction.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Replace the tonic spelling.
    pub fn set_tonic(&mut self, tonic: Pitch) {
        self.tonic = tonic;
    }
    /// Replace the written tonic octave.
    pub fn set_octave(&mut self, octave: u8) {
        self.octave = octave;
    }

    /// Validate and replace scale type, mode, and direction as one operation.
    ///
    /// # Errors
    ///
    /// Returns [`ScaleError::IncompatibleMode`] without changing the scale when the pair is invalid.
    pub fn set_pattern(
        &mut self,
        scale_type: ScaleType,
        mode: Option<Mode>,
        direction: Direction,
    ) -> Result<(), ScaleError> {
        let replacement = Self::new(scale_type, self.tonic, self.octave, mode, direction)?;
        self.scale_type = replacement.scale_type;
        self.mode = replacement.mode;
        self.direction = replacement.direction;
        self.intervals = replacement.intervals;
        Ok(())
    }

    /// Return pitch classes in directed traversal order, including terminal tonic.
    pub fn pitch_classes_in_traversal_order(&self) -> Vec<u8> {
        self.spelled_tones()
            .into_iter()
            .map(|pitch| pitch.as_u8())
            .collect()
    }

    fn traversal_offsets(&self) -> Vec<u32> {
        let steps = self
            .intervals
            .iter()
            .map(|interval| interval.semitone_count);
        match self.direction {
            Direction::Ascending => inclusive_interval_offsets(steps),
            Direction::Descending => inclusive_interval_offsets(steps.rev()),
        }
    }

    fn directed_offset(&self, offset: u32) -> i64 {
        match self.direction {
            Direction::Ascending => i64::from(offset),
            Direction::Descending => -i64::from(offset),
        }
    }

    pub(crate) fn spelled_tones(&self) -> Vec<Pitch> {
        self.spelled_tones_at_offsets(&self.traversal_offsets())
    }

    fn spelled_tones_at_offsets(&self, offsets: &[u32]) -> Vec<Pitch> {
        use crate::note::KeySignature;
        let tonic_pc = self.tonic.as_u8();
        let pcs = offsets
            .iter()
            .map(|&offset| transpose_pitch_class(tonic_pc, self.directed_offset(offset)));
        let effective_mode = self.mode.or(match self.scale_type {
            ScaleType::HarmonicMinor => Some(Mode::HarmonicMinor),
            ScaleType::MelodicMinor => Some(Mode::MelodicMinor),
            ScaleType::Blues => Some(Mode::Blues),
            ScaleType::PentatonicMinor => Some(Mode::PentatonicMinor),
            _ => None,
        });
        let key_signature = KeySignature::new_with_mode(self.tonic, effective_mode);
        pcs.into_iter()
            .enumerate()
            .map(|(i, pc)| {
                if i == 0 {
                    self.tonic
                } else {
                    Pitch::from(key_signature.get_preferred_spelling(Pitch::from_u8(pc)))
                }
            })
            .collect()
    }

    fn spelled_targets(&self) -> Vec<(Pitch, i32)> {
        let offsets = self.traversal_offsets();
        let tones = self.spelled_tones_at_offsets(&offsets);
        let root_sound = i32::from(Note::new(self.tonic, self.octave).absolute_semitones());
        tones
            .into_iter()
            .zip(offsets)
            .map(|(tone, offset)| {
                let displacement = i32::try_from(self.directed_offset(offset))
                    .expect("validated scale offsets fit in i32");
                (tone, root_sound + displacement)
            })
            .collect()
    }

    /// Create a new scale with a given direction.
    ///
    /// # Errors
    ///
    /// Returns [`ScaleError::IncompatibleMode`] when a named `mode` is not
    /// supported by `scale_type`. `None` is accepted for every scale type.
    /// Construction validates the symbolic pattern, not the physical register.
    /// It may succeed while [`Notes::notes`] later returns [`ScaleError::Note`]
    /// because a selected spelling cannot fit its required written octave.
    pub fn new(
        scale_type: ScaleType,
        tonic: Pitch,
        octave: u8,
        mode: Option<Mode>,
        direction: Direction,
    ) -> Result<Self, ScaleError> {
        if let Some(mode) = mode {
            if !mode_is_compatible(scale_type, Some(mode)) {
                return Err(ScaleError::IncompatibleMode { scale_type, mode });
            }
        }
        let mut intervals = match scale_type {
            ScaleType::Diatonic => Interval::from_semitones(&[2, 2, 1, 2, 2, 2, 1]),
            ScaleType::HarmonicMinor => Interval::from_semitones(&[2, 1, 2, 2, 1, 3, 1]),
            // Descending melodic minor uses natural minor (Aeolian) intervals
            ScaleType::MelodicMinor if direction == Direction::Descending => {
                Interval::from_semitones(&[2, 1, 2, 2, 1, 2, 2])
            }
            ScaleType::MelodicMinor => Interval::from_semitones(&[2, 1, 2, 2, 2, 2, 1]),
            ScaleType::PentatonicMajor => Interval::from_semitones(&[2, 2, 3, 2, 3]),
            ScaleType::PentatonicMinor => Interval::from_semitones(&[3, 2, 2, 3, 2]),
            ScaleType::Blues => Interval::from_semitones(&[3, 2, 1, 1, 3, 2]),
            ScaleType::Chromatic => Interval::from_semitones(&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]),
            ScaleType::WholeTone => Interval::from_semitones(&[2, 2, 2, 2, 2, 2]),
            ScaleType::Octatonic => Interval::from_semitones(&[1, 2, 1, 2, 1, 2, 1, 2]),
        }?;

        match mode {
            None => {}
            Some(mode) => {
                match mode {
                    Ionian => {}
                    Dorian => intervals.rotate_left(1),
                    Phrygian => intervals.rotate_left(2),
                    Lydian => intervals.rotate_left(3),
                    Mixolydian => intervals.rotate_left(4),
                    Aeolian => intervals.rotate_left(5),
                    Locrian => intervals.rotate_left(6),
                    // New scale types don't have modal variations
                    Mode::PentatonicMajor
                    | Mode::PentatonicMinor
                    | Mode::Blues
                    | Mode::Chromatic
                    | Mode::WholeTone => {}
                    _ => {}
                };
            }
        };

        Ok(Scale {
            tonic,
            octave,
            scale_type,
            mode,
            intervals,
            direction,
        })
    }

    /// Parse a scale from a tonic and mode, using the requested direction.
    ///
    /// The complete input is trimmed once. The tonic parser reads its maximal prefix; mode
    /// recognition receives the exact remaining suffix, including any separator whitespace.
    /// The returned scale starts in octave 4.
    ///
    /// # Errors
    ///
    /// Returns [`ScaleError::InvalidRegex`] for an invalid tonic prefix, or
    /// [`ScaleError::ModeFromRegex`]
    /// when no supported mode is recognized.
    pub fn from_regex_in_direction(string: &str, direction: Direction) -> Result<Self, ScaleError> {
        let input = string.trim();
        let (tonic, tonic_match) = Pitch::from_regex(input).map_err(|error| match error {
            crate::note::NoteError::InvalidPitch => ScaleError::InvalidRegex,
            other => ScaleError::Note(other),
        })?;
        let mode_string = &input[tonic_match.end()..];
        let (mode, _) = Mode::from_regex(mode_string)?;
        let scale_type = ScaleType::from_mode(mode);
        let octave = 4;
        let scale = Scale::new(scale_type, tonic, octave, Some(mode), direction)?;
        Ok(scale)
    }

    /// Parse an ascending scale from a tonic and mode.
    ///
    /// This is the ascending-direction convenience wrapper for
    /// [`from_regex_in_direction`](Self::from_regex_in_direction).
    ///
    /// # Errors
    ///
    /// Returns the tonic or mode recognition errors documented by
    /// [`from_regex_in_direction`](Self::from_regex_in_direction).
    pub fn from_regex(string: &str) -> Result<Self, ScaleError> {
        Self::from_regex_in_direction(string, Direction::Ascending)
    }

    /// Find all scales whose pitch-class set contains the given pitches.
    /// Returns (tonic, mode) pairs sorted by closeness of fit (smallest
    /// matching scale first).
    pub fn identify(pitches: &[Pitch]) -> Vec<(Pitch, Mode)> {
        use strum::IntoEnumIterator;

        if pitches.is_empty() {
            return vec![];
        }
        let target = crate::set_class::cyclic_set(pitches.iter().map(|pitch| pitch.as_u8()));
        let mut matches = Vec::new();
        for (mode_index, mode) in Mode::iter().enumerate() {
            let scale_type = ScaleType::from_mode(mode);
            if let Ok(scale) = Scale::new(
                scale_type,
                Pitch::from_u8(0),
                4,
                Some(mode),
                Direction::Ascending,
            ) {
                let template =
                    crate::set_class::cyclic_set(scale.pitch_classes_in_traversal_order());
                for root in template.translated_containing(&target) {
                    matches.push((template.points().len(), root, mode_index, mode));
                }
            }
        }
        matches.sort_by_key(|&(size, root, mode_index, _)| (size, root, mode_index));
        matches
            .into_iter()
            .map(|(_, root, _, mode)| {
                (
                    Pitch::from_u8(u8::try_from(root).expect("root below twelve")),
                    mode,
                )
            })
            .collect()
    }

    /// Return the ascending-prefix distances in the stored interval recipe.
    ///
    /// For descending scales this retains its historical ascending meaning;
    /// it does not describe the directed traversal.
    pub fn absolute_intervals(&self) -> Vec<Interval> {
        // Constructors and deserialization validate a positive 12-semitone
        // recipe. Its exclusive starts therefore fit in u8 and Interval.
        let steps: Vec<u32> = self
            .intervals
            .iter()
            .map(|interval| u32::from(interval.semitone_count))
            .collect();
        music_comp_discrete_maths::sequence::exclusive_prefix_sums(&steps)
            .expect("validated scale prefixes fit in u32")
            .into_iter()
            .map(|start| {
                let semitones = u8::try_from(start).expect("validated scale starts fit in u8");
                Interval::from_semitone(semitones).expect("scale starts lie below 12")
            })
            .collect()
    }
}

impl Notes for Scale {
    type Error = ScaleError;

    fn notes(&self) -> Result<Vec<Note>, Self::Error> {
        self.spelled_targets()
            .into_iter()
            .map(|(pitch, target)| {
                crate::note::note_from_spelling_and_absolute(pitch, target)
                    .map_err(ScaleError::Note)
            })
            .collect()
    }
}

fn mode_is_compatible(scale_type: ScaleType, mode: Option<Mode>) -> bool {
    use Mode::*;
    match scale_type {
        ScaleType::Diatonic => {
            mode.is_none()
                || matches!(
                    mode,
                    Some(Ionian | Dorian | Phrygian | Lydian | Mixolydian | Aeolian | Locrian)
                )
        }
        ScaleType::HarmonicMinor => mode.is_none() || mode == Some(HarmonicMinor),
        ScaleType::MelodicMinor => mode.is_none() || mode == Some(MelodicMinor),
        ScaleType::PentatonicMajor => mode.is_none() || mode == Some(PentatonicMajor),
        ScaleType::PentatonicMinor => mode.is_none() || mode == Some(PentatonicMinor),
        ScaleType::Blues => mode.is_none() || mode == Some(Blues),
        ScaleType::Chromatic => mode.is_none() || mode == Some(Chromatic),
        ScaleType::WholeTone => mode.is_none() || mode == Some(WholeTone),
        ScaleType::Octatonic => mode.is_none(),
    }
}

impl Default for Scale {
    fn default() -> Self {
        Scale::new(
            ScaleType::Diatonic,
            Pitch {
                letter: NoteLetter::C,
                accidental: 0,
            },
            4,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap()
    }
}

#[cfg(feature = "serde")]
fn deserialize_required_mode<'de, D>(deserializer: D) -> Result<Option<Mode>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    <Option<Mode> as serde::Deserialize>::deserialize(deserializer)
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Scale {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            tonic: Pitch,
            octave: u8,
            scale_type: ScaleType,
            #[serde(deserialize_with = "deserialize_required_mode")]
            mode: Option<Mode>,
            intervals: Vec<Interval>,
            direction: Direction,
        }

        use serde::de::Error as _;
        let wire = Wire::deserialize(deserializer)?;
        let canonical = Scale::new(
            wire.scale_type,
            wire.tonic,
            wire.octave,
            wire.mode,
            wire.direction,
        )
        .map_err(D::Error::custom)?;
        if wire.intervals != canonical.intervals {
            return Err(D::Error::custom(
                "scale intervals do not match its type, mode, and direction",
            ));
        }
        Ok(Self {
            tonic: wire.tonic,
            octave: wire.octave,
            scale_type: wire.scale_type,
            mode: wire.mode,
            intervals: wire.intervals,
            direction: wire.direction,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::NoteLetter;
    use strum::IntoEnumIterator;

    fn allowed(scale_type: ScaleType, mode: Option<Mode>) -> bool {
        match scale_type {
            ScaleType::Diatonic => {
                mode.is_none()
                    || matches!(
                        mode,
                        Some(
                            Mode::Ionian
                                | Mode::Dorian
                                | Mode::Phrygian
                                | Mode::Lydian
                                | Mode::Mixolydian
                                | Mode::Aeolian
                                | Mode::Locrian
                        )
                    )
            }
            ScaleType::HarmonicMinor => mode.is_none() || mode == Some(Mode::HarmonicMinor),
            ScaleType::MelodicMinor => mode.is_none() || mode == Some(Mode::MelodicMinor),
            ScaleType::PentatonicMajor => mode.is_none() || mode == Some(Mode::PentatonicMajor),
            ScaleType::PentatonicMinor => mode.is_none() || mode == Some(Mode::PentatonicMinor),
            ScaleType::Blues => mode.is_none() || mode == Some(Mode::Blues),
            ScaleType::Chromatic => mode.is_none() || mode == Some(Mode::Chromatic),
            ScaleType::WholeTone => mode.is_none() || mode == Some(Mode::WholeTone),
            ScaleType::Octatonic => mode.is_none(),
        }
    }

    #[test]
    fn core_sound_contract_scale_matrix_views_and_atomic_pattern() {
        let modes = std::iter::once(None)
            .chain(Mode::iter().map(Some))
            .collect::<Vec<_>>();
        let mut accepted = 0;
        let mut rejected = 0;
        for scale_type in ScaleType::iter() {
            for mode in modes.iter().copied() {
                for direction in [Direction::Ascending, Direction::Descending] {
                    let valid = allowed(scale_type, mode);
                    let result =
                        Scale::new(scale_type, Pitch::new(NoteLetter::C, 0), 4, mode, direction);
                    assert_eq!(
                        result.is_ok(),
                        valid,
                        "{scale_type:?} {mode:?} {direction:?}"
                    );
                    if valid {
                        accepted += 1;
                    } else {
                        rejected += 1;
                        assert!(matches!(result, Err(ScaleError::IncompatibleMode { .. })));
                    }
                }
            }
        }
        assert_eq!((accepted, rejected), (46, 224));

        let mut scale = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::G, 0),
            4,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap();
        let before = scale.clone();
        assert!(scale
            .set_pattern(
                ScaleType::Diatonic,
                Some(Mode::PentatonicMajor),
                Direction::Descending
            )
            .is_err());
        assert_eq!(scale, before);
        let notes = scale.notes().unwrap();
        assert_eq!(
            notes.iter().map(|n| n.pitch.as_u8()).collect::<Vec<_>>(),
            scale.pitch_classes_in_traversal_order()
        );

        let mut high = scale.clone();
        high.set_octave(u8::MAX);
        assert!(high.notes().is_err());
        assert_eq!(high.pitch_classes_in_traversal_order().len(), 8);

        let c_sharp = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::C, 1),
            4,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap();
        assert_eq!(
            c_sharp.notes().unwrap()[6],
            Note::new(Pitch::new(NoteLetter::B, 1), 4)
        );
        let g_flat = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::G, -1),
            4,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap();
        assert_eq!(
            g_flat.notes().unwrap()[3],
            Note::new(Pitch::new(NoteLetter::C, -1), 5)
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn core_sound_contract_scale_dependent_wire_validation() {
        let scale = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::C, 0),
            4,
            None,
            Direction::Ascending,
        )
        .unwrap();
        let value = serde_json::to_value(&scale).unwrap();
        assert!(serde_json::from_value::<Scale>(value.clone()).is_ok());
        let mut missing_mode = value.clone();
        missing_mode.as_object_mut().unwrap().remove("mode");
        assert!(serde_json::from_value::<Scale>(missing_mode).is_err());
        let mut unknown = value.clone();
        unknown["extra"] = serde_json::json!(true);
        assert!(serde_json::from_value::<Scale>(unknown).is_err());
        let mut incompatible = value.clone();
        incompatible["mode"] = serde_json::json!("PentatonicMajor");
        assert!(serde_json::from_value::<Scale>(incompatible).is_err());
        let mut noncanonical = value.clone();
        noncanonical["intervals"][0]["quality"] = serde_json::json!("Minor");
        assert!(serde_json::from_value::<Scale>(noncanonical).is_err());
        let mut equivalent = value;
        equivalent["mode"] = serde_json::json!("Ionian");
        assert!(serde_json::from_value::<Scale>(equivalent).is_ok());

        let ascending = Scale::new(
            ScaleType::MelodicMinor,
            Pitch::new(NoteLetter::C, 0),
            4,
            Some(Mode::MelodicMinor),
            Direction::Ascending,
        )
        .unwrap();
        let mut stale = serde_json::to_value(ascending).unwrap();
        stale["direction"] = serde_json::json!("Descending");
        assert!(serde_json::from_value::<Scale>(stale).is_err());
        let diatonic = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::C, 0),
            4,
            None,
            Direction::Ascending,
        )
        .unwrap();
        let mut equivalent_direction = serde_json::to_value(diatonic).unwrap();
        equivalent_direction["direction"] = serde_json::json!("Descending");
        assert!(serde_json::from_value::<Scale>(equivalent_direction).is_ok());
    }
}
