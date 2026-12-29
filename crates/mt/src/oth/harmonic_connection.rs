//! Checked voice transport along the canonical chord graph.

use super::{VoicingError, VoicingSpace, VoicingState};
use crate::quintal::{BaseSpace, PcChord, StackKind, VoicedChord};
use music_comp_discrete_maths::transport::{
    Connection, IntegerConnection, IntegerLiftError, IntegerMap, TransportError,
};
use std::ops::RangeInclusive;

/// The rule used to connect the eight voicings above adjacent chords.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarmonicRule {
    /// Keep three players fixed and move the remaining player one semitone.
    CommonTone,
    /// Preserve the native rank in the selected family.
    FixedIndex,
}

/// An explicit choice of register for fixed-index transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedIndexRegister {
    /// Preserve the common octave offset from each state's normalized bass.
    /// The sounding bass can change when the chord changes.
    NormalizedBass,
}

/// A failure to construct, follow or sound a harmonic route.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum HarmonicError {
    /// Finite endpoints belong to different families.
    #[error("route endpoints belong to different families")]
    FamilyMismatch,
    /// Finite states have no absolute register to bound.
    #[error("finite routes do not accept sounding bounds")]
    FiniteBounds,
    /// The discovery budget was exhausted.
    #[error("route search exceeded its {limit}-state discovery limit")]
    DiscoveryLimit {
        /// Maximum allowed distinct discoveries.
        limit: usize,
    },
    /// The provider could not complete the search.
    #[error(transparent)]
    Search(#[from] music_comp_discrete_maths::transport::SearchError),
    /// A return map and playback connection use different rules.
    #[error("return and connection use different harmonic rules")]
    RuleMismatch,
    /// A local label array is not a permutation of 0 through 3.
    #[error("invalid local labels for {chord:?} in {family:?}")]
    InvalidLabels {
        /// Chord whose labels are invalid.
        chord: PcChord,
        /// Family whose labels are invalid.
        family: StackKind,
    },
    /// The same chord was given more than one label assignment.
    #[error("duplicate local labels for {0:?}")]
    DuplicateLabels(PcChord),
    /// The chord is absent from the base catalogue.
    #[error("chord {0:?} is outside the base space")]
    OutsideBase(PcChord),
    /// The two catalogues do not have the same chord order.
    #[error("base and voicing catalogues differ")]
    CatalogueMismatch,
    /// The selected rule requires an explicit register policy.
    #[error("fixed-index playback requires a register policy")]
    RegisterPolicyRequired,
    /// The supplied policy does not apply to this rule.
    #[error("register policy applies only to fixed-index transport")]
    UnexpectedRegisterPolicy,
    /// A registered tuple does not belong to the required destination.
    #[error("voicing belongs to {actual:?}, expected {expected:?}")]
    WrongChord {
        /// Expected chord.
        expected: PcChord,
        /// Actual chord.
        actual: PcChord,
    },
    /// Two routes have different endpoints.
    #[error("route ends at {actual:?}, expected {expected:?}")]
    EndpointMismatch {
        /// Required endpoint.
        expected: PcChord,
        /// Supplied endpoint.
        actual: PcChord,
    },
    /// The supplied bounds are reversed.
    #[error("invalid playback bounds")]
    InvalidBounds,
    /// A voice is outside the requested bounds.
    #[error("stop {stop}, voice {voice}: pitch {pitch} outside playback bounds")]
    Bounds {
        /// Stop number, with zero denoting the opening.
        stop: usize,
        /// Player slot.
        voice: usize,
        /// Sounding pitch.
        pitch: i64,
    },
    /// Registered coordinate arithmetic overflowed.
    #[error("registered pitch overflow")]
    Overflow,
    /// A voicing could not be projected or realized.
    #[error(transparent)]
    Voicing(#[from] VoicingError),
    /// A finite route failed validation.
    #[error(transparent)]
    Transport(#[from] TransportError),
    /// A registered route failed validation.
    #[error(transparent)]
    Integer(#[from] IntegerLiftError),
}

/// A finite trace including its starting state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarmonicTrace(Vec<VoicingState>);

impl HarmonicTrace {
    /// States in playback order, including the opening.
    #[must_use]
    pub fn states(&self) -> &[VoicingState] {
        &self.0
    }
}

/// A registered trace including every checked stop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredTrace(Vec<[i64; 4]>);

impl RegisteredTrace {
    /// Ordered sounding pitches at every stop.
    #[must_use]
    pub fn pitches(&self) -> &[[i64; 4]] {
        &self.0
    }
}

/// A permutation acting on voicings over the common destination.
#[derive(Debug, Clone)]
pub struct HarmonicComparison {
    destination: PcChord,
    map: music_comp_discrete_maths::group::Permutation,
}

impl HarmonicComparison {
    /// Apply the comparison to a state at the destination.
    ///
    /// # Errors
    /// Rejects a state over another chord or outside the voicing space.
    pub fn apply(
        &self,
        space: &VoicingSpace,
        state: VoicingState,
    ) -> Result<VoicingState, HarmonicError> {
        check_chord(self.destination, state.chord())?;
        let rank = space.chord_rank(state)?;
        let target = self
            .map
            .apply(rank)
            .ok_or(HarmonicError::CatalogueMismatch)?;
        space
            .at_chord_rank(self.destination, target)
            .ok_or(HarmonicError::CatalogueMismatch)
    }

    /// Reverse the comparison at the same destination.
    #[must_use]
    pub fn inverse(&self) -> Self {
        Self {
            destination: self.destination,
            map: self.map.inverse(),
        }
    }
}

/// A destination comparison retaining the signed octave displacement.
#[derive(Debug, Clone)]
pub struct RegisteredComparison {
    destination: PcChord,
    map: IntegerMap,
}

impl RegisteredComparison {
    /// Apply the comparison to any registered tuple in the selected family.
    ///
    /// # Errors
    /// Rejects the wrong destination, invalid voicings and coordinate overflow.
    pub fn apply(
        &self,
        space: &VoicingSpace,
        pitches: [i64; 4],
        family: StackKind,
    ) -> Result<[i64; 4], HarmonicError> {
        let state = space.project_registered(pitches, family)?;
        check_chord(self.destination, state.chord())?;
        let rank = space.chord_rank(state)?;
        let (rank, octave) = self.map.apply(rank, pitches[0].div_euclid(12))?;
        let target = space
            .at_chord_rank(self.destination, rank)
            .ok_or(HarmonicError::CatalogueMismatch)?;
        realize(space, target, octave)
    }

    /// Reverse the comparison, retaining octave displacement.
    ///
    /// # Errors
    /// Returns an error if an offset cannot be negated.
    pub fn inverse(&self) -> Result<Self, HarmonicError> {
        Ok(Self {
            destination: self.destination,
            map: self.map.inverse()?,
        })
    }
}

/// A reusable finite connection over the existing chord and voicing spaces.
///
/// Routes name their starting chord separately and list subsequent chords in
/// order. A repeated consecutive chord is not an edge. An empty route is valid.
/// The provider's local order is quintal successors 0–3 followed by quartal
/// successors 0–3. Fixed-index transport preserves the native rank within
/// each family, equivalently its successor rank.
#[derive(Debug)]
pub struct HarmonicConnection<'a> {
    pub(super) base: &'a BaseSpace,
    pub(super) space: &'a VoicingSpace,
    pub(super) rule: HarmonicRule,
    pub(super) finite: Connection<'a>,
    offsets: Vec<(usize, usize, Vec<i64>)>,
}

impl<'a> HarmonicConnection<'a> {
    /// Validate all directed edges and both families.
    ///
    /// # Errors
    /// Returns an error for inconsistent catalogues or invalid transport.
    pub fn new(
        base: &'a BaseSpace,
        space: &'a VoicingSpace,
        rule: HarmonicRule,
    ) -> Result<Self, HarmonicError> {
        if base.chords() != space.chords() {
            return Err(HarmonicError::CatalogueMismatch);
        }
        let mut maps = Vec::new();
        let mut offsets = Vec::new();
        for (from, to) in base.arcs() {
            let source = base.chords()[from];
            let target = base.chords()[to];
            let mut images = Vec::with_capacity(8);
            let mut row = Vec::with_capacity(8);
            let fibre = space
                .chord_projection()
                .fibre(from)
                .map_err(TransportError::from)?;
            let target_fibre = space
                .chord_projection()
                .fibre(to)
                .map_err(TransportError::from)?;
            for &id in fibre {
                let state = space.state_at(id).ok_or(HarmonicError::CatalogueMismatch)?;
                let (next, offset) = match rule {
                    HarmonicRule::CommonTone => {
                        let mut pitches = state.normalized();
                        let target_pcs = target.pcs();
                        let voice = pitches
                            .iter()
                            .position(|p| !target_pcs.contains(&(p.rem_euclid(12) as u8)))
                            .ok_or(HarmonicError::CatalogueMismatch)?;
                        let added = target_pcs
                            .into_iter()
                            .find(|pc| !source.pcs().contains(pc))
                            .ok_or(HarmonicError::CatalogueMismatch)?;
                        let distance = (i64::from(added) - pitches[voice]).rem_euclid(12);
                        let step = match distance {
                            1 => 1,
                            11 => -1,
                            _ => return Err(HarmonicError::CatalogueMismatch),
                        };
                        pitches[voice] += step;
                        let next = space.project_registered(pitches, state.family())?;
                        (next, pitches[0].div_euclid(12))
                    }
                    HarmonicRule::FixedIndex => {
                        let next = space
                            .states(target, state.family())?
                            .into_iter()
                            .find(|s| s.rank() == state.rank())
                            .ok_or(HarmonicError::CatalogueMismatch)?;
                        (next, 0)
                    }
                };
                if next.chord() != target || next.family() != state.family() {
                    return Err(HarmonicError::CatalogueMismatch);
                }
                images.push(space.chord_rank(next)?);
                row.push(offset);
            }
            if images.len() != target_fibre.len() {
                return Err(HarmonicError::CatalogueMismatch);
            }
            let permutation = music_comp_discrete_maths::group::Permutation::new(images)
                .map_err(TransportError::from)?;
            maps.push((from, to, permutation));
            offsets.push((from, to, row));
        }
        let finite = Connection::new(base.graph(), space.chord_projection(), maps)?;
        Ok(Self {
            base,
            space,
            rule,
            finite,
            offsets,
        })
    }

    pub(super) fn index(&self, chord: PcChord) -> Result<usize, HarmonicError> {
        self.base
            .chord_index(&chord)
            .ok_or(HarmonicError::OutsideBase(chord))
    }

    pub(super) fn route(&self, route: &[PcChord]) -> Result<Vec<usize>, HarmonicError> {
        route.iter().map(|&chord| self.index(chord)).collect()
    }

    /// Follow a route in the finite model.
    ///
    /// # Errors
    /// Rejects unknown states, chords and nonedges.
    pub fn trace(
        &self,
        start: VoicingState,
        destinations: &[PcChord],
    ) -> Result<HarmonicTrace, HarmonicError> {
        let id = self.space.state_id(start)?;
        let route = self.route(destinations)?;
        let ids = self.finite.lift(id, &route)?;
        let states = ids
            .into_iter()
            .map(|i| {
                self.space
                    .state_at(i)
                    .ok_or(HarmonicError::CatalogueMismatch)
            })
            .collect::<Result<_, _>>()?;
        Ok(HarmonicTrace(states))
    }

    /// Join two finite routes after checking their shared chord.
    ///
    /// # Errors
    /// Rejects invalid edges and mismatched joins.
    pub fn join(
        &self,
        start: PcChord,
        first: &[PcChord],
        second_start: PcChord,
        second: &[PcChord],
    ) -> Result<Vec<PcChord>, HarmonicError> {
        let a = self.index(start)?;
        let f = self.route(first)?;
        let b = self.index(second_start)?;
        let s = self.route(second)?;
        self.finite
            .join(a, &f, b, &s)
            .map_err(|e| self.route_error(e))?;
        Ok(first.iter().chain(second).copied().collect())
    }

    /// Compare two routes at their common destination, first after inverse second.
    ///
    /// # Errors
    /// Rejects invalid edges and unequal endpoints.
    pub fn compare(
        &self,
        start: PcChord,
        first: &[PcChord],
        second: &[PcChord],
    ) -> Result<HarmonicComparison, HarmonicError> {
        let a = self.index(start)?;
        let f = self.route(first)?;
        let b = self.route(second)?;
        let map = self
            .finite
            .compare(a, &f, &b)
            .map_err(|e| self.route_error(e))?;
        Ok(HarmonicComparison {
            destination: first.last().copied().unwrap_or(start),
            map,
        })
    }

    /// Build a reusable registered view for common-tone transport.
    ///
    /// # Errors
    /// Fixed-index transport requires an explicit register policy.
    pub fn registered(&self) -> Result<RegisteredConnection<'_, 'a>, HarmonicError> {
        if self.rule != HarmonicRule::CommonTone {
            return Err(HarmonicError::RegisterPolicyRequired);
        }
        self.registered_inner()
    }

    /// Build a registered view with an explicit fixed-index policy.
    ///
    /// # Errors
    /// Rejects a policy for the common-tone rule.
    pub fn registered_with(
        &self,
        _policy: FixedIndexRegister,
    ) -> Result<RegisteredConnection<'_, 'a>, HarmonicError> {
        if self.rule != HarmonicRule::FixedIndex {
            return Err(HarmonicError::UnexpectedRegisterPolicy);
        }
        self.registered_inner()
    }

    fn registered_inner(&self) -> Result<RegisteredConnection<'_, 'a>, HarmonicError> {
        let lift = IntegerConnection::new(&self.finite, self.offsets.iter().cloned())?;
        Ok(RegisteredConnection {
            connection: self,
            lift,
        })
    }

    fn route_error(&self, error: TransportError) -> HarmonicError {
        match error {
            TransportError::JoinMismatch { expected, actual } => {
                match (
                    self.base.chords().get(expected),
                    self.base.chords().get(actual),
                ) {
                    (Some(&expected), Some(&actual)) => {
                        HarmonicError::EndpointMismatch { expected, actual }
                    }
                    _ => HarmonicError::CatalogueMismatch,
                }
            }
            error => error.into(),
        }
    }
}

/// A registered view borrowing the validated finite connection.
#[derive(Debug)]
pub struct RegisteredConnection<'c, 'a> {
    pub(super) connection: &'c HarmonicConnection<'a>,
    lift: IntegerConnection<'c>,
}

impl RegisteredConnection<'_, '_> {
    /// Follow a tuple, optionally checking inclusive bounds at every stop.
    ///
    /// # Errors
    /// Rejects invalid starting voicings, edges, bounds and overflow.
    pub fn trace(
        &self,
        start: [i64; 4],
        family: StackKind,
        destinations: &[PcChord],
        bounds: Option<RangeInclusive<i64>>,
    ) -> Result<RegisteredTrace, HarmonicError> {
        if bounds.as_ref().is_some_and(|r| r.is_empty()) {
            return Err(HarmonicError::InvalidBounds);
        }
        let state = self.connection.space.project_registered(start, family)?;
        let id = self.connection.space.state_id(state)?;
        let route = self.connection.route(destinations)?;
        let mut current = (id, start[0].div_euclid(12));
        let mut pitches = Vec::with_capacity(route.len() + 1);
        for (stop, next) in std::iter::once(None)
            .chain(route.into_iter().map(Some))
            .enumerate()
        {
            if let Some(next) = next {
                current = self.lift.step(current, next)?;
            }
            let (id, octave) = current;
            let state = self
                .connection
                .space
                .state_at(id)
                .ok_or(HarmonicError::CatalogueMismatch)?;
            let tuple = realize(self.connection.space, state, octave)?;
            if let Some(bounds) = &bounds {
                for (voice, pitch) in tuple.into_iter().enumerate() {
                    if !bounds.contains(&pitch) {
                        return Err(HarmonicError::Bounds { stop, voice, pitch });
                    }
                }
            }
            pitches.push(tuple);
        }
        Ok(RegisteredTrace(pitches))
    }

    /// Follow a MIDI voicing, checking the MIDI range at every stop.
    ///
    /// # Errors
    /// Rejects invalid voicings, edges or out-of-range intermediate pitches.
    pub fn trace_midi(
        &self,
        start: &VoicedChord,
        family: StackKind,
        destinations: &[PcChord],
    ) -> Result<RegisteredTrace, HarmonicError> {
        self.trace(
            start.pitches().map(i64::from),
            family,
            destinations,
            Some(0..=127),
        )
    }

    /// Compare registered routes at their common destination.
    ///
    /// # Errors
    /// Rejects invalid routes and unequal endpoints.
    pub fn compare(
        &self,
        start: PcChord,
        first: &[PcChord],
        second: &[PcChord],
    ) -> Result<RegisteredComparison, HarmonicError> {
        let a = self.connection.index(start)?;
        let f = self.connection.route(first)?;
        let b = self.connection.route(second)?;
        let map = self.lift.compare(a, &f, &b).map_err(|e| match e {
            IntegerLiftError::Transport(error) => self.connection.route_error(error),
            error => error.into(),
        })?;
        Ok(RegisteredComparison {
            destination: first.last().copied().unwrap_or(start),
            map,
        })
    }
}

pub(super) fn check_chord(expected: PcChord, actual: PcChord) -> Result<(), HarmonicError> {
    if expected == actual {
        Ok(())
    } else {
        Err(HarmonicError::WrongChord { expected, actual })
    }
}

fn realize(
    space: &VoicingSpace,
    state: VoicingState,
    octave: i64,
) -> Result<[i64; 4], HarmonicError> {
    let bass = i64::try_from(i128::from(state.normalized()[0]) + 12 * i128::from(octave))
        .map_err(|_| HarmonicError::Overflow)?;
    Ok(space.realize(state, bass)?)
}

/// Allowed direction of the base chord's one-semitone replacement.
///
/// For fixed-index transport this describes the base edge, not the motion
/// of each sounding player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteDirection {
    /// Permit either direction.
    Both,
    /// Replace a pitch class by its chromatic successor.
    Ascending,
    /// Replace a pitch class by its chromatic predecessor.
    Descending,
}

/// Constraints on a shortest unit-edge route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutePolicy {
    /// Allowed direction of each base replacement.
    pub direction: RouteDirection,
    /// Inclusive sounding bounds at every stop. Applicable only to registered routes.
    pub bounds: Option<RangeInclusive<i64>>,
    /// Maximum distinct discoveries, including the start and goal.
    pub limit: usize,
}

