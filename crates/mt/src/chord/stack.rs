//! Directed interval recipes shared by named chords and OTH.
//!
//! A stack retains the generating order, including revisits. An inversion,
//! an unordered pitch-class set and an analysis of the root are separate views.

use crate::note::{
    note_from_spelling_and_absolute, transpose_pitch_class, Note, NoteError, NoteLetter, Pitch,
};
use crate::set_class::{cyclic_set, PitchClassSet};
use music_comp_discrete_maths::{
    cyclic::{centred_distance, translate_with_carry, HalfTurn},
    finite::CyclicSet,
    traversal::{differences, integrate, walk, PeriodicScale},
};
use std::{num::NonZeroUsize, sync::LazyLock};

/// Context supplied by the musician. It makes no claim of formal admissibility.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HarmonicSystem {
    /// Organisation around the triad.
    CommonPractice,
    /// Organisation around the tetrad with OTH rules for fourths and fifths.
    OpenToneHarmony,
    /// A caller's practice, optionally organised around a basic chord size.
    Named {
        /// User-defined name, compared verbatim.
        name: String,
        /// Distinct pitch classes in the basic chord, when specified.
        basic_cardinality: Option<NonZeroUsize>,
    },
}

impl HarmonicSystem {
    /// Size of the system's basic chord, independent of the current stack.
    pub fn basic_cardinality(&self) -> Option<usize> {
        match self {
            Self::CommonPractice => Some(3),
            Self::OpenToneHarmony => Some(4),
            Self::Named {
                basic_cardinality, ..
            } => basic_cardinality.map(NonZeroUsize::get),
        }
    }
}

/// Construction by written intervals. Directions and qualities may vary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Construction {
    /// Seconds.
    Secundal,
    /// Thirds.
    Tertian,
    /// Fourths.
    Quartal,
    /// Fifths.
    Quintal,
    /// A different common absolute staff displacement, in letter steps.
    Uniform(u16),
    /// Semitones alone, without a written interval family.
    Chromatic,
    /// Several displacements or a mixture of written and sound-only moves.
    Mixed,
}

/// One move from the preceding tone, in seven-letter and twelve-semitone space.
/// Negative values descend. A written unison moves zero letters and an octave
/// moves seven. Compound intervals retain their full displacements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StackStep {
    /// Signed letter displacement. None requests canonical sharp spelling.
    pub letters: Option<i16>,
    /// Signed displacement in semitones.
    pub semitones: i16,
}

impl StackStep {
    /// Specify both displacements, e.g. (2, 4) for an ascending major third.
    pub const fn new(letters: i16, semitones: i16) -> Self {
        Self {
            letters: Some(letters),
            semitones,
        }
    }

    /// Specify sound alone, without claiming a written interval family.
    pub const fn chromatic(semitones: i16) -> Self {
        Self {
            letters: None,
            semitones,
        }
    }

    /// Move up two staff positions by the given number of semitones.
    pub const fn third(semitones: i16) -> Self {
        Self::new(2, semitones)
    }
    /// Move up three staff positions by the given number of semitones.
    pub const fn fourth(semitones: i16) -> Self {
        Self::new(3, semitones)
    }
    /// Move up four staff positions by the given number of semitones.
    pub const fn fifth(semitones: i16) -> Self {
        Self::new(4, semitones)
    }

    fn construction(self) -> Construction {
        match self.letters.map(i16::unsigned_abs) {
            None => Construction::Chromatic,
            Some(1) => Construction::Secundal,
            Some(2) => Construction::Tertian,
            Some(3) => Construction::Quartal,
            Some(4) => Construction::Quintal,
            Some(n) => Construction::Uniform(n),
        }
    }

    fn letter(self, from: NoteLetter) -> Option<NoteLetter> {
        let (_, index) = translate_with_carry(7, from as u32, i64::from(self.letters?))
            .expect("a note letter is a valid staff position");
        Some(NoteLetter::from_index(index as u8))
    }

    fn advance(self, from: Pitch, index: usize) -> Result<Pitch, StackError> {
        let Some(letters) = self.letters else {
            return Ok(Pitch::from_u8(transpose_pitch_class(
                from.as_u8(),
                i64::from(self.semitones),
            )));
        };
        static NATURALS: LazyLock<CyclicSet> = LazyLock::new(|| cyclic_set([0, 2, 4, 5, 7, 9, 11]));
        let staff = PeriodicScale::new(&NATURALS, 0).expect("C is natural");
        let natural = i64::from(Pitch::new(from.letter, 0).as_u8());
        let target = staff
            .shift(natural, i64::from(letters))
            .expect("bounded staff move");
        let [_, sound] = integrate(
            natural,
            [i64::from(from.accidental), i64::from(self.semitones)],
        )
        .expect("bounded sound move");
        let [alteration] = differences(target.coordinate, [sound]).expect("bounded alteration");
        let accidental =
            i8::try_from(alteration).map_err(|_| StackError::Accidental { index, alteration })?;
        Ok(Pitch::new(
            self.letter(from.letter).expect("written step"),
            accidental,
        ))
    }
}

