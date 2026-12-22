//! Intervals between notes.

mod errors;

pub use errors::IntervalError;

use crate::note::{note_from_spelling_and_absolute, pitch_class_distance, transpose_pitch_class};
use crate::note::{Note, NoteError, Pitch};
use std::fmt;
use std::fmt::Display;
use strum_macros::Display;

/// The quality of an interval; major, minor, etc.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Quality {
    /// A perfect interval; unisons, fourths, fifths, and octaves.
    Perfect,
    Major,
    Minor,
    Augmented,
    Diminished,
}

impl Display for Quality {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let string = match self {
            Quality::Perfect => "P",
            Quality::Major => "M",
            Quality::Minor => "m",
            Quality::Augmented => "A",
            Quality::Diminished => "d",
        };
        write!(f, "{}", string)
    }
}

/// The number of an interval.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Number {
    Unison,
    Second,
    Third,
    Fourth,
    Fifth,
    Sixth,
    Seventh,
    Octave,
    Ninth,
    Tenth,
    Eleventh,
    Twelfth,
    Thirteenth,
    Fourteenth,
    Fifteenth,
}

impl Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let string = match self {
            Number::Unison => "1",
            Number::Second => "2",
            Number::Third => "3",
            Number::Fourth => "4",
            Number::Fifth => "5",
            Number::Sixth => "6",
            Number::Seventh => "7",
            Number::Octave => "8",
            Number::Ninth => "9",
            Number::Tenth => "10",
            Number::Eleventh => "11",
            Number::Twelfth => "12",
            Number::Thirteenth => "13",
            Number::Fourteenth => "14",
            Number::Fifteenth => "15",
        };
        write!(f, "{}", string)
    }
}

/// A step between notes.
#[derive(Display, Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Step {
    /// A semitone step.
    Half,
    /// A tone step.
    Whole,
    /// A tritone step.
    Tritone,
}

/// An interval between two notes.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Interval {
    /// The number of semitones between the notes.
    pub semitone_count: u8,
    /// The quality of the interval.
    pub quality: Quality,
    /// The number of the interval.
    pub number: Number,
    /// The step of the interval.
    pub step: Option<Step>,
}

impl Interval {
    /// Create a new interval.
    pub fn new(semitone_count: u8, quality: Quality, number: Number, step: Option<Step>) -> Self {
        Interval {
            semitone_count,
            quality,
            number,
            step,
        }
    }

    /// Creates multiple intervals each based on the number of semitones from the root.
    ///
    /// # Errors
    ///
    /// Fails if any interval exceeds 24 semitones.
    pub fn from_semitones(semi_tones: &[u8]) -> Result<Vec<Self>, IntervalError> {
        let mut intervals: Vec<Interval> = vec![];

        if semi_tones.is_empty() {
            return Err(IntervalError::InvalidInterval);
        }

        for i in semi_tones {
            let interval = Self::from_semitone(*i)?;
            intervals.push(interval);
        }

        Ok(intervals)
    }

    /// Create an interval based on the number of semitones from the root.
    ///
    /// # Errors
    ///
    /// Fails if `sc` exceeds 24 semitones.
    pub fn from_semitone(sc: u8) -> Result<Self, IntervalError> {
        let (number, quality, mut step): (Number, Quality, Option<Step>);
        step = None;

        match sc {
            0 => {
                number = Number::Unison;
                quality = Quality::Perfect;
            }
            1 => {
                number = Number::Second;
                quality = Quality::Minor;
                step = Some(Step::Half);
            }
            2 => {
                number = Number::Second;
                quality = Quality::Major;
                step = Some(Step::Whole);
            }
            3 => {
                number = Number::Third;
                quality = Quality::Minor;
            }
            4 => {
                number = Number::Third;
                quality = Quality::Major;
            }
            5 => {
                number = Number::Fourth;
                quality = Quality::Perfect;
            }
            6 => {
                number = Number::Fifth;
                quality = Quality::Diminished;
                step = Some(Step::Tritone);
            }
            7 => {
                number = Number::Fifth;
                quality = Quality::Perfect;
            }
            8 => {
                number = Number::Sixth;
                quality = Quality::Minor;
            }
            9 => {
                number = Number::Sixth;
                quality = Quality::Major;
            }
            10 => {
                number = Number::Seventh;
                quality = Quality::Minor;
            }
            11 => {
                number = Number::Seventh;
                quality = Quality::Major;
            }
            12 => {
                number = Number::Octave;
                quality = Quality::Perfect;
            }
            13..=24 => {
                // Compound intervals = simple interval + octave
                let simple = Self::from_semitone(sc - 12)?;
                number = match simple.number {
                    Number::Unison => Number::Octave,
                    Number::Second => Number::Ninth,
                    Number::Third => Number::Tenth,
                    Number::Fourth => Number::Eleventh,
                    Number::Fifth => Number::Twelfth,
                    Number::Sixth => Number::Thirteenth,
                    Number::Seventh => Number::Fourteenth,
                    Number::Octave => Number::Fifteenth,
                    _ => return Err(IntervalError::InvalidInterval),
                };
                quality = simple.quality;
            }
            _ => {
                return Err(IntervalError::InvalidInterval);
            }
        };

        Ok(Interval {
            semitone_count: sc,
            number,
            quality,
            step,
        })
    }

