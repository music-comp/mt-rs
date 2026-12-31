//! Voice positions belong to players. They need not follow pitch height.

use super::{Construction, HarmonicSystem, Stack, StackError, StackStep};
use crate::note::{note_from_spelling_and_absolute, Note, Pitch};
use crate::set_class::PitchClassSet;
use music_comp_discrete_maths::traversal::integrate;

/// One instruction in player order. Each position is a separate occurrence,
/// including unisons and octave doublings.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub enum Voice {
    /// An independently specified note with a written octave.
    Start(Note),
    /// Take a directed interval from the indicated earlier voice.
    From {
        /// Zero-based position in this recipe.
        voice: usize,
        /// Spelled or chromatic displacement from that voice.
        step: StackStep,
    },
}

impl Voice {
    /// Take `step` from a preceding player. [Recipe::new] checks the position.
    pub fn from_voice(voice: usize, step: StackStep) -> Self {
        Self::From { voice, step }
    }

    fn class(&self, earlier: &[u8]) -> u8 {
        match self {
            Self::Start(note) => note.pitch.as_u8(),
            Self::From { voice, step } => step.destination(earlier[*voice]),
        }
    }

    fn sound(&self, earlier: &[i64]) -> i64 {
        match self {
            Self::Start(note) => note.absolute_semitones().into(),
            Self::From { voice, step } => step.sound(earlier[*voice]),
        }
    }

    // A compact chain has an implicit source position for each interval.
    fn chain(steps: impl IntoIterator<Item = StackStep>) -> impl Iterator<Item = Self> {
        steps
            .into_iter()
            .enumerate()
            .map(|(voice, step)| Self::from_voice(voice, step))
    }
}

/// An invalid instruction or edit. Positions are zero-based.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RecipeError {
    /// At least one player is required.
    #[error("a recipe needs at least one voice")]
    Empty,
    /// References must point to a strictly earlier player.
    #[error("voice {position} cannot take an interval from voice {voice}")]
    Reference {
        /// Player being defined.
        position: usize,
        /// Requested source position.
        voice: usize,
    },
    /// Only independent starts can move without changing the recipe.
    #[error("voice {0} is absent or has a generating interval")]
    NotStart(usize),
}

/// A harmonic construction in stable player order. Starts, directed
/// relationships and optional system context survive replay. Equality checks
/// all three. Compare [Self::notes] for the written realisation alone.
///
/// ```
/// use music_comp_mt::{chord::{Recipe, StackStep, Voice}, note::Note};
/// let c = Note::new("C".parse()?, 4);
/// let e = Note::new("E".parse()?, 4);
/// let pair = Recipe::new([
///     Voice::Start(c), Voice::Start(e),
///     Voice::from_voice(0, StackStep::fifth(7)),
///     Voice::from_voice(1, StackStep::fifth(7)),
/// ])?;
/// assert_eq!(pair.pitch_classes(), [0, 4, 7, 11]);
/// let moved = pair.with_start(0, Note::new("C#".parse()?, 4))?;
/// assert_eq!(moved.pitch_classes(), [1, 4, 8, 11]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Recipe {
    voices: Vec<Voice>,
    system: Option<HarmonicSystem>,
}

impl Recipe {
    /// Accept a finite, nonempty sequence in player order. Reject missing,
    /// forward or self references. Rendering checks spelling and register.
    pub fn new(voices: impl IntoIterator<Item = Voice>) -> Result<Self, RecipeError> {
        let voices: Vec<_> = voices.into_iter().collect();
        if voices.is_empty() {
            return Err(RecipeError::Empty);
        }
        for (position, instruction) in voices.iter().enumerate() {
            if let Voice::From { voice, .. } = *instruction {
                if voice >= position {
                    return Err(RecipeError::Reference { position, voice });
                }
            }
        }
        Ok(Self {
            voices,
            system: None,
        })
    }

    /// Read the original instructions, including each interval's source.
    pub fn voices(&self) -> &[Voice] {
        &self.voices
    }

    // The first voice cannot refer to an earlier player. Named chords use
    // this position for their generating root, independent of inversion.
    pub(super) fn first(&self) -> &Note {
        let Voice::Start(note) = &self.voices[0] else {
            unreachable!("validated first voice")
        };
        note
    }

    pub(super) fn set_first(&mut self, note: Note) {
        self.voices[0] = Voice::Start(note);
    }

    /// Common family of the supplied moves, [Construction::Mixed] for
    /// differing families, or `None` when all voices are independent.
    /// This ignores connectivity. Inspect [Self::voices] to compare sources.
    pub fn construction(&self) -> Option<Construction> {
        StackStep::family(self.voices.iter().filter_map(|v| match v {
            Voice::Start(_) => None,
            Voice::From { step, .. } => Some(*step),
        }))
    }