/// A shortest finite route, including both endpoints.
#[derive(Debug, Clone)]
pub struct HarmonicRoute {
    chords: Vec<PcChord>,
    trace: HarmonicTrace,
}

impl HarmonicRoute {
    /// Chords in traversal order, including the start.
    #[must_use]
    pub fn chords(&self) -> &[PcChord] {
        &self.chords
    }
    /// Finite states along the route.
    #[must_use]
    pub fn trace(&self) -> &HarmonicTrace {
        &self.trace
    }
    /// Number of unit base edges.
    #[must_use]
    pub fn edges(&self) -> usize {
        self.chords.len() - 1
    }
}

/// A shortest registered route, including both endpoints.
#[derive(Debug, Clone)]
pub struct RegisteredRoute {
    chords: Vec<PcChord>,
    trace: RegisteredTrace,
}

impl RegisteredRoute {
    /// Chords in traversal order, including the start.
    #[must_use]
    pub fn chords(&self) -> &[PcChord] {
        &self.chords
    }
    /// Ordered sounding pitches along the route.
    #[must_use]
    pub fn trace(&self) -> &RegisteredTrace {
        &self.trace
    }
    /// Number of unit base edges.
    #[must_use]
    pub fn edges(&self) -> usize {
        self.chords.len() - 1
    }
}