    /// Returns true if this interval spans more than one octave.
    pub fn is_compound(&self) -> bool {
        self.semitone_count > 12
    }

    /// Returns the simple (within-octave) equivalent of a compound interval.
    pub fn simple(&self) -> Interval {
        if self.semitone_count <= 12 {
            return *self;
        }
        let simple = self.semitone_count % 12;
        Interval::from_semitone(if simple == 0 && self.semitone_count > 0 {
            12
        } else {
            simple
        })
        .unwrap_or(*self)
    }

    /// Calculate the interval between two pitches using letter names to
    /// determine the interval number and semitone distance for quality.
    ///
    /// This distinguishes augmented 4th (F to B) from diminished 5th (F to Cb)
    /// even though both span 6 semitones. Only handles standard qualities
    /// (Perfect, Major, Minor, Augmented, Diminished); returns Err for
    /// doubly-augmented/diminished intervals.
    ///
    /// # Errors
    ///
    /// Returns [`IntervalError::InvalidInterval`] when the pitch spelling
    /// requires a quality outside the supported standard set.
    pub fn between(from: &Pitch, to: &Pitch) -> Result<Self, IntervalError> {
        let letter_dist = from.letter.distance_to(to.letter);
        let semitone_dist = pitch_class_distance(from.as_u8(), to.as_u8());

        let number = match letter_dist {
            0 => Number::Unison,
            1 => Number::Second,
            2 => Number::Third,
            3 => Number::Fourth,
            4 => Number::Fifth,
            5 => Number::Sixth,
            6 => Number::Seventh,
            _ => return Err(IntervalError::InvalidInterval),
        };

        // Expected semitone count for the "natural" version of each interval
        let natural_semitones: u8 = match number {
            Number::Unison => 0,
            Number::Second => 2,
            Number::Third => 4,
            Number::Fourth => 5,
            Number::Fifth => 7,
            Number::Sixth => 9,
            Number::Seventh => 11,
            Number::Octave => 12,
            // between() only produces simple intervals (letter_dist 0-6)
            _ => return Err(IntervalError::InvalidInterval),
        };

        let is_perfect_kind = matches!(
            number,
            Number::Unison | Number::Fourth | Number::Fifth | Number::Octave
        );

        // diff: how many semitones above (+) or below (-) the natural interval
        let diff = semitone_dist as i8 - natural_semitones as i8;

        let quality = if is_perfect_kind {
            match diff {
                0 => Quality::Perfect,
                1 | -11 => Quality::Augmented,
                -1 | 11 => Quality::Diminished,
                _ => return Err(IntervalError::InvalidInterval),
            }
        } else {
            match diff {
                0 => Quality::Major,
                -1 | 11 => Quality::Minor,
                1 | -11 => Quality::Augmented,
                -2 | 10 => Quality::Diminished,
                _ => return Err(IntervalError::InvalidInterval),
            }
        };

        let step = match semitone_dist {
            1 => Some(Step::Half),
            2 => Some(Step::Whole),
            6 => Some(Step::Tritone),
            _ => None,
        };

        Ok(Interval {
            semitone_count: semitone_dist,
            quality,
            number,
            step,
        })
    }

    /// Creates an interval by inverting the given interval
    /// e.g. Perfect fifth (C to G) becomes a perfect fourth (G to C)
    pub fn invert(self) -> Result<Self, IntervalError> {
        if self.semitone_count == 12 {
            Self::from_semitone(12)
        } else {
            let adjusted = pitch_class_distance(self.semitone_count % 12, 0);
            Self::from_semitone(adjusted)
        }
    }

    /// Move the given note up by this interval.
    ///
    /// # Errors
    ///
    /// Returns a note error if the chosen canonical spelling cannot fit in a written octave.
    pub fn second_note_from(self, first_note: Note) -> Result<Note, NoteError> {
        if self.semitone_count == 0 {
            return Ok(first_note);
        }
        let target = i32::from(first_note.absolute_semitones()) + i32::from(self.semitone_count);
        let pitch = Pitch::from_u8(transpose_pitch_class(
            first_note.pitch.as_u8(),
            i64::from(self.semitone_count),
        ));
        note_from_spelling_and_absolute(pitch, target)
    }

