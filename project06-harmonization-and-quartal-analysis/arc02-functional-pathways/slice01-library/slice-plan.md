# Functional library analysis

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

- `docs/dev/0006-functional-pathway-detection-implementation-plan.md` → [`historical-primary`](artifacts/originals/docs/dev/0006-functional-pathway-detection-implementation-plan.md); SHA-256 `e6dcccb03810977db026df2c6e2470223b2c365755b55d1aab917222689cdbd5`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/dev/0006-functional-pathway-detection-implementation-plan.md`.

## Commit 1: Library Additions

### 1.1 — New file: `crates/mt/src/quintal/functional.rs`

```rust
//! OTH functional regions and canonical pathways.
//!
//! The 14 T/I orbits map to seven functional regions named after natural
//! landforms. Two canonical pathways (Cadence and Departure) define
//! recognized harmonic motions through this terrain.

use super::Orbit;

/// The seven OTH functional regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum FunctionalRegion {
    /// Q777. Maximum stability.
    Summit,
    /// Q787, Q877. Stable but not the apex.
    Plateau,
    /// Q786, Q776, Q876, Q867. Transitional terrain.
    Slope,
    /// Q767, Q868, Q878. Maximum tension, minimum connectivity.
    Valley,
    /// Q686. Structural dominant, T6-symmetric pivot.
    Saddle,
    /// Q688, Q788. Edge of stability.
    Precipice,
    /// Q676. Most constrained orbit.
    Narrows,
}

impl std::fmt::Display for FunctionalRegion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            FunctionalRegion::Summit => "Summit",
            FunctionalRegion::Plateau => "Plateau",
            FunctionalRegion::Slope => "Slope",
            FunctionalRegion::Valley => "Valley",
            FunctionalRegion::Saddle => "Saddle",
            FunctionalRegion::Precipice => "Precipice",
            FunctionalRegion::Narrows => "Narrows",
        };
        f.write_str(name)
    }
}

impl Orbit {
    /// Return the functional region this orbit belongs to.
    pub fn functional_region(&self) -> FunctionalRegion {
        match self {
            Orbit::Q777 => FunctionalRegion::Summit,
            Orbit::Q787 | Orbit::Q877 => FunctionalRegion::Plateau,
            Orbit::Q786 | Orbit::Q776 | Orbit::Q876 | Orbit::Q867 => FunctionalRegion::Slope,
            Orbit::Q767 | Orbit::Q868 | Orbit::Q878 => FunctionalRegion::Valley,
            Orbit::Q686 => FunctionalRegion::Saddle,
            Orbit::Q688 | Orbit::Q788 => FunctionalRegion::Precipice,
            Orbit::Q676 => FunctionalRegion::Narrows,
        }
    }
}

/// A canonical OTH functional pathway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Pathway {
    /// Saddle → Slope → Summit.
    Cadence,
    /// Summit → Plateau → Slope → Saddle.
    Departure,
}

impl Pathway {
    /// The functional-region sequence this pathway represents.
    pub fn region_sequence(&self) -> &'static [FunctionalRegion] {
        match self {
            Pathway::Cadence => &[
                FunctionalRegion::Saddle,
                FunctionalRegion::Slope,
                FunctionalRegion::Summit,
            ],
            Pathway::Departure => &[
                FunctionalRegion::Summit,
                FunctionalRegion::Plateau,
                FunctionalRegion::Slope,
                FunctionalRegion::Saddle,
            ],
        }
    }

    /// All canonical pathways.
    pub fn all() -> &'static [Pathway] {
        &[Pathway::Cadence, Pathway::Departure]
    }
}