fn search_error(error: music_comp_discrete_maths::transport::SearchError) -> HarmonicError {
    match error {
        music_comp_discrete_maths::transport::SearchError::Limit { limit } => {
            HarmonicError::DiscoveryLimit { limit }
        }
        error => HarmonicError::Search(error),
    }
}

fn permits(direction: RouteDirection, from: PcChord, to: PcChord) -> bool {
    if direction == RouteDirection::Both {
        return true;
    }
    let removed = from.pcs().into_iter().find(|p| !to.pcs().contains(p));
    let added = to.pcs().into_iter().find(|p| !from.pcs().contains(p));
    match (removed, added, direction) {
        (Some(a), Some(b), RouteDirection::Ascending) => (b + 12 - a) % 12 == 1,
        (Some(a), Some(b), RouteDirection::Descending) => (a + 12 - b) % 12 == 1,
        _ => false,
    }
}

impl HarmonicConnection<'_> {
    /// Find one shortest route in the finite family. The goal includes its rank.
    ///
    /// Neighbours are considered in provider base-catalogue order. Equal
    /// shortest routes receive no musical ranking. `Ok(None)` means complete
    /// exploration proved the goal unreachable. An empty journey has zero
    /// edges and one state. A zero discovery limit fails even for that journey.
    ///
    /// # Errors
    /// Rejects invalid states, different families, register bounds on a finite
    /// query, or an exhausted discovery budget.
    pub fn shortest_route(
        &self,
        start: VoicingState,
        goal: VoicingState,
        policy: &RoutePolicy,
    ) -> Result<Option<HarmonicRoute>, HarmonicError> {
        let a = self.space.state_id(start)?;
        let b = self.space.state_id(goal)?;
        if start.family() != goal.family() {
            return Err(HarmonicError::FamilyMismatch);
        }
        if policy.bounds.is_some() {
            return Err(HarmonicError::FiniteBounds);
        }
        let path = self
            .finite
            .shortest_lift_by(
                (a, ()),
                (b, ()),
                policy.limit,
                |id, _| {
                    self.space
                        .state_at(id)
                        .is_some_and(|s| s.family() == start.family())
                },
                |id, _, next| {
                    let from = self.space.state_at(id)?;
                    let to = self.space.state_at(next)?;
                    permits(policy.direction, from.chord(), to.chord()).then_some(())
                },
            )
            .map_err(search_error)?;
        path.map(|path| {
            let states = path
                .into_iter()
                .map(|(id, ())| {
                    self.space
                        .state_at(id)
                        .ok_or(HarmonicError::CatalogueMismatch)
                })
                .collect::<Result<Vec<_>, _>>()?;
            let chords = states.iter().map(|s| s.chord()).collect();
            Ok(HarmonicRoute {
                chords,
                trace: HarmonicTrace(states),
            })
        })
        .transpose()
    }
}

