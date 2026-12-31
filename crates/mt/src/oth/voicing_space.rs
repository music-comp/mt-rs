//! Registered voicings over the selected quintal traversal and its quartal dual.

use crate::quartal::quartal_root;
use crate::quintal::{
    enumerate_all, quintal_root, PcChord, PcStack, QuintalError, StackKind, VoicedChord,
};
use crate::scale::{RegisteredScale, RegisteredScaleError};
use music_comp_discrete_maths::{
    fibre::{Projection, Torsor},
    geometry::{self, GeometryError},
    group::{FiniteAction, Permutation, PermutationGroup},
};

/// A failure to select, compare or place a voicing.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum VoicingError {
    /// The chord has no selected quintal stack.
    #[error("chord {0:?} is outside the OTH catalogue")]
    OutsideCatalogue(PcChord),
    /// The ordered tuple is not a common-octave translate of a selected state.
    #[error("voicing is outside the selected {0:?} family")]
    OutsideFamily(StackKind),
    /// Relative movement requires the same chord and family.
    #[error("voicing states must belong to the same chord and family")]
    DifferentFibre,
    /// The requested bass does not have the pitch class of the state's bass.
    #[error("bass {bass} does not match pitch class {expected}")]
    BassClass {
        /// Requested registered bass.
        bass: i64,
        /// Required bass pitch class.
        expected: i64,
    },
    /// Checked coordinate placement failed.
    #[error(transparent)]
    Geometry(#[from] GeometryError),
    /// A registered scale operation failed.
    #[error(transparent)]
    Scale(#[from] RegisteredScaleError),
    /// A MIDI or chord operation failed.
    #[error(transparent)]
    Chord(#[from] QuintalError),
}

/// A finite state, independent of a common octave displacement.
///
/// The normalized tuple has its bass in 0..12 and preserves all four
/// intervals. Rank is native to the family. The successor rank always follows
/// ascending scalar motion, including in the predecessor-numbered quartal family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoicingState {
    chord: PcChord,
    family: StackKind,
    rank: u8,
    pitches: [i64; 4],
}

impl VoicingState {
    /// The unordered pitch-class projection.
    #[must_use]
    pub fn chord(self) -> PcChord {
        self.chord
    }

    /// The selected family.
    #[must_use]
    pub fn family(self) -> StackKind {
        self.family
    }

    /// Native rank, counting successors for quintal and predecessors for quartal.
    #[must_use]
    pub fn rank(self) -> u8 {
        self.rank
    }

    /// Rank measured in ascending scalar successor steps from the selected root.
    #[must_use]
    pub fn successor_rank(self) -> u8 {
        convert_rank(self.family, usize::from(self.rank)) as u8
    }

    /// Ordered pitches with only a common octave displacement removed.
    #[must_use]
    pub fn normalized(self) -> [i64; 4] {
        self.pitches
    }
}

/// An explicitly supplied stack and its registered realization.
///
/// An independently selected quartal stack can occupy a nonzero rank in the
/// selected dual family. The supplied stack remains available as its own identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoicingOrigin {
    stack: PcStack,
    pitches: [i64; 4],
    state: VoicingState,
}

impl VoicingOrigin {
    /// The supplied traversal, without reselection.
    #[must_use]
    pub fn stack(self) -> PcStack {
        self.stack
    }

    /// The actual ordered pitches at the requested scientific octave.
    #[must_use]
    pub fn pitches(self) -> [i64; 4] {
        self.pitches
    }

    /// The corresponding finite state in the selected family.
    #[must_use]
    pub fn state(self) -> VoicingState {
        self.state
    }
}

