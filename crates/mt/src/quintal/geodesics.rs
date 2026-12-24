//! Geodesic (shortest-path) enumeration and counting on the base space graph.
//!
//! Provides functions to enumerate all shortest paths between two chords,
//! count them without materializing, find all metrically intermediate
//! ("passing") chords, and compute the full geodesic-distribution profile
//! from a single source.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

use super::base_space::BaseSpace;
use super::orbit::{classify_orbit, Orbit};
use super::PcChord;

/// All shortest paths from chord `a` to chord `b` in the base space.
///
/// Each path is a sequence of `PcChord`s starting at `a` and ending at `b`.
/// Returns an empty `Vec` if either chord is not in the space or if
/// no path exists (which cannot happen in the connected quintal base space).
///
/// Special case: if `a == b`, returns `vec![vec![a]]`.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{geodesics, BaseSpace, PcChord};
///
/// let space = BaseSpace::new();
/// let a = PcChord::new([0, 2, 7, 9]).unwrap();
/// let paths = geodesics(&space, &a, &a);
/// assert_eq!(paths, vec![vec![a]]);
/// ```
pub fn geodesics(space: &BaseSpace, a: &PcChord, b: &PcChord) -> Vec<Vec<PcChord>> {
    let (Some(ai), Some(bi)) = (space.chord_index(a), space.chord_index(b)) else {
        return Vec::new();
    };
    space
        .graph()
        .shortest_paths(ai, bi)
        .expect("canonical indices")
        .into_iter()
        .map(|path| path.into_iter().map(|i| space.chords()[i]).collect())
        .collect()
}

/// Count the number of shortest paths from chord `a` to chord `b` without
/// materializing them.
///
/// Returns 0 if either chord is not in the space. Returns 1 if `a == b`.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{count_geodesics, BaseSpace, PcChord};
///
/// let space = BaseSpace::new();
/// let a = PcChord::new([0, 2, 7, 9]).unwrap();
/// assert_eq!(count_geodesics(&space, &a, &a), 1);
/// ```
pub fn count_geodesics(space: &BaseSpace, a: &PcChord, b: &PcChord) -> usize {
    let (Some(ai), Some(bi)) = (space.chord_index(a), space.chord_index(b)) else {
        return 0;
    };
    let counts = space
        .graph()
        .distances_and_counts_from(ai)
        .expect("canonical counts fit u64");
    usize::try_from(counts.counts[bi]).expect("canonical counts are at most 1136")
}

/// All chords metrically between `a` and `b`: every chord `z` where
/// `d(a, z) + d(z, b) == d(a, b)`.
///
/// The endpoints `a` and `b` are excluded from the result. Returns an
/// empty `Vec` if either chord is missing, if `a == b`, or if no
/// intermediate chords exist (i.e., `a` and `b` are adjacent).
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{passing_chords, distance, BaseSpace, PcChord};
///
/// let space = BaseSpace::new();
/// let a = PcChord::new([0, 2, 7, 9]).unwrap();
/// let b = PcChord::new([0, 2, 6, 9]).unwrap();
/// // Adjacent chords have no passing chords.
/// assert!(passing_chords(&space, &a, &b).is_empty());
/// ```
pub fn passing_chords(space: &BaseSpace, a: &PcChord, b: &PcChord) -> Vec<PcChord> {
    let (Some(ai), Some(bi)) = (space.chord_index(a), space.chord_index(b)) else {
        return Vec::new();
    };
    space
        .graph()
        .passing_points(ai, bi)
        .expect("canonical indices")
        .into_iter()
        .map(|i| space.chords()[i])
        .collect()
}

// ───────────────────────────── Distribution API ─────────────────────────────

