//! Access to content, construction and registered notes.

use super::{Chord, Recipe, Stack, StackError};
use crate::{
    figured_bass::Realization,
    harmony::{DiatonicChord, PivotChord},
    note::{Note, Notes},
    oth::{Dyad, DyadPair, OthReading, OthSymbol, PcDyad, VoicingOrigin, VoicingState},
    quartal::QuartalVoicedChord,
    quintal::{ChordScale, PcChord, PcStack, VoicedChord},
    set_class::PitchClassSet,
};

/// Compare distinct pitch classes across representations. This view ignores
/// voice order, spelling, octave, repetitions, system and generating relations.
/// A bare set or a MIDI performance supports this view without claiming a
/// [ToRecipe] construction.
///
/// ```
/// use music_comp_mt::{chord::{Chord, PitchContent}, quintal::VoicedChord};
/// let played = VoicedChord::new([48, 52, 55, 60])?;
/// let named = Chord::default();
/// let items: [&dyn PitchContent; 2] = [&played, &named];
/// assert!(items[0].same_content(items[1]));
/// assert_eq!(played.cardinality(), 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait PitchContent {
    /// Project to an unordered set in twelve pitch classes.
    fn pitch_class_set(&self) -> PitchClassSet;

    /// Number of distinct classes, including each doubled class only once.
    fn cardinality(&self) -> usize {
        self.pitch_class_set().len()
    }

    /// Compare content without inferring how the other object was generated.
    fn same_content(&self, other: &dyn PitchContent) -> bool {
        self.pitch_class_set() == other.pitch_class_set()
    }
}

impl<T: PitchContent + ?Sized> PitchContent for &T {
    fn pitch_class_set(&self) -> PitchClassSet {
        (**self).pitch_class_set()
    }

    fn cardinality(&self) -> usize {
        (**self).cardinality()
    }
}

/// Recover editable generating instructions before inversion or placement.
/// The caller supplies the missing register information. A stored [Recipe]
/// takes `()` and preserves every start. [DyadPair] takes two independent
/// written octaves. Single stacks and named chords take a written root octave.
/// For [OthReading], one common octave is supplied for all starts. Match its
/// dyad variant to specify different octaves. [PcStack] and [VoicingOrigin]
/// retain the declared order and choose canonical spelling for the root.
///
/// To inspect a stored recipe without allocating, use `AsRef<Recipe>` on
/// [Chord], [DiatonicChord], [PivotChord] or [Recipe]. Compare realisations
/// with [Recipe::notes] and retain the instructions for [Recipe::with_start].
///
/// ```
/// use music_comp_mt::{
///     chord::{Chord, ToRecipe}, note::Note, oth::OthSymbol,
/// };
/// fn move_first<C: ToRecipe<Register=u8>>(source:&C) -> Result<Vec<Note>, Box<dyn std::error::Error>> {
///     let edit = source.to_recipe(4).with_start(0, Note::new("D".parse()?, 4))?;
///     Ok(edit.notes()?)
/// }
/// let fifths: OthSymbol = "C<5>".parse()?;
/// assert_eq!(move_first(&Chord::default())?[1].pitch, "F#".parse()?);
/// assert_eq!(move_first(&fifths)?[1].pitch, "A".parse()?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait ToRecipe: PitchContent {
    /// Written octave input for this representation.
    type Register;
    /// Return an owned recipe. [Recipe::notes] checks written range.
    fn to_recipe(&self, register: Self::Register) -> Recipe;
}

impl AsRef<Recipe> for Recipe {
    fn as_ref(&self) -> &Recipe {
        self
    }
}
impl AsRef<Recipe> for Chord {
    fn as_ref(&self) -> &Recipe {
        &self.recipe
    }
}
impl AsRef<Recipe> for DiatonicChord {
    fn as_ref(&self) -> &Recipe {
        self.chord.as_ref()
    }
}
impl AsRef<Recipe> for PivotChord {
    fn as_ref(&self) -> &Recipe {
        self.chord.as_ref()
    }
}

