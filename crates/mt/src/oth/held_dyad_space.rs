//! Motion among formal partners of one held dyad.

use super::{DyadSpace, PcDyad};
use crate::harmony::{is_semitone_exchange, HarmonicCatalogue, HarmonicSpace};
use music_comp_discrete_maths::{
    finite::single_exchange,
    graph::{Graph, InducedGraph},
};
use std::sync::LazyLock;

// Each vertex is a dyad. A move retains one pitch class and shifts the other
// by one semitone in either direction, including across the octave boundary.
static MOTION: LazyLock<Graph> = LazyLock::new(|| {
    let space = DyadSpace::default();
    let dyads = space.dyads();
    Graph::from_predicate(dyads.len(), |a, b| {
        is_semitone_exchange(single_exchange(&dyads[a].pcs(), &dyads[b].pcs()))
    })
});

/// Failure to route between partners of a held dyad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum HeldDyadError {
    /// The supplied dyad is not compatible with the held dyad.
    #[error("dyad {0:?} is not a partner of the held dyad")]
    NotPartner(PcDyad),
    /// Both partners are valid, but no sequence of legal moves connects them.
    #[error("the partners are disconnected by legal moves")]
    Unreachable,
}

/// The induced motion graph on partners of a fixed formal dyad.
///
/// A vertex identifies the changing dyad and hence one complete chord with
/// the held dyad. A move retains one of the changing pitch classes and shifts
/// the other by one semitone modulo 12. This describes formal connectivity
/// without specifying register, duration or perceived resolution.
#[derive(Debug, Clone)]
pub struct HeldDyadSpace {
    held: PcDyad,
    partners: Vec<PcDyad>,
    induced: InducedGraph,
}

impl HarmonicCatalogue for HeldDyadSpace {
    type Member = PcDyad;
    fn members(&self) -> &[PcDyad] {
        self.partners()
    }
}

impl HarmonicSpace for HeldDyadSpace {
    fn graph(&self) -> &Graph {
        self.induced.graph()
    }
}

impl HeldDyadSpace {
    pub(super) fn new(held: PcDyad, indices: &[usize], catalogue: &[PcDyad]) -> Self {
        let induced = MOTION.induced_subgraph(indices).expect("catalogue indices");
        let partners = induced
            .parent_vertices()
            .iter()
            .map(|&i| catalogue[i])
            .collect();
        Self {
            held,
            partners,
            induced,
        }
    }

    /// The fixed dyad.
    #[must_use]
    pub fn held(&self) -> PcDyad {
        self.held
    }

    /// Compatible partners in ascending pitch-class order.
    #[must_use]
    pub fn partners(&self) -> &[PcDyad] {
        &self.partners
    }

    fn index(&self, partner: PcDyad) -> Result<usize, HeldDyadError> {
        self.partners
            .binary_search(&partner)
            .map_err(|_| HeldDyadError::NotPartner(partner))
    }

    /// Legal one-semitone moves from a partner, in ascending order.
    ///
    /// # Errors
    /// Returns [`HeldDyadError::NotPartner`] if the dyad is incompatible.
    pub fn neighbours(&self, partner: PcDyad) -> Result<Vec<PcDyad>, HeldDyadError> {
        let i = self.index(partner)?;
        Ok(self
            .induced
            .graph()
            .neighbors(i)
            .expect("local partner")
            .iter()
            .map(|&j| self.partners[j])
            .collect())
    }

    /// All shortest routes, including both endpoints, in provider predecessor order.
    ///
    /// # Errors
    /// Returns [`HeldDyadError::NotPartner`] for the first incompatible endpoint
    /// in caller order, or [`HeldDyadError::Unreachable`] for disconnected partners.
    pub fn shortest_paths(
        &self,
        start: PcDyad,
        finish: PcDyad,
    ) -> Result<Vec<Vec<PcDyad>>, HeldDyadError> {
        let a = self.index(start)?;
        let b = self.index(finish)?;
        let paths = self
            .induced
            .graph()
            .shortest_paths(a, b)
            .expect("local partners");
        if paths.is_empty() {
            return Err(HeldDyadError::Unreachable);
        }
        Ok(paths
            .into_iter()
            .map(|p| p.into_iter().map(|i| self.partners[i]).collect())
            .collect())
    }

    /// Individually unavoidable internal partners, in ascending order.
    ///
    /// Longer routes count when testing separation. Identical endpoints and
    /// connected pairs without a single internal separator yield an empty list.
    ///
    /// # Errors
    /// Returns [`HeldDyadError::NotPartner`] for the first incompatible endpoint
    /// in caller order, or [`HeldDyadError::Unreachable`] for disconnected partners.
    pub fn separators_between(
        &self,
        start: PcDyad,
        finish: PcDyad,
    ) -> Result<Vec<PcDyad>, HeldDyadError> {
        let a = self.index(start)?;
        let b = self.index(finish)?;
        self.induced
            .graph()
            .separators_between(a, b)
            .expect("local partners")
            .map(|vertices| vertices.into_iter().map(|i| self.partners[i]).collect())
            .ok_or(HeldDyadError::Unreachable)
    }
}