/// Failures in construction or exact rendering. Step indices start at zero.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StackError {
    /// A stack requires a starting pitch and at least one move.
    #[error("a chord stack needs at least one step")]
    Empty,
    /// A named size requires that many distinct pitch classes.
    #[error("expected {expected} distinct pitch classes, found {actual}")]
    Cardinality { expected: usize, actual: usize },
    /// The requested spelling would exceed the accidental range of Pitch.
    #[error("step {index} requires accidental {alteration}")]
    Accidental { index: usize, alteration: i64 },
    /// A written octave fell outside the range of Note.
    #[error(transparent)]
    Note(#[from] NoteError),
}

/// An ordered recipe with an optional musical context. Equality includes
/// spelling, steps and context. Compare [pitch-class sets](Self::pitch_class_set)
/// when those distinctions should be ignored.
///
/// ```
/// use music_comp_mt::chord::{Construction, Stack, StackStep};
/// let stack = Stack::new("D".parse()?, [3, 4, 3].map(StackStep::third))?;
/// assert_eq!(stack.construction(), Construction::Tertian);
/// assert_eq!(stack.pitch_classes(), [2, 5, 9, 0]);
/// assert_eq!(stack.cardinality(), 4);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Stack {
    root: Pitch,
    steps: Vec<StackStep>,
    system: Option<HarmonicSystem>,
}

impl Stack {
    /// Construct a dyad. Returns [StackError::Cardinality] for a repeated class.
    pub fn dyad(root: Pitch, step: StackStep) -> Result<Self, StackError> {
        Self::new(root, [step])?.require_cardinality(2)
    }

    /// Construct a triad. Returns [StackError::Cardinality] for a repeated class.
    pub fn triad(root: Pitch, steps: [StackStep; 2]) -> Result<Self, StackError> {
        Self::new(root, steps)?.require_cardinality(3)
    }

    /// Construct a tetrad. Returns [StackError::Cardinality] for a repeated class.
    pub fn tetrad(root: Pitch, steps: [StackStep; 3]) -> Result<Self, StackError> {
        Self::new(root, steps)?.require_cardinality(4)
    }

    /// Check the resulting number of distinct pitch classes, including for
    /// recipes with doublings. Returns [StackError::Cardinality] on mismatch.
    pub fn require_cardinality(self, expected: usize) -> Result<Self, StackError> {
        let actual = self.cardinality();
        if actual == expected {
            Ok(self)
        } else {
            Err(StackError::Cardinality { expected, actual })
        }
    }

    /// Collect a finite recipe in generating order. Returns [StackError::Empty]
    /// for no moves. Exact spelling and register are checked when requested.
    pub fn new(
        root: Pitch,
        steps: impl IntoIterator<Item = StackStep>,
    ) -> Result<Self, StackError> {
        let steps: Vec<_> = steps.into_iter().collect();
        if steps.is_empty() {
            return Err(StackError::Empty);
        }
        Ok(Self {
            root,
            steps,
            system: None,
        })
    }

    /// Take exactly `count` steps, requesting each from its zero-based index
    /// and preceding spelled pitch. Saves the resulting recipe. Returns
    /// [StackError::Empty] for zero moves or the first unspellable step.
    pub fn generate(
        root: Pitch,
        count: usize,
        mut next: impl FnMut(usize, Pitch) -> StackStep,
    ) -> Result<Self, StackError> {
        let mut pitch = root;
        let mut steps = Vec::new();
        for index in 0..count {
            let step = next(index, pitch);
            pitch = step.advance(pitch, index)?;
            steps.push(step);
        }
        Self::new(root, steps)
    }

    /// Attach or replace the musician's context without changing any steps.
    #[must_use]
    pub fn with_system(mut self, system: HarmonicSystem) -> Self {
        self.system = Some(system);
        self
    }
    /// The supplied context, if any. No system is inferred from an interval.
    pub fn system(&self) -> Option<&HarmonicSystem> {
        self.system.as_ref()
    }
    /// Starting pitch before any inversion or revoicing.
    pub fn root(&self) -> Pitch {
        self.root
    }

    /// Start the same directed recipe on another spelled pitch. The context
    /// is retained. This replays the recorded moves without calling a generator.
    #[must_use]
    pub fn on(&self, root: Pitch) -> Self {
        Self {
            root,
            ..self.clone()
        }
    }

