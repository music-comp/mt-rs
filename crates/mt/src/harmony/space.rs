use crate::chord::PitchContent;
pub use music_comp_discrete_maths::graph::{Graph, GraphError};

/// Does one distinct pitch class leave and one enter? Ignores register,
/// doubling, spelling and construction. Equal content gives no exchange.
pub fn one_class_apart<T: PitchContent>(a: &T, b: &T) -> bool {
    a.pitch_class_set()
        .single_exchange(&b.pitch_class_set())
        .is_some()
}

/// As [one_class_apart], requiring the exchanged classes to be a semitone
/// apart in either direction, including B and C.
pub fn semitone_apart<T: PitchContent>(a: &T, b: &T) -> bool {
    is_semitone_exchange(a.pitch_class_set().single_exchange(&b.pitch_class_set()))
}

// OTH catalogues already carry sorted classes. Keep their pair tests allocation-free.
pub(crate) fn is_semitone_exchange(change: Option<(u8, u8)>) -> bool {
    change.is_some_and(|(from, to)| {
        matches!(
            music_comp_discrete_maths::cyclic::forward_distance(12, from.into(), to.into()),
            Ok(1 | 11)
        )
    })
}

/// An ordered, finite musical vocabulary. Each occurrence has its own
/// zero-based index, stable for the lifetime of this catalogue.
///
/// For example, [crate::oth::VoicingSpace] groups states by chord and
/// family. Its projections and directed actions supply no unique undirected
/// neighbourhood. Use [Self::connect_by] to study a relation of your choice.
pub trait HarmonicCatalogue {
    /// The original musical values, with any available construction intact.
    type Member: PitchContent;

    /// All occurrences in catalogue order, including repetitions.
    fn members(&self) -> &[Self::Member];

    /// All indices with the requested pitch-class content, in catalogue order.
    /// Spelling, register, doubling, generation and interpretation are ignored.
    fn indices_of_content(&self, target: &dyn PitchContent) -> Vec<usize> {
        let content = target.pitch_class_set();
        self.members()
            .iter()
            .enumerate()
            .filter_map(|(i, member)| (member.pitch_class_set() == content).then_some(i))
            .collect()
    }

    /// Study a new symmetric relation on the same indices, borrowing the
    /// original members. See [ChordSpace::from_relation] for evaluation order.
    fn connect_by(
        &self,
        mut related: impl FnMut(&Self::Member, &Self::Member) -> bool,
    ) -> ChordSpace<&Self::Member>
    where
        Self: Sized,
    {
        ChordSpace::from_relation(self.members(), |&a, &b| related(a, b))
    }
}

/// A catalogue with one specified undirected relation. Implementors must
/// give graph vertex `i` the meaning of `members()[i]` for every member.
/// An edge has the meaning supplied by this space. It carries no implied
/// direction, duration or harmonic function.
///
/// ```
/// use music_comp_mt::{harmony::HarmonicSpace, oth::DyadSpace, quintal::BaseSpace};
/// fn size(space: &impl HarmonicSpace) -> usize { space.members().len() }
/// assert_eq!(size(&DyadSpace::new()), 30);
/// assert_eq!(size(&BaseSpace::new()), 228);
/// ```
pub trait HarmonicSpace: HarmonicCatalogue {
    /// Borrow the indexed graph for distances, shortest paths, induced
    /// subgraphs and other operations provided by discrete-maths.
    fn graph(&self) -> &Graph;

    /// Neighbours in ascending catalogue order. An isolate has an empty
    /// list. An index outside the catalogue returns `None`.
    fn neighbours_at(&self, index: usize) -> Option<Vec<&Self::Member>> {
        let members = self.members();
        self.graph()
            .neighbors(index)?
            .iter()
            .map(|&i| members.get(i))
            .collect()
    }
}

/// A finite harmonic space built from any values with [PitchContent].
/// Keep one type such as [crate::chord::Recipe] to inspect the original
/// instructions, or mix types by borrowing them as `&dyn PitchContent`.
///
/// ```
/// use music_comp_mt::{
///     chord::{Chord, PitchContent}, harmony::{ChordSpace, HarmonicSpace},
///     quintal::VoicedChord,
/// };
/// let triad = Chord::default();
/// let played = VoicedChord::new([48, 52, 55, 60])?;
/// let readings: [&dyn PitchContent; 2] = [&triad, &played];
/// let space = ChordSpace::from_relation(readings, |a, b| a.same_content(*b));
/// assert_eq!(space.graph().neighbors(0), Some(&[1][..]));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct ChordSpace<T> {
    members: Vec<T>,
    graph: Graph,
}

impl<T: PitchContent> ChordSpace<T> {
    /// Preserve input order and test each pair of indices `i < j` once in
    /// lexicographic order. Supply a symmetric musical test. A true result
    /// joins both directions. The predicate is discarded after construction.
    /// For a large sparse catalogue consider [Self::from_edges].
    pub fn from_relation(
        members: impl IntoIterator<Item = T>,
        mut related: impl FnMut(&T, &T) -> bool,
    ) -> Self {
        let members: Vec<_> = members.into_iter().collect();
        let graph = Graph::from_predicate(members.len(), |i, j| related(&members[i], &members[j]));
        Self { members, graph }
    }

    /// Connect supplied zero-based pairs in input member order. Duplicate
    /// and reversed edges are coalesced. Unconnected members are retained.
    ///
    /// # Errors
    /// Returns the first invalid endpoint or self-loop in input order.
    pub fn from_edges(
        members: impl IntoIterator<Item = T>,
        edges: &[(usize, usize)],
    ) -> Result<Self, GraphError> {
        let members: Vec<_> = members.into_iter().collect();
        let graph = Graph::new(members.len(), edges)?;
        Ok(Self { members, graph })
    }
}

impl<T: PitchContent> HarmonicCatalogue for ChordSpace<T> {
    type Member = T;
    fn members(&self) -> &[T] {
        &self.members
    }
}

impl<T: PitchContent> HarmonicSpace for ChordSpace<T> {
    fn graph(&self) -> &Graph {
        &self.graph
    }
}
