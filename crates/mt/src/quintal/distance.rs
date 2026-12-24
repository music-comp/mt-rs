//! Shortest-path distance and eccentricity computations on the base space graph.
//!
//! All functions operate on the [`BaseSpace`] graph. The canonical base space
//! has 228 vertices and 600 undirected edges.

use std::collections::HashMap;

use super::base_space::BaseSpace;
use super::PcChord;

// Exhaustive canonical base-space checks establish diameter 8.
pub(super) fn narrow_distance(distance: usize) -> u8 {
    u8::try_from(distance).expect("canonical base-space distances are at most 8")
}

/// Shortest-path distance between two chords in the base space.
///
/// Returns `None` if either chord is not present in the space or if
/// the two chords are not connected (which cannot happen in the quintal
/// base space since it is connected).
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{distance, BaseSpace, PcChord};
///
/// let space = BaseSpace::new();
/// let a = PcChord::new([0, 2, 7, 9]).unwrap();
/// assert_eq!(distance(&space, &a, &a), Some(0));
/// ```
pub fn distance(space: &BaseSpace, a: &PcChord, b: &PcChord) -> Option<u8> {
    let ai = space.chord_index(a)?;
    let bi = space.chord_index(b)?;
    space
        .graph()
        .distance(ai, bi)
        .expect("canonical indices")
        .map(narrow_distance)
}

/// Shortest-path distances from one chord to all others in the base space.
///
/// Returns a map from each reachable chord to its distance from `a`.
/// Returns an empty map if `a` is not in the space.
pub fn all_distances_from(space: &BaseSpace, a: &PcChord) -> HashMap<PcChord, u8> {
    let mut result = HashMap::new();
    if let Some(ai) = space.chord_index(a) {
        let dists = space.graph().distances_from(ai).expect("canonical index");
        for (i, d) in dists.iter().enumerate() {
            if let Some(dist) = d {
                result.insert(space.chords()[i], narrow_distance(*dist));
            }
        }
    }
    result
}

/// Eccentricity of a chord: the maximum shortest-path distance from that
/// chord to any other chord in the base space.
///
/// Returns `None` if the chord is not in the space.
pub fn eccentricity(space: &BaseSpace, a: &PcChord) -> Option<u8> {
    let ai = space.chord_index(a)?;
    Some(narrow_distance(
        space.graph().eccentricity(ai).expect("canonical index"),
    ))
}

/// Diameter of the base space: the maximum eccentricity across all chords,
/// equivalently the longest shortest path between any pair of chords.
pub fn diameter(space: &BaseSpace) -> u8 {
    narrow_distance(space.graph().diameter())
}

/// Center of the base space: all chords whose eccentricity equals the
/// minimum eccentricity (the radius).
///
/// In graph theory the center is the set of vertices that minimize the
/// maximum distance to any other vertex.
pub fn center(space: &BaseSpace) -> Vec<PcChord> {
    space
        .graph()
        .center()
        .into_iter()
        .map(|i| space.chords()[i])
        .collect()
}