impl std::fmt::Display for Pathway {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Pathway::Cadence => f.write_str("Cadence"),
            Pathway::Departure => f.write_str("Departure"),
        }
    }
}
```

Unit tests at bottom of file:
- All 14 orbits map to the correct region (1+2+4+3+1+2+1 = 14 check).
- `Pathway::region_sequence` returns correct sequences.
- `Pathway::all()` returns both variants.

### 1.2 — Wire into `quintal/mod.rs`

Add `pub mod functional;` and re-export:
```rust
pub use functional::{FunctionalRegion, Pathway};
```

### 1.3 — New file: `crates/mt/src/harmonize/functional.rs`

Note on rustdoc: per the DC-04/DC-14 conventions established in Phase 2.4, every public type and function gets the full "summary + semantics + `# Examples`" treatment. Sketches below show the required rustdoc level. Each public item also gets per-field/per-variant doc paragraphs.

```rust
//! Functional pathway matching and trajectory classification for harmonizations.
//!
//! Given a [`Harmonization`] produced by [`crate::harmonize::harmonize_melody`],
//! these helpers detect canonical OTH pathways (Cadence, Departure) and
//! classify the progression's degree trajectory (Ascent / Descent / Traverse
//! / Mixed). Useful for re-ranking results by functional interest rather
//! than by least-movement only.

use crate::quintal::{classify_orbit, FunctionalRegion, Orbit, Pathway};
use super::Harmonization;

/// A canonical pathway found within a progression.
///
/// Returned by [`match_functional_pathways`]. Multiple matches per
/// progression are possible — the same pathway type can appear at
/// different positions, and different pathways can overlap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchedPathway {
    /// Which canonical pathway matched (e.g. [`Pathway::Cadence`]).
    pub pathway: Pathway,
    /// 0-indexed position in the progression's `chords` array where the
    /// match starts. Inclusive.
    pub start_position: usize,
    /// 0-indexed position where the match ends. Inclusive.
    pub end_position: usize,
}

/// Find all canonical OTH functional pathways that occur as contiguous
/// subsequences in a harmonization's functional-region sequence.
///
/// Each chord in the input is projected to its [`FunctionalRegion`] (via
/// [`Orbit::functional_region`]). The resulting region sequence is then
/// scanned for occurrences of every canonical pathway returned by
/// [`Pathway::all`]. Matches are reported as [`MatchedPathway`] entries
/// with inclusive `start_position` and `end_position` indices.
///
/// Matching is **contiguous-only** in this iteration. Overlapping
/// matches and multiple matches of the same pathway are returned
/// independently. Chords whose orbit cannot be classified are treated
/// as non-matching positions; this should never occur for output of
/// `harmonize_melody`, but is handled defensively rather than via
/// `expect` because `to_pc_chord` is fallible.
///
/// # Examples
///
/// ```
/// // Build a 3-chord harmonization that traces a Cadence
/// // (Saddle → Slope → Summit) and verify exactly one match is found.
/// // [doctest body here — construct via VoicedChord::new with chord
/// //  pitches that classify to Q686, then a Slope orbit, then Q777]
/// ```
pub fn match_functional_pathways(harmonization: &Harmonization) -> Vec<MatchedPathway> {
    let regions: Vec<Option<FunctionalRegion>> = harmonization
        .chords
        .iter()
        .map(|vc| {
            vc.to_pc_chord()
                .ok()
                .and_then(|pc| classify_orbit(&pc))
                .map(|orb| orb.functional_region())
        })
        .collect();

    let mut matches = Vec::new();
    for &pathway in Pathway::all() {
        let pattern = pathway.region_sequence();
        if pattern.len() > regions.len() {
            continue;
        }
        for i in 0..=regions.len() - pattern.len() {
            let window = &regions[i..i + pattern.len()];
            let matched = window
                .iter()
                .zip(pattern.iter())
                .all(|(actual, expected)| *actual == Some(*expected));
            if matched {
                matches.push(MatchedPathway {
                    pathway,
                    start_position: i,
                    end_position: i + pattern.len() - 1,
                });
            }
        }
    }
    matches
}

