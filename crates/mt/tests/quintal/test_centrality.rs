extern crate music_comp_mt as theory;

use std::collections::{BTreeMap, BTreeSet};

use theory::quintal::{
    all_distances_from, betweenness_centrality, classify_orbit, saddle_chords, BaseSpace, Orbit,
    PcChord,
};

#[test]
fn test_saddle_count() {
    let space = BaseSpace::new();
    assert_eq!(saddle_chords(&space).len(), 6);
}

#[test]
fn test_saddle_are_q686() {
    let space = BaseSpace::new();
    let saddle = saddle_chords(&space);
    for chord in &saddle {
        assert_eq!(
            classify_orbit(chord),
            Some(Orbit::Q686),
            "Saddle chord {:?} is not Q686",
            chord
        );
    }
}

#[test]
fn test_saddle_centrality_normalized_value() {
    let space = BaseSpace::new();
    let bc = betweenness_centrality(&space);
    let saddle = saddle_chords(&space);
    for chord in &saddle {
        let c = bc[chord];
        assert!(
            (c - 0.045638334234672145).abs() < 1e-12,
            "Saddle chord {:?} centrality {} not near 0.045638334234672145",
            chord,
            c
        );
    }
}

#[test]
fn centrality_all_scores_match_independent_oracle() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("centrality_expected.json")).unwrap();
    let provenance = &fixture["provenance"];
    assert_eq!(provenance["vertices"].as_u64(), Some(228));
    assert_eq!(provenance["undirected_edges"].as_u64(), Some(600));
    assert_eq!(
        provenance["unordered_endpoint_denominator"].as_u64(),
        Some(25_651)
    );
    assert_eq!(provenance["projection_date"].as_str(), Some("2026-12-09"));
    assert_eq!(
        provenance["exact_oracle_sha256"].as_str(),
        Some("d504d7ad485941d0f18f34e472343926d1e458b5371378fe6890858cf3eb566c")
    );
    assert_eq!(
        provenance["construction"].as_str(),
        Some("Independent C(12,4) legal-set/permutation and shared-three-PC/single-semitone graph enumeration; no production Rust outputs or Brandes recurrence.")
    );
    assert_eq!(
        provenance["method"].as_str(),
        Some("Unordered s<t, endpoints exclude v; distance additivity identifies through-v shortest paths; exact rational sigma(s,v)*sigma(v,t)/sigma(s,t), normalized by C(n-1,2). No Brandes recurrence.")
    );

    let rows = fixture["scores"].as_array().expect("scores array");
    assert_eq!(rows.len(), 228);
    let mut expected = BTreeMap::new();
    let mut previous_pcs = None;
    for row in rows {
        let pcs: [u8; 4] = serde_json::from_value(row["pcs"].clone())
            .expect("each fixture key contains exactly four pitch classes");
        assert!(
            pcs.iter().all(|pc| *pc < 12) && pcs.windows(2).all(|pair| pair[0] < pair[1]),
            "fixture PCS key is not a canonical set: {pcs:?}"
        );
        if let Some(previous) = previous_pcs {
            assert!(
                previous < pcs,
                "fixture rows are not sorted: {previous:?} then {pcs:?}"
            );
        }
        previous_pcs = Some(pcs);
        let value = row["normalized_float"]
            .as_f64()
            .expect("normalized_float must be a JSON number");
        assert!(value.is_finite() && (0.0..=1.0).contains(&value));
        assert!(
            expected.insert(pcs, value).is_none(),
            "duplicate fixture key {pcs:?}"
        );
    }

    let space = BaseSpace::new();
    let actual: BTreeMap<[u8; 4], f64> = betweenness_centrality(&space)
        .into_iter()
        .map(|(chord, value)| (chord.pcs(), value))
        .collect();
    assert_eq!(actual.len(), 228);
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>()
    );
    for (pcs, expected_value) in expected {
        let actual_value = actual[&pcs];
        assert!(
            actual_value.is_finite() && (actual_value - expected_value).abs() < 1e-12,
            "centrality for {pcs:?}: actual {actual_value}, expected {expected_value}"
        );
    }
}

#[test]
fn test_saddle_membership_matches_independent_sets() {
    let space = BaseSpace::new();
    let saddle = saddle_chords(&space);
    let actual: BTreeSet<[u8; 4]> = saddle.iter().map(PcChord::pcs).collect();
    let expected: BTreeSet<[u8; 4]> = [
        [0, 2, 6, 8],
        [0, 4, 6, 10],
        [1, 3, 7, 9],
        [1, 5, 7, 11],
        [2, 4, 8, 10],
        [3, 5, 9, 11],
    ]
    .into_iter()
    .collect();
    assert_eq!(saddle.len(), 6);
    assert_eq!(actual, expected);
}

