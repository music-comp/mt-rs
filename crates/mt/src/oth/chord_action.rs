//! Chromatic actions on pitch classes and labelled slot pairings.

use super::PcDyad;
use crate::quintal::{enumerate_all, PcChord, PcStack, QuintalError, StackKind};
use music_comp_discrete_maths::group::{FiniteAction, Permutation, PermutationGroup};
use std::{collections::BTreeSet, sync::LazyLock};

/// Invalid raw pitch classes or a malformed permutation of four slots.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ActionError {
    /// The input must supply four distinct pitch classes in `0..=11`.
    #[error(transparent)]
    Pitch(#[from] QuintalError),
    /// Slot images must be a permutation of 0, 1, 2, 3.
    #[error("invalid four-slot permutation {0:?}")]
    Slots([usize; 4]),
}

/// A chromatic transposition or inversion modulo twelve.
///
/// `T_n(x) = x + n` and `I_n(x) = n - x`. Products apply the rightmost
/// action first. An action preserves the order of entered positions. It does
/// not specify a sounding register or move players between slots.
///
/// ```
/// use music_comp_mt::{oth::{ChordAction, PcDyad}, quintal::PcStack};
/// let cg = PcDyad::new([0, 7])?;
/// let da = PcDyad::new([2, 9])?;
/// let stack: PcStack = "C<5>".parse::<music_comp_mt::oth::OthSymbol>()?.stack();
/// let i = ChordAction::invert(9);
/// assert_eq!(i.apply_stack(stack).pitch_classes_in_stack_order(), [9, 2, 7, 0]);
/// assert_eq!(i.apply_dyad(cg), da);
/// assert_eq!(i.apply_dyad(da), cg);
/// assert_eq!(ChordAction::stabilizer(stack.to_pc_chord()),
///            [ChordAction::transpose(0), i]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChordAction {
    inversion: bool,
    offset: u8,
}

impl ChordAction {
    /// Transpose by any signed number of semitones, reduced modulo twelve.
    #[must_use]
    pub fn transpose(offset: i32) -> Self {
        Self {
            inversion: false,
            offset: offset.rem_euclid(12) as u8,
        }
    }

    /// Invert about zero, then transpose by the given signed offset.
    #[must_use]
    pub fn invert(offset: i32) -> Self {
        Self {
            inversion: true,
            offset: offset.rem_euclid(12) as u8,
        }
    }

    /// The normalized offset in 0..12.
    #[must_use]
    pub fn offset(self) -> u8 {
        self.offset
    }

    /// Whether this action is an inversion.
    #[must_use]
    pub fn is_inversion(self) -> bool {
        self.inversion
    }

    /// All acting elements, in order T0 through T11, then I0 through I11.
    #[must_use]
    pub fn all() -> Vec<Self> {
        (0..12)
            .map(Self::transpose)
            .chain((0..12).map(Self::invert))
            .collect()
    }

    /// Compose with the right-hand action, applying it first.
    #[must_use]
    pub fn compose(self, right: Self) -> Self {
        let offset = i32::from(self.offset)
            + if self.inversion {
                -i32::from(right.offset)
            } else {
                i32::from(right.offset)
            };
        if self.inversion ^ right.inversion {
            Self::invert(offset)
        } else {
            Self::transpose(offset)
        }
    }

    /// The action that undoes this one.
    #[must_use]
    pub fn inverse(self) -> Self {
        if self.inversion {
            self
        } else {
            Self::transpose(-i32::from(self.offset))
        }
    }

    fn coordinate(self, pc: u8) -> u8 {
        let n = i32::from(self.offset);
        let x = i32::from(pc);
        (if self.inversion { n - x } else { n + x }).rem_euclid(12) as u8
    }

    /// Apply to an unordered four-class set, whether or not it is OTH legal.
    #[must_use]
    pub fn apply_chord(self, chord: PcChord) -> PcChord {
        if self.inversion {
            crate::quintal::invert_transpose(&chord, self.offset)
        } else {
            crate::quintal::transpose(&chord, self.offset)
        }
    }

    /// Apply to an unordered dyad.
    #[must_use]
    pub fn apply_dyad(self, dyad: PcDyad) -> PcDyad {
        PcDyad::new(dyad.pcs().map(|pc| self.coordinate(pc))).expect("T/I preserves dyad legality")
    }

    /// Apply in the entered traversal order. Inversion exchanges the stack
    /// kind with its complementary kind while retaining the four slots.
    #[must_use]
    pub fn apply_stack(self, stack: PcStack) -> PcStack {
        let kind = match (self.inversion, stack.kind()) {
            (false, kind) => kind,
            (true, StackKind::Quintal) => StackKind::Quartal,
            (true, StackKind::Quartal) => StackKind::Quintal,
        };
        PcStack::new(
            kind,
            stack
                .pitch_classes_in_stack_order()
                .map(|pc| self.coordinate(pc)),
        )
        .expect("T/I preserves complementary stack legality")
    }

