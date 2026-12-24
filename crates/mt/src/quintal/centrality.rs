//! Betweenness centrality for the quintal base space graph.
//!
//! Uses the provider's Brandes algorithm for normalized undirected betweenness
//! centrality on the 228-vertex base space, identifying the "saddle" chords
//! that lie on the greatest fraction of shortest paths.

use std::collections::HashMap;

use super::base_space::BaseSpace;
use super::PcChord;

/// Compute the normalized betweenness centrality for every chord in the
/// base space using Brandes' algorithm.
///
/// Betweenness centrality measures how often a chord lies on shortest paths
/// between other chords. For each unordered endpoint pair `{s, t}` with
/// `s != t` and `v` distinct from both endpoints, the raw score `B(v)` adds
/// the fraction of shortest `s`-to-`t` paths that pass through `v`. The
/// returned normalized score is `b(v) = B(v) / C(n-1, 2)`, so values fall in
/// `[0, 1]` for an undirected graph.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{betweenness_centrality, BaseSpace};
///
/// let space = BaseSpace::new();
/// let bc = betweenness_centrality(&space);
/// assert_eq!(bc.len(), 228);
/// ```
pub fn betweenness_centrality(space: &BaseSpace) -> HashMap<PcChord, f64> {
    let scores = space
        .graph()
        .betweenness_centrality()
        .expect("canonical counts fit u64");
    space.chords().iter().copied().zip(scores).collect()
}

/// Return the top 6 chords by betweenness centrality (the "saddle" chords).
///
/// In the quintal base space these are the chords that act as critical
/// junctions, lying on the greatest proportion of shortest paths. They
/// are expected to belong to the Q686 ("augmented analogue") orbit with
/// a normalized centrality of approximately 0.045638.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{saddle_chords, BaseSpace};
///
/// let space = BaseSpace::new();
/// let saddle = saddle_chords(&space);
/// assert_eq!(saddle.len(), 6);
/// ```
pub fn saddle_chords(space: &BaseSpace) -> Vec<PcChord> {
    let bc = betweenness_centrality(space);
    let mut sorted: Vec<(PcChord, f64)> = bc.into_iter().collect();
    sorted.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sorted.into_iter().take(6).map(|(chord, _)| chord).collect()
}

/// Deprecated alias for [`saddle_chords`].
///
/// The project terminology has migrated from "Crossroads" to "Saddle"; this
/// thin wrapper preserves backward compatibility for downstream callers.
/// New code should call [`saddle_chords`] directly.
#[deprecated(since = "0.5.2", note = "renamed to `saddle_chords`")]
pub fn crossroads_chords(space: &BaseSpace) -> Vec<PcChord> {
    saddle_chords(space)
}

#[cfg(test)]
mod tests {
    use super::{betweenness_centrality, BaseSpace};

    #[test]
    fn centrality_global_unordered_identity() {
        let space = BaseSpace::new();
        let centrality = betweenness_centrality(&space);
        let total: f64 = centrality.values().sum();

        assert!(
            (total - 94_686.0 / 25_651.0).abs() < 1e-10,
            "global normalized centrality {total} != unordered identity {}",
            94_686.0 / 25_651.0
        );
    }

    #[test]
    fn centrality_maximum_matches_independent_oracle() {
        let space = BaseSpace::new();
        let centrality = betweenness_centrality(&space);
        let maximum = centrality.values().copied().fold(0.0, f64::max);

        assert!(
            (maximum - 0.045638334234672145).abs() < 1e-12,
            "maximum normalized centrality {maximum} != 0.045638334234672145"
        );
    }
}
