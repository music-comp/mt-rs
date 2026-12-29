//! Closed routes and their actions on the players above a chord.

use super::harmonic_connection::HarmonicConnection;
use super::{HarmonicError, HarmonicRule, RegisteredConnection, VoicingState};
use crate::quintal::{PcChord, StackKind};
use music_comp_discrete_maths::{graph::CycleBasis, group::Permutation, transport::Connection};
use std::ops::RangeInclusive;

/// A checked view of returns for one particular connection and rule.
///
/// ```
/// use music_comp_mt::{
///     oth::{HarmonicConnection, HarmonicReturn, HarmonicRule, VoicingSpace},
///     quintal::{BaseSpace, StackKind},
/// };
/// let base = BaseSpace::new();
/// let space = VoicingSpace::new();
/// let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
/// let returns = HarmonicReturn::new(&connection);
/// let root = space.chords()[0];
/// let tree = returns.tree(root, 100)?;
/// assert_eq!(tree.cycle_count(), 373);
/// assert_eq!(tree.elements().len(), 4);
/// let walk = tree.walk(0)?;
/// let state = space.states(root, StackKind::Quintal)?[0];
/// let result = walk.map().apply(state)?;
/// assert_eq!(walk.map().inverse().apply(result)?, state);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct HarmonicReturn<'c, 'a> {
    connection: &'c HarmonicConnection<'a>,
}

impl<'c, 'a> HarmonicReturn<'c, 'a> {
    /// Analyse the supplied connection.
    #[must_use]
    pub fn new(connection: &'c HarmonicConnection<'a>) -> Self {
        Self { connection }
    }

    /// Check a route whose destinations must return to its opening chord.
    /// An empty route is the identity.
    ///
    /// # Errors
    /// Rejects unknown chords, nonedges and open walks.
    pub fn walk(
        &self,
        start: PcChord,
        destinations: &[PcChord],
    ) -> Result<ClosedHarmonicWalk, HarmonicError> {
        let root = self.connection.index(start)?;
        let route = self.connection.route(destinations)?;
        let map = self.connection.finite.loop_map(root, &route)?;
        Ok(ClosedHarmonicWalk {
            start,
            destinations: destinations.to_vec(),
            map: ReturnMap::new(self.connection, start, map)?,
        })
    }

    /// Construct a breadth-first tree and its complete return group at the root.
    ///
    /// # Errors
    /// Rejects an unknown root or a group exceeding the supplied element limit.
    pub fn tree(&self, root: PcChord, limit: usize) -> Result<ReturnTree<'c, 'a>, HarmonicError> {
        let index = self.connection.index(root)?;
        let basis = CycleBasis::new(self.connection.finite.graph(), Some(index))
            .map_err(music_comp_discrete_maths::transport::TransportError::from)?;
        let group = self.connection.finite.holonomy(&basis, index, limit)?;
        let frames = self.connection.finite.tree_frames(&basis)?;
        let maps = group
            .elements()
            .iter()
            .cloned()
            .map(|p| ReturnMap::new(self.connection, root, p))
            .collect::<Result<_, _>>()?;
        Ok(ReturnTree {
            connection: self.connection,
            root,
            basis,
            frames,
            maps,
        })
    }
}

/// A validated closed route and its finite action.
#[derive(Debug, Clone)]
pub struct ClosedHarmonicWalk {
    start: PcChord,
    destinations: Vec<PcChord>,
    map: ReturnMap,
}

impl ClosedHarmonicWalk {
    /// The opening and closing chord.
    #[must_use]
    pub fn root(&self) -> PcChord {
        self.start
    }

    /// The destinations in playback order.
    #[must_use]
    pub fn destinations(&self) -> &[PcChord] {
        &self.destinations
    }

    /// The finite action on the eight voicings.
    #[must_use]
    pub fn map(&self) -> &ReturnMap {
        &self.map
    }

    /// Play this route using a registered view of the same rule.
    ///
    /// # Errors
    /// Rejects a different rule, wrong base or family, bounds and overflow.
    /// Fixed-index playback requires constructing the registered view with
    /// an explicit policy.
    pub fn play(
        &self,
        registered: &RegisteredConnection<'_, '_>,
        start: [i64; 4],
        family: StackKind,
        bounds: Option<RangeInclusive<i64>>,
    ) -> Result<[i64; 4], HarmonicError> {
        let connection = registered.connection;
        if connection.rule != self.map.rule {
            return Err(HarmonicError::RuleMismatch);
        }
        let state = connection.space.project_registered(start, family)?;
        super::harmonic_connection::check_chord(self.start, state.chord())?;
        let trace = registered.trace(start, family, &self.destinations, bounds)?;
        Ok(*trace.pitches().last().expect("trace includes opening"))
    }
}

