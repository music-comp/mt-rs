use super::stack::{select_stack, PcStack, StackKind};
use super::QuintalError;

/// Three interval magnitudes whose meaning depends on the owning API.
///
/// For a [`PcChord`], `interval_structure` reports upward modular steps from
/// its selected quintal [`super::stack::PcStack`], each in `{6, 7, 8}`. These
/// raw steps need not partition one octave. For a [`VoicedChord`], the same
/// tuple stores physical upward MIDI gaps and need not be a legal root stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IntervalStructure(pub u8, pub u8, pub u8);

impl IntervalStructure {
    /// Create a new interval structure from three interval values.
    pub fn new(a: u8, b: u8, c: u8) -> Self {
        IntervalStructure(a, b, c)
    }

    /// Returns `true` if each component is in {6, 7, 8}.
    pub fn is_legal(&self) -> bool {
        (6..=8).contains(&self.0) && (6..=8).contains(&self.1) && (6..=8).contains(&self.2)
    }

    /// Returns the three intervals as an array.
    pub fn intervals(&self) -> [u8; 3] {
        [self.0, self.1, self.2]
    }
}

/// A sorted set of four distinct pitch classes in `0..=11`.
///
/// The set contains no stack order or register. Only 228 of the 495
/// possible sets admit a legal OTH stack. See [`PcChord::quintal_stack`]
/// and [`PcChord::quartal_stack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PcChord {
    /// The four pitch classes in sorted ascending order.
    pcs: [u8; 4],
}

/// Project any recipe with four distinct pitch classes, forgetting order,
/// doublings and spelling. Use [PcChord::is_legal] for OTH set membership
/// or [PcStack::try_from] to check the actual generating order.
impl TryFrom<&crate::chord::Stack> for PcChord {
    type Error = QuintalError;
    fn try_from(stack: &crate::chord::Stack) -> Result<Self, Self::Error> {
        let set = crate::set_class::cyclic_set(stack.pitch_classes());
        Self::from_unsorted(&crate::set_class::pitch_classes(set.points()))
    }
}

impl PcChord {
    /// Create a new `PcChord` from four pitch classes.
    ///
    /// The input is sorted ascending internally. All values must be in 0..=11
    /// and all four must be distinct.
    ///
    /// # Errors
    ///
    /// Returns [`QuintalError::PitchClassOutOfRange`] for a value above 11 or
    /// [`QuintalError::DuplicatePitchClasses`] for a repeated value.
    pub fn new(mut pcs: [u8; 4]) -> Result<Self, QuintalError> {
        for &pc in &pcs {
            if pc > 11 {
                return Err(QuintalError::PitchClassOutOfRange(pc));
            }
        }
        pcs.sort();
        // Check for duplicates (easy after sorting).
        for i in 0..3 {
            if pcs[i] == pcs[i + 1] {
                return Err(QuintalError::DuplicatePitchClasses);
            }
        }
        Ok(PcChord { pcs })
    }

    /// Create a `PcChord` from an unsorted slice of pitch classes.
    ///
    /// The slice must contain exactly 4 elements.
    ///
    /// # Errors
    ///
    /// Returns [`QuintalError::WrongCardinality`] unless the slice has four
    /// entries; otherwise it returns the validation error from [`Self::new`].
    pub fn from_unsorted(pcs: &[u8]) -> Result<Self, QuintalError> {
        if pcs.len() != 4 {
            return Err(QuintalError::WrongCardinality(pcs.len()));
        }
        let arr: [u8; 4] = [pcs[0], pcs[1], pcs[2], pcs[3]];
        Self::new(arr)
    }

    /// Return the interval structure of the canonical quintal stack, if any.
    ///
    /// This compatibility accessor describes upward modular pitch-class steps,
    /// not physical MIDI gaps. The selected traversal is available from
    /// [`Self::quintal_stack`].
    pub fn interval_structure(&self) -> Option<IntervalStructure> {
        self.quintal_stack().map(|stack| {
            let [a, b, c] = stack.intervals_upward_mod12();
            IntervalStructure(a, b, c)
        })
    }