impl Notes for Recipe {
    type Error = StackError;
    fn notes(&self) -> Result<Vec<Note>, Self::Error> {
        Recipe::notes(self)
    }
}

impl PitchContent for Recipe {
    fn pitch_class_set(&self) -> PitchClassSet {
        Recipe::pitch_class_set(self)
    }
}
impl ToRecipe for Recipe {
    type Register = ();
    fn to_recipe(&self, (): ()) -> Recipe {
        self.clone()
    }
}

impl PitchContent for Stack {
    fn pitch_class_set(&self) -> PitchClassSet {
        Stack::pitch_class_set(self)
    }
}
impl ToRecipe for Stack {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        self.recipe(octave)
    }
}

impl PitchContent for Chord {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.as_ref().pitch_class_set()
    }
}
impl ToRecipe for Chord {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        self.recipe(octave)
    }
}

impl PitchContent for DiatonicChord {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.chord.pitch_class_set()
    }
}
impl ToRecipe for DiatonicChord {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        self.chord.recipe(octave)
    }
}

impl PitchContent for PivotChord {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.chord.pitch_class_set()
    }
}
impl ToRecipe for PivotChord {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        self.chord.recipe(octave)
    }
}

impl PitchContent for Dyad {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.stack().pitch_class_set()
    }
}
impl ToRecipe for Dyad {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        self.recipe(octave)
    }
}

impl PitchContent for DyadPair {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.recipe([0, 0]).pitch_class_set()
    }
}
impl ToRecipe for DyadPair {
    type Register = [u8; 2];
    fn to_recipe(&self, octaves: Self::Register) -> Recipe {
        self.recipe(octaves)
    }
}

impl PitchContent for OthSymbol {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.stack().pitch_class_set()
    }
}
impl ToRecipe for OthSymbol {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        self.voice_recipe(octave)
    }
}

impl PitchContent for OthReading {
    fn pitch_class_set(&self) -> PitchClassSet {
        match self {
            Self::Stack(s) => s.pitch_class_set(),
            Self::Dyads(pair) => pair.pitch_class_set(),
        }
    }
}
impl ToRecipe for OthReading {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        match self {
            Self::Stack(s) => s.to_recipe(octave),
            Self::Dyads(pair) => pair.to_recipe([octave; 2]),
        }
    }
}

impl PitchContent for PcStack {
    fn pitch_class_set(&self) -> PitchClassSet {
        PitchClassSet::new(&self.pitch_classes_in_stack_order())
    }
}
impl ToRecipe for PcStack {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        OthSymbol::from(*self).to_recipe(octave)
    }
}
impl PitchContent for VoicingOrigin {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.stack().pitch_class_set()
    }
}
impl ToRecipe for VoicingOrigin {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        self.stack().to_recipe(octave)
    }
}

impl PitchContent for PitchClassSet {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.clone()
    }
    fn cardinality(&self) -> usize {
        self.len()
    }
}
impl PitchContent for PcChord {
    fn pitch_class_set(&self) -> PitchClassSet {
        PitchClassSet::new(&self.pcs())
    }
}
impl PitchContent for PcDyad {
    fn pitch_class_set(&self) -> PitchClassSet {
        PitchClassSet::new(&self.pcs())
    }
}
impl PitchContent for ChordScale {
    fn pitch_class_set(&self) -> PitchClassSet {
        PitchClassSet::new(&self.pcs())
    }
}
impl PitchContent for VoicedChord {
    fn pitch_class_set(&self) -> PitchClassSet {
        PitchClassSet::new(&self.pitch_classes_in_voice_order())
    }
}
impl PitchContent for QuartalVoicedChord {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.as_voiced().pitch_class_set()
    }
}
impl PitchContent for VoicingState {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.chord().pitch_class_set()
    }
}
impl PitchContent for Realization {
    fn pitch_class_set(&self) -> PitchClassSet {
        let pcs: Vec<_> = std::iter::once(&self.bass)
            .chain(&self.upper_voices)
            .map(|n| n.pitch.as_u8())
            .collect();
        PitchClassSet::new(&pcs)
    }
}
