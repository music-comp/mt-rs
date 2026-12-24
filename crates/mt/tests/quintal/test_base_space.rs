extern crate music_comp_mt as theory;

#[cfg(feature = "serde")]
use theory::quintal::distance;
use theory::quintal::{enumerate_all, is_adjacent, BaseSpace, PcChord};

#[cfg(test)]
mod base_space_tests {
    use super::*;
    use std::collections::BTreeMap;

    // --- enumerate_all ---

    #[test]
    fn test_enumerate_all_count() {
        assert_eq!(enumerate_all().len(), 228);
    }

    #[test]
    fn test_enumerate_all_unique() {
        let chords = enumerate_all();
        let mut seen = std::collections::HashSet::new();
        for c in &chords {
            assert!(seen.insert(c), "Duplicate chord: {:?}", c);
        }
    }

    #[test]
    fn test_enumerate_all_all_legal() {
        for c in enumerate_all() {
            assert!(c.is_legal(), "Chord {:?} is not legal", c);
        }
    }

    #[test]
    fn test_enumerate_all_sorted() {
        let chords = enumerate_all();
        for i in 1..chords.len() {
            assert!(
                chords[i - 1] < chords[i],
                "Chords not sorted at index {}: {:?} >= {:?}",
                i,
                chords[i - 1],
                chords[i]
            );
        }
    }

    #[test]
    fn test_known_chord_present() {
        let chords = enumerate_all();
        let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
        assert!(chords.contains(&cgda));
    }

    // --- is_adjacent ---

    #[test]
    fn test_adjacency_single_voice() {
        // C-G-D-A [0,2,7,9] -> C-F#-D-A [0,2,6,9] (G=7 -> F#=6)
        let a = PcChord::new([0, 2, 7, 9]).unwrap();
        let b = PcChord::new([0, 2, 6, 9]).unwrap();
        assert!(is_adjacent(&a, &b));
    }

    #[test]
    fn test_adjacency_symmetric() {
        let a = PcChord::new([0, 2, 7, 9]).unwrap();
        let b = PcChord::new([0, 2, 6, 9]).unwrap();
        assert_eq!(is_adjacent(&a, &b), is_adjacent(&b, &a));
    }

    #[test]
    fn test_not_adjacent_same() {
        let a = PcChord::new([0, 2, 7, 9]).unwrap();
        assert!(!is_adjacent(&a, &a));
    }

    #[test]
    fn test_not_adjacent_two_voices() {
        let a = PcChord::new([0, 2, 7, 9]).unwrap();
        let b = PcChord::new([0, 3, 8, 9]).unwrap();
        // Two voices differ: 2->3 and 7->8.
        // Even though each differs by 1, TWO voices changed.
        if b.is_legal() {
            assert!(!is_adjacent(&a, &b));
        }
    }

    #[test]
    fn test_not_adjacent_disjoint() {
        let a = PcChord::new([0, 1, 6, 7]).unwrap();
        let b = PcChord::new([2, 3, 8, 9]).unwrap();
        if a.is_legal() && b.is_legal() {
            assert!(!is_adjacent(&a, &b));
        }
    }

    #[test]
    fn test_adjacency_mod12_wrap() {
        // Test that adjacency wraps around the 0/11 boundary.
        let chords = enumerate_all();
        let has_wrap = chords.iter().any(|a| {
            a.pcs().contains(&0)
                && chords
                    .iter()
                    .any(|b| b.pcs().contains(&11) && is_adjacent(a, b))
        });
        assert!(
            has_wrap,
            "Expected at least one adjacency across the 0/11 boundary"
        );
    }

    #[test]
    fn test_known_adjacency() {
        // From the paper: C-G-D-A is adjacent to C-F#-D-A.
        let a = PcChord::new([0, 2, 7, 9]).unwrap();
        let b = PcChord::new([0, 2, 6, 9]).unwrap();
        assert!(is_adjacent(&a, &b));
    }

