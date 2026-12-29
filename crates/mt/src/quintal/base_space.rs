use music_comp_discrete_maths::graph::Graph;
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;

use super::PcChord;

/// Of the 495 sets of four distinct pitch classes, return the 228 that
/// admit a quintal stack with each upward modular step in `6..=8`.
///
/// Chords are returned in lexicographic order of their pitch-class arrays.
pub fn enumerate_all() -> Vec<PcChord> {
    music_comp_discrete_maths::finite::combinations::<4>(12)
        .map(|points| {
            PcChord::new(points.map(|point| point as u8)).expect("in-range distinct classes")
        })
        .filter(PcChord::is_legal)
        .collect()
}

/// Two `PcChord`s are adjacent if they share exactly 3 pitch classes
/// and the two differing pitch classes differ by exactly 1 mod 12.
///
/// Both chords must be legal for adjacency to hold.
pub fn is_adjacent(a: &PcChord, b: &PcChord) -> bool {
    if !a.is_legal() || !b.is_legal() {
        return false;
    }

    let Some((removed, added)) =
        music_comp_discrete_maths::finite::single_exchange(&a.pcs(), &b.pcs())
    else {
        return false;
    };
    let distance = music_comp_discrete_maths::cyclic::forward_distance(
        12,
        u32::from(removed),
        u32::from(added),
    )
    .expect("PcChord coordinates are canonical");
    distance == 1 || distance == 11
}

/// The base space B: the graph of all 228 legal quintal chords
/// with adjacency defined by single-semitone voice moves.
///
/// Each chord is connected to its neighbors by edges representing
/// the minimal voice-leading motion of a single pitch class moving
/// by one semitone. Serde input is accepted only when its indexed vertices and
/// adjacency rows exactly match this canonical graph.
#[derive(Clone)]
pub struct BaseSpace {
    chords: Vec<PcChord>,
    graph: Graph,
}

impl BaseSpace {
    // Project canonical CSR rows in the historical wire/debug shape.
    fn adjacency(&self) -> Vec<&[usize]> {
        (0..self.len())
            .map(|i| self.graph.neighbors(i).expect("canonical vertex"))
            .collect()
    }

    pub(crate) fn graph(&self) -> &Graph {
        &self.graph
    }
}

impl std::fmt::Debug for BaseSpace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseSpace")
            .field("chords", &self.chords)
            .field("adjacency", &self.adjacency())
            .finish()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for BaseSpace {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut wire = serializer.serialize_struct("BaseSpace", 2)?;
        wire.serialize_field("chords", &self.chords)?;
        wire.serialize_field("adjacency", &self.adjacency())?;
        wire.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for BaseSpace {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            chords: Vec<PcChord>,
            adjacency: Vec<Vec<usize>>,
        }

        let wire = Wire::deserialize(deserializer)?;
        let canonical = Self::new();
        if wire.chords != canonical.chords
            || wire
                .adjacency
                .iter()
                .map(Vec::as_slice)
                .ne(canonical.adjacency())
        {
            return Err(serde::de::Error::custom(
                "BaseSpace vertices and adjacency must match the canonical indexed graph",
            ));
        }
        Ok(canonical)
    }
}

impl BaseSpace {
    /// Build the complete base space by enumerating all legal chords
    /// and computing the full adjacency graph.
    pub fn new() -> Self {
        let chords = enumerate_all();
        let graph = Graph::from_predicate(chords.len(), |i, j| is_adjacent(&chords[i], &chords[j]));
        BaseSpace { chords, graph }
    }

    /// Returns the number of chords in the base space.
    pub fn len(&self) -> usize {
        self.chords.len()
    }

    /// Returns `true` if the base space contains no chords.
    pub fn is_empty(&self) -> bool {
        self.chords.is_empty()
    }

    /// Returns a slice of all chords in the base space.
    pub fn chords(&self) -> &[PcChord] {
        &self.chords
    }

    /// Returns the index of the given chord in the base space, or `None`
    /// if the chord is not present.
    ///
    /// Uses binary search since chords are stored in sorted order.
    pub fn chord_index(&self, chord: &PcChord) -> Option<usize> {
        self.chords.binary_search(chord).ok()
    }

    /// Returns the indices of all neighbors of the given chord, or `None`
    /// if the chord is not in the base space.
    pub fn neighbors(&self, chord: &PcChord) -> Option<&[usize]> {
        self.chord_index(chord)
            .and_then(|i| self.graph.neighbors(i))
    }

    /// Returns the degree (number of neighbors) of the given chord, or
    /// `None` if the chord is not in the base space.
    pub fn degree(&self, chord: &PcChord) -> Option<usize> {
        self.chord_index(chord).and_then(|i| self.graph.degree(i))
    }

    /// Returns a map from degree to the count of chords having that degree.
    pub fn degree_distribution(&self) -> BTreeMap<usize, usize> {
        self.graph.degree_distribution()
    }

    /// Returns true when every chord is reachable from every other chord.
    pub fn is_connected(&self) -> bool {
        self.graph.is_connected()
    }

    /// Iterate both orientations of every edge in ascending index order.
    pub fn arcs(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.graph.arcs()
    }

    /// Iterate two-step walks from an indexed chord, including returns.
    pub fn two_step_walks(&self, source: usize) -> Option<impl Iterator<Item = [usize; 3]> + '_> {
        self.graph.two_step_walks(source)
    }
}

impl Default for BaseSpace {
    fn default() -> Self {
        Self::new()
    }
}
