extern crate music_comp_mt as theory;

use std::collections::BTreeSet;

use theory::quartal::{
    base_space, quartal_orbits_by_betweenness, quartal_saddle_chords, QuartalIntervalStructure,
    QuartalOrbit,
};
use theory::quintal::{saddle_chords as quintal_saddle_chords, PcChord};

#[test]
fn test_quartal_saddle_chords_count_and_is() {
    let space = base_space();
    let saddle = quartal_saddle_chords(&space);
    assert_eq!(saddle.len(), 6);
    // Saddle orbit Q646 is palindromic: every pair has the same IS (6, 4, 6).
    for (chord, is) in &saddle {
        assert_eq!(
            *is,
            QuartalIntervalStructure(6, 4, 6),
            "chord {:?} did not produce QuartalIntervalStructure(6, 4, 6)",
            chord
        );
    }
}

#[test]
fn test_quartal_saddle_chords_match_quintal() {
    // The PcChord set returned by quartal_saddle_chords (drop the IS) must
    // equal the Vec<PcChord> returned by quintal::saddle_chords.
    let space = base_space();
    let quartal_saddle = quartal_saddle_chords(&space);
    let quartal_pcs: BTreeSet<[u8; 4]> = quartal_saddle
        .iter()
        .map(|(chord, _)| chord.pcs())
        .collect();
    let quintal_saddle = quintal_saddle_chords(&space);
    let quintal_pcs: BTreeSet<[u8; 4]> = quintal_saddle.iter().map(PcChord::pcs).collect();
    assert_eq!(quartal_saddle.len(), 6);
    assert_eq!(quintal_saddle.len(), 6);
    assert_eq!(quartal_pcs.len(), 6);
    assert_eq!(quintal_pcs.len(), 6);
    assert_eq!(quartal_pcs, quintal_pcs);
}

#[test]
fn test_quartal_orbits_by_betweenness_count() {
    let space = base_space();
    let ranked = quartal_orbits_by_betweenness(&space);
    assert_eq!(ranked.len(), 14);
}

#[test]
fn test_quartal_orbits_by_betweenness_top_is_saddle() {
    let space = base_space();
    let ranked = quartal_orbits_by_betweenness(&space);
    assert_eq!(ranked[0].0, QuartalOrbit::Q646);
    assert!(
        ranked[0].1 > ranked[1].1,
        "Saddle (Q646) betweenness should strictly exceed the next orbit's"
    );
}

#[test]
fn test_quartal_orbit_ranks_and_maxima_match_independent_oracle() {
    let space = base_space();
    let ranked = quartal_orbits_by_betweenness(&space);
    let expected = [
        (QuartalOrbit::Q646, 0.045638334234672145),
        (QuartalOrbit::Q545, 0.038_897_850_599_097_56),
        (QuartalOrbit::Q555, 0.0366986492157284),
        (QuartalOrbit::Q645, 0.032_563_624_841_639_03),
        (QuartalOrbit::Q446, 0.022618115879325343),
        (QuartalOrbit::Q554, 0.016157074294484083),
        (QuartalOrbit::Q655, 0.013829027317922448),
        (QuartalOrbit::Q654, 0.009_493_034_231_625_94),
        (QuartalOrbit::Q445, 0.008_205_636_582_834_776),
        (QuartalOrbit::Q656, 0.008111126352590611),
        (QuartalOrbit::Q564, 0.005_040_902_215_936_321),
        (QuartalOrbit::Q454, 0.004_792_174_973_320_422),
        (QuartalOrbit::Q464, 0.003_788_726_429_217_65),
        (QuartalOrbit::Q565, 0.0033609934131226264),
    ];
    assert_eq!(ranked.len(), expected.len());
    for ((actual_orbit, actual_score), (expected_orbit, expected_score)) in
        ranked.iter().zip(expected)
    {
        assert_eq!(*actual_orbit, expected_orbit);
        assert!(
            (*actual_score - expected_score).abs() < 1e-12,
            "{actual_orbit:?}: actual {actual_score}, expected {expected_score}"
        );
    }
}

#[test]
fn test_quartal_orbits_by_betweenness_descending() {
    let space = base_space();
    let ranked = quartal_orbits_by_betweenness(&space);
    for window in ranked.windows(2) {
        assert!(
            window[0].1 >= window[1].1,
            "betweenness must be non-strictly descending: {:?} < {:?}",
            window[0],
            window[1]
        );
    }
}

#[test]
fn test_quartal_orbits_by_betweenness_no_duplicates() {
    let space = base_space();
    let ranked = quartal_orbits_by_betweenness(&space);
    let mut seen = std::collections::BTreeSet::new();
    for (orbit, _) in &ranked {
        assert!(
            seen.insert(*orbit),
            "duplicate QuartalOrbit in ranking: {:?}",
            orbit
        );
    }
    // Every variant must appear.
    for variant in QuartalOrbit::all() {
        assert!(
            seen.contains(variant),
            "QuartalOrbit::{:?} missing from ranking",
            variant
        );
    }
}