#[test]
fn centrality_unordered_distance_identity() {
    let space = BaseSpace::new();
    let chords = space.chords();
    let centrality = betweenness_centrality(&space);
    let mut interior_positions = 0_u64;

    for (source_index, source) in chords.iter().enumerate() {
        let distances = all_distances_from(&space, source);
        assert_eq!(
            distances.len(),
            chords.len(),
            "incomplete distances from {source:?}"
        );
        for target in &chords[source_index + 1..] {
            let distance = distances
                .get(target)
                .copied()
                .expect("canonical connected graph contains every target");
            assert!(
                distance > 0,
                "distinct endpoints have zero distance: {source:?}, {target:?}"
            );
            interior_positions += u64::from(distance - 1);
        }
    }

    assert_eq!(interior_positions, 94_686);
    let total: f64 = centrality.values().sum();
    assert!(
        (total - interior_positions as f64 / 25_651.0).abs() < 1e-10,
        "global centrality {total} differs from distance identity {}",
        interior_positions as f64 / 25_651.0
    );
}

#[test]
fn test_centrality_nonnegative() {
    let space = BaseSpace::new();
    let bc = betweenness_centrality(&space);
    for (chord, &val) in &bc {
        assert!(val >= 0.0, "Negative centrality for {:?}: {}", chord, val);
    }
}

#[test]
fn test_centrality_bounded() {
    let space = BaseSpace::new();
    let bc = betweenness_centrality(&space);
    for (chord, &val) in &bc {
        assert!(val <= 1.0, "Centrality > 1.0 for {:?}: {}", chord, val);
    }
}

#[test]
fn test_centrality_all_228() {
    let space = BaseSpace::new();
    let bc = betweenness_centrality(&space);
    assert_eq!(bc.len(), 228);
}

#[test]
fn test_orbit_invariant_centrality() {
    // All members of Q777 should have the same centrality
    let space = BaseSpace::new();
    let bc = betweenness_centrality(&space);
    let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
    let cgda_c = bc[&cgda];
    // Check all Q777 members
    for chord in space.chords() {
        if classify_orbit(chord) == Some(Orbit::Q777) {
            let c = bc[chord];
            assert!(
                (c - cgda_c).abs() < 1e-10,
                "Q777 member {:?} centrality {} != {}",
                chord,
                c,
                cgda_c
            );
        }
    }
}

#[test]
fn test_orbit_invariant_all_orbits() {
    // Centrality should be constant within each orbit
    let space = BaseSpace::new();
    let bc = betweenness_centrality(&space);
    for &orb in Orbit::all() {
        let members: Vec<_> = space
            .chords()
            .iter()
            .filter(|c| classify_orbit(c) == Some(orb))
            .collect();
        if members.len() > 1 {
            let first_c = bc[members[0]];
            for &chord in &members[1..] {
                let c = bc[chord];
                assert!(
                    (c - first_c).abs() < 1e-10,
                    "Orbit {:?} member {:?} centrality {} != {}",
                    orb,
                    chord,
                    c,
                    first_c
                );
            }
        }
    }
}

#[test]
fn test_saddle_includes_known() {
    let space = BaseSpace::new();
    let saddle = saddle_chords(&space);
    let known = PcChord::new([0, 2, 6, 8]).unwrap();
    assert!(saddle.contains(&known));
}

#[test]
fn test_saddle_have_max_centrality() {
    let space = BaseSpace::new();
    let bc = betweenness_centrality(&space);
    let saddle = saddle_chords(&space);
    let min_saddle_c = saddle.iter().map(|c| bc[c]).fold(f64::INFINITY, f64::min);
    // No non-saddle chord should have higher centrality
    for chord in space.chords() {
        if !saddle.contains(chord) {
            assert!(
                bc[chord] <= min_saddle_c + 1e-10,
                "Non-saddle {:?} centrality {} exceeds saddle minimum {}",
                chord,
                bc[chord],
                min_saddle_c
            );
        }
    }
}

/// Backward-compat smoke test: the deprecated `crossroads_chords` alias still
/// exists and returns the same result as `saddle_chords`. Without this we'd
/// be silently free to remove the alias; with it, removing the alias becomes
/// a deliberate choice that breaks at least one test in the same crate.
#[test]
#[allow(deprecated)]
fn test_crossroads_chords_alias_matches_saddle_chords() {
    use theory::quintal::crossroads_chords;
    let space = BaseSpace::new();
    let crossroads_vec = crossroads_chords(&space);
    let saddle_vec = saddle_chords(&space);
    assert_eq!(crossroads_vec.len(), 6);
    assert_eq!(saddle_vec.len(), 6);
    let crossroads: BTreeSet<[u8; 4]> = crossroads_vec.iter().map(PcChord::pcs).collect();
    let saddle: BTreeSet<[u8; 4]> = saddle_vec.iter().map(PcChord::pcs).collect();
    assert_eq!(crossroads.len(), 6, "alias has duplicate saddle members");
    assert_eq!(saddle.len(), 6, "saddle result has duplicate members");
    assert_eq!(crossroads, saddle);
}

#[test]
fn saddle_ties_are_in_ascending_chord_order() {
    let space = BaseSpace::new();
    let scores = betweenness_centrality(&space);
    let saddle = saddle_chords(&space);
    let mut expected: Vec<_> = scores
        .iter()
        .map(|(&chord, &score)| (chord, score))
        .collect();
    expected.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    assert_eq!(
        saddle,
        expected
            .iter()
            .take(6)
            .map(|&(chord, _)| chord)
            .collect::<Vec<_>>()
    );
    for pair in saddle.windows(2) {
        if scores[&pair[0]].total_cmp(&scores[&pair[1]]).is_eq() {
            assert!(pair[0] < pair[1]);
        }
    }
}