    /// Adjacent moves, including any that revisit a pitch class.
    pub fn steps(&self) -> &[StackStep] {
        &self.steps
    }
    /// Classify the written moves independently of system and cardinality.
    pub fn construction(&self) -> Construction {
        let first = self.steps[0].construction();
        if self.steps.iter().all(|s| s.construction() == first) {
            first
        } else {
            Construction::Mixed
        }
    }

    /// The starting pitch class and successive destinations, with C = 0.
    pub fn pitch_classes(&self) -> Vec<u8> {
        let root = self.root.as_u8();
        std::iter::once(root)
            .chain(Self::destinations(root, self.steps.iter().copied()).map(|(_, pc)| pc))
            .collect()
    }

    // Fixed-size OTH adapters can project a whole recipe in a single call.
    pub(crate) fn walk_classes<const N: usize>(root: u8, steps: [StackStep; N]) -> [u8; N] {
        walk(12, root.into(), steps.map(|s| i64::from(s.semitones)))
            .expect("canonical starting pitch class")
            .map(|pc| pc as u8)
    }

    fn destinations(
        root: u8,
        steps: impl Iterator<Item = StackStep>,
    ) -> impl Iterator<Item = (StackStep, u8)> {
        steps.scan(root, |pc, step| {
            [*pc] = Self::walk_classes(*pc, [step]);
            Some((step, *pc))
        })
    }

    /// Forget order, context, spelling and repetitions.
    pub fn pitch_class_set(&self) -> PitchClassSet {
        PitchClassSet::new(&self.pitch_classes())
    }
    /// Distinct pitch classes. A doubled triad still has cardinality three.
    pub fn cardinality(&self) -> usize {
        self.pitch_class_set().len()
    }

    /// Render in generating order. Returns [StackError::Accidental] if a
    /// written step cannot be spelled exactly with an i8 accidental.
    pub fn pitches(&self) -> Result<Vec<Pitch>, StackError> {
        let mut pitch = self.root;
        let mut result = vec![pitch];
        for (index, step) in self.steps.iter().enumerate() {
            pitch = step.advance(pitch, index)?;
            result.push(pitch);
        }
        Ok(result)
    }

    /// Place the starting pitch at its written octave and follow the signed
    /// semitone steps, retaining order and repetitions. Checks spelling first,
    /// then returns [StackError::Note] for an unrepresentable written octave.
    pub fn notes(&self, root_octave: u8) -> Result<Vec<Note>, StackError> {
        let pitches = self.pitches()?;
        Ok(place(
            &pitches,
            root_octave,
            self.steps.iter().map(|s| s.semitones),
        )?)
    }

    // Preserve the 0.9.x display policies. A simplified pitch must never
    // change the letter used for a later member of the generating stack.
    pub(crate) fn legacy_pitches(&self, limit: i8) -> Vec<Pitch> {
        Self::render(self.root, self.steps.iter().copied(), limit).collect()
    }

    pub(crate) fn render(
        root: Pitch,
        steps: impl Iterator<Item = StackStep>,
        limit: i8,
    ) -> impl Iterator<Item = Pitch> {
        let destinations = Self::destinations(root.as_u8(), steps);
        let mut letter = root.letter;
        std::iter::once(root).chain(destinations.map(move |(step, pc)| {
            letter = step
                .letter(letter)
                .unwrap_or_else(|| Pitch::from_u8(pc).letter);
            spell_with_limit(letter, pc, limit)
        }))
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Stack {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            root: Pitch,
            steps: Vec<StackStep>,
            system: Option<HarmonicSystem>,
        }
        let wire = Wire::deserialize(deserializer)?;
        let mut stack = Self::new(wire.root, wire.steps).map_err(serde::de::Error::custom)?;
        stack.system = wire.system;
        Ok(stack)
    }
}

// Both callers supply a nonempty spelled sequence and one move per following tone.
pub(super) fn place(
    pitches: &[Pitch],
    octave: u8,
    steps: impl Iterator<Item = i16>,
) -> Result<Vec<Note>, NoteError> {
    let root = Note::new(pitches[0], octave);
    let mut sound = i64::from(root.absolute_semitones());
    let mut result = vec![root];
    for (step, &pitch) in steps.zip(&pitches[1..]) {
        [sound] = integrate(sound, [i64::from(step)]).expect("one step from a valid Note");
        result.push(note_from_spelling_and_absolute(pitch, sound as i32)?);
    }
    Ok(result)
}

pub(crate) fn spell_with_limit(letter: NoteLetter, pc: u8, limit: i8) -> Pitch {
    let natural = Pitch::new(letter, 0).as_u8();
    let accidental = centred_distance(12, natural.into(), pc.into(), HalfTurn::Negative)
        .expect("canonical pitch classes") as i8;
    if accidental.abs() > limit {
        Pitch::from_u8(pc)
    } else {
        Pitch::new(letter, accidental)
    }
}