    /// Select the lexicographically smallest legal quintal traversal.
    ///
    /// `PcChord::pcs()` remains the sorted set. This method returns a separate
    /// ordered object and returns `None` when the set has no legal quintal
    /// stack.
    #[must_use]
    pub fn quintal_stack(&self) -> Option<PcStack> {
        select_stack(self, StackKind::Quintal)
    }

    /// Select the lexicographically smallest legal quartal traversal.
    ///
    /// This is an independent quartal selection policy. It can choose a
    /// different root and order from the dual of [`Self::quintal_stack`].
    #[must_use]
    pub fn quartal_stack(&self) -> Option<PcStack> {
        select_stack(self, StackKind::Quartal)
    }

    /// Return the quartal dual of the selected quintal traversal.
    ///
    /// Unlike [`Self::quartal_stack`], this preserves the explicitly named
    /// quintal selection and reverses that traversal. The two policies differ
    /// for 13 of the 228 legal four-PC sets.
    #[must_use]
    pub fn quartal_stack_from_quintal(&self) -> Option<PcStack> {
        self.quintal_stack().map(|stack| stack.dual())
    }

    /// Returns `true` if this pitch-class chord admits a legal quintal
    /// interval structure (all forward intervals in {6, 7, 8}).
    pub fn is_legal(&self) -> bool {
        self.interval_structure().is_some()
    }

    /// Returns the first legal quintal stacking: the ordered pitch classes
    /// and their interval structure. Returns `None` if no legal stacking exists.
    pub(crate) fn legal_quintal_stacking(&self) -> Option<([u8; 4], IntervalStructure)> {
        let stack = self.quintal_stack()?;
        let [a, b, c] = stack.intervals_upward_mod12();
        Some((
            stack.pitch_classes_in_stack_order(),
            IntervalStructure(a, b, c),
        ))
    }

    /// Compute the indexed gaps of this canonical pitch-class set.
    pub(crate) fn cyclic_steps(&self) -> [u8; 4] {
        // The private representation is validated by new(), including on
        // deserialization. Four distinct sorted residues below 12 meet the
        // provider's preconditions, and each gap is at most 12.
        let points = self.pcs.map(u32::from);
        let gaps = music_comp_discrete_maths::cyclic::cyclic_gaps(12, &points)
            .expect("PcChord contains four increasing residues below 12");
        gaps.map(|gap| u8::try_from(gap).expect("a twelve-class gap fits in u8"))
    }

    /// Returns the four pitch classes as an array.
    pub fn pcs(&self) -> [u8; 4] {
        self.pcs
    }
}

/// Four physical MIDI pitches in strictly ascending order.
///
/// C3–G3–C4–G4 has four voices but only two distinct pitch classes.
/// Such octave doublings prevent projection to a [`PcChord`] or a
/// [`super::fiber::ChordScale`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct VoicedChord {
    /// The four MIDI pitches in strictly ascending order.
    pitches: [u8; 4],
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for PcChord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            pcs: [u8; 4],
        }
        let wire = <Wire as serde::Deserialize>::deserialize(deserializer)?;
        PcChord::new(wire.pcs).map_err(serde::de::Error::custom)
    }
}

impl VoicedChord {
    pub(crate) fn from_signed(pitches: [i16; 4]) -> Result<Self, QuintalError> {
        for (voice, pitch) in pitches.iter().copied().enumerate() {
            if !(0..=127).contains(&pitch) {
                return Err(QuintalError::MidiPitchOutOfRange { voice, pitch });
            }
        }
        Self::new(pitches.map(|pitch| pitch as u8))
    }