    // --- BaseSpace ---

    #[test]
    fn test_base_space_size() {
        let space = BaseSpace::new();
        assert_eq!(space.len(), 228);
    }

    #[test]
    fn test_base_space_not_empty() {
        let space = BaseSpace::new();
        assert!(!space.is_empty());
    }

    #[test]
    fn test_chord_index_round_trip() {
        let space = BaseSpace::new();
        for (i, chord) in space.chords().iter().enumerate() {
            assert_eq!(space.chord_index(chord), Some(i));
        }
    }

    #[test]
    fn test_chord_index_missing() {
        let space = BaseSpace::new();
        // This chord is illegal so it should not be in the space.
        let illegal = PcChord::new([0, 1, 2, 3]).unwrap();
        assert_eq!(space.chord_index(&illegal), None);
    }

    #[test]
    fn test_neighbors_returns_none_for_missing() {
        let space = BaseSpace::new();
        let illegal = PcChord::new([0, 1, 2, 3]).unwrap();
        assert!(space.neighbors(&illegal).is_none());
    }

    #[test]
    fn test_degree_distribution() {
        let space = BaseSpace::new();
        let dist = space.degree_distribution();
        let mut expected = BTreeMap::new();
        expected.insert(4, 90);
        expected.insert(5, 48);
        expected.insert(6, 60);
        expected.insert(8, 30);
        assert_eq!(dist, expected);
    }

    #[test]
    fn test_is_connected() {
        let space = BaseSpace::new();
        assert!(space.is_connected());
    }

    #[test]
    fn test_cgda_degree() {
        let space = BaseSpace::new();
        let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
        assert_eq!(space.degree(&cgda), Some(8));
    }

    #[test]
    fn test_saddle_degree() {
        let space = BaseSpace::new();
        let saddle = PcChord::new([0, 2, 6, 8]).unwrap();
        assert_eq!(space.degree(&saddle), Some(8));
    }

    #[test]
    fn test_total_degree_sum_even() {
        let space = BaseSpace::new();
        let total: usize = space
            .chords()
            .iter()
            .map(|c| space.degree(c).unwrap())
            .sum();
        assert_eq!(total % 2, 0);
        // 2 * edges = total degree sum
        assert_eq!(total, 1200);
    }

    #[test]
    fn test_degree_returns_none_for_missing() {
        let space = BaseSpace::new();
        let illegal = PcChord::new([0, 1, 2, 3]).unwrap();
        assert!(space.degree(&illegal).is_none());
    }

