//! Generating stacks and named chords.
//!
//! Use [Recipe] for independent starts, branches and interleaved voices,
//! [Stack] for an arbitrary sequence of intervals and [Chord] for the
//! established vocabulary of qualities, extensions and inversions. Recover
//! its recipe with [Chord::stack]. A system label is optional.
//!
//! Use [PitchContent] across types to compare pitch classes and [ToRecipe]
//! to replay a supplied construction. Borrow a named chord's instructions
//! as `&Recipe` with [AsRef]. [Recipe] also implements [crate::note::Notes].
//!
//! Compare [Stack::pitch_class_set] for pitch content. To ask whether the
//! **given order** is an OTH stack, convert to [crate::quintal::PcStack].
//! To ask whether **some order** works, project to [crate::quintal::PcChord]
//! and ask for its [quintal stack](crate::quintal::PcChord::quintal_stack).
//!
//! ```
//! use music_comp_mt::{chord::{Stack, StackStep}, quintal::{PcChord, PcStack}};
//! let thirds = Stack::tetrad("D".parse()?, [3, 4, 3].map(StackStep::third))?;
//! assert!(PcStack::try_from(&thirds).is_err());
//! let set = PcChord::try_from(&thirds)?;
//! assert!(set.quintal_stack().is_some());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod errors;
mod named;
mod number;
mod quality;
mod recipe;
pub(crate) mod stack;
mod traits;

pub use errors::ChordError;
pub use number::Number;
pub use quality::Quality;
pub use recipe::{Recipe, RecipeError, Voice};
pub use stack::{Construction, HarmonicSystem, Stack, StackError, StackStep};
pub use traits::{PitchContent, ToRecipe};

use crate::interval::Interval;
use crate::note::{Note, NoteError, NoteLetter, Notes, Pitch};
use music_comp_discrete_maths::cyclic::{forward_gap, translate_with_carry};
use Number::Triad;

/// A named generating recipe with a requested quality, extension and inversion.
/// The legacy interval view is derived when the recipe changes.
#[derive(Debug, Clone, PartialEq)]
pub struct Chord {
    recipe: Recipe,
    intervals: Vec<Interval>,
    quality: Quality,
    number: Number,
    inversion: u8,
}

#[cfg(feature = "serde")]
impl serde::Serialize for Chord {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut wire = serializer.serialize_struct("Chord", 6)?;
        wire.serialize_field("root", &self.root())?;
        wire.serialize_field("octave", &self.octave())?;
        wire.serialize_field("intervals", &self.intervals)?;
        wire.serialize_field("quality", &self.quality)?;
        wire.serialize_field("number", &self.number)?;
        wire.serialize_field("inversion", &self.inversion)?;
        wire.end()
    }
}

impl Chord {
    /// Return the root pitch spelling.
    pub fn root(&self) -> Pitch {
        self.recipe.first().pitch
    }
    /// Return the written bass/root octave.
    pub fn octave(&self) -> u8 {
        self.recipe.first().octave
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
    /// Return the legacy semitone-based intervals between successive tones.
    /// Use [Self::stack] to retain written interval families.
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }

    /// Replace the root spelling.
    pub fn set_root(&mut self, root: Pitch) {
        self.recipe.set_first(Note::new(root, self.octave()));
    }
    /// Replace the written bass/root octave.
    pub fn set_octave(&mut self, octave: u8) {
        self.recipe.set_first(Note::new(self.root(), octave));
    }
    /// Replace chord kind and rebuild its canonical intervals.
    pub fn set_kind(&mut self, quality: Quality, number: Number) {
        let octave = self.octave();
        *self = Self::with_inversion(self.root(), quality, number, self.inversion);
        self.set_octave(octave);
    }
    /// Replace inversion, reducing it modulo the available chord tones.
    pub fn set_inversion(&mut self, inversion: u8) {
        let count = self.recipe.voices().len() as u32;
        self.inversion = translate_with_carry(count, 0, inversion.into())
            .expect("a named chord has at least its root")
            .1 as u8;
    }

    /// Return pitch classes in chord-tone order, retaining extension duplicates.
    pub fn pitch_classes_in_chord_order(&self) -> Vec<u8> {
        let mut tones = self.recipe.pitch_classes();
        tones.rotate_left(self.inversion as usize);
        tones
    }

    /// The generating recipe before inversion. Suspensions retain their
    /// second and fourth. A chord symbol alone implies no particular system.
    /// Use [Stack::pitches] for exact spelling. Legacy rendering simplifies
    /// alterations beyond a single sharp or flat.
    pub fn stack(&self) -> Stack {
        self.recipe.as_stack().expect("named recipes are chains").0
    }