impl RegisteredConnection<'_, '_> {
    /// Find one shortest route between exact ordered sounding tuples.
    ///
    /// The provider key combines the selected finite state with the signed
    /// octave of the bass. This uniquely determines every ordered pitch.
    /// Bounds apply to all four pitches at every stop. Direction refers to
    /// the base replacement, including for fixed-index transport.
    /// Ties follow provider base-catalogue order without musical preference.
    /// Neighbours with any pitch outside the signed i64 domain are excluded.
    ///
    /// ```
    /// use music_comp_mt::{
    ///     oth::{HarmonicConnection, HarmonicRule, RouteDirection, RoutePolicy, VoicingSpace},
    ///     quintal::{BaseSpace, StackKind},
    /// };
    /// let base = BaseSpace::new();
    /// let space = VoicingSpace::new();
    /// let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    /// let policy = RoutePolicy {
    ///     direction: RouteDirection::Ascending,
    ///     bounds: Some(0..=127),
    ///     limit: 100_000,
    /// };
    /// let route = connection.registered()?.shortest_route(
    ///     [48, 55, 62, 69], [50, 57, 67, 72], StackKind::Quintal, &policy,
    /// )?.expect("reachable");
    /// assert_eq!(route.edges(), 12);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Rejects invalid endpoints or bounds, checked arithmetic failures and
    /// exhausted discovery budgets. `Ok(None)` denotes proven unreachability.
    pub fn shortest_route(
        &self,
        start: [i64; 4],
        goal: [i64; 4],
        family: StackKind,
        policy: &RoutePolicy,
    ) -> Result<Option<RegisteredRoute>, HarmonicError> {
        if policy.bounds.as_ref().is_some_and(|r| r.is_empty()) {
            return Err(HarmonicError::InvalidBounds);
        }
        let space = self.connection.space;
        let a = space.state_id(space.project_registered(start, family)?)?;
        let b = space.state_id(space.project_registered(goal, family)?)?;
        if let Some(bounds) = &policy.bounds {
            for (stop, tuple) in [start, goal].into_iter().enumerate() {
                for (voice, pitch) in tuple.into_iter().enumerate() {
                    if !bounds.contains(&pitch) {
                        return Err(HarmonicError::Bounds { stop, voice, pitch });
                    }
                }
            }
        }
        let path = self
            .lift
            .shortest_lift_by(
                (a, start[0].div_euclid(12)),
                (b, goal[0].div_euclid(12)),
                policy.limit,
                |id, octave| {
                    space.state_at(id).is_some_and(|state| {
                        let offset = 12 * i128::from(octave);
                        state.normalized().into_iter().all(|pitch| {
                            i64::try_from(i128::from(pitch) + offset).is_ok_and(|p| {
                                policy.bounds.as_ref().is_none_or(|r| r.contains(&p))
                            })
                        })
                    })
                },
                |(id, _), target| {
                    let from = space.state_at(id).map(|s| s.chord());
                    let to = self.connection.base.chords().get(target).copied();
                    from.zip(to)
                        .is_some_and(|(a, b)| permits(policy.direction, a, b))
                },
            )
            .map_err(search_error)?;
        path.map(|path| {
            let mut chords = Vec::with_capacity(path.len());
            let mut pitches = Vec::with_capacity(path.len());
            for (id, octave) in path {
                let state = space.state_at(id).ok_or(HarmonicError::CatalogueMismatch)?;
                chords.push(state.chord());
                pitches.push(realize(space, state, octave)?);
            }
            Ok(RegisteredRoute {
                chords,
                trace: RegisteredTrace(pitches),
            })
        })
        .transpose()
    }
}