/// Two four-state voicing families over every legal OTH chord.
///
/// Each chord uses its selected quintal stack and the reversed quartal dual.
/// The independent quartal selection is available through
/// [`PcChord::quartal_stack`] and can be supplied as an origin explicitly.
/// A state identifies only common-octave translates of an ordered tuple.
///
/// ```
/// use music_comp_mt::{oth::VoicingSpace, quintal::{PcChord, StackKind}};
/// let space = VoicingSpace::new();
/// let chord = PcChord::new([0, 2, 7, 9])?;
/// let states = space.states(chord, StackKind::Quintal)?;
/// let placed = space.place(states[0], 48)?;
/// let next = space.apply(states[0], 1)?;
/// let delta = space.relative(states[0], next)?;
/// assert_eq!(delta, 1);
/// assert_eq!(space.recover(&placed, StackKind::Quintal, delta.into())?.pitches(),
///            [50, 57, 67, 72]);
///
/// // Choose the first successor as zero. The opening is now three steps away
/// // in finite coordinates, which do not retain octave carry.
/// let zero = next;
/// let opening = space.apply(zero, 3)?;
/// assert_eq!(space.relative(zero, opening)?, 3);
/// assert_eq!(space.place(opening, 48)?, placed);
/// let sounding_zero = space.place(zero, 50)?;
/// assert_eq!(space.recover(&sounding_zero, StackKind::Quintal, -1)?, placed);
/// assert_eq!(space.recover(&sounding_zero, StackKind::Quintal, 3)?.pitches(),
///            [60, 67, 74, 81]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct VoicingSpace {
    chords: Vec<PcChord>,
    // Within each chord/family fibre, states are in successor order.
    states: Vec<VoicingState>,
    projection: Projection,
    chord_projection: Projection,
    action: FiniteAction,
}

/// Catalogue order follows chord, then quintal before quartal, then successor
/// order within the family. Use [VoicingSpace::states] for native rank order.
impl crate::harmony::HarmonicCatalogue for VoicingSpace {
    type Member = VoicingState;
    fn members(&self) -> &[VoicingState] {
        &self.states
    }
}

impl Default for VoicingSpace {
    fn default() -> Self {
        Self::new()
    }
}

impl VoicingSpace {
    /// Construct the complete catalogue using the existing OTH stack selection.
    #[must_use]
    pub fn new() -> Self {
        let chords = enumerate_all();
        let mut states = Vec::with_capacity(chords.len() * 8);
        let mut images = Vec::with_capacity(chords.len() * 8);
        let mut chord_images = Vec::with_capacity(chords.len() * 8);
        for (index, &chord) in chords.iter().enumerate() {
            for (family_index, family) in [StackKind::Quintal, StackKind::Quartal]
                .into_iter()
                .enumerate()
            {
                let root = match family {
                    StackKind::Quintal => quintal_root(&chord, 4)
                        .expect("catalogue root fits MIDI")
                        .pitches()
                        .map(i64::from),
                    StackKind::Quartal => quartal_root(&chord, 4)
                        .expect("catalogue root fits MIDI")
                        .pitches()
                        .map(i64::from),
                };
                let scale =
                    RegisteredScale::new(chord.pcs(), root[0]).expect("valid catalogue scale");
                for successor in 0..4 {
                    let moves = scale
                        .shift_voices(&root, successor as i64, None)
                        .expect("small catalogue shift");
                    let pitches = std::array::from_fn(|i| moves[i].coordinate);
                    let pitches =
                        geometry::representative(12, pitches, 0).expect("small catalogue tuple");
                    let rank = convert_rank(family, successor) as u8;
                    states.push(VoicingState {
                        chord,
                        family,
                        rank,
                        pitches,
                    });
                    images.push(index * 2 + family_index);
                    chord_images.push(index);
                }
            }
        }
        let projection = Projection::new(chords.len() * 2, images).expect("valid family indices");
        let chord_projection =
            Projection::new(chords.len(), chord_images).expect("valid chord indices");
        let rotation = Permutation::new(vec![1, 2, 3, 0]).expect("four-cycle");
        let group = PermutationGroup::new(4, &[rotation], 4).expect("cyclic group of order four");
        let action = FiniteAction::new(&group, 4, Clone::clone).expect("identity action");
        Self {
            chords,
            states,
            projection,
            chord_projection,
            action,
        }
    }

    fn base(&self, chord: PcChord, family: StackKind) -> Result<usize, VoicingError> {
        let i = self
            .chords
            .binary_search(&chord)
            .map_err(|_| VoicingError::OutsideCatalogue(chord))?;
        Ok(i * 2 + usize::from(family == StackKind::Quartal))
    }