    /// The generating instructions in root position at a written octave.
    /// Ignores inversion. [Notes::notes] returns the legacy inverted
    /// realisation with simplified spelling.
    pub fn recipe(&self, root_octave: u8) -> Recipe {
        let mut recipe = self.recipe.clone();
        recipe.set_first(Note::new(self.root(), root_octave));
        recipe
    }

    /// The realised extension. Unavailable suspended extensions retain
    /// the requested [Self::number] but sound as unextended suspensions.
    pub fn realised_number(&self) -> Number {
        named::realised_number(self.quality, self.number)
    }

    pub(crate) fn spelled_tones(&self) -> Vec<Pitch> {
        self.recipe.legacy_pitches(1)
    }

    /// Create a new chord.
    pub fn new(root: Pitch, quality: Quality, number: Number) -> Self {
        Self::with_inversion(root, quality, number, 0)
    }

    /// Create a new chord with a given inversion.
    pub fn with_inversion(root: Pitch, quality: Quality, number: Number, inversion: u8) -> Self {
        let stack =
            Stack::new(root, named::steps(quality, number).iter().copied()).expect("named recipe");
        Self::from_named_stack(stack, quality, number, inversion)
    }

    fn from_named_stack(stack: Stack, quality: Quality, number: Number, inversion: u8) -> Self {
        let intervals = named::intervals(stack.steps());
        let mut chord = Self {
            recipe: stack.recipe(4),
            intervals,
            quality,
            number,
            inversion: 0,
        };
        chord.set_inversion(inversion);
        chord
    }

    // A scale supplies its own written thirds. Keep the original moves and
    // use the catalogue only for naming. Degree reports prefer MajorSeventh.
    pub(crate) fn diatonic(stack: Stack) -> Option<Self> {
        let pattern = named::patterns()
            .iter()
            .find(|p| p.steps == stack.steps())?;
        let number = match (pattern.quality, pattern.number) {
            (Quality::Major, Number::Seventh) => Number::MajorSeventh,
            (_, number) => number,
        };
        Some(Self::from_named_stack(stack, pattern.quality, number, 0))
    }

    /// Read named tones in generating order, measuring consecutive upward
    /// pitch-class gaps. Enharmonic input is accepted. The result uses the
    /// named spelling from the first pitch.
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

    /// Read adjacent upward semitone counts in generating order. Aliases
    /// prefer major over dominant, diminished over half-diminished, and
    /// Seventh over MajorSeventh when both describe the same construction.
    ///
    /// # Errors
    ///
    /// Returns [`ChordError::UnknownIntervalPattern`] when the complete
    /// interval slice does not match a recognized chord pattern.
    pub fn from_interval(root: Pitch, interval: &[u8]) -> Result<Self, ChordError> {
        let pattern = named::patterns()
            .iter()
            .find(|p| p.gaps == interval)
            .ok_or_else(|| ChordError::UnknownIntervalPattern(interval.to_vec()))?;
        Ok(Self::new(root, pattern.quality, pattern.number))
    }

    /// Identify named recipes from three through seven pitches. Rooted
    /// comparison ignores input order after the bass but keeps multiplicity.
    /// Return candidates in input root order, then catalogue order. Aliases
    /// use the same preferred names as [Self::from_interval].
    /// Tries each pitch as the potential root and determines inversion
    /// from which chord tone is in the bass (first input pitch).
    pub fn identify(pitches: &[Pitch]) -> Vec<Chord> {
        if !(3..=7).contains(&pitches.len()) {
            return vec![];
        }
        let pcs: Vec<_> = pitches.iter().map(Pitch::as_u8).collect();
        let mut matches = Vec::new();
        for (index, &root) in pitches.iter().enumerate() {
            let signature = named::signature(&pcs, index);
            for pattern in named::patterns().iter().filter(|p| p.rooted == signature) {
                let mut chord = Self::new(root, pattern.quality, pattern.number);
                let tones = chord.recipe.pitch_classes();
                let bass = tones
                    .iter()
                    .position(|&pc| pc == pcs[0])
                    .expect("same rooted content");
                chord.set_inversion(bass as u8);
                matches.push(chord);
            }
        }
        matches
    }

    /// Legacy semitone intervals in generating order, derived from the
    /// written recipe. Use [Self::stack] for the actual staff displacements.
    pub fn chord_intervals(quality: Quality, number: Number) -> Vec<Interval> {
        named::intervals(named::steps(quality, number))
    }