    /// Apply to four entered pitch classes without sorting their slots.
    ///
    /// # Errors
    /// Returns a pitch error for out-of-range or repeated classes.
    pub fn apply_order(self, pcs: [u8; 4]) -> Result<[u8; 4], ActionError> {
        PcChord::new(pcs)?;
        Ok(pcs.map(|pc| self.coordinate(pc)))
    }

    /// The 228 legal OTH sets in lexicographic pitch-class order.
    #[must_use]
    pub fn catalogue() -> Vec<PcChord> {
        enumerate_all()
    }

    /// Distinct images in lexicographic pitch-class order.
    #[must_use]
    pub fn orbit(chord: PcChord) -> Vec<PcChord> {
        let catalogue = &*PITCH_ACTION;
        catalogue
            .action
            .orbit(catalogue.index(chord))
            .expect("catalogue point")
            .into_iter()
            .map(|i| catalogue.chords[i])
            .collect()
    }

    /// All acting elements fixing the set, in the order of [`Self::all`].
    #[must_use]
    pub fn stabilizer(chord: PcChord) -> Vec<Self> {
        Self::transporters(chord, chord)
    }

    /// All acting elements carrying `from` to `to`, in [`Self::all`] order.
    /// A valid unreachable pair has no transporters.
    #[must_use]
    pub fn transporters(from: PcChord, to: PcChord) -> Vec<Self> {
        let catalogue = &*PITCH_ACTION;
        let mut result: Vec<_> = catalogue
            .action
            .transporters(catalogue.index(from), catalogue.index(to))
            .expect("catalogue points")
            .map(chord_action_from_permutation)
            .collect();
        result.sort_unstable();
        result
    }

    fn permutation(self) -> Permutation {
        Permutation::new((0..12).map(|pc| usize::from(self.coordinate(pc))).collect())
            .expect("T/I is bijective")
    }
}

fn chord_action_from_permutation(p: &Permutation) -> ChordAction {
    let n = p.images()[0] as i32;
    if p.images()[1] == (n as usize + 1) % 12 {
        ChordAction::transpose(n)
    } else {
        ChordAction::invert(n)
    }
}

struct PitchAction {
    chords: Vec<PcChord>,
    action: FiniteAction,
}

impl PitchAction {
    fn index(&self, chord: PcChord) -> usize {
        self.chords
            .binary_search(&chord)
            .expect("all four-class sets")
    }
}

// PcChord admits all 495 four-class sets. The legal OTH subset is exposed
// separately through enumerate_all. The provider checks the full action once.
static PITCH_ACTION: LazyLock<PitchAction> = LazyLock::new(|| {
    let chords: Vec<_> = music_comp_discrete_maths::finite::combinations::<4>(12)
        .map(|pcs| PcChord::new(pcs.map(|pc| pc as u8)).expect("distinct classes"))
        .collect();
    let group = PermutationGroup::new(
        12,
        &[
            ChordAction::transpose(1).permutation(),
            ChordAction::invert(0).permutation(),
        ],
        24,
    )
    .expect("T/I group");
    let action = FiniteAction::new(&group, chords.len(), |p| {
        let transform = chord_action_from_permutation(p);
        let images = chords
            .iter()
            .map(|chord| {
                let image = transform.apply_chord(*chord);
                chords
                    .binary_search(&image)
                    .expect("T/I preserves four-class sets")
            })
            .collect();
        Permutation::new(images).expect("T/I permutes four-class sets")
    })
    .expect("T/I action");
    PitchAction { chords, action }
});

/// An unordered partition of four labelled slots into two unordered pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SlotPairing {
    /// Slots 0 and 1, and slots 2 and 3.
    P01_23,
    /// Slots 0 and 2, and slots 1 and 3.
    P02_13,
    /// Slots 0 and 3, and slots 1 and 2.
    P03_12,
}

impl SlotPairing {
    /// All three pairings in lexical order.
    pub const ALL: [Self; 3] = [Self::P01_23, Self::P02_13, Self::P03_12];

    /// The formal OTH pairing of the four entered positions.
    pub const FORMAL: Self = Self::P01_23;

    /// The two pairs, each ascending, in lexical order.
    #[must_use]
    pub fn slots(self) -> [[usize; 2]; 2] {
        match self {
            Self::P01_23 => [[0, 1], [2, 3]],
            Self::P02_13 => [[0, 2], [1, 3]],
            Self::P03_12 => [[0, 3], [1, 2]],
        }
    }

    fn index(self) -> usize {
        match self {
            Self::P01_23 => 0,
            Self::P02_13 => 1,
            Self::P03_12 => 2,
        }
    }

    fn relabel(self, images: [usize; 4]) -> Self {
        let mut pairs = self.slots().map(|pair| {
            let mut pair = pair.map(|slot| images[slot]);
            pair.sort_unstable();
            pair
        });
        pairs.sort_unstable();
        Self::ALL
            .into_iter()
            .find(|p| p.slots() == pairs)
            .expect("a bijection preserves pairings")
    }
}

