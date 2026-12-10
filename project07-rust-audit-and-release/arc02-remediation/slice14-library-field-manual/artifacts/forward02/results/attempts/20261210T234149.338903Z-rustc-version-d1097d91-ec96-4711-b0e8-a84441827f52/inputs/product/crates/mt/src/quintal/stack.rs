//! Validated, ordered pitch-class stacks shared by the quintal and quartal APIs.

use std::error::Error;
use std::fmt;

use super::types::PcChord;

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

        let mut pitch_classes_in_stack_order = [root_pc; 4];
        let mut cumulative = u16::from(root_pc);
        for (index, semitones) in intervals.into_iter().enumerate() {
            cumulative += u16::from(semitones);
            pitch_classes_in_stack_order[index + 1] = (cumulative % 12) as u8;
        }

        Self::new(kind, pitch_classes_in_stack_order)
    }

    /// Return the stack's interval domain.
    #[must_use]
    pub fn kind(&self) -> StackKind {
        self.kind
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
        [
            (i16::from(pcs[1]) - i16::from(pcs[0])).rem_euclid(12) as u8,
            (i16::from(pcs[2]) - i16::from(pcs[1])).rem_euclid(12) as u8,
            (i16::from(pcs[3]) - i16::from(pcs[2])).rem_euclid(12) as u8,
        ]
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
        let pcs = self.pitch_classes_in_stack_order;
        Self::new(kind, [pcs[3], pcs[2], pcs[1], pcs[0]])
            .expect("reversal preserves distinct PCs and complementary legal steps")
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
    for permutation in &PERMUTATIONS_4 {
        let pcs = chord.pcs();
        let ordered = [
            pcs[permutation[0]],
            pcs[permutation[1]],
            pcs[permutation[2]],
            pcs[permutation[3]],
        ];
        if let Ok(stack) = PcStack::new(kind, ordered) {
            return Some(stack);
        }
    }
    None
}

// Lexicographic permutations of index tuples. Since PcChord::pcs is sorted,
// this also enumerates candidate pitch-class traversals in lexicographic order.
const PERMUTATIONS_4: [[usize; 4]; 24] = [
    [0, 1, 2, 3],
    [0, 1, 3, 2],
    [0, 2, 1, 3],
    [0, 2, 3, 1],
    [0, 3, 1, 2],
    [0, 3, 2, 1],
    [1, 0, 2, 3],
    [1, 0, 3, 2],
    [1, 2, 0, 3],
    [1, 2, 3, 0],
    [1, 3, 0, 2],
    [1, 3, 2, 0],
    [2, 0, 1, 3],
    [2, 0, 3, 1],
    [2, 1, 0, 3],
    [2, 1, 3, 0],
    [2, 3, 0, 1],
    [2, 3, 1, 0],
    [3, 0, 1, 2],
    [3, 0, 2, 1],
    [3, 1, 0, 2],
    [3, 1, 2, 0],
    [3, 2, 0, 1],
    [3, 2, 1, 0],
];