/// The distances and checked geodesic counts from a single source.
///
/// **Both maps include the source** with `distance = 0` and
/// `geodesic_count = 1`, matching the σ(source | source) = 1 base case used
/// throughout the spec. For a connected source on `B`, both maps have
/// `len() == 228` (one entry per chord in the space).
///
/// If you want a profile that *excludes* the source — one row per *other*
/// chord — use [`geodesic_distribution`] instead.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DistAndGeodesicCounts {
    /// Shortest-path distance from the source to each reachable chord.
    /// **Includes the source** at distance 0.
    pub distances: HashMap<PcChord, u8>,
    /// σ(target | source) — the count of distinct shortest paths from the
    /// source to each reachable chord. **Includes the source** with
    /// `geodesic_count = 1` (the σ(source | source) = 1 base case).
    pub geodesic_counts: HashMap<PcChord, u64>,
}

/// One row of the per-target geodesic profile.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GeodesicProfileEntry {
    /// The target chord this row is about.
    pub chord: PcChord,
    /// The orbit `chord` belongs to (always classifiable for chords in `B`).
    pub orbit: Orbit,
    /// Shortest-path distance from the source.
    pub distance: u8,
    /// σ(target | source) — the count of distinct shortest paths.
    pub geodesic_count: u64,
}

/// One row of the aggregate distribution table (one per distance bucket).
///
/// `max_chords` pairs each tying chord with its orbit so the two-vec
/// "must stay the same length" smell is replaced by a single vector of
/// `(chord, orbit)` tuples.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GeodesicBucket {
    /// The distance this bucket represents.
    pub distance: u8,
    /// How many chords lie at exactly this distance.
    pub chords_at_d: usize,
    /// Mean geodesic count across the bucket's chords.
    pub avg_geodesics: f64,
    /// Largest geodesic count in the bucket.
    pub max_geodesics: u64,
    /// Every chord that ties for `max_geodesics`, paired with its orbit.
    /// Sorted by `pcs` ascending for determinism.
    pub max_chords: Vec<(PcChord, Orbit)>,
}

/// Full result: aggregate buckets + per-chord detail + sanity totals.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GeodesicDistribution {
    /// The source chord this profile was generated from.
    pub source: PcChord,
    /// The orbit the source belongs to.
    pub source_orbit: Orbit,
    /// The eccentricity of the source — the largest distance to any
    /// reachable chord.
    pub eccentricity: u8,
    /// Total reachable chords **excluding the source itself**. On the
    /// connected quintal base space this is always |B| − 1 = 227.
    pub reachable_chords: usize,
    /// Buckets ordered by `distance` ascending. The graph is connected and
    /// every distance `1..=eccentricity` is populated for the sources we
    /// care about, but the API does not guarantee dense indexing — read
    /// `bucket.distance` rather than indexing by `d - 1`.
    pub buckets: Vec<GeodesicBucket>,
    /// Per-target detail, sorted by
    /// (distance ascending, geodesic_count descending, pcs ascending).
    ///
    /// **Excludes the source** — one row per *other* chord. For any in-space
    /// source, `per_chord.len() == reachable_chords` (= 227 on the connected
    /// base space) and `per_chord.iter().all(|e| e.distance >= 1)`.
    /// If you need σ(source | source) = 1, use
    /// [`distances_and_geodesic_counts`] instead.
    pub per_chord: Vec<GeodesicProfileEntry>,
}

/// Expose both distance and σ counts for every reachable
/// chord. Returns `None` if `source` is not a member of `space`.
///
/// **The source itself is included** in both maps with distance 0 and
/// σ = 1. For a connected source on `B`, both maps have `len() == 228`.
/// If you want one row per *other* chord (the source excluded), use
/// [`geodesic_distribution`] instead.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{distances_and_geodesic_counts, BaseSpace, PcChord};
///
/// let space = BaseSpace::new();
/// let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
/// let result = distances_and_geodesic_counts(&space, &cgda).unwrap();
/// assert_eq!(result.distances.len(), 228);
/// assert_eq!(result.distances[&cgda], 0);
/// assert_eq!(result.geodesic_counts[&cgda], 1);
/// ```
#[must_use]
pub fn distances_and_geodesic_counts(
    space: &BaseSpace,
    source: &PcChord,
) -> Option<DistAndGeodesicCounts> {
    let si = space.chord_index(source)?;
    let result = space
        .graph()
        .distances_and_counts_from(si)
        .expect("canonical counts fit u64");
    let mut distances = HashMap::with_capacity(space.len());
    let mut geodesic_counts = HashMap::with_capacity(space.len());
    for (i, chord) in space.chords().iter().enumerate() {
        if let Some(d) = result.distances[i] {
            distances.insert(*chord, super::distance::narrow_distance(d));
            geodesic_counts.insert(*chord, result.counts[i]);
        }
    }
    Some(DistAndGeodesicCounts {
        distances,
        geodesic_counts,
    })
}