/// A permutation of the eight physical states over one chord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReturnMap {
    root: PcChord,
    rule: HarmonicRule,
    states: [VoicingState; 8],
    map: Permutation,
}

impl ReturnMap {
    fn new(
        connection: &HarmonicConnection<'_>,
        root: PcChord,
        map: Permutation,
    ) -> Result<Self, HarmonicError> {
        let mut states = Vec::with_capacity(8);
        for rank in 0..8 {
            states.push(
                connection
                    .space
                    .at_chord_rank(root, rank)
                    .ok_or(HarmonicError::CatalogueMismatch)?,
            );
        }
        Ok(Self {
            root,
            rule: connection.rule,
            states: states
                .try_into()
                .map_err(|_| HarmonicError::CatalogueMismatch)?,
            map,
        })
    }

    /// The chord on which this permutation acts.
    #[must_use]
    pub fn root(&self) -> PcChord {
        self.root
    }

    /// The image of each native-ranked state in the selected family.
    ///
    /// Quintal native ranks count successors and quartal native ranks count
    /// predecessors. Use `successor_rank` on both source and target when
    /// comparing the two families in ascending coordinates.
    #[must_use]
    pub fn images(&self, family: StackKind) -> [VoicingState; 4] {
        let mut source = self
            .states
            .iter()
            .copied()
            .filter(|s| s.family() == family)
            .collect::<Vec<_>>();
        source.sort_by_key(|s| s.rank());
        std::array::from_fn(|i| self.apply(source[i]).expect("state at root"))
    }

    /// Apply the map to a physical state over its root.
    ///
    /// # Errors
    /// Rejects a state at another chord.
    pub fn apply(&self, state: VoicingState) -> Result<VoicingState, HarmonicError> {
        super::harmonic_connection::check_chord(self.root, state.chord())?;
        let index = self
            .states
            .iter()
            .position(|&s| s == state)
            .ok_or(HarmonicError::CatalogueMismatch)?;
        Ok(self.states[self
            .map
            .apply(index)
            .ok_or(HarmonicError::CatalogueMismatch)?])
    }

    /// Reverse the permutation.
    #[must_use]
    pub fn inverse(&self) -> Self {
        Self {
            map: self.map.inverse(),
            ..self.clone()
        }
    }
}

/// A breadth-first tree with fundamental walks and its finite return group.
#[derive(Debug)]
pub struct ReturnTree<'c, 'a> {
    connection: &'c HarmonicConnection<'a>,
    root: PcChord,
    basis: CycleBasis<'c>,
    frames: Vec<Permutation>,
    maps: Vec<ReturnMap>,
}

impl ReturnTree<'_, '_> {
    /// Root of the tree.
    #[must_use]
    pub fn root(&self) -> PcChord {
        self.root
    }

    /// All group elements, including identity.
    #[must_use]
    pub fn elements(&self) -> &[ReturnMap] {
        &self.maps
    }

    /// Number of fundamental walks.
    #[must_use]
    pub fn cycle_count(&self) -> usize {
        self.basis.chords().len()
    }

    /// Parent and child chords in tree discovery order.
    #[must_use]
    pub fn edges(&self) -> Vec<(PcChord, PcChord)> {
        self.basis
            .forest()
            .iter()
            .map(|&(a, b)| {
                (
                    self.connection.base.chords()[a],
                    self.connection.base.chords()[b],
                )
            })
            .collect()
    }

    /// Recover a checked fundamental walk, including its root.
    ///
    /// # Errors
    /// Rejects an invalid cycle number.
    pub fn walk(&self, index: usize) -> Result<ClosedHarmonicWalk, HarmonicError> {
        let path = self
            .basis
            .walk(index)
            .map_err(music_comp_discrete_maths::transport::TransportError::from)?;
        let chords = path[1..]
            .iter()
            .map(|&i| self.connection.base.chords()[i])
            .collect::<Vec<_>>();
        HarmonicReturn::new(self.connection).walk(self.root, &chords)
    }