    #[test]
    fn test_adjacency_consistency() {
        // If i is in adjacency[j], then j must be in adjacency[i].
        let space = BaseSpace::new();
        let chords = space.chords();
        for (i, chord) in chords.iter().enumerate() {
            if let Some(neighbors) = space.neighbors(chord) {
                for &j in neighbors {
                    let j_neighbors = space.neighbors(&chords[j]).unwrap();
                    assert!(
                        j_neighbors.contains(&i),
                        "Asymmetric adjacency: {} -> {} but not {} -> {}",
                        i,
                        j,
                        j,
                        i
                    );
                }
            }
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn metadata_base_space_serde_accepts_only_canonical_indexed_graph() {
        use serde_json::json;
        let original = BaseSpace::new();
        let mut value = serde_json::to_value(&original).unwrap();
        let decoded: BaseSpace = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(decoded.len(), 228);
        assert_eq!(decoded.chords(), original.chords());
        assert_eq!(decoded.is_connected(), original.is_connected());
        assert_eq!(
            decoded.degree_distribution(),
            original.degree_distribution()
        );
        assert_eq!(
            decoded.degree_distribution(),
            BTreeMap::from([(4, 90), (5, 48), (6, 60), (8, 30)])
        );
        assert_eq!(
            decoded
                .degree_distribution()
                .iter()
                .map(|(degree, count)| degree * count)
                .sum::<usize>()
                / 2,
            600
        );
        assert_eq!(decoded.chords()[0].pcs(), [0, 1, 4, 6]);
        assert_eq!(
            decoded.neighbors(&decoded.chords()[0]).unwrap(),
            &[1, 4, 12, 114]
        );
        assert!(decoded
            .neighbors(&decoded.chords()[1])
            .unwrap()
            .contains(&0));
        assert!(!decoded
            .neighbors(&decoded.chords()[2])
            .unwrap()
            .contains(&0));
        let summit = PcChord::new([0, 2, 7, 9]).unwrap();
        let saddle = PcChord::new([0, 2, 6, 8]).unwrap();
        assert_eq!(distance(&decoded, &summit, &saddle), Some(2));

        let mut bad = value.clone();
        bad["adjacency"][0] = json!([228]);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["adjacency"][0] = json!([1, 1, 4, 12, 114]);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["adjacency"][0] = json!([0, 1, 4, 12, 114]);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["adjacency"][0] = json!("not an adjacency row");
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["adjacency"][0] = json!([1, 4, 12]);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["adjacency"][0] = json!([4, 1, 12, 114]);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["adjacency"][0]
            .as_array_mut()
            .unwrap()
            .retain(|index| index != 1);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["adjacency"][0]
            .as_array_mut()
            .unwrap()
            .retain(|index| index != 1);
        bad["adjacency"][1]
            .as_array_mut()
            .unwrap()
            .retain(|index| index != 0);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["adjacency"][0].as_array_mut().unwrap().push(json!(2));
        bad["adjacency"][0]
            .as_array_mut()
            .unwrap()
            .sort_by_key(|index| index.as_u64());
        bad["adjacency"][2].as_array_mut().unwrap().push(json!(0));
        bad["adjacency"][2]
            .as_array_mut()
            .unwrap()
            .sort_by_key(|index| index.as_u64());
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["chords"].as_array_mut().unwrap().swap(0, 1);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["chords"].as_array_mut().unwrap().pop();
        bad["adjacency"].as_array_mut().unwrap().pop();
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["chords"]
            .as_array_mut()
            .unwrap()
            .push(value["chords"][0].clone());
        bad["adjacency"]
            .as_array_mut()
            .unwrap()
            .push(value["adjacency"][0].clone());
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["chords"][0] = bad["chords"][1].clone();
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["chords"][0]["pcs"] = json!([0, 1, 1, 4]);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());

        // Apply a vertex permutation and the corresponding index remap: this remains
        // an isomorphic graph, but cannot be accepted as the canonical indexed wire.
        let mut bad = value.clone();
        bad["chords"].as_array_mut().unwrap().swap(0, 1);
        bad["adjacency"].as_array_mut().unwrap().swap(0, 1);
        for row in bad["adjacency"].as_array_mut().unwrap() {
            for index in row.as_array_mut().unwrap() {
                if index.as_u64() == Some(0) {
                    *index = json!(1);
                } else if index.as_u64() == Some(1) {
                    *index = json!(0);
                }
            }
        }
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad["extra"] = json!(1);
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        let mut bad = value.clone();
        bad.as_object_mut().unwrap().remove("adjacency");
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
        assert!(
            serde_json::from_str::<BaseSpace>(r#"{"chords":[],"chords":[],"adjacency":[]}"#)
                .is_err()
        );

        // The existing PcChord wire accepts unordered pitch classes and normalizes them.
        let first = value["chords"][0]["pcs"].as_array_mut().unwrap();
        first.reverse();
        let normalized: BaseSpace = serde_json::from_value(value).unwrap();
        assert_eq!(normalized.chords(), original.chords());
        assert_eq!(
            normalized.degree_distribution().values().sum::<usize>(),
            228
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn metadata_base_space_serde_rejects_independent_shape_and_duplicate_cases() {
        use serde_json::json;

        let original = BaseSpace::new();
        let canonical = serde_json::to_value(&original).unwrap();

        let valid_but_illegal = PcChord::new([0, 1, 2, 3]).unwrap();
        assert!(!valid_but_illegal.is_legal());
        assert!(!enumerate_all().contains(&valid_but_illegal));
        let mut bad = canonical.clone();
        bad["chords"][0] = serde_json::to_value(valid_but_illegal).unwrap();
        assert!(serde_json::from_value::<BaseSpace>(bad).is_err());

        let mut missing_row = canonical.clone();
        missing_row["adjacency"].as_array_mut().unwrap().pop();
        assert!(serde_json::from_value::<BaseSpace>(missing_row).is_err());
        let mut extra_row = canonical.clone();
        let first_row = extra_row["adjacency"][0].clone();
        extra_row["adjacency"]
            .as_array_mut()
            .unwrap()
            .push(first_row);
        assert!(serde_json::from_value::<BaseSpace>(extra_row).is_err());

        let mut both_empty = canonical.clone();
        both_empty["chords"] = json!([]);
        both_empty["adjacency"] = json!([]);
        assert!(serde_json::from_value::<BaseSpace>(both_empty).is_err());
        let mut only_chords_empty = canonical.clone();
        only_chords_empty["chords"] = json!([]);
        assert!(serde_json::from_value::<BaseSpace>(only_chords_empty).is_err());
        let mut only_adjacency_empty = canonical.clone();
        only_adjacency_empty["adjacency"] = json!([]);
        assert!(serde_json::from_value::<BaseSpace>(only_adjacency_empty).is_err());

        let chords = serde_json::to_string(&canonical["chords"]).unwrap();
        let adjacency = serde_json::to_string(&canonical["adjacency"]).unwrap();
        let duplicate_key =
            format!("{{\"chords\":{chords},\"chords\":{chords},\"adjacency\":{adjacency}}}");
        assert!(serde_json::from_str::<BaseSpace>(&duplicate_key).is_err());
    }
}

#[test]
fn graph_views_match_legacy_chord_order() {
    let space = BaseSpace::new();
    let chords = space.chords();
    let rows: Vec<Vec<usize>> = chords
        .iter()
        .map(|a| {
            chords
                .iter()
                .enumerate()
                .filter_map(|(i, b)| is_adjacent(a, b).then_some(i))
                .collect()
        })
        .collect();
    let expected_arcs: Vec<_> = rows
        .iter()
        .enumerate()
        .flat_map(|(i, row)| row.iter().map(move |&j| (i, j)))
        .collect();
    assert_eq!(space.arcs().collect::<Vec<_>>(), expected_arcs);
    for (i, chord) in chords.iter().enumerate() {
        let row = space.neighbors(chord).unwrap();
        assert_eq!(row, rows[i]);
        assert!(std::ptr::eq(
            row.as_ptr(),
            space.neighbors(chord).unwrap().as_ptr()
        ));
        let walks: Vec<_> = rows[i]
            .iter()
            .flat_map(|&j| rows[j].iter().map(move |&k| [i, j, k]))
            .collect();
        assert_eq!(space.two_step_walks(i).unwrap().collect::<Vec<_>>(), walks);
    }
    assert!(space.two_step_walks(chords.len()).is_none());

    struct Legacy<'a> {
        chords: &'a [PcChord],
        adjacency: &'a [Vec<usize>],
    }
    impl std::fmt::Debug for Legacy<'_> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("BaseSpace")
                .field("chords", &self.chords)
                .field("adjacency", &self.adjacency)
                .finish()
        }
    }
    let legacy = Legacy {
        chords,
        adjacency: &rows,
    };
    assert_eq!(format!("{space:?}"), format!("{legacy:?}"));
    assert_eq!(format!("{space:#?}"), format!("{legacy:#?}"));
}
