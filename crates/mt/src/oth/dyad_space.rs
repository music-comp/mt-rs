//! The formal compatibility graph of unordered pitch-class dyads.

use super::{Dyad, OthSymbol, SymbolError};
use crate::harmony::{ChordSpace, Graph, HarmonicCatalogue, HarmonicSpace};
use crate::quintal::{enumerate_all, PcChord, QuintalError};
use std::{collections::BTreeMap, sync::LazyLock};

/// An unordered pair of distinct pitch classes separated by four to eight semitones.
///
/// The two classes are stored in ascending order, independent of spelling or
/// voice order. Use [`Dyad`] when the directed interval and spelling matter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PcDyad([u8; 2]);

impl PcDyad {
    /// Validate and sort two pitch classes.
    ///
    /// # Errors
    /// Returns a pitch-class error for the first value above 11, a duplicate
    /// error for equal values, or a dyad-step error for a gap outside 4..=8.
    pub fn new(mut pcs: [u8; 2]) -> Result<Self, SymbolError> {
        for pc in pcs {
            if pc > 11 {
                return Err(QuintalError::PitchClassOutOfRange(pc).into());
            }
        }
        pcs.sort_unstable();
        if pcs[0] == pcs[1] {
            return Err(QuintalError::DuplicatePitchClasses.into());
        }
        let gap = pcs[1] - pcs[0];
        if !(4..=8).contains(&gap) {
            return Err(SymbolError::DyadStep(gap));
        }
        Ok(Self(pcs))
    }

    /// The two pitch classes in ascending order.
    #[must_use]
    pub fn pcs(self) -> [u8; 2] {
        self.0
    }
}

impl From<Dyad> for PcDyad {
    fn from(dyad: Dyad) -> Self {
        Self::new(dyad.pitches().map(|pitch| pitch.as_u8()))
            .expect("a validated dyad has a formal pitch-class interval")
    }
}

struct Catalogue {
    space: ChordSpace<PcDyad>,
    symbols: BTreeMap<(usize, usize), OthSymbol>,
}

static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| {
    let dyads: Vec<_> = music_comp_discrete_maths::finite::combinations::<2>(12)
        .filter_map(|pair| PcDyad::new(pair.map(|pc| pc as u8)).ok())
        .collect();
    let mut symbols = BTreeMap::new();
    // Opposite cyclic ranks form the formal pairing. The selected quintal
    // stack is retained as the label even when another traversal exists.
    for chord in enumerate_all() {
        let [a, b, c, d] = chord.pcs();
        let x = dyads.binary_search(&PcDyad([a, c])).expect("formal pair");
        let y = dyads.binary_search(&PcDyad([b, d])).expect("formal pair");
        let symbol = OthSymbol::from(chord.quintal_stack().expect("legal chord"));
        symbols.insert((x.min(y), x.max(y)), symbol);
    }
    let edges: Vec<_> = symbols.keys().copied().collect();
    Catalogue {
        space: ChordSpace::from_edges(dyads, &edges).expect("distinct catalogue vertices"),
        symbols,
    }
});

/// The immutable graph of formal dyad pairings in Open Tone Harmony.
///
/// Vertices are unordered pitch-class dyads. An edge joins two disjoint dyads
/// when they are opposite-rank pairs in the pitch-class set of an OTH
/// tetrad. The catalogue is built once and shared by all instances.
///
/// ```
/// use music_comp_mt::oth::{DyadSpace, PcDyad};
/// let space = DyadSpace::new();
/// let cg = PcDyad::new([0, 7])?;
/// let eb = PcDyad::new([4, 11])?;
/// assert_eq!(space.common_neighbours(cg, eb).len(), 7);
/// # Ok::<(), music_comp_mt::oth::SymbolError>(())
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DyadSpace {
    _private: (),
}

impl HarmonicCatalogue for DyadSpace {
    type Member = PcDyad;
    fn members(&self) -> &[PcDyad] {
        CATALOGUE.space.members()
    }
}

impl HarmonicSpace for DyadSpace {
    fn graph(&self) -> &Graph {
        CATALOGUE.space.graph()
    }
}

impl DyadSpace {
    /// Access the shared formal catalogue.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// All 30 vertices in lexicographic pitch-class order.
    #[must_use]
    pub fn dyads(&self) -> &[PcDyad] {
        self.members()
    }

    fn index(&self, dyad: PcDyad) -> usize {
        self.dyads().binary_search(&dyad).expect("validated dyad")
    }

    /// Restrict one-semitone dyad motion to partners compatible with `held`.
    #[must_use]
    pub fn holding(&self, held: PcDyad) -> super::HeldDyadSpace {
        let indices = self
            .graph()
            .neighbors(self.index(held))
            .expect("catalogue vertex");
        super::HeldDyadSpace::new(held, indices, self.dyads())
    }

    /// Formal neighbours in lexicographic pitch-class order.
    #[must_use]
    pub fn neighbours(&self, x: PcDyad) -> Vec<PcDyad> {
        self.graph()
            .neighbors(self.index(x))
            .expect("catalogue vertex")
            .iter()
            .map(|&i| self.dyads()[i])
            .collect()
    }

    /// Shared formal neighbours in lexicographic pitch-class order.
    /// An input compared with itself returns all its neighbours.
    #[must_use]
    pub fn common_neighbours(&self, x: PcDyad, y: PcDyad) -> Vec<PcDyad> {
        self.graph()
            .common_neighbors(self.index(x), self.index(y))
            .expect("catalogue vertices")
            .into_iter()
            .map(|i| self.dyads()[i])
            .collect()
    }

    /// All selected parent symbols, pure stacks first, then lexical neighbour order.
    #[must_use]
    pub fn parents(&self, dyad: PcDyad) -> Vec<OthSymbol> {
        let mut parents: Vec<_> = self
            .neighbours(dyad)
            .into_iter()
            .map(|other| self.symbol(dyad, other).expect("formal edge"))
            .collect();
        parents.sort_by_key(|s| !super::dyad::is_pure(*s));
        parents
    }

    /// The tetrad's pitch-class set for a formal edge, or `None` for any non-edge.
    #[must_use]
    pub fn chord(&self, x: PcDyad, y: PcDyad) -> Option<PcChord> {
        self.symbol(x, y).map(|symbol| symbol.stack().to_pc_chord())
    }

    pub(super) fn symbol(&self, x: PcDyad, y: PcDyad) -> Option<OthSymbol> {
        let (a, b) = (self.index(x), self.index(y));
        CATALOGUE.symbols.get(&(a.min(b), a.max(b))).copied()
    }
}
