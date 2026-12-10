extern crate music_comp_mt as theory;
use theory::quintal::{orbit_modes, Orbit};
use theory::set_class::PitchClassSet;

#[cfg(test)]
mod set_class_tests {
    use super::*;
    use std::collections::BTreeSet;

    fn json_u8_array(value: &serde_json::Value) -> Vec<u8> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|value| u8::try_from(value.as_u64().unwrap()).unwrap())
            .collect()
    }

    #[test]
    fn test_create_from_slice() {
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.len(), 3);
        assert!(pcs.contains(0));
        assert!(pcs.contains(4));
        assert!(pcs.contains(7));
    }

    #[test]
    fn test_wraps_mod_12() {
        let pcs = PitchClassSet::new(&[13, 16, 19]);
        assert_eq!(pcs.len(), 3);
        assert!(pcs.contains(1));
        assert!(pcs.contains(4));
        assert!(pcs.contains(7));
    }

    #[test]
    fn test_deduplicates() {
        let pcs = PitchClassSet::new(&[0, 0, 4, 7, 7]);
        assert_eq!(pcs.len(), 3);
    }

    #[test]
    fn test_transpose() {
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        let t2 = pcs.transpose(2);
        assert!(t2.contains(2));
        assert!(t2.contains(6));
        assert!(t2.contains(9));
    }

    #[test]
    fn test_transpose_wraps() {
        let pcs = PitchClassSet::new(&[10, 11]);
        let t3 = pcs.transpose(3);
        assert!(t3.contains(1));
        assert!(t3.contains(2));
    }

    #[test]
    fn test_invert_i0() {
        // I_0 of {0,4,7} = {0, 12-4, 12-7} = {0, 8, 5}
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        let i0 = pcs.invert(0);
        assert!(i0.contains(0));
        assert!(i0.contains(5));
        assert!(i0.contains(8));
    }

    #[test]
    fn test_normal_form_already_compact() {
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.normal_form(), vec![0, 4, 7]);
    }

    #[test]
    fn test_normal_form_reorders() {
        let pcs = PitchClassSet::new(&[7, 0, 4]);
        assert_eq!(pcs.normal_form(), vec![0, 4, 7]);
    }

    #[test]
    fn test_normal_form_chromatic_cluster() {
        let pcs = PitchClassSet::new(&[11, 0, 1]);
        assert_eq!(pcs.normal_form(), vec![11, 0, 1]);
    }

    #[test]
    fn normal_order_contract_literal_compact() {
        let pcs = PitchClassSet::new(&[0, 5, 7]);
        assert_eq!(pcs.normal_form(), vec![5, 7, 0]);
    }

    #[test]
    fn normal_order_contract_literal_four_note() {
        let pcs = PitchClassSet::new(&[1, 4, 8, 9]);
        assert_eq!(pcs.normal_form(), vec![8, 9, 1, 4]);
    }

    #[test]
    fn normal_order_contract_literal_deep_tie() {
        let pcs = PitchClassSet::new(&[0, 1, 5, 6, 8]);
        assert_eq!(pcs.normal_form(), vec![5, 6, 8, 0, 1]);
    }

    #[test]
    fn normal_order_contract_edges() {
        assert_eq!(PitchClassSet::new(&[]).normal_form(), Vec::<u8>::new());
        assert_eq!(PitchClassSet::new(&[7]).normal_form(), vec![7]);
        assert_eq!(
            PitchClassSet::new(&(0..12).collect::<Vec<_>>()).normal_form(),
            (0..12).collect::<Vec<_>>()
        );

        let diminished_seventh = PitchClassSet::new(&[0, 3, 6, 9]);
        assert_eq!(diminished_seventh.normal_form(), vec![0, 3, 6, 9]);
        assert_eq!(
            diminished_seventh.transpose(3).normal_form(),
            vec![0, 3, 6, 9]
        );
    }

    #[test]
    fn normal_order_contract_all_4096() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("normal_order_expected.json")).unwrap();
        let fixture_object = fixture.as_object().unwrap();
        assert_eq!(fixture_object.len(), 2);
        assert_eq!(
            fixture["definition"].as_str().unwrap(),
            "Minimum outer span, then lexicographically smallest ascending offsets from the first PC; identical offsets tie by smallest starting PC. PC order is a cyclic ascending rotation, not physical register or chord stack. Prime is the smallest zero-based normal across the complete T/I group."
        );

        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 4096);

        let mut prime_forms = BTreeSet::new();
        let mut prime_forms_by_cardinality: [BTreeSet<Vec<u8>>; 13] =
            std::array::from_fn(|_| BTreeSet::new());
        let mut forte_some = 0usize;
        let mut forte_none = 0usize;

        for (expected_mask, case) in cases.iter().enumerate() {
            let case_object = case.as_object().unwrap();
            assert_eq!(case_object.len(), 4, "mask index {expected_mask}");
            assert!(case_object.contains_key("mask"));
            assert!(case_object.contains_key("normal"));
            assert!(case_object.contains_key("prime"));
            assert!(case_object.contains_key("interval_vector"));

            let mask = case["mask"].as_u64().unwrap();
            assert_eq!(mask, expected_mask as u64);
            let pcs: Vec<u8> = (0..12).filter(|pc| mask & (1u64 << pc) != 0).collect();
            let set = PitchClassSet::new(&pcs);
            let expected_normal = json_u8_array(&case["normal"]);
            let expected_prime = json_u8_array(&case["prime"]);
            let expected_vector: [u8; 6] =
                json_u8_array(&case["interval_vector"]).try_into().unwrap();

            assert!(expected_normal.iter().all(|pc| *pc < 12));
            assert!(expected_prime.iter().all(|pc| *pc < 12));
            assert!(expected_vector.iter().all(|count| *count <= 12));
            assert_eq!(
                expected_normal.len(),
                pcs.len(),
                "normal cardinality at {mask}"
            );
            assert_eq!(
                expected_prime.len(),
                pcs.len(),
                "prime cardinality at {mask}"
            );
            assert_eq!(
                expected_vector
                    .iter()
                    .map(|count| usize::from(*count))
                    .sum::<usize>(),
                pcs.len() * pcs.len().saturating_sub(1) / 2,
                "interval-pair count at {mask}"
            );

            let actual_normal = set.normal_form();
            assert_eq!(actual_normal, expected_normal, "normal form at mask {mask}");
            assert_eq!(
                actual_normal.len(),
                pcs.len(),
                "normal cardinality at {mask}"
            );
            let actual_mask = actual_normal
                .iter()
                .fold(0u64, |bits, pc| bits | (1u64 << pc));
            assert_eq!(actual_mask, mask, "normal set membership at mask {mask}");
            assert!(
                actual_normal
                    .windows(2)
                    .filter(|pair| pair[1] <= pair[0])
                    .count()
                    <= 1,
                "normal order wraps more than once at mask {mask}"
            );

            let actual_prime = set.prime_form();
            assert_eq!(actual_prime, expected_prime, "prime form at mask {mask}");
            assert_eq!(actual_prime.len(), pcs.len(), "prime cardinality at {mask}");
            prime_forms.insert(expected_prime.clone());
            prime_forms_by_cardinality[pcs.len()].insert(expected_prime);

            let actual_vector = set.interval_vector();
            assert_eq!(
                actual_vector, expected_vector,
                "interval vector at mask {mask}"
            );
            assert_eq!(
                actual_vector
                    .iter()
                    .map(|count| usize::from(*count))
                    .sum::<usize>(),
                pcs.len() * pcs.len().saturating_sub(1) / 2,
                "actual interval-pair count at {mask}"
            );

            if set.forte_number().is_some() {
                forte_some += 1;
            } else {
                forte_none += 1;
            }
        }

        assert_eq!(prime_forms.len(), 224);
        assert_eq!(
            prime_forms_by_cardinality.map(|forms| forms.len()),
            [1, 1, 6, 12, 29, 38, 50, 38, 29, 12, 6, 1, 1]
        );
        assert_eq!(forte_some, 715);
        assert_eq!(forte_none, 3381);
    }

    #[test]
    fn normal_order_contract_forte_labels() {
        let controls: &[(&[u8], &str)] = &[
            (&[0, 1, 2], "3-1"),
            (&[0, 1, 2, 3], "4-1"),
            (&[0, 1, 2, 4], "4-2"),
            (&[0, 1, 2, 5], "4-4"),
            (&[0, 1, 2, 6], "4-5"),
            (&[0, 1, 2, 7], "4-6"),
            (&[0, 1, 3], "3-2"),
            (&[0, 1, 3, 4], "4-3"),
            (&[0, 1, 3, 5], "4-11"),
            (&[0, 1, 3, 6], "4-13"),
            (&[0, 1, 3, 7], "4-z29"),
            (&[0, 1, 4], "3-3"),
            (&[0, 1, 4, 5], "4-7"),
            (&[0, 1, 4, 6], "4-z15"),
            (&[0, 1, 4, 7], "4-18"),
            (&[0, 1, 4, 8], "4-19"),
            (&[0, 1, 5], "3-4"),
            (&[0, 1, 5, 6], "4-8"),
            (&[0, 1, 5, 7], "4-16"),
            (&[0, 1, 5, 8], "4-20"),
            (&[0, 1, 6], "3-5"),
            (&[0, 1, 6, 7], "4-9"),
            (&[0, 2, 3, 5], "4-10"),
            (&[0, 2, 3, 6], "4-12"),
            (&[0, 2, 3, 7], "4-14"),
            (&[0, 2, 4], "3-6"),
            (&[0, 2, 4, 6], "4-21"),
            (&[0, 2, 4, 7], "4-22"),
            (&[0, 2, 4, 8], "4-24"),
            (&[0, 2, 5], "3-7"),
            (&[0, 2, 5, 7], "4-23"),
            (&[0, 2, 5, 8], "4-27"),
            (&[0, 2, 6], "3-8"),
            (&[0, 2, 6, 8], "4-25"),
            (&[0, 2, 7], "3-9"),
            (&[0, 3, 4, 7], "4-17"),
            (&[0, 3, 5, 8], "4-26"),
            (&[0, 3, 6], "3-10"),
            (&[0, 3, 6, 9], "4-28"),
            (&[0, 3, 7], "3-11"),
            (&[0, 4, 8], "3-12"),
        ];

        assert_eq!(controls.len(), 41);
        for &(prime, expected_label) in controls {
            let set = PitchClassSet::new(prime);
            assert_eq!(set.prime_form(), prime, "prime form for {prime:?}");
            assert_eq!(
                set.forte_number().as_deref(),
                Some(expected_label),
                "Forte label for {prime:?}"
            );
        }
    }

    #[test]
    fn normal_order_contract_oth_forte() {
        let controls = [
            (Orbit::Q777, [0, 2, 7, 9], [0, 2, 5, 7], "4-23"),
            (Orbit::Q767, [0, 1, 7, 8], [0, 1, 5, 6], "4-8"),
            (Orbit::Q787, [0, 3, 7, 10], [0, 3, 5, 8], "4-26"),
            (Orbit::Q676, [0, 1, 6, 7], [0, 1, 6, 7], "4-9"),
            (Orbit::Q686, [0, 2, 6, 8], [0, 2, 6, 8], "4-25"),
            (Orbit::Q878, [0, 3, 8, 11], [0, 3, 4, 7], "4-17"),
            (Orbit::Q868, [0, 2, 8, 10], [0, 2, 4, 6], "4-21"),
            (Orbit::Q776, [0, 2, 7, 8], [0, 1, 5, 7], "4-16"),
            (Orbit::Q877, [0, 3, 8, 10], [0, 2, 4, 7], "4-22"),
            (Orbit::Q867, [0, 2, 8, 9], [0, 1, 4, 6], "4-z15"),
            (Orbit::Q876, [0, 3, 8, 9], [0, 1, 4, 7], "4-18"),
            (Orbit::Q788, [0, 3, 7, 11], [0, 1, 4, 8], "4-19"),
            (Orbit::Q786, [0, 3, 7, 9], [0, 2, 5, 8], "4-27"),
            (Orbit::Q688, [0, 2, 6, 10], [0, 2, 4, 8], "4-24"),
        ];

        assert_eq!(controls.len(), 14);
        for (orbit, representative, expected_prime, expected_label) in controls {
            let orbit_modes = orbit_modes(&orbit);
            let representative_pcs = orbit_modes.modes()[0].pcs_from_c();
            assert_eq!(
                representative_pcs, representative,
                "representative for {orbit:?}"
            );

            let set = PitchClassSet::new(&representative_pcs);
            assert_eq!(set.prime_form(), expected_prime, "prime for {orbit:?}");
            assert_eq!(
                orbit_modes.forte_number().as_deref(),
                Some(expected_label),
                "Forte label for {orbit:?}"
            );
        }
    }

    #[test]
    fn test_prime_form_major_triad() {
        // Major triad {0,4,7}: prime form = [0,3,7]
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.prime_form(), vec![0, 3, 7]);
    }

    #[test]
    fn test_prime_form_minor_triad() {
        let pcs = PitchClassSet::new(&[0, 3, 7]);
        assert_eq!(pcs.prime_form(), vec![0, 3, 7]);
    }

    #[test]
    fn test_prime_form_transposition_invariant() {
        // D major {2,6,9} should have same prime form as C major {0,4,7}
        let c = PitchClassSet::new(&[0, 4, 7]);
        let d = PitchClassSet::new(&[2, 6, 9]);
        assert_eq!(c.prime_form(), d.prime_form());
    }

    #[test]
    fn test_interval_vector_major_triad() {
        // {0,4,7}: ic3=1 (0-4→4→ic4... wait)
        // 0-4=4→ic4, 0-7=7→ic5, 4-7=3→ic3
        // iv = [0, 0, 1, 1, 1, 0]
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.interval_vector(), [0, 0, 1, 1, 1, 0]);
    }

    #[test]
    fn test_interval_vector_chromatic_trichord() {
        // {0,1,2}: 0-1=1→ic1, 0-2=2→ic2, 1-2=1→ic1
        // iv = [2, 1, 0, 0, 0, 0]
        let pcs = PitchClassSet::new(&[0, 1, 2]);
        assert_eq!(pcs.interval_vector(), [2, 1, 0, 0, 0, 0]);
    }

    #[test]
    fn test_interval_vector_tritone_dyad() {
        // {0,6}: ic6=1
        let pcs = PitchClassSet::new(&[0, 6]);
        assert_eq!(pcs.interval_vector(), [0, 0, 0, 0, 0, 1]);
    }

    #[test]
    fn test_forte_number_major_triad() {
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.forte_number(), Some("3-11".to_string()));
    }

    #[test]
    fn test_forte_number_diminished_triad() {
        let pcs = PitchClassSet::new(&[0, 3, 6]);
        assert_eq!(pcs.forte_number(), Some("3-10".to_string()));
    }

    #[test]
    fn test_forte_number_augmented_triad() {
        let pcs = PitchClassSet::new(&[0, 4, 8]);
        assert_eq!(pcs.forte_number(), Some("3-12".to_string()));
    }

    #[test]
    fn test_forte_number_chromatic_trichord() {
        let pcs = PitchClassSet::new(&[0, 1, 2]);
        assert_eq!(pcs.forte_number(), Some("3-1".to_string()));
    }

    #[test]
    fn test_forte_number_dim7_tetrachord() {
        // {0,3,6,9} = 4-28
        let pcs = PitchClassSet::new(&[0, 3, 6, 9]);
        assert_eq!(pcs.forte_number(), Some("4-28".to_string()));
    }

    #[test]
    fn test_forte_number_transposed_set() {
        // D major {2,6,9} should get same Forte number as C major
        let pcs = PitchClassSet::new(&[2, 6, 9]);
        assert_eq!(pcs.forte_number(), Some("3-11".to_string()));
    }

    #[test]
    fn test_empty_set() {
        let pcs = PitchClassSet::new(&[]);
        assert!(pcs.is_empty());
        assert_eq!(pcs.normal_form(), Vec::<u8>::new());
        assert_eq!(pcs.prime_form(), Vec::<u8>::new());
        assert_eq!(pcs.forte_number(), None);
    }

    #[test]
    fn core_sound_contract_pitch_class_raw_arithmetic_and_wire_boundary() {
        assert_eq!(PitchClassSet::new(&[255]), PitchClassSet::new(&[3]));
        let set = PitchClassSet::new(&[0, 11]);
        assert_eq!(set.transpose(u8::MAX), PitchClassSet::new(&[2, 3]));
        assert_eq!(set.invert(u8::MAX), PitchClassSet::new(&[3, 4]));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn core_sound_contract_pitch_class_set_dependent_wire_validation() {
        let set = PitchClassSet::new(&[0, 2, 7]);
        let value = serde_json::to_value(&set).unwrap();
        assert_eq!(value.as_object().unwrap().len(), 1);
        assert_eq!(
            serde_json::from_value::<PitchClassSet>(value.clone()).unwrap(),
            set
        );

        let unsorted_repeated = serde_json::json!({ "pcs": [7, 0, 7, 2] });
        assert_eq!(
            serde_json::from_value::<PitchClassSet>(unsorted_repeated).unwrap(),
            set
        );

        let with_unknown = serde_json::json!({ "pcs": [0, 2, 7], "ignored": true });
        assert_eq!(
            serde_json::from_value::<PitchClassSet>(with_unknown).unwrap(),
            set
        );

        let out_of_range = serde_json::json!({ "pcs": [255] });
        assert!(serde_json::from_value::<PitchClassSet>(out_of_range).is_err());
        let missing = serde_json::json!({});
        assert!(serde_json::from_value::<PitchClassSet>(missing).is_err());

        let json = serde_json::to_string(&value).unwrap();
        let duplicate = format!("{{\"pcs\":[],{}}}", &json[1..json.len() - 1]);
        assert!(serde_json::from_str::<PitchClassSet>(&duplicate).is_err());
    }
}