/// The shape of a progression's degree trajectory across positions.
///
/// Degree is the chord-graph connectivity of each chord (4, 5, 6, or 8 —
/// see the README's degree distribution `{4:90, 5:48, 6:60, 8:30}`).
/// Each variant corresponds to a named harmonic-motion category from
/// OTH:
///
/// - [`Trajectory::Ascent`] — degrees non-decreasing across positions
///   AND not all equal. The "strong" direction in OTH grammar.
/// - [`Trajectory::Descent`] — degrees non-increasing AND not all equal.
///   Departure from stability toward tension.
/// - [`Trajectory::Traverse`] — all degrees equal. Lateral motion at
///   constant tension level.
/// - [`Trajectory::Mixed`] — neither monotonic nor constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Trajectory {
    /// Degrees non-decreasing and not all equal.
    Ascent,
    /// Degrees non-increasing and not all equal.
    Descent,
    /// All degrees equal.
    Traverse,
    /// Neither monotonic nor constant.
    Mixed,
}

impl std::fmt::Display for Trajectory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trajectory::Ascent => f.write_str("Ascent"),
            Trajectory::Descent => f.write_str("Descent"),
            Trajectory::Traverse => f.write_str("Traverse"),
            Trajectory::Mixed => f.write_str("Mixed"),
        }
    }
}

/// Classify a harmonization's degree trajectory.
///
/// Computes the per-position degree sequence by classifying each chord's
/// orbit and looking up its [`Orbit::degree`], then categorizes the
/// resulting sequence per the [`Trajectory`] variants. Single-chord
/// harmonizations classify as [`Trajectory::Traverse`] (degenerately
/// constant).
///
/// Panics with a clear `expect` message if any chord in the input cannot
/// be classified — this is an invariant violation, not a runtime error,
/// because `harmonize_melody` only produces chords from the 228-chord
/// OTH base space.
///
/// # Examples
///
/// ```
/// // Build a 4-chord harmonization with degrees [4, 5, 6, 8] and verify
/// // it classifies as Ascent.
/// // [doctest body here]
/// ```
pub fn classify_trajectory(harmonization: &Harmonization) -> Trajectory {
    let degrees: Vec<usize> = harmonization
        .chords
        .iter()
        .map(|vc| {
            let pc = vc
                .to_pc_chord()
                .expect("invariant: harmonize_melody output is in BaseSpace (PcChord projection cannot fail)");
            let orb = classify_orbit(&pc)
                .expect("invariant: harmonize_melody output is in BaseSpace (orbit classification cannot fail)");
            orb.degree()
        })
        .collect();

    if degrees.len() <= 1 {
        return Trajectory::Traverse;
    }

    let all_equal = degrees.windows(2).all(|w| w[0] == w[1]);
    if all_equal {
        return Trajectory::Traverse;
    }

    let non_decreasing = degrees.windows(2).all(|w| w[0] <= w[1]);
    if non_decreasing {
        return Trajectory::Ascent;
    }

    let non_increasing = degrees.windows(2).all(|w| w[0] >= w[1]);
    if non_increasing {
        return Trajectory::Descent;
    }

    Trajectory::Mixed
}
```

Unit tests: pathway matching on hand-built harmonizations (one Cadence; one with both Departure and Cadence overlapping; one with no matches), trajectory classification on hand-built harmonizations whose degree sequences are [4, 5, 6, 8] (Ascent), [8, 6, 5, 4] (Descent), [6, 6, 6] (Traverse), [4, 4, 5] (Ascent — non-strict), [6, 4, 8] (Mixed), and a single-chord case (Traverse).

### 1.4 — Wire into `harmonize/mod.rs`

Add `pub mod functional;` and re-export:
```rust
pub use functional::{classify_trajectory, match_functional_pathways, MatchedPathway, Trajectory};
```

### 1.5 — Verification

```bash
cargo check
cargo test --all-features
cargo clippy --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.