    /// Create a new `VoicedChord` from four MIDI pitches.
    ///
    /// The pitches must be in strictly ascending order.
    ///
    /// Values above MIDI 127 are rejected before checking voice order.
    ///
    /// # Errors
    ///
    /// Returns [`QuintalError::MidiPitchOutOfRange`] for the first voice above
    /// 127, or [`QuintalError::NotAscending`] when all values are in range but
    /// are not strictly ascending.
    pub fn new(pitches: [u8; 4]) -> Result<Self, QuintalError> {
        for (voice, pitch) in pitches.iter().copied().enumerate() {
            if pitch > 127 {
                return Err(QuintalError::MidiPitchOutOfRange {
                    voice,
                    pitch: i16::from(pitch),
                });
            }
        }
        if pitches[0] >= pitches[1] || pitches[1] >= pitches[2] || pitches[2] >= pitches[3] {
            return Err(QuintalError::NotAscending);
        }
        Ok(VoicedChord { pitches })
    }

    /// Returns the physical upward gaps between adjacent stored MIDI pitches.
    ///
    /// This compatibility accessor is equivalent to
    /// [`Self::adjacent_intervals_upward`]. These are absolute-pitch gaps, not
    /// an ordered pitch-class stack's modular intervals.
    pub fn interval_structure(&self) -> IntervalStructure {
        let [a, b, c, d] = self.pitches.map(i64::from);
        let gaps = music_comp_discrete_maths::traversal::differences(a, [b, c, d])
            .expect("MIDI pitch differences fit");
        let [x, y, z] = gaps.map(|gap| u8::try_from(gap).expect("ascending MIDI pitches"));
        IntervalStructure(x, y, z)
    }

    /// Return the four absolute MIDI pitches in ascending voice order.
    #[must_use]
    pub fn pitches(&self) -> [u8; 4] {
        self.pitches
    }

    /// Return each voice reduced modulo twelve, preserving voice order.
    #[must_use]
    pub fn pitch_classes_in_voice_order(&self) -> [u8; 4] {
        music_comp_discrete_maths::geometry::project(12, self.pitches.map(i64::from))
            .expect("positive pitch-class period")
            .map(|pc| pc as u8)
    }

    /// Return the physical upward gaps between adjacent stored voices.
    #[must_use]
    pub fn adjacent_intervals_upward(&self) -> [u8; 3] {
        self.interval_structure().intervals()
    }

    /// Return the same four MIDI pitches in descending traversal order.
    #[must_use]
    pub fn pitches_descending(&self) -> [u8; 4] {
        let mut pitches = self.pitches;
        pitches.reverse();
        pitches
    }

    /// Return signed physical gaps while traversing the stored voices downward.
    #[must_use]
    pub fn signed_intervals_descending(&self) -> [i16; 3] {
        let [a, b, c, d] = self.pitches_descending().map(i64::from);
        music_comp_discrete_maths::traversal::differences(a, [b, c, d])
            .expect("MIDI pitch differences fit")
            .map(|gap| i16::try_from(gap).expect("MIDI pitch difference fits"))
    }

    /// Convert to a `PcChord` by reducing each pitch mod 12.
    ///
    /// Returns an error if the reduction produces duplicate pitch classes
    /// (e.g., pitches 48 and 60 both reduce to pitch class 0).
    ///
    /// # Errors
    ///
    /// Returns [`QuintalError::DuplicatePitchClasses`] if the four physical
    /// voices do not project to four distinct pitch classes.
    pub fn to_pc_chord(&self) -> Result<PcChord, QuintalError> {
        let pcs = self.pitch_classes_in_voice_order();
        PcChord::new(pcs)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for VoicedChord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            pitches: [u8; 4],
        }
        let wire = <Wire as serde::Deserialize>::deserialize(deserializer)?;
        VoicedChord::new(wire.pitches).map_err(serde::de::Error::custom)
    }
}

/// The number of legal quintal inversions determines a fiber's class.
///
/// `ClassA` denotes one legal inversion; `ClassB` denotes two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FiberClass {
    ClassA,
    ClassB,
}