    /// Check that tree-coordinate transport is identity on every tree edge.
    ///
    /// # Errors
    /// Propagates provider frame or edge errors.
    pub fn tree_edges_are_identity(&self) -> Result<bool, HarmonicError> {
        let flat = self.connection.finite.reframe(&self.frames)?;
        for &(a, b) in self.basis.forest() {
            let p = flat.edge(a, b)?;
            if p != &Permutation::identity(p.degree()) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Reuse the tree's local coordinates for many closed walks.
    ///
    /// # Errors
    /// Propagates provider frame validation errors.
    pub fn framed(&self) -> Result<FramedReturns<'_, '_>, HarmonicError> {
        Ok(FramedReturns {
            connection: self.connection,
            finite: self.connection.finite.reframe(&self.frames)?,
        })
    }
}

/// A family-preserving old-to-new relabelling at one chord.
///
/// Arrays give new labels for old successor ranks 0 through 3. Labels are
/// coordinates, and do not select sounding voicings. Relabelled maps should
/// be compared only when their local labels have the same meaning.
#[derive(Debug, Clone, Copy)]
pub struct LocalLabels {
    /// Chord whose labels change.
    pub chord: PcChord,
    /// Old-to-new quintal successor labels.
    pub quintal: [u8; 4],
    /// Old-to-new quartal successor labels.
    pub quartal: [u8; 4],
}

/// A loop permutation in local labels, independent of sounding states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalReturnMap {
    root: PcChord,
    rule: HarmonicRule,
    images: [[u8; 4]; 2],
}

impl LocalReturnMap {
    /// The chord whose labels the map permutes.
    #[must_use]
    pub fn root(&self) -> PcChord {
        self.root
    }

    /// The harmonic rule used to compute this map.
    #[must_use]
    pub fn rule(&self) -> HarmonicRule {
        self.rule
    }
    /// Images of labels 0 through 3 for the chosen family.
    #[must_use]
    pub fn images(&self, family: StackKind) -> [u8; 4] {
        self.images[usize::from(family == StackKind::Quartal)]
    }
}

impl HarmonicReturn<'_, '_> {
    /// Change labels at specified chords for repeated loop queries.
    /// Unspecified chords retain successor labels.
    ///
    /// # Errors
    /// Rejects duplicate chords, invalid permutations and invalid walks.
    pub fn reframe(&self, labels: &[LocalLabels]) -> Result<FramedReturns<'_, '_>, HarmonicError> {
        let mut frames = vec![Permutation::identity(8); self.connection.base.chords().len()];
        let mut used = vec![false; frames.len()];
        for label in labels {
            let index = self.connection.index(label.chord)?;
            if used[index] {
                return Err(HarmonicError::DuplicateLabels(label.chord));
            }
            used[index] = true;
            for (family, values) in [
                (StackKind::Quintal, label.quintal),
                (StackKind::Quartal, label.quartal),
            ] {
                let mut seen = [false; 4];
                for value in values {
                    if value >= 4 || std::mem::replace(&mut seen[usize::from(value)], true) {
                        return Err(HarmonicError::InvalidLabels {
                            chord: label.chord,
                            family,
                        });
                    }
                }
            }
            let images = label
                .quintal
                .into_iter()
                .chain(label.quartal.into_iter().map(|x| x + 4))
                .map(usize::from)
                .collect();
            frames[index] = Permutation::new(images)
                .map_err(music_comp_discrete_maths::transport::TransportError::from)?;
        }
        Ok(FramedReturns {
            connection: self.connection,
            finite: self.connection.finite.reframe(&frames)?,
        })
    }
}

/// A reusable connection in local labels. Physical states are unchanged.
#[derive(Debug)]
pub struct FramedReturns<'c, 'a> {
    connection: &'c HarmonicConnection<'a>,
    finite: Connection<'a>,
}

impl FramedReturns<'_, '_> {
    /// Images of local source labels along a directed edge.
    ///
    /// Labels refer to the same family at each endpoint.
    ///
    /// # Errors
    /// Rejects unknown chords and nonedges.
    pub fn edge_images(
        &self,
        from: PcChord,
        to: PcChord,
        family: StackKind,
    ) -> Result<[u8; 4], HarmonicError> {
        let from = self.connection.index(from)?;
        let to = self.connection.index(to)?;
        let map = self.finite.edge(from, to)?;
        let offset = usize::from(family == StackKind::Quartal) * 4;
        Ok(std::array::from_fn(|i| {
            (map.images()[offset + i] - offset) as u8
        }))
    }

    /// Compute a closed walk in these local coordinates.
    ///
    /// # Errors
    /// Rejects unknown chords, nonedges and open walks.
    pub fn walk(
        &self,
        root: PcChord,
        destinations: &[PcChord],
    ) -> Result<LocalReturnMap, HarmonicError> {
        let index = self.connection.index(root)?;
        let route = self.connection.route(destinations)?;
        let map = self.finite.loop_map(index, &route)?;
        let images = map.images();
        Ok(LocalReturnMap {
            root,
            rule: self.connection.rule,
            images: std::array::from_fn(|family| {
                std::array::from_fn(|rank| (images[family * 4 + rank] % 4) as u8)
            }),
        })
    }
}
