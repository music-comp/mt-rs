//! Chords.

mod errors;
mod number;
mod quality;

pub use errors::ChordError;
pub use number::Number;
pub use quality::Quality;

use crate::interval::Interval;
use crate::note::{
    inclusive_interval_offsets, pitch_class_distance, transpose_pitch_class, Note, NoteError,
    NoteLetter, Notes, Pitch,
};
use music_comp_discrete_maths::cyclic::forward_gap;
use Number::Triad;

/// A chord.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Chord {
    root: Pitch,
    octave: u8,
    intervals: Vec<Interval>,
    quality: Quality,
    number: Number,
    inversion: u8,
}

impl Chord {
    /// Return the root pitch spelling.
    pub fn root(&self) -> Pitch {
        self.root
    }
    /// Return the written bass/root octave.
    pub fn octave(&self) -> u8 {
        self.octave
    }
    /// Return the chord quality.
    pub fn quality(&self) -> Quality {
        self.quality
    }
    /// Return the chord number.
    pub fn number(&self) -> Number {
        self.number
    }
    /// Return the inversion index.
    pub fn inversion(&self) -> u8 {
        self.inversion
    }
    /// Return the ordered compound interval recipe.
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }

    /// Replace the root spelling.
    pub fn set_root(&mut self, root: Pitch) {
        self.root = root;
    }
    /// Replace the written bass/root octave.
    pub fn set_octave(&mut self, octave: u8) {
        self.octave = octave;
    }
    /// Replace chord kind and rebuild its canonical intervals.
    pub fn set_kind(&mut self, quality: Quality, number: Number) {
        self.quality = quality;
        self.number = number;
        self.intervals = Self::chord_intervals(quality, number);
        self.inversion %= (self.intervals.len() + 1) as u8;
    }
    /// Replace inversion, reducing it modulo the available chord tones.
    pub fn set_inversion(&mut self, inversion: u8) {
        self.inversion = inversion % (self.intervals.len() + 1) as u8;
    }

    /// Return pitch classes in chord-tone order, retaining extension duplicates.
    pub fn pitch_classes_in_chord_order(&self) -> Vec<u8> {
        let mut tones = self.spelled_tones();
        tones.rotate_left(self.inversion as usize);
        tones.into_iter().map(|pitch| pitch.as_u8()).collect()
    }

    fn tone_offsets(&self) -> Vec<u32> {
        inclusive_interval_offsets(
            self.intervals
                .iter()
                .map(|interval| interval.semitone_count),
        )
    }

    pub(crate) fn spelled_tones(&self) -> Vec<Pitch> {
        self.spelled_tones_at_offsets(&self.tone_offsets())
    }

    fn spelled_tones_at_offsets(&self, offsets: &[u32]) -> Vec<Pitch> {
        let mut tones = Vec::with_capacity(self.intervals.len() + 1);
        tones.push(self.root);
        let letter_offsets: &[u8] = match self.quality {
            Quality::Suspended2 => &[0, 1, 4, 6, 1, 3, 5],
            Quality::Suspended4 => &[0, 3, 4, 6, 1, 3, 5],
            _ => &[0, 2, 4, 6, 1, 3, 5],
        };
        let root_pc = self.root.as_u8();
        for (index, &cumulative) in offsets.iter().skip(1).enumerate() {
            let pc = transpose_pitch_class(root_pc, i64::from(cumulative));
            let offset = letter_offsets
                .get(index + 1)
                .copied()
                .unwrap_or(((index + 1) as u8 * 2) % 7);
            let letter = NoteLetter::from_index((self.root.letter as u8 + offset) % 7);
            let natural = Pitch::new(letter, 0).as_u8();
            let difference = pitch_class_distance(natural, pc);
            tones.push(match difference {
                0 => Pitch::new(letter, 0),
                1 => Pitch::new(letter, 1),
                11 => Pitch::new(letter, -1),
                _ => Pitch::from_u8(pc),
            });
        }
        tones
    }

    fn spelled_targets(&self) -> Vec<(Pitch, i32)> {
        let offsets = self.tone_offsets();
        let tones = self.spelled_tones_at_offsets(&offsets);
        let root_sound = i32::from(Note::new(self.root, self.octave).absolute_semitones());
        let mut spelled: Vec<_> = tones
            .into_iter()
            .zip(offsets)
            .map(|(tone, offset)| {
                (
                    tone,
                    root_sound + i32::try_from(offset).expect("chord offsets fit in i32"),
                )
            })
            .collect();
        spelled.rotate_left(self.inversion as usize);
        let anchor = i32::from(Note::new(spelled[0].0, self.octave).absolute_semitones());
        let translation = anchor - spelled[0].1;
        let mut previous = None;
        for (_, target) in &mut spelled {
            *target += translation;
            if let Some(last) = previous {
                while *target <= last {
                    *target += 12;
                }
            }
            previous = Some(*target);
        }
        spelled
    }

    /// Create a new chord.
    pub fn new(root: Pitch, quality: Quality, number: Number) -> Self {
        Self::with_inversion(root, quality, number, 0)
    }

    /// Create a new chord with a given inversion.
    pub fn with_inversion(root: Pitch, quality: Quality, number: Number, inversion: u8) -> Self {
        let intervals = Self::chord_intervals(quality, number);
        let inversion = inversion % (intervals.len() + 1) as u8;
        Chord {
            root,
            octave: 4,
            intervals,
            quality,
            number,
            inversion,
        }
    }

    ///
    /// # Errors
    ///
    /// Returns [`ChordError::InvalidNote`] when any whitespace-delimited token
    /// is not a pitch, or when fewer than two pitches remain after commas are
    /// removed. Returns [`ChordError::UnknownIntervalPattern`] when the
    /// successive pitch classes do not match a recognized chord pattern.
    pub fn from_string(string: &str) -> Result<Self, ChordError> {
        let notes: Vec<Pitch> = string
            .replace(',', "")
            .split_whitespace()
            .map(|x| Pitch::try_parse(x).ok_or_else(|| ChordError::InvalidNote(x.to_string())))
            .collect::<Result<Vec<_>, _>>()?;

        if notes.len() < 2 {
            return Err(ChordError::InvalidNote("need at least 2 notes".to_string()));
        }

        // Pitch::as_u8 returns a residue below 12, so the checked gap is
        // always in 1..=12 and fits in a byte. Preserve the supplied order.
        let intervals: Vec<u8> = notes
            .windows(2)
            .map(|pair| {
                let gap = forward_gap(12, u32::from(pair[0].as_u8()), u32::from(pair[1].as_u8()))
                    .expect("pitch residues are within the twelve-class period");
                u8::try_from(gap).expect("a twelve-class gap fits in u8")
            })
            .collect();

        Chord::from_interval(notes[0], &intervals)
    }

    ///
    /// # Errors
    ///
    /// Returns [`ChordError::UnknownIntervalPattern`] when the complete
    /// interval slice does not match a recognized chord pattern.
    pub fn from_interval(root: Pitch, interval: &[u8]) -> Result<Self, ChordError> {
        use Number::*;
        use Quality::*;
        let (quality, number) = match *interval {
            [4, 3] => (Major, Triad),
            [3, 4] => (Minor, Triad),
            [2, 5] => (Suspended2, Triad),
            [5, 2] => (Suspended4, Triad),
            [4, 4] => (Augmented, Triad),
            [3, 3] => (Diminished, Triad),
            [4, 3, 4] => (Major, Seventh),
            [3, 4, 3] => (Minor, Seventh),
            [4, 4, 2] => (Augmented, Seventh),
            [4, 4, 3] => (Augmented, MajorSeventh),
            [3, 3, 3] => (Diminished, Seventh),
            [3, 3, 4] => (HalfDiminished, Seventh),
            [3, 4, 4] => (Minor, MajorSeventh),
            [4, 3, 3] => (Dominant, Seventh),
            [2, 5, 3] => (Suspended2, Seventh),
            [5, 2, 3] => (Suspended4, Seventh),
            [4, 3, 3, 4] => (Dominant, Ninth),
            [4, 3, 4, 3] => (Major, Ninth),
            [4, 3, 3, 4, 3] => (Dominant, Eleventh),
            [4, 3, 4, 3, 3] => (Major, Eleventh),
            [3, 4, 3, 4, 3] => (Minor, Eleventh),
            [4, 3, 3, 4, 3, 4] => (Dominant, Thirteenth),
            [4, 3, 4, 3, 3, 4] => (Major, Thirteenth),
            [3, 4, 3, 4, 3, 4] => (Minor, Thirteenth),
            _ => return Err(ChordError::UnknownIntervalPattern(interval.to_vec())),
        };
        Ok(Self::new(root, quality, number))
    }

    /// Identify possible chords from a set of pitches.
    /// Tries each pitch as the potential root and determines inversion
    /// from which chord tone is in the bass (first input pitch).
    pub fn identify(pitches: &[Pitch]) -> Vec<Chord> {
        if pitches.len() < 2 {
            return vec![];
        }

        let pcs: Vec<u8> = pitches.iter().map(|p| p.as_u8()).collect();
        let n = pcs.len();
        let mut results = Vec::new();

        for root_idx in 0..n {
            let root = pitches[root_idx];
            let root_pc = pcs[root_idx];

            // Compute intervals from this root to all other pitches
            let mut above_root: Vec<u8> = pcs
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != root_idx)
                .map(|(_, &pc)| pitch_class_distance(root_pc, pc))
                .collect();
            above_root.sort();

            // Convert to adjacent step intervals (what from_interval expects)
            let mut steps = Vec::new();
            let mut prev = 0u8;
            for &interval in &above_root {
                steps.push(interval - prev);
                prev = interval;
            }

            if let Ok(chord) = Self::from_interval(root, &steps) {
                // Determine inversion: which chord tone is the bass (first input pitch)?
                let bass_pc = pcs[0];
                let root_chord = Self::new(root, chord.quality, chord.number);
                let chord_pcs = root_chord.pitch_classes_in_chord_order();
                let inversion = chord_pcs.iter().position(|&pc| pc == bass_pc).unwrap_or(0);

                let mut chord = chord;
                chord.inversion = inversion as u8;
                results.push(chord);
            }
        }

        results
    }

    pub fn chord_intervals(quality: Quality, number: Number) -> Vec<Interval> {
        use Number::*;
        use Quality::*;
        match (&quality, &number) {
            // Triads
            (Major, Triad) | (Dominant, Triad) => Interval::from_semitones(&[4, 3]),
            (Minor, Triad) => Interval::from_semitones(&[3, 4]),
            (Suspended2, Triad) => Interval::from_semitones(&[2, 5]),
            (Suspended4, Triad) => Interval::from_semitones(&[5, 2]),
            (Augmented, Triad) => Interval::from_semitones(&[4, 4]),
            (Diminished, Triad) | (HalfDiminished, Triad) => Interval::from_semitones(&[3, 3]),
            // Sevenths
            (Major, Seventh) | (Major, MajorSeventh) => Interval::from_semitones(&[4, 3, 4]),
            (Minor, Seventh) => Interval::from_semitones(&[3, 4, 3]),
            (Augmented, Seventh) => Interval::from_semitones(&[4, 4, 2]),
            (Augmented, MajorSeventh) => Interval::from_semitones(&[4, 4, 3]),
            (Diminished, Seventh) => Interval::from_semitones(&[3, 3, 3]),
            (HalfDiminished, Seventh) => Interval::from_semitones(&[3, 3, 4]),
            (Minor, MajorSeventh) => Interval::from_semitones(&[3, 4, 4]),
            (Dominant, Seventh) => Interval::from_semitones(&[4, 3, 3]),
            // Dominant MajorSeventh is musically the same as Major Seventh
            (Dominant, MajorSeventh) => Interval::from_semitones(&[4, 3, 4]),
            (Diminished, MajorSeventh) | (HalfDiminished, MajorSeventh) => {
                Interval::from_semitones(&[3, 3, 5])
            }
            // Ninths
            (Dominant, Ninth) => Interval::from_semitones(&[4, 3, 3, 4]),
            (Major, Ninth) => Interval::from_semitones(&[4, 3, 4, 3]),
            (Minor, Ninth) => Interval::from_semitones(&[3, 4, 3, 4]),
            (Augmented, Ninth) => Interval::from_semitones(&[4, 4, 2, 4]),
            (Diminished, Ninth) => Interval::from_semitones(&[3, 3, 3, 5]),
            (HalfDiminished, Ninth) => Interval::from_semitones(&[3, 3, 4, 4]),
            // Elevenths
            (Dominant, Eleventh) => Interval::from_semitones(&[4, 3, 3, 4, 3]),
            (Major, Eleventh) => Interval::from_semitones(&[4, 3, 4, 3, 3]),
            (Minor, Eleventh) => Interval::from_semitones(&[3, 4, 3, 4, 3]),
            (Augmented, Eleventh) => Interval::from_semitones(&[4, 4, 2, 4, 3]),
            (Diminished, Eleventh) => Interval::from_semitones(&[3, 3, 3, 5, 3]),
            (HalfDiminished, Eleventh) => Interval::from_semitones(&[3, 3, 4, 4, 3]),
            // Thirteenths
            (Dominant, Thirteenth) => Interval::from_semitones(&[4, 3, 3, 4, 3, 4]),
            (Major, Thirteenth) => Interval::from_semitones(&[4, 3, 4, 3, 3, 4]),
            (Minor, Thirteenth) => Interval::from_semitones(&[3, 4, 3, 4, 3, 4]),
            (Augmented, Thirteenth) => Interval::from_semitones(&[4, 4, 2, 4, 3, 4]),
            (Diminished, Thirteenth) => Interval::from_semitones(&[3, 3, 3, 5, 3, 4]),
            (HalfDiminished, Thirteenth) => Interval::from_semitones(&[3, 3, 4, 4, 3, 4]),
            // Suspended sevenths
            (Suspended2, Seventh) => Interval::from_semitones(&[2, 5, 3]),
            (Suspended4, Seventh) => Interval::from_semitones(&[5, 2, 3]),
            // Suspended extensions beyond 7th default to their base triad
            (Suspended2, _) => Interval::from_semitones(&[2, 5]),
            (Suspended4, _) => Interval::from_semitones(&[5, 2]),
        }
        .unwrap()
    }

    /// Parse a chord from a symbolic prefix, with an optional slash inversion or bass note.
    ///
    /// Leading and trailing whitespace around the complete input is ignored. The first slash
    /// ends the chord prefix; the root is read first, quality is recognized at the beginning of
    /// the exact remaining prefix, and the extension search starts after that quality match.
    /// Unrecognized quality text retains the Major/Triad default. An unrecognized extension
    /// after a recognized quality defaults to Triad.
    ///
    /// The trimmed slash suffix is accepted as a `u8` inversion when possible and reduced modulo
    /// the chord's tone count. Otherwise, a recognized maximal pitch prefix selects the first
    /// exactly equal spelled tone; trailing text after a valid pitch prefix is tolerated.
    /// An empty suffix, an invalid or unrecognized pitch prefix, a nonmember bass, or a number
    /// outside `u8` falls back to root position (inversion zero).
    /// Parsing recognizes symbolic pitches and does not realize physical notes.
    ///
    /// # Errors
    ///
    /// Returns [`ChordError::InvalidRegex`] when the
    /// root prefix is not a pitch. Physical note generation errors are reported later by
    /// [`Notes::notes`], not by this method.
    pub fn from_regex(string: &str) -> Result<Self, ChordError> {
        let input = string.trim();
        let slash_option = input.find('/');
        let head = &input[..slash_option.unwrap_or(input.len())];
        let (pitch, pitch_match) = Pitch::from_regex(head).map_err(|error| match error {
            NoteError::InvalidPitch => ChordError::InvalidRegex,
            other => ChordError::Note(other),
        })?;

        let bass_note_result = if let Some(slash) = slash_option {
            Pitch::from_regex(input[slash + 1..].trim())
        } else {
            Err(NoteError::InvalidPitch)
        };
        let inversion_num_option = if let Some(slash) = slash_option {
            input[slash + 1..].trim().parse::<u8>().ok()
        } else {
            None
        };

        let quality_input = &head[pitch_match.end()..];
        let (quality, quality_match_option) = Quality::from_regex(quality_input)?;

        let number = if let Some(quality_match) = quality_match_option {
            Number::from_regex(&quality_input[quality_match.end()..])
                .unwrap_or((Triad, None))
                .0
        } else {
            Triad
        };

        let chord =
            Chord::with_inversion(pitch, quality, number, inversion_num_option.unwrap_or(0));

        if let Ok((bass_note, _)) = bass_note_result {
            let tones = chord.spelled_tones();
            let inversion = tones
                .iter()
                .position(|pitch| *pitch == bass_note)
                .unwrap_or(0);

            if inversion != 0 {
                return Ok(Chord::with_inversion(
                    pitch,
                    quality,
                    number,
                    inversion as u8,
                ));
            }
        }

        Ok(chord)
    }
}