    /// Move the given note down by this interval.
    ///
    /// # Errors
    ///
    /// Returns a note error if the chosen canonical spelling cannot fit in a written octave.
    pub fn second_note_down_from(self, first_note: Note) -> Result<Note, NoteError> {
        if self.semitone_count == 0 {
            return Ok(first_note);
        }
        let target = i32::from(first_note.absolute_semitones()) - i32::from(self.semitone_count);
        let pitch = Pitch::from_u8(transpose_pitch_class(
            first_note.pitch.as_u8(),
            -i64::from(self.semitone_count),
        ));
        note_from_spelling_and_absolute(pitch, target)
    }

    /// Produce the list of notes that have had each interval applied in order.
    ///
    /// # Errors
    ///
    /// Returns the first note error; no partial sequence is returned.
    pub fn to_notes(
        root: Note,
        intervals: impl IntoIterator<Item = Interval>,
    ) -> Result<Vec<Note>, NoteError> {
        let mut notes = vec![root];

        for interval in intervals {
            let interval_second_note = interval.second_note_from(notes.last().unwrap().clone())?;
            notes.push(interval_second_note);
        }

        Ok(notes)
    }

    /// Produce the list of notes that have had each interval applied in order.
    ///
    /// # Errors
    ///
    /// Returns the first note error; no partial sequence is returned.
    pub fn to_notes_reverse(
        root: Note,
        intervals: impl IntoIterator<Item = Interval>,
    ) -> Result<Vec<Note>, NoteError> {
        let mut notes = vec![root];

        let reversed = intervals
            .into_iter()
            .collect::<Vec<Interval>>()
            .into_iter()
            .rev();
        for interval in reversed {
            let interval_second_note =
                interval.second_note_down_from(notes.last().unwrap().clone())?;
            notes.push(interval_second_note);
        }

        Ok(notes)
    }
}

impl Default for Interval {
    fn default() -> Self {
        Interval {
            semitone_count: 0,
            quality: Quality::Perfect,
            number: Number::Unison,
            step: None,
        }
    }
}

impl Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Interval {
                semitone_count: _,
                quality: Quality::Diminished,
                number: Number::Fifth,
                step: _,
            } => write!(f, "T"),
            Interval {
                semitone_count: _,
                quality: Quality::Augmented,
                number: Number::Fourth,
                step: _,
            } => write!(f, "T"),
            Interval {
                semitone_count: _,
                quality: _,
                number: Number::Unison,
                step: _,
            } => write!(f, "1"),
            Interval {
                semitone_count: _,
                quality: _,
                number: Number::Octave,
                step: _,
            } => write!(f, "1"),
            _ => write!(f, "{}{}", self.quality, self.number),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::NoteLetter;

    #[test]
    fn core_sound_contract_interval_physical_sound_zero_and_bounds() {
        let c4 = Note::new(Pitch::new(NoteLetter::C, 0), 4);
        assert_eq!(
            Interval::from_semitone(7)
                .unwrap()
                .second_note_from(c4.clone())
                .unwrap()
                .absolute_semitones(),
            67
        );
        assert_eq!(
            Interval::from_semitone(12)
                .unwrap()
                .second_note_down_from(c4)
                .unwrap()
                .absolute_semitones(),
            48
        );
        let unusual = Note::new(Pitch::new(NoteLetter::C, 13), 7);
        assert_eq!(
            Interval::default()
                .second_note_from(unusual.clone())
                .unwrap(),
            unusual
        );
        assert!(Interval::from_semitone(1)
            .unwrap()
            .second_note_down_from(Note::new(Pitch::new(NoteLetter::C, 0), 0))
            .is_err());
        let root = Note::new(Pitch::new(NoteLetter::B, 0), u8::MAX);
        assert!(Interval::to_notes(
            root,
            [Interval::default(), Interval::from_semitone(1).unwrap()]
        )
        .is_err());
    }

    #[test]
    fn core_sound_contract_raw_interval_simple_and_inversion_extremes() {
        let raw_simple = Interval::new(5, Quality::Augmented, Number::Second, Some(Step::Half));
        assert_eq!(raw_simple.simple(), raw_simple);
        for (raw, simple) in [(13, 1), (24, 12), (25, 1), (255, 3)] {
            let value = Interval::new(raw, Quality::Major, Number::Second, None).simple();
            assert_eq!(value.semitone_count, simple);
        }
        assert_eq!(
            Interval::from_semitone(12)
                .unwrap()
                .invert()
                .unwrap()
                .semitone_count,
            12
        );
        assert_eq!(
            Interval::new(24, Quality::Perfect, Number::Octave, None)
                .invert()
                .unwrap()
                .semitone_count,
            0
        );
    }
}