    pub(super) fn state_id(&self, state: VoicingState) -> Result<usize, VoicingError> {
        let base = self.base(state.chord, state.family)?;
        let fibre = self.projection.fibre(base).expect("valid base");
        let id = fibre[usize::from(state.successor_rank())];
        if self.states[id] != state {
            return Err(VoicingError::DifferentFibre);
        }
        Ok(id)
    }

    pub(super) fn chord_projection(&self) -> &Projection {
        &self.chord_projection
    }

    pub(super) fn state_at(&self, id: usize) -> Option<VoicingState> {
        self.states.get(id).copied()
    }

    pub(super) fn chord_rank(&self, state: VoicingState) -> Result<usize, VoicingError> {
        let id = self.state_id(state)?;
        let base = self
            .chord_projection
            .project(id)
            .map_err(|_| VoicingError::DifferentFibre)?;
        self.chord_projection
            .fibre(base)
            .map_err(|_| VoicingError::DifferentFibre)?
            .binary_search(&id)
            .map_err(|_| VoicingError::DifferentFibre)
    }

    pub(super) fn at_chord_rank(&self, chord: PcChord, rank: usize) -> Option<VoicingState> {
        let base = self.chords.binary_search(&chord).ok()?;
        let id = *self.chord_projection.fibre(base).ok()?.get(rank)?;
        self.state_at(id)
    }

    /// The catalogue in pitch-class order.
    #[must_use]
    pub fn chords(&self) -> &[PcChord] {
        &self.chords
    }

    /// Four states in native rank order.
    ///
    /// # Errors
    /// Returns an error for a chord outside the OTH catalogue.
    pub fn states(
        &self,
        chord: PcChord,
        family: StackKind,
    ) -> Result<[VoicingState; 4], VoicingError> {
        let base = self.base(chord, family)?;
        let fibre = self.projection.fibre(base).expect("valid base");
        Ok(std::array::from_fn(|rank| {
            let successor = convert_rank(family, rank);
            self.states[fibre[successor]]
        }))
    }

    /// Project an ordered signed tuple, removing only a common octave shift.
    ///
    /// # Errors
    /// Rejects invalid pitch classes, unsupported chords and tuples outside the
    /// selected family. Independent octave changes are not discarded.
    pub fn project_registered(
        &self,
        pitches: [i64; 4],
        family: StackKind,
    ) -> Result<VoicingState, VoicingError> {
        let pcs = geometry::project(12, pitches)?.map(|p| p as u8);
        let chord = PcChord::new(pcs)?;
        let base = self.base(chord, family)?;
        let normalized = geometry::representative(12, pitches, 0)?;
        self.projection
            .fibre(base)
            .expect("valid base")
            .iter()
            .map(|&id| self.states[id])
            .find(|state| state.pitches == normalized)
            .ok_or(VoicingError::OutsideFamily(family))
    }

    /// Project a MIDI chord into the chosen family.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::project_registered`].
    pub fn project(
        &self,
        chord: &VoicedChord,
        family: StackKind,
    ) -> Result<VoicingState, VoicingError> {
        self.project_registered(chord.pitches().map(i64::from), family)
    }

    /// Place a state at a specified signed bass with the same pitch class.
    ///
    /// # Errors
    /// Rejects an incompatible bass or a coordinate outside the signed range.
    pub fn realize(&self, state: VoicingState, bass: i64) -> Result<[i64; 4], VoicingError> {
        self.state_id(state)?;
        let expected = state.pitches[0];
        if bass.rem_euclid(12) != expected {
            return Err(VoicingError::BassClass { bass, expected });
        }
        Ok(geometry::align(
            state.pitches,
            0,
            bass,
            i64::MIN..=i64::MAX,
        )?)
    }

    /// Place a state at a MIDI bass.
    ///
    /// # Errors
    /// Rejects a mismatched bass or any pitch outside MIDI 0..=127.
    pub fn place(&self, state: VoicingState, bass: u8) -> Result<VoicedChord, VoicingError> {
        let pitches = self.realize(state, i64::from(bass))?;
        for (voice, pitch) in pitches.into_iter().enumerate() {
            if !(0..=127).contains(&pitch) {
                return Err(QuintalError::MidiPitchOutOfRange {
                    voice,
                    pitch: pitch as i16,
                }
                .into());
            }
        }
        Ok(VoicedChord::new(pitches.map(|p| p as u8))?)
    }