    /// Recover a stack and its written root octave only when the supplied
    /// instructions form one consecutive chain of at least two players.
    /// No rearrangement or pitch-based inference is attempted.
    pub fn as_stack(&self) -> Option<(Stack, u8)> {
        let Voice::Start(root) = &self.voices[0] else {
            return None;
        };
        let steps = self.voices[1..]
            .iter()
            .enumerate()
            .map(|(index, v)| match v {
                Voice::From { voice, step } if *voice == index => Some(*step),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let mut stack = Stack::new(root.pitch, steps).ok()?;
        if let Some(system) = &self.system {
            stack = stack.with_system(system.clone());
        }
        Some((stack, root.octave))
    }

    /// Replace one independent note and retain every interval. Returns
    /// [RecipeError::NotStart] for an absent or derived position.
    pub fn with_start(&self, position: usize, note: Note) -> Result<Self, RecipeError> {
        if !matches!(self.voices.get(position), Some(Voice::Start(_))) {
            return Err(RecipeError::NotStart(position));
        }
        let mut result = self.clone();
        result.voices[position] = Voice::Start(note);
        Ok(result)
    }

    /// Supply a context without inferring membership or altering the voices.
    #[must_use]
    pub fn with_system(mut self, system: HarmonicSystem) -> Self {
        self.system = Some(system);
        self
    }

    /// The caller's context, if supplied.
    pub fn system(&self) -> Option<&HarmonicSystem> {
        self.system.as_ref()
    }

    /// Pitch classes in player order, retaining repeated sounds even when an
    /// exact spelling or octave would be out of range.
    pub fn pitch_classes(&self) -> Vec<u8> {
        let mut pcs = Vec::with_capacity(self.voices.len());
        for voice in &self.voices {
            pcs.push(voice.class(&pcs));
        }
        pcs
    }

    // OTH uses fixed player slots, including signed octave origins. Supply
    // the first coordinate directly so no canonical spelling is imposed.
    pub(crate) fn four_classes(root: u8, steps: [StackStep; 3]) -> [u8; 4] {
        let mut result = [root; 4];
        for (position, voice) in (1..4).zip(Voice::chain(steps)) {
            result[position] = voice.class(&result[..position]);
        }
        result
    }

    pub(crate) fn four_sounds(root: i64, steps: [StackStep; 3]) -> [i64; 4] {
        let mut result = [root; 4];
        for (position, voice) in (1..4).zip(Voice::chain(steps)) {
            result[position] = voice.sound(&result[..position]);
        }
        result
    }

    /// Forget order, spelling, register, context and repeated occurrences.
    pub fn pitch_class_set(&self) -> PitchClassSet {
        PitchClassSet::new(&self.pitch_classes())
    }

    /// Number of distinct pitch classes, independent of the number of players.
    pub fn cardinality(&self) -> usize {
        self.pitch_class_set().len()
    }

    // Legacy notation may simplify a pitch. Keep its original letter for
    // dependent voices, even when the display has changed enharmonically.
    pub(crate) fn legacy_pitches(&self, limit: i8) -> Vec<Pitch> {
        let mut letters = Vec::with_capacity(self.voices.len());
        self.voices
            .iter()
            .zip(self.pitch_classes())
            .map(|(instruction, pc)| match instruction {
                Voice::Start(note) => {
                    letters.push(note.pitch.letter);
                    note.pitch
                }
                Voice::From { voice, step } => {
                    let letter = step
                        .letter(letters[*voice])
                        .unwrap_or_else(|| Pitch::from_u8(pc).letter);
                    letters.push(letter);
                    super::stack::spell_with_limit(letter, pc, limit)
                }
            })
            .collect()
    }

    /// Exact pitches in player order. Accidental errors index the directed
    /// instructions from zero, skipping independent starts.
    pub fn pitches(&self) -> Result<Vec<Pitch>, StackError> {
        let mut pitches = Vec::with_capacity(self.voices.len());
        let mut index = 0;
        for voice in &self.voices {
            pitches.push(match voice {
                Voice::Start(note) => note.pitch,
                Voice::From { voice, step } => {
                    let pitch = step.advance(pitches[*voice], index)?;
                    index += 1;
                    pitch
                }
            });
        }
        Ok(pitches)
    }

    /// Realise the instructions in player order. Spelling errors precede
    /// [StackError::Note] for a written octave outside 0..=255.
    pub fn notes(&self) -> Result<Vec<Note>, StackError> {
        let mut notes: Vec<Note> = Vec::with_capacity(self.voices.len());
        for (voice, pitch) in self.voices.iter().zip(self.pitches()?) {
            notes.push(match voice {
                Voice::Start(note) => note.clone(),
                Voice::From { voice, step } => step.place(&notes[*voice], pitch)?,
            });
        }
        Ok(notes)
    }
}

impl Stack {
    /// Assign the first player a written octave. Each subsequent player
    /// takes the recorded interval from the immediately preceding one.
    pub fn recipe(&self, octave: u8) -> Recipe {
        let first = Voice::Start(Note::new(self.root(), octave));
        let rest = Voice::chain(self.steps().iter().copied());
        Recipe {
            voices: std::iter::once(first).chain(rest).collect(),
            system: self.system().cloned(),
        }
    }
}

impl StackStep {
    pub(crate) fn place(self, from: &Note, pitch: Pitch) -> Result<Note, crate::note::NoteError> {
        let sound = self.sound(from.absolute_semitones().into());
        note_from_spelling_and_absolute(pitch, sound as i32)
    }

    fn sound(self, from: i64) -> i64 {
        integrate(from, [i64::from(self.semitones)]).expect("step from a bounded register")[0]
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Recipe {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            voices: Vec<Voice>,
            system: Option<HarmonicSystem>,
        }
        let wire = Wire::deserialize(deserializer)?;
        let mut recipe = Self::new(wire.voices).map_err(serde::de::Error::custom)?;
        recipe.system = wire.system;
        Ok(recipe)
    }
}