/// A permutation of four labelled positions, independent of pitch classes.
///
/// Images map each old slot to its new slot. Composition applies the right
/// operand first. The induced action on unordered pairings has a kernel of
/// four elements and an image of six permutations.
///
/// ```
/// use music_comp_mt::oth::{SlotPairing, SlotPermutation};
/// let swap = SlotPermutation::new([1, 0, 2, 3])?;
/// let cycle = SlotPermutation::new([1, 2, 0, 3])?;
/// assert_ne!(swap.compose(cycle), cycle.compose(swap));
/// assert_eq!(SlotPermutation::all().len(), 24);
/// assert_eq!(SlotPermutation::stabilizer(SlotPairing::FORMAL).len(), 8);
/// assert_eq!(SlotPermutation::kernel().len(), 4);
/// assert_eq!(SlotPermutation::image().len(), 6);
/// # Ok::<(), music_comp_mt::oth::ActionError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlotPermutation([usize; 4]);

impl SlotPermutation {
    /// Validate the images of slots 0 through 3.
    ///
    /// # Errors
    /// Returns an error if an image repeats or lies outside 0..4.
    pub fn new(images: [usize; 4]) -> Result<Self, ActionError> {
        Permutation::new(images.to_vec()).map_err(|_| ActionError::Slots(images))?;
        Ok(Self(images))
    }

    /// The new slot of each old slot.
    #[must_use]
    pub fn images(self) -> [usize; 4] {
        self.0
    }

    fn permutation(self) -> Permutation {
        Permutation::new(self.0.to_vec()).expect("validated slot permutation")
    }

    fn from_permutation(p: &Permutation) -> Self {
        Self(p.images().try_into().expect("four-slot permutation"))
    }

    /// Compose with the right-hand permutation, applying it first.
    #[must_use]
    pub fn compose(self, right: Self) -> Self {
        Self::from_permutation(
            &self
                .permutation()
                .compose(&right.permutation())
                .expect("equal degrees"),
        )
    }

    /// Reverse this permutation.
    #[must_use]
    pub fn inverse(self) -> Self {
        Self::from_permutation(&self.permutation().inverse())
    }

    /// All 24 permutations in lexicographic image order.
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut elements: Vec<_> = SLOT_ACTION
            .group()
            .elements()
            .iter()
            .map(Self::from_permutation)
            .collect();
        elements.sort_unstable();
        elements
    }

    /// Relabel both pairs by this permutation.
    #[must_use]
    pub fn apply_pairing(self, pairing: SlotPairing) -> SlotPairing {
        let induced = SLOT_ACTION
            .induced(&self.permutation())
            .expect("all slot permutations");
        SlotPairing::ALL[induced.images()[pairing.index()]]
    }

    /// All permutations carrying one pairing to another, in lexical order.
    #[must_use]
    pub fn transporters(from: SlotPairing, to: SlotPairing) -> Vec<Self> {
        let mut elements: Vec<_> = SLOT_ACTION
            .transporters(from.index(), to.index())
            .expect("three pairings")
            .map(Self::from_permutation)
            .collect();
        elements.sort_unstable();
        elements
    }

    /// All permutations fixing the given pairing, in lexical order.
    #[must_use]
    pub fn stabilizer(pairing: SlotPairing) -> Vec<Self> {
        Self::transporters(pairing, pairing)
    }

    /// All permutations fixing every pairing, in lexical order.
    #[must_use]
    pub fn kernel() -> Vec<Self> {
        let mut elements: Vec<_> = SLOT_ACTION
            .kernel()
            .iter()
            .map(Self::from_permutation)
            .collect();
        elements.sort_unstable();
        elements
    }

    /// Distinct induced permutations of the three pairings, in lexical order.
    /// Each array gives the images of [`SlotPairing::ALL`] in that order.
    #[must_use]
    pub fn image() -> Vec<[SlotPairing; 3]> {
        SLOT_ACTION
            .group()
            .elements()
            .iter()
            .map(|p| {
                let induced = SLOT_ACTION.induced(p).expect("acting element");
                SlotPairing::ALL.map(|pairing| SlotPairing::ALL[induced.images()[pairing.index()]])
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

static SLOT_ACTION: LazyLock<FiniteAction> = LazyLock::new(|| {
    let swap = Permutation::new(vec![1, 0, 2, 3]).expect("swap");
    let cycle = Permutation::new(vec![1, 2, 3, 0]).expect("cycle");
    let group = PermutationGroup::new(4, &[swap, cycle], 24).expect("S4");
    FiniteAction::new(&group, 3, |p| {
        let slots: [usize; 4] = p.images().try_into().expect("four slots");
        let images = SlotPairing::ALL.map(|pairing| pairing.relabel(slots).index());
        Permutation::new(images.to_vec()).expect("permutation of pairings")
    })
    .expect("action on pairings")
});