impl Notes for Chord {
    type Error = ChordError;

    fn notes(&self) -> Result<Vec<Note>, Self::Error> {
        self.spelled_targets()
            .into_iter()
            .map(|(pitch, target)| {
                crate::note::note_from_spelling_and_absolute(pitch, target)
                    .map_err(ChordError::Note)
            })
            .collect()
    }
}

impl Default for Chord {
    fn default() -> Self {
        let quality = Quality::Major;
        let number = Number::Triad;
        Chord {
            root: Pitch {
                letter: NoteLetter::C,
                accidental: 0,
            },
            octave: 4,
            intervals: Self::chord_intervals(quality, number),
            quality,
            number,
            inversion: 0,
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Chord {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            root: Pitch,
            octave: u8,
            intervals: Vec<Interval>,
            quality: Quality,
            number: Number,
            inversion: u8,
        }

        use serde::de::Error as _;
        let wire = Wire::deserialize(deserializer)?;
        let canonical = Chord::chord_intervals(wire.quality, wire.number);
        if wire.intervals != canonical {
            return Err(D::Error::custom("chord intervals do not match its kind"));
        }
        if usize::from(wire.inversion) > canonical.len() {
            return Err(D::Error::custom(
                "chord inversion is outside its tone count",
            ));
        }
        Ok(Self {
            root: wire.root,
            octave: wire.octave,
            intervals: wire.intervals,
            quality: wire.quality,
            number: wire.number,
            inversion: wire.inversion,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::NoteLetter;

    #[test]
    fn core_sound_contract_chord_spelling_inversion_and_pc_order() {
        let cb_major = Chord::new(Pitch::new(NoteLetter::C, -1), Quality::Major, Number::Triad);
        let notes = cb_major.notes().unwrap();
        assert_eq!(
            notes
                .iter()
                .map(|note| note.pitch.to_string())
                .collect::<Vec<_>>(),
            ["Cb", "Eb", "Gb"]
        );
        assert_eq!(
            notes
                .iter()
                .map(|note| note.absolute_semitones())
                .collect::<Vec<_>>(),
            [59, 63, 66]
        );

        let mut ab_minor = Chord::with_inversion(
            Pitch::new(NoteLetter::A, -1),
            Quality::Minor,
            Number::Triad,
            1,
        );
        ab_minor.set_octave(0);
        let notes = ab_minor.notes().unwrap();
        assert_eq!(
            notes
                .iter()
                .map(|note| note.pitch.to_string())
                .collect::<Vec<_>>(),
            ["Cb", "Eb", "Ab"]
        );
        assert_eq!(
            notes
                .iter()
                .map(|note| note.absolute_semitones())
                .collect::<Vec<_>>(),
            [11, 15, 20]
        );
        assert_eq!(ab_minor.pitch_classes_in_chord_order(), [11, 3, 8]);

        let diminished = Chord::new(
            Pitch::new(NoteLetter::C, 0),
            Quality::Diminished,
            Number::Thirteenth,
        );
        assert_eq!(
            diminished.pitch_classes_in_chord_order(),
            [0, 3, 6, 9, 2, 5, 9]
        );
        let mut inversion = diminished.clone();
        inversion.set_inversion(1);
        assert_eq!(
            inversion.pitch_classes_in_chord_order(),
            [3, 6, 9, 2, 5, 9, 0]
        );

        let mut changed = Chord::with_inversion(
            Pitch::new(NoteLetter::G, 0),
            Quality::Major,
            Number::Ninth,
            4,
        );
        changed.set_kind(Quality::Major, Number::Triad);
        assert_eq!(changed.inversion(), 1);
        assert_eq!(
            changed
                .intervals()
                .iter()
                .map(|i| i.semitone_count)
                .collect::<Vec<_>>(),
            [4, 3]
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn core_sound_contract_chord_dependent_wire_validation() {
        let value = serde_json::to_value(Chord::default()).unwrap();
        assert!(serde_json::from_value::<Chord>(value.clone()).is_ok());
        let mut missing = value.clone();
        missing.as_object_mut().unwrap().remove("inversion");
        assert!(serde_json::from_value::<Chord>(missing).is_err());
        let mut unknown = value.clone();
        unknown["extra"] = serde_json::json!(true);
        assert!(serde_json::from_value::<Chord>(unknown).is_err());
        let mut stale = value.clone();
        stale["intervals"][0]["quality"] = serde_json::json!("Minor");
        assert!(serde_json::from_value::<Chord>(stale).is_err());
        let mut inversion = value.clone();
        inversion["inversion"] = serde_json::json!(255);
        assert!(serde_json::from_value::<Chord>(inversion).is_err());
        let mut equivalent = value;
        equivalent["quality"] = serde_json::json!("Dominant");
        assert!(serde_json::from_value::<Chord>(equivalent).is_ok());
    }
}
