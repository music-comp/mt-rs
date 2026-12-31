//! Validated, ordered pitch-class stacks shared by the quintal and quartal APIs.

use std::error::Error;
use std::fmt;

use super::types::PcChord;
use crate::chord::{Construction, Stack, StackStep};

/// The interval domain that validates an ordered pitch-class stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum StackKind {
    /// Upward modular steps of six, seven, or eight semitones.
    Quintal,
    /// Upward modular steps of four, five, or six semitones.
    Quartal,
}

impl StackKind {
    pub(crate) fn step(self, semitones: u8) -> StackStep {
        match self {
            Self::Quartal => StackStep::fourth(semitones.into()),
            Self::Quintal => StackStep::fifth(semitones.into()),
        }
    }

    fn contains(self, semitones: u8) -> bool {
        match self {
            Self::Quintal => (6..=8).contains(&semitones),
            Self::Quartal => (4..=6).contains(&semitones),
        }
    }
}

/// A recoverable validation error for an ordered pitch-class stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StackError {
    /// A pitch class was outside `0..=11`.
    PitchClassOutOfRange(u8),
    /// The traversal contains the same pitch class more than once.
    DuplicatePitchClasses,
    /// An upward modular step is outside the selected stack kind's range.
    IllegalStep {
        /// The stack domain being validated.
        kind: StackKind,
        /// The step index, from zero through two.
        index: usize,
        /// The offending semitones: a computed upward modulo-12 step from `PcStack::new`,
        /// or the supplied raw interval from `PcStack::from_intervals`.
        semitones: u8,
    },
}

impl fmt::Display for StackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PitchClassOutOfRange(pc) => {
                write!(f, "pitch class out of range: {pc} (must be 0..=11)")
            }
            Self::DuplicatePitchClasses => f.write_str("duplicate pitch classes in stack"),
            Self::IllegalStep {
                kind,
                index,
                semitones,
            } => write!(
                f,
                "illegal {kind:?} step at index {index}: {semitones} semitones"
            ),
        }
    }
}

impl Error for StackError {}

/// Four distinct pitch classes in a validated, named traversal order.
///
/// Pitch classes are never sorted: the supplied first element is the stack
/// root and each later element is reached by an upward modular step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PcStack {
    kind: StackKind,
    pitch_classes_in_stack_order: [u8; 4],
}

impl PcStack {
    /// Validate four pitch classes in their supplied traversal order.
    ///
    /// # Examples
    ///
    /// ```
    /// use music_comp_mt::quintal::{PcStack, StackKind};
    ///
    /// let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    /// assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
    /// assert_eq!(stack.to_pc_chord().pcs(), [0, 2, 7, 9]);
    /// # Ok::<_, music_comp_mt::quintal::StackError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if a pitch class is outside `0..=11`, a pitch class
    /// repeats, or an upward modular step is outside the selected kind's
    /// interval range. Validation checks all pitch-class ranges first,
    /// duplicates second, and steps last.
    ///
    pub fn new(kind: StackKind, pitch_classes_in_stack_order: [u8; 4]) -> Result<Self, StackError> {
        for &pc in &pitch_classes_in_stack_order {
            if pc > 11 {
                return Err(StackError::PitchClassOutOfRange(pc));
            }
        }

        for i in 0..4 {
            for j in (i + 1)..4 {
                if pitch_classes_in_stack_order[i] == pitch_classes_in_stack_order[j] {
                    return Err(StackError::DuplicatePitchClasses);
                }
            }
        }

        let stack = Self {
            kind,
            pitch_classes_in_stack_order,
        };
        for (index, semitones) in stack.intervals_upward_mod12().into_iter().enumerate() {
            if !kind.contains(semitones) {
                return Err(StackError::IllegalStep {
                    kind,
                    index,
                    semitones,
                });
            }
        }

        Ok(stack)
    }

    /// Build a stack from a root and three raw upward step sizes.
    ///
    /// Raw step sizes are validated before accumulation; invalid recipes are
    /// not normalized modulo twelve into different valid steps.
    ///
    /// # Errors
    ///
    /// Returns an error if `root_pc` is outside `0..=11`, a raw interval is
    /// outside the selected kind's domain, or the recipe revisits a pitch
    /// class.
    pub fn from_intervals(
        kind: StackKind,
        root_pc: u8,
        intervals: [u8; 3],
    ) -> Result<Self, StackError> {
        if root_pc > 11 {
            return Err(StackError::PitchClassOutOfRange(root_pc));
        }

        for (index, &semitones) in intervals.iter().enumerate() {
            if !kind.contains(semitones) {
                return Err(StackError::IllegalStep {
                    kind,
                    index,
                    semitones,
                });
            }
        }

        let pitch_classes_in_stack_order =
            crate::chord::Recipe::four_classes(root_pc, intervals.map(|s| kind.step(s)));

        Self::new(kind, pitch_classes_in_stack_order)
    }

    /// Return the stack's interval domain.
    #[must_use]
    pub fn kind(&self) -> StackKind {
        self.kind
    }

    pub(crate) fn steps(&self) -> [StackStep; 3] {
        self.intervals_upward_mod12().map(|s| self.kind.step(s))
    }

    /// Return the four pitch classes in preserved traversal order.
    #[must_use]
    pub fn pitch_classes_in_stack_order(&self) -> [u8; 4] {
        self.pitch_classes_in_stack_order
    }