    /// Read an exact compact lead-sheet symbol from the named catalogue.
    /// Supports 7, maj7, m7, dim7, m7b5, m(maj7), dim(maj7), 7(#5),
    /// maj7(#5), 7sus2, 7sus4 and the major, minor and dominant forms
    /// of 9, 11 and 13. A slash bass matches by pitch class. This recovers
    /// content and bass, with no claim about the original generating order.
    ///
    /// # Errors
    /// Returns [ChordError::InvalidRegex] for unsupported suffixes, malformed
    /// pitches or a bass outside the chord. No default quality is assumed.
    pub fn from_jazz(input: &str) -> Result<Self, ChordError> {
        use Number::*;
        use Quality::*;
        let input = input.trim();
        let (head, bass) = match input.split_once('/') {
            Some((head, bass)) => (
                head,
                Some(Pitch::try_parse(bass).ok_or(ChordError::InvalidRegex)?),
            ),
            None => (input, None),
        };
        let (root, prefix) = Pitch::from_regex(head).map_err(|_| ChordError::InvalidRegex)?;
        let (quality, number) = match &head[prefix.end()..] {
            "7" => (Dominant, Seventh),
            "maj7" => (Major, MajorSeventh),
            "m7" => (Minor, Seventh),
            "dim7" => (Diminished, Seventh),
            "m7b5" => (HalfDiminished, Seventh),
            "m(maj7)" => (Minor, MajorSeventh),
            "dim(maj7)" => (Diminished, MajorSeventh),
            "7(#5)" => (Augmented, Seventh),
            "maj7(#5)" => (Augmented, MajorSeventh),
            "7sus2" => (Suspended2, Seventh),
            "7sus4" => (Suspended4, Seventh),
            "9" => (Dominant, Ninth),
            "m9" => (Minor, Ninth),
            "maj9" => (Major, Ninth),
            "11" => (Dominant, Eleventh),
            "m11" => (Minor, Eleventh),
            "maj11" => (Major, Eleventh),
            "13" => (Dominant, Thirteenth),
            "m13" => (Minor, Thirteenth),
            "maj13" => (Major, Thirteenth),
            _ => return Err(ChordError::InvalidRegex),
        };
        let mut chord = Self::new(root, quality, number);
        if let Some(bass) = bass {
            let index = chord
                .recipe
                .pitch_classes()
                .iter()
                .position(|&pc| pc == bass.as_u8())
                .ok_or(ChordError::InvalidRegex)?;
            chord.set_inversion(index as u8);
        }
        Ok(chord)
    }

    /// Parse a chord from a symbolic prefix, with an optional slash inversion or bass note.
    ///
    /// Compact jazz extensions use [Self::from_jazz] and its strict slash bass.
    /// Unavailable compact alterations, added tones and sixths return an error.
    /// The following permissive rules apply to the traditional word grammar.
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
    /// root prefix is not a pitch or a compact jazz extension is unsupported.
    /// Physical note generation errors are reported later by
    /// [`Notes::notes`], not by this method.
    pub fn from_regex(string: &str) -> Result<Self, ChordError> {
        let input = string.trim();
        let slash_option = input.find('/');
        let head = &input[..slash_option.unwrap_or(input.len())];
        let (pitch, pitch_match) = Pitch::from_regex(head).map_err(|error| match error {
            NoteError::InvalidPitch => ChordError::InvalidRegex,
            other => ChordError::Note(other),
        })?;

        let suffix = &head[pitch_match.end()..];
        if !suffix.contains(char::is_whitespace)
            && (suffix.contains('(')
                || suffix.starts_with("add")
                || suffix.starts_with(|c: char| c.is_ascii_digit())
                || ["maj", "m", "dim", "aug"].iter().any(|prefix| {
                    suffix
                        .strip_prefix(prefix)
                        .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit()))
                }))
        {
            return Self::from_jazz(input);
        }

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

        let quality_input = suffix;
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
        // Named chords place the rotated tones in strictly ascending order.
        // A general Stack can instead descend or specify compound movements.
        let mut tones = self.spelled_tones();
        tones.rotate_left(self.inversion as usize);
        let gaps = tones.windows(2).map(|pair| {
            forward_gap(12, pair[0].as_u8().into(), pair[1].as_u8().into())
                .expect("canonical pitch classes") as i16
        });
        stack::place(&tones, self.octave(), gaps).map_err(ChordError::Note)
    }
}

impl Default for Chord {
    fn default() -> Self {
        Self::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad)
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
        let mut chord = Self::new(wire.root, wire.quality, wire.number);
        if wire.intervals != chord.intervals {
            return Err(D::Error::custom("chord intervals do not match its kind"));
        }
        if usize::from(wire.inversion) > chord.intervals.len() {
            return Err(D::Error::custom(
                "chord inversion is outside its tone count",
            ));
        }
        chord.set_octave(wire.octave);
        chord.set_inversion(wire.inversion);
        Ok(chord)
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