/// Compute the full §6 geodesic-distribution profile from `source` over the
/// base space.
///
/// Aggregates the distance and count result of [`distances_and_geodesic_counts`]
/// into per-distance buckets (count, average σ, max σ, and the chord
/// identities tying for max σ) plus a per-target detail vector. Returns
/// `None` if `source` is not a member of `space`.
///
/// **The source itself is not included** as a row in `per_chord` and is
/// excluded from every bucket. With |B| = 228 and the source in the base
/// space, `per_chord.len() == reachable_chords == 227` — one row per
/// *other* chord. If you need σ(source | source) = 1, use
/// [`distances_and_geodesic_counts`] instead.
///
/// The provider computes distances and counts without enumerating paths.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quintal::{geodesic_distribution, BaseSpace, PcChord};
///
/// let space = BaseSpace::new();
/// let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
/// let dist = geodesic_distribution(&space, &cgda).unwrap();
/// assert_eq!(dist.reachable_chords, 227);
/// assert_eq!(dist.per_chord.len(), 227);  // source excluded
/// ```
#[must_use]
pub fn geodesic_distribution(space: &BaseSpace, source: &PcChord) -> Option<GeodesicDistribution> {
    let DistAndGeodesicCounts {
        distances,
        geodesic_counts,
    } = distances_and_geodesic_counts(space, source)?;

    // Bucket targets by distance, excluding the source (distance 0).
    let mut by_distance: BTreeMap<u8, Vec<PcChord>> = BTreeMap::new();
    for (chord, &d) in &distances {
        if d == 0 {
            continue;
        }
        by_distance.entry(d).or_default().push(*chord);
    }

    let buckets: Vec<GeodesicBucket> = by_distance
        .iter()
        .map(|(&distance, members)| {
            let chords_at_d = members.len();
            let sum_geodesics: u64 = members.iter().map(|c| geodesic_counts[c]).sum();
            let avg_geodesics = sum_geodesics as f64 / chords_at_d as f64;
            let max_geodesics = members
                .iter()
                .map(|c| geodesic_counts[c])
                .max()
                .expect("bucket is non-empty by construction");

            let mut max_chords: Vec<(PcChord, Orbit)> = members
                .iter()
                .filter(|c| geodesic_counts[*c] == max_geodesics)
                .map(|c| {
                    let orbit =
                        classify_orbit(c).expect("BaseSpace chords are always classifiable");
                    (*c, orbit)
                })
                .collect();
            max_chords.sort_by_key(|(c, _)| c.pcs());

            GeodesicBucket {
                distance,
                chords_at_d,
                avg_geodesics,
                max_geodesics,
                max_chords,
            }
        })
        .collect();

    let eccentricity = buckets.last().map(|b| b.distance).unwrap_or(0);
    let reachable_chords: usize = buckets.iter().map(|b| b.chords_at_d).sum();

    let mut per_chord: Vec<GeodesicProfileEntry> = distances
        .iter()
        .filter(|(_, &distance)| distance != 0)
        .map(|(chord, &distance)| GeodesicProfileEntry {
            chord: *chord,
            orbit: classify_orbit(chord).expect("BaseSpace chords are always classifiable"),
            distance,
            geodesic_count: geodesic_counts[chord],
        })
        .collect();
    per_chord.sort_by_key(|e| (e.distance, Reverse(e.geodesic_count), e.chord.pcs()));

    Some(GeodesicDistribution {
        source: *source,
        source_orbit: classify_orbit(source).expect("BaseSpace chords are always classifiable"),
        eccentricity,
        reachable_chords,
        buckets,
        per_chord,
    })
}