    /// Return the three upward modular steps derived from this traversal.
    #[must_use]
    pub fn intervals_upward_mod12(&self) -> [u8; 3] {
        let pcs = self.pitch_classes_in_stack_order;
        std::array::from_fn(|i| crate::note::pitch_class_distance(pcs[i], pcs[i + 1]))
    }

    /// Project this ordered traversal to its canonical unordered pitch-class set.
    #[must_use]
    pub fn to_pc_chord(&self) -> PcChord {
        PcChord::new(self.pitch_classes_in_stack_order)
            .expect("a validated PcStack contains four distinct in-range PCs")
    }

    /// Reverse the traversal and switch to its modularly complementary kind.
    #[must_use]
    pub fn dual(&self) -> Self {
        let kind = match self.kind {
            StackKind::Quintal => StackKind::Quartal,
            StackKind::Quartal => StackKind::Quintal,
        };
        let mut pcs = self.pitch_classes_in_stack_order;
        pcs.reverse();
        Self::new(kind, pcs).expect("reversal preserves distinct PCs and complementary legal steps")
    }
}

/// A general recipe cannot be used verbatim as a formal OTH construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum OthStackError {
    /// Independent starts or branches do not supply one ordered stack.
    #[error("the supplied voices do not form one consecutive chain")]
    NotChain,
    /// Wrong number of adjacent moves for the requested object.
    #[error("expected {expected} steps, got {actual}")]
    Length { expected: usize, actual: usize },
    /// OTH requires successive ascending fourths or successive ascending fifths.
    #[error("expected ascending fourths or ascending fifths")]
    Family,
    /// A raw step outside the OTH range, before reduction. Indices start at zero.
    #[error("invalid {kind:?} step {index} of {semitones} semitones")]
    Step {
        index: usize,
        kind: StackKind,
        semitones: i16,
    },
    /// The generated stack revisits a pitch class or violates a PcStack invariant.
    #[error(transparent)]
    Invalid(#[from] StackError),
}

pub(crate) fn oth_steps<const N: usize>(
    stack: &Stack,
) -> Result<(StackKind, [u8; N]), OthStackError> {
    if stack.steps().len() != N {
        return Err(OthStackError::Length {
            expected: N,
            actual: stack.steps().len(),
        });
    }
    let kind = match stack.construction() {
        Construction::Quartal => StackKind::Quartal,
        Construction::Quintal => StackKind::Quintal,
        _ => return Err(OthStackError::Family),
    };
    let mut intervals = [0; N];
    for (index, step) in stack.steps().iter().enumerate() {
        if !matches!(step.letters, Some(3 | 4)) {
            return Err(OthStackError::Family);
        }
        intervals[index] = u8::try_from(step.semitones)
            .ok()
            .filter(|&s| kind.contains(s))
            .ok_or(OthStackError::Step {
                index,
                kind,
                semitones: step.semitones,
            })?;
    }
    Ok((kind, intervals))
}

/// Require one consecutive chain. Use [PcChord::try_from] instead to ask
/// about content without claiming a generating order.
impl TryFrom<&crate::chord::Recipe> for PcStack {
    type Error = OthStackError;
    fn try_from(recipe: &crate::chord::Recipe) -> Result<Self, Self::Error> {
        let (stack, _) = recipe.as_stack().ok_or(OthStackError::NotChain)?;
        Self::try_from(&stack)
    }
}

/// Validate the supplied order and raw intervals, ignoring any system label.
/// This projection discards the spelling of the starting pitch.
impl TryFrom<&Stack> for PcStack {
    type Error = OthStackError;
    fn try_from(stack: &Stack) -> Result<Self, Self::Error> {
        let (kind, intervals) = oth_steps(stack)?;
        Ok(Self::from_intervals(kind, stack.root().as_u8(), intervals)?)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for PcStack {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct ValidatedStack {
            kind: StackKind,
            pitch_classes_in_stack_order: [u8; 4],
        }

        let value = ValidatedStack::deserialize(deserializer)?;
        Self::new(value.kind, value.pitch_classes_in_stack_order).map_err(serde::de::Error::custom)
    }
}

/// Select the lexicographically smallest valid traversal of this set.
pub(crate) fn select_stack(chord: &PcChord, kind: StackKind) -> Option<PcStack> {
    use music_comp_discrete_maths::traversal::DirectedPaths;
    use std::sync::OnceLock;

    type Catalogue = [Option<[u8; 4]>; 4096];
    static QUINTAL: OnceLock<Catalogue> = OnceLock::new();
    static QUARTAL: OnceLock<Catalogue> = OnceLock::new();
    let cache = match kind {
        StackKind::Quintal => &QUINTAL,
        StackKind::Quartal => &QUARTAL,
    };
    let catalogue = cache.get_or_init(|| {
        let mut entries = [None; 4096];
        for pcs in music_comp_discrete_maths::finite::combinations::<4>(12) {
            let pcs = pcs.map(|pc| pc as u8);
            let mask = pcs.into_iter().fold(0usize, |mask, pc| mask | (1 << pc));
            let paths = DirectedPaths::<4>::new(|a, b| {
                kind.contains(crate::note::pitch_class_distance(pcs[a], pcs[b]))
            });
            entries[mask] = paths.first().map(|path| path.map(|i| pcs[i]));
        }
        entries
    });
    let mask = chord
        .pcs()
        .into_iter()
        .fold(0usize, |mask, pc| mask | (1 << pc));
    catalogue[mask].map(|pcs| PcStack::new(kind, pcs).expect("catalogue contains legal paths"))
}