    /// The unique successor displacement from an origin to another state.
    ///
    /// # Errors
    /// Rejects states over different chords or families.
    pub fn relative(&self, origin: VoicingState, state: VoicingState) -> Result<u8, VoicingError> {
        if origin.chord != state.chord || origin.family != state.family {
            return Err(VoicingError::DifferentFibre);
        }
        let a = self.state_id(origin)?;
        let b = self.state_id(state)?;
        let base = self.projection.project(a).expect("valid state");
        let torsor =
            Torsor::new(&self.projection, base, &self.action).expect("regular four-state fibre");
        Ok(torsor.relative(a, b).expect("same fibre").images()[0] as u8)
    }

    /// Apply a signed successor displacement to a chosen finite origin.
    ///
    /// # Errors
    /// Rejects an unknown state.
    pub fn apply(&self, origin: VoicingState, steps: i64) -> Result<VoicingState, VoicingError> {
        let id = self.state_id(origin)?;
        let base = self.projection.project(id).expect("valid state");
        let torsor =
            Torsor::new(&self.projection, base, &self.action).expect("regular four-state fibre");
        let element = self
            .action
            .group()
            .elements()
            .iter()
            .find(|p| p.images()[0] == steps.rem_euclid(4) as usize)
            .expect("all rotations");
        let result = torsor.apply(id, element).expect("same fibre");
        Ok(self.states[result])
    }

    /// Recover a registered MIDI voicing from a registered origin and a signed move.
    /// The full displacement retains octave carry. Steps always count scalar
    /// successors, including for the native predecessor-numbered quartal family.
    ///
    /// # Errors
    /// Rejects an origin outside the selected family or an out-of-range result.
    pub fn recover(
        &self,
        origin: &VoicedChord,
        family: StackKind,
        steps: i64,
    ) -> Result<VoicedChord, VoicingError> {
        let state = self.project(origin, family)?;
        let scale = RegisteredScale::new(state.chord.pcs(), i64::from(origin.pitches()[0]))?;
        Ok(scale.shift_chord(origin, steps)?)
    }

    /// Preserve an explicitly supplied stack as the origin, at a scientific octave.
    ///
    /// # Errors
    /// Rejects a stack outside the catalogue or selected family, or an
    /// unrepresentable registered tuple.
    pub fn origin_from_stack(
        &self,
        stack: PcStack,
        octave: i8,
    ) -> Result<VoicingOrigin, VoicingError> {
        let pitches = stack_pitches(stack, octave);
        let state = self.project_registered(pitches, stack.kind())?;
        Ok(VoicingOrigin {
            stack,
            pitches,
            state,
        })
    }

    /// Choose one state per chord and family in catalogue order.
    /// These are the selected stack roots, checked as a provider section.
    #[must_use]
    pub fn origins(&self) -> Vec<VoicingState> {
        let section = self
            .projection
            .first_section()
            .expect("every family has a root");
        section.states().iter().map(|&id| self.states[id]).collect()
    }

    /// The chord projection of a state, checked against the catalogue.
    ///
    /// # Errors
    /// Rejects an unknown state.
    pub fn project_chord(&self, state: VoicingState) -> Result<PcChord, VoicingError> {
        let id = self.state_id(state)?;
        let chord = self.chord_projection.project(id).expect("valid state");
        Ok(self.chords[chord])
    }
}

// Conversion between native and successor coordinates is its own inverse.
fn convert_rank(family: StackKind, rank: usize) -> usize {
    match family {
        StackKind::Quintal => rank,
        StackKind::Quartal => (4 - rank) % 4,
    }
}

fn stack_pitches(stack: PcStack, octave: i8) -> [i64; 4] {
    let root = 12 * (i64::from(octave) + 1) + i64::from(stack.pitch_classes_in_stack_order()[0]);
    crate::chord::Recipe::four_sounds(root, stack.steps())
}
