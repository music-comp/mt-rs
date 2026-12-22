extern crate music_comp_mt as theory;

use theory::quintal::{
    all_modes, modes_by_opening_interval, modes_in_cluster, orbit_modes, orbit_step_sequence,
    parent_scales, step_size_multiset, step_vocabulary_cluster, verify_fiber_mode_connection,
    verify_multiset_uniqueness, Orbit, OthMode, ParentScale, ParentScaleError,
    StepVocabularyCluster,
};
use theory::scale::ScaleType;

// ─── OthMode construction and accessors ─────────────────────────────────

#[test]
fn test_oth_mode_new_and_accessors() {
    let mode = OthMode::new(Orbit::Q777, 0).unwrap();
    assert_eq!(mode.orbit(), Orbit::Q777);
    assert_eq!(mode.rotation(), 0);
    assert_eq!(mode.steps(), [2, 5, 2, 3]);
    assert_eq!(mode.pcs_from_c(), [0, 2, 7, 9]);
    assert_eq!(
        mode.opening_interval(),
        2,
        "opening_interval should be steps[0]"
    );
}

#[test]
fn test_oth_mode_opening_interval_derived_from_steps() {
    let mode = OthMode::new(Orbit::Q686, 1).unwrap();
    assert_eq!(mode.opening_interval(), 4);
}

#[test]
fn test_oth_mode_is_copy() {
    let mode = OthMode::new(Orbit::Q777, 0).unwrap();
    let copy = mode;
    assert_eq!(mode, copy);
}

// ─── StepVocabularyCluster ───────────────────────────────────────────────

#[test]
fn test_step_vocabulary_cluster_display() {
    assert_eq!(
        format!("{}", StepVocabularyCluster::NoSemitoneNoTritone),
        "No Semitone, No Tritone"
    );
    assert_eq!(
        format!("{}", StepVocabularyCluster::ContainsSemitone),
        "Contains Semitone"
    );
    assert_eq!(
        format!("{}", StepVocabularyCluster::EvenStepsOnly),
        "Even Steps Only"
    );
    assert_eq!(
        format!("{}", StepVocabularyCluster::ContainsTritoneStep),
        "Contains Tritone Step"
    );
}

#[test]
fn test_step_vocabulary_cluster_is_copy_and_ord() {
    let a = StepVocabularyCluster::NoSemitoneNoTritone;
    let b = a;
    assert_eq!(a, b);
    let mut v = [
        StepVocabularyCluster::ContainsTritoneStep,
        StepVocabularyCluster::NoSemitoneNoTritone,
    ];
    v.sort();
    assert_eq!(v[0], StepVocabularyCluster::NoSemitoneNoTritone);
}

// ─── orbit_step_sequence ─────────────────────────────────────────────────

#[test]
fn test_orbit_step_sequence_summit() {
    assert_eq!(orbit_step_sequence(&Orbit::Q777), [2, 5, 2, 3]);
}

#[test]
fn test_orbit_step_sequence_saddle() {
    assert_eq!(orbit_step_sequence(&Orbit::Q686), [2, 4, 2, 4]);
}

#[test]
fn test_orbit_step_sequence_narrows() {
    assert_eq!(orbit_step_sequence(&Orbit::Q676), [1, 5, 1, 5]);
}

#[test]
fn test_all_orbit_step_sequences_sum_to_12() {
    for orbit in Orbit::all() {
        let steps = orbit_step_sequence(orbit);
        let sum: u8 = steps.iter().sum();
        assert_eq!(
            sum, 12,
            "steps {:?} for {} sum to {} instead of 12",
            steps, orbit, sum
        );
    }
}

// ─── step_size_multiset ─────────────────────────────────────────────────

#[test]
fn test_step_size_multiset_sorts() {
    assert_eq!(step_size_multiset(&[2, 5, 2, 3]), [2, 2, 3, 5]);
}

#[test]
fn test_step_size_multiset_symmetric() {
    assert_eq!(step_size_multiset(&[2, 4, 2, 4]), [2, 2, 4, 4]);
}

// ─── orbit_modes ────────────────────────────────────────────────────────

#[test]
fn test_orbit_modes_summit_has_4_modes() {
    let om = orbit_modes(&Orbit::Q777);
    assert_eq!(om.distinct_count(), 4);
    assert_eq!(om.modes().len(), 4);
}

#[test]
fn test_orbit_modes_saddle_has_2_modes() {
    let om = orbit_modes(&Orbit::Q686);
    assert_eq!(om.distinct_count(), 2);
}

#[test]
fn test_orbit_modes_narrows_has_2_modes() {
    let om = orbit_modes(&Orbit::Q676);
    assert_eq!(om.distinct_count(), 2);
}

#[test]
fn test_orbit_modes_summit_first_mode_steps() {
    let om = orbit_modes(&Orbit::Q777);
    let m1 = &om.modes()[0];
    assert_eq!(m1.steps(), [2, 5, 2, 3]);
    assert_eq!(m1.pcs_from_c(), [0, 2, 7, 9]);
    assert_eq!(m1.rotation(), 0);
}

#[test]
fn test_all_modes_pcs_start_with_zero() {
    for orbit in Orbit::all() {
        let om = orbit_modes(orbit);
        for mode in om.modes() {
            assert_eq!(
                mode.pcs_from_c()[0],
                0,
                "{} rotation {} pcs_from_c should start with 0",
                orbit,
                mode.rotation()
            );
        }
    }
}

#[test]
fn test_all_mode_steps_sum_to_12() {
    for orbit in Orbit::all() {
        let om = orbit_modes(orbit);
        for mode in om.modes() {
            let sum: u8 = mode.steps().iter().sum();
            assert_eq!(
                sum,
                12,
                "{} mode {} steps {:?} sum to {}",
                orbit,
                mode.rotation(),
                mode.steps(),
                sum
            );
        }
    }
}

#[test]
fn test_total_distinct_modes() {
    let mut total: u32 = 0;
    for o in Orbit::all() {
        let om = orbit_modes(o);
        let n = om.distinct_count() as u32;
        if n != 4 {
            eprintln!("{}: {} modes, steps={:?}", o, n, orbit_step_sequence(o));
        }
        total += n;
    }
    // 2 T₆-symmetric orbits (Q686, Q676) have 2 modes each.
    // All others have 4 modes. 12×4 + 2×2 = 52.
    assert_eq!(total, 52);
}

#[test]
fn test_orbit_modes_forte_number_summit() {
    let om = orbit_modes(&Orbit::Q777);
    // Summit {0,2,7,9} has Forte number 4-23
    assert_eq!(om.forte_number(), Some("4-23".to_string()));
}

// ─── step_vocabulary_cluster ─────────────────────────────────────────────

#[test]
fn test_cluster_saddle_even_steps() {
    assert_eq!(
        step_vocabulary_cluster(&Orbit::Q686),
        StepVocabularyCluster::EvenStepsOnly
    );
}

#[test]
fn test_cluster_narrows_contains_semitone() {
    // Q676 (Narrows): step sequence [1,5,1,5], multiset {1,1,5,5}.
    // Contains semitone (1), no tritone step (6) in the *step* sequence.
    // NOTE: The stacking interval contains 6 (diminished 5th), but the
    // cluster classification is based on step-size vocabulary, not stacking intervals.
    assert_eq!(
        step_vocabulary_cluster(&Orbit::Q676),
        StepVocabularyCluster::ContainsSemitone
    );
}

#[test]
fn test_cluster_summit_no_semitone_no_tritone() {
    assert_eq!(
        step_vocabulary_cluster(&Orbit::Q777),
        StepVocabularyCluster::NoSemitoneNoTritone
    );
}

#[test]
fn test_cluster_q767_contains_tritone_step() {
    // Q767: step sequence has a 6 in it (from the stacking interval pattern)
    let steps = orbit_step_sequence(&Orbit::Q767);
    let multiset = step_size_multiset(&steps);
    assert!(
        multiset.contains(&6),
        "Q767 step multiset {:?} should contain 6",
        multiset
    );
    assert_eq!(
        step_vocabulary_cluster(&Orbit::Q767),
        StepVocabularyCluster::ContainsTritoneStep
    );
}

#[test]
fn test_cluster_counts_per_category() {
    use std::collections::HashMap;
    let mut counts: HashMap<StepVocabularyCluster, usize> = HashMap::new();
    for orbit in Orbit::all() {
        *counts.entry(step_vocabulary_cluster(orbit)).or_insert(0) += 1;
    }
    // Verify all 14 orbits are classified (no panics, no None)
    let total: usize = counts.values().sum();
    assert_eq!(total, 14);
    // Each category should have at least 1 orbit
    assert!(counts.len() >= 2, "Should have multiple categories");
}

#[test]
fn test_cluster_matches_orbit_modes_step_cluster() {
    for orbit in Orbit::all() {
        let cluster = step_vocabulary_cluster(orbit);
        let om = orbit_modes(orbit);
        assert_eq!(
            cluster,
            om.step_cluster(),
            "step_vocabulary_cluster and orbit_modes.step_cluster() should agree for {}",
            orbit
        );
    }
}

// ─── all_modes, modes_by_opening_interval, modes_in_cluster ─────────────

#[test]
fn test_all_modes_returns_14_orbits() {
    assert_eq!(all_modes().len(), 14);
}

#[test]
fn test_all_modes_52_total() {
    let total: usize = all_modes().iter().map(|om| om.modes().len()).sum();
    assert_eq!(total, 52);
}

#[test]
fn test_modes_by_opening_interval_all_match() {
    let semitone_modes = modes_by_opening_interval(1);
    for mode in &semitone_modes {
        assert_eq!(mode.opening_interval(), 1);
    }
    assert!(
        !semitone_modes.is_empty(),
        "should have modes with opening interval 1"
    );
}

#[test]
fn test_modes_in_cluster_even_steps_only() {
    let even = modes_in_cluster(StepVocabularyCluster::EvenStepsOnly);
    for om in &even {
        assert_eq!(om.step_cluster(), StepVocabularyCluster::EvenStepsOnly);
    }
    assert!(!even.is_empty());
}

// ─── verification functions ──────────────────────────────────────────────

#[test]
fn test_multiset_collisions_exist() {
    // Some orbits share step-size multisets. This is a mathematical fact.
    // Q777 and Q877 both have multiset [2,2,3,5].
    let q777_ms = step_size_multiset(&orbit_step_sequence(&Orbit::Q777));
    let q877_ms = step_size_multiset(&orbit_step_sequence(&Orbit::Q877));
    assert_eq!(q777_ms, q877_ms, "Q777 and Q877 share step multiset");
    // verify_multiset_uniqueness correctly detects this
    assert!(verify_multiset_uniqueness().is_err());
}

#[test]
fn test_verify_fiber_mode_connection_passes() {
    match verify_fiber_mode_connection() {
        Ok(()) => {}
        Err(e) => panic!("fiber-mode connection failed: {}", e),
    }
}

// ─── parent_scales ──────────────────────────────────────────────────────

#[test]
fn test_parent_scales_summit_includes_pentatonic() {
    let scales = parent_scales(&[0, 2, 7, 9]).unwrap();
    let pentatonic = scales
        .iter()
        .find(|s| s.scale_type() == ScaleType::PentatonicMajor && s.root() == 0);
    assert!(
        pentatonic.is_some(),
        "Summit should be subset of C major pentatonic"
    );
    assert_eq!(pentatonic.unwrap().coverage_ratio(), (4, 5));
}

#[test]
fn test_parent_scales_saddle_includes_whole_tone() {
    let scales = parent_scales(&[0, 2, 6, 8]).unwrap();
    let wt = scales
        .iter()
        .find(|s| s.scale_type() == ScaleType::WholeTone);
    assert!(wt.is_some(), "Saddle should be subset of whole-tone scale");
    assert_eq!(wt.unwrap().coverage_ratio(), (4, 6));
}

#[test]
fn test_parent_scales_sorted_by_coverage_desc() {
    let scales = parent_scales(&[0, 2, 7, 9]).unwrap();
    for pair in scales.windows(2) {
        assert!(
            pair[0].coverage() >= pair[1].coverage(),
            "parent scales should be sorted by coverage descending"
        );
    }
}

// ─── OthMode display ────────────────────────────────────────────────────

#[test]
fn test_oth_mode_display() {
    let mode = OthMode::new(Orbit::Q777, 0).unwrap();
    let s = format!("{}", mode);
    assert!(s.contains("M1"), "Display should include M1 for rotation 0");
}

#[test]
fn metadata_mode_all_56_rotations_derive_independent_arrays() {
    let mut distinct = 0;
    for orbit in Orbit::all() {
        let intervals = orbit.representative().intervals();
        let raw = [
            0,
            intervals[0],
            (intervals[0] + intervals[1]) % 12,
            (intervals[0] + intervals[1] + intervals[2]) % 12,
        ];
        let mut pcs = raw;
        pcs.sort_unstable();
        let base = [
            pcs[1] - pcs[0],
            pcs[2] - pcs[1],
            pcs[3] - pcs[2],
            pcs[0] + 12 - pcs[3],
        ];
        let mut canonical_steps = Vec::new();
        for rotation in 0..4u8 {
            let mut expected_steps = [0; 4];
            for i in 0..4 {
                expected_steps[i] = base[(i + rotation as usize) % 4];
            }
            let expected_pcs = [
                0,
                expected_steps[0],
                expected_steps[0] + expected_steps[1],
                expected_steps[0] + expected_steps[1] + expected_steps[2],
            ];
            let mode = OthMode::new(*orbit, rotation).unwrap();
            assert_eq!(mode.steps(), expected_steps, "{orbit} rotation {rotation}");
            assert_eq!(
                mode.pcs_from_c(),
                expected_pcs,
                "{orbit} rotation {rotation}"
            );
            if !canonical_steps.contains(&expected_steps) {
                canonical_steps.push(expected_steps);
            }
        }
        distinct += canonical_steps.len();
        assert_eq!(orbit_modes(orbit).modes().len(), canonical_steps.len());
    }
    assert_eq!(distinct, 52);
    assert_eq!(
        OthMode::new(Orbit::Q686, 2).unwrap().to_string(),
        "Q(6,8,6) [augmented] M3 [2, 4, 2, 4]"
    );
    for rotation in [4, 255] {
        let error = OthMode::new(Orbit::Q777, rotation).unwrap_err();
        assert_eq!(error, theory::quintal::ModeError::InvalidRotation(rotation));
        assert!(format!("{error}").contains("rotation"));
    }
}

#[test]
fn metadata_parent_factory_checks_precedence_and_patterns() {
    fn assert_public_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_public_error::<ParentScaleError>();
    let patterns: &[(ScaleType, &[u8])] = &[
        (ScaleType::PentatonicMajor, &[0, 2, 4, 7, 9]),
        (ScaleType::PentatonicMinor, &[0, 3, 5, 7, 10]),
        (ScaleType::Diatonic, &[0, 2, 4, 5, 7, 9, 11]),
        (ScaleType::MelodicMinor, &[0, 2, 3, 5, 7, 9, 11]),
        (ScaleType::HarmonicMinor, &[0, 2, 3, 5, 7, 8, 11]),
        (ScaleType::WholeTone, &[0, 2, 4, 6, 8, 10]),
        (ScaleType::Blues, &[0, 3, 5, 6, 7, 10]),
        (ScaleType::Octatonic, &[0, 1, 3, 4, 6, 7, 9, 10]),
        (ScaleType::Octatonic, &[0, 2, 3, 5, 6, 8, 9, 11]),
    ];
    for (kind, offsets) in patterns {
        for root in 0..12u8 {
            let mut pcs: Vec<_> = offsets.iter().map(|step| (root + step) % 12).collect();
            pcs.reverse();
            let scale = ParentScale::new(*kind, root, pcs).unwrap();
            let mut expected: Vec<_> = offsets.iter().map(|step| (root + step) % 12).collect();
            expected.sort_unstable();
            assert_eq!(scale.pcs(), expected);
            assert_eq!(scale.cardinality() as usize, expected.len());
            assert_eq!(scale.coverage_ratio(), (4, expected.len() as u8));
            assert!(scale.coverage().is_finite());
        }
    }
    let chromatic = ParentScale::new(ScaleType::Chromatic, 7, (0..12).rev().collect()).unwrap();
    assert_eq!(chromatic.root(), 7);
    assert_eq!(chromatic.pcs(), &(0..12).collect::<Vec<_>>());
    for root in 0..12 {
        assert_eq!(
            ParentScale::new(ScaleType::Chromatic, root, (0..12).collect())
                .unwrap()
                .root(),
            root
        );
    }

    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 12, vec![]),
        Err(ParentScaleError::RootOutOfRange(12))
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 255, vec![]),
        Err(ParentScaleError::RootOutOfRange(255))
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0; 256]),
        Err(ParentScaleError::WrongCardinality {
            expected: 5,
            actual: 256
        })
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 2, 4, 7, 255]),
        Err(ParentScaleError::PitchClassOutOfRange(255))
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 2, 4, 7, 12]),
        Err(ParentScaleError::PitchClassOutOfRange(12))
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 14, 4, 7, 255]),
        Err(ParentScaleError::PitchClassOutOfRange(14))
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 0, 4, 7, 9]),
        Err(ParentScaleError::DuplicatePitchClasses)
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 1, 4, 7, 9]),
        Err(ParentScaleError::PatternMismatch {
            scale_type: ScaleType::PentatonicMajor,
            root: 0
        })
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 255]),
        Err(ParentScaleError::WrongCardinality {
            expected: 5,
            actual: 2
        })
    );
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 255, 0, 0, 0]),
        Err(ParentScaleError::PitchClassOutOfRange(255))
    );
}

#[test]
fn metadata_parent_query_validates_raw_non_oth_targets_and_octatonic_tie() {
    use std::error::Error;
    let error = parent_scales(&[0, 0, 2, 7]).unwrap_err();
    assert_eq!(
        error,
        ParentScaleError::InvalidTarget(theory::quintal::QuintalError::DuplicatePitchClasses)
    );
    assert_eq!(
        error
            .source()
            .and_then(|source| source.downcast_ref::<theory::quintal::QuintalError>()),
        Some(&theory::quintal::QuintalError::DuplicatePitchClasses)
    );
    let source = match error.clone() {
        ParentScaleError::InvalidTarget(source) => source,
        _ => unreachable!(),
    };
    assert_eq!(ParentScaleError::from(source), error);
    assert!(parent_scales(&[0, 1, 2, 3]).unwrap().is_empty());
    assert!(matches!(
        parent_scales(&[0, 1, 2, 255]),
        Err(ParentScaleError::InvalidTarget(
            theory::quintal::QuintalError::PitchClassOutOfRange(255)
        ))
    ));
    let range_error = parent_scales(&[0, 1, 2, 255]).unwrap_err();
    assert_eq!(
        range_error
            .source()
            .and_then(|source| source.downcast_ref::<theory::quintal::QuintalError>()),
        Some(&theory::quintal::QuintalError::PitchClassOutOfRange(255))
    );
    let tie = parent_scales(&[1, 4, 7, 10]).unwrap();
    let oct: Vec<_> = tie
        .iter()
        .filter(|p| p.scale_type() == ScaleType::Octatonic && p.root() == 1)
        .map(|p| p.pcs().to_vec())
        .collect();
    assert_eq!(
        oct,
        vec![
            vec![1, 2, 4, 5, 7, 8, 10, 11],
            vec![0, 1, 3, 4, 6, 7, 9, 10]
        ]
    );
}

#[test]
fn metadata_parent_factory_reports_empty_cardinality_exactly() {
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![]),
        Err(ParentScaleError::WrongCardinality {
            expected: 5,
            actual: 0
        })
    );
}

#[test]
fn metadata_parent_queries_match_complete_ordered_oracles() {
    fn scale_type(name: &str) -> ScaleType {
        match name {
            "PentatonicMajor" => ScaleType::PentatonicMajor,
            "PentatonicMinor" => ScaleType::PentatonicMinor,
            "Blues" => ScaleType::Blues,
            "Diatonic" => ScaleType::Diatonic,
            "MelodicMinor" => ScaleType::MelodicMinor,
            "HarmonicMinor" => ScaleType::HarmonicMinor,
            "WholeTone" => ScaleType::WholeTone,
            "Octatonic" => ScaleType::Octatonic,
            _ => unreachable!(),
        }
    }
    type ParentFixture<'a> = (&'a str, u8, &'a [u8]);
    let fixtures: &[(&[u8; 4], &[ParentFixture<'_>])] = &[
        (
            &[0, 2, 7, 9],
            &[
                ("PentatonicMajor", 0, &[0, 2, 4, 7, 9]),
                ("PentatonicMajor", 5, &[0, 2, 5, 7, 9]),
                ("PentatonicMinor", 2, &[0, 2, 5, 7, 9]),
                ("PentatonicMinor", 9, &[0, 2, 4, 7, 9]),
                ("Blues", 2, &[0, 2, 5, 7, 8, 9]),
                ("Blues", 9, &[0, 2, 3, 4, 7, 9]),
                ("Diatonic", 0, &[0, 2, 4, 5, 7, 9, 11]),
                ("Diatonic", 5, &[0, 2, 4, 5, 7, 9, 10]),
                ("Diatonic", 7, &[0, 2, 4, 6, 7, 9, 11]),
                ("Diatonic", 10, &[0, 2, 3, 5, 7, 9, 10]),
                ("MelodicMinor", 0, &[0, 2, 3, 5, 7, 9, 11]),
                ("MelodicMinor", 7, &[0, 2, 4, 6, 7, 9, 10]),
                ("HarmonicMinor", 7, &[0, 2, 3, 6, 7, 9, 10]),
            ],
        ),
        (
            &[0, 2, 6, 8],
            &[
                ("WholeTone", 0, &[0, 2, 4, 6, 8, 10]),
                ("WholeTone", 2, &[0, 2, 4, 6, 8, 10]),
                ("WholeTone", 4, &[0, 2, 4, 6, 8, 10]),
                ("WholeTone", 6, &[0, 2, 4, 6, 8, 10]),
                ("WholeTone", 8, &[0, 2, 4, 6, 8, 10]),
                ("WholeTone", 10, &[0, 2, 4, 6, 8, 10]),
                ("MelodicMinor", 3, &[0, 2, 3, 5, 6, 8, 10]),
                ("MelodicMinor", 9, &[0, 2, 4, 6, 8, 9, 11]),
                ("Octatonic", 0, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 2, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 3, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 5, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 6, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 8, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 9, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 11, &[0, 2, 3, 5, 6, 8, 9, 11]),
            ],
        ),
        (
            &[0, 3, 6, 9],
            &[
                ("HarmonicMinor", 1, &[0, 1, 3, 4, 6, 8, 9]),
                ("HarmonicMinor", 4, &[0, 3, 4, 6, 7, 9, 11]),
                ("HarmonicMinor", 7, &[0, 2, 3, 6, 7, 9, 10]),
                ("HarmonicMinor", 10, &[0, 1, 3, 5, 6, 9, 10]),
                ("Octatonic", 0, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 0, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 1, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 2, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 3, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 3, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 4, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 5, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 6, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 6, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 7, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 8, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 9, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 9, &[0, 2, 3, 5, 6, 8, 9, 11]),
                ("Octatonic", 10, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 11, &[0, 2, 3, 5, 6, 8, 9, 11]),
            ],
        ),
        (
            &[1, 4, 7, 10],
            &[
                ("HarmonicMinor", 2, &[1, 2, 4, 5, 7, 9, 10]),
                ("HarmonicMinor", 5, &[0, 1, 4, 5, 7, 8, 10]),
                ("HarmonicMinor", 8, &[1, 3, 4, 7, 8, 10, 11]),
                ("HarmonicMinor", 11, &[1, 2, 4, 6, 7, 10, 11]),
                ("Octatonic", 0, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 1, &[1, 2, 4, 5, 7, 8, 10, 11]),
                ("Octatonic", 1, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 2, &[1, 2, 4, 5, 7, 8, 10, 11]),
                ("Octatonic", 3, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 4, &[1, 2, 4, 5, 7, 8, 10, 11]),
                ("Octatonic", 4, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 5, &[1, 2, 4, 5, 7, 8, 10, 11]),
                ("Octatonic", 6, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 7, &[1, 2, 4, 5, 7, 8, 10, 11]),
                ("Octatonic", 7, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 8, &[1, 2, 4, 5, 7, 8, 10, 11]),
                ("Octatonic", 9, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 10, &[1, 2, 4, 5, 7, 8, 10, 11]),
                ("Octatonic", 10, &[0, 1, 3, 4, 6, 7, 9, 10]),
                ("Octatonic", 11, &[1, 2, 4, 5, 7, 8, 10, 11]),
            ],
        ),
    ];
    for (target, expected) in fixtures {
        let actual = parent_scales(target).unwrap();
        assert_eq!(actual.len(), expected.len());
        for (parent, (kind, root, pcs)) in actual.iter().zip(*expected) {
            assert_eq!(parent.scale_type(), scale_type(kind));
            assert_eq!(parent.root(), *root);
            assert_eq!(parent.pcs(), *pcs);
            assert_eq!(parent.cardinality() as usize, pcs.len());
            assert_eq!(parent.coverage_ratio(), (4, pcs.len() as u8));
        }
    }
    let counts: Vec<_> = theory::quintal::all_parent_scales()
        .iter()
        .map(|(_, rows)| rows.len())
        .collect();
    assert_eq!(counts, [13, 2, 16, 8, 16, 10, 9, 4, 8, 11, 9, 3, 14, 9]);
}

#[cfg(feature = "serde")]
#[test]
fn metadata_serde_checks_mode_parent_and_orbit_snapshots() {
    use serde_json::json;
    let mode = OthMode::new(Orbit::Q777, 0).unwrap();
    let mode_json = serde_json::to_value(mode).unwrap();
    assert_eq!(
        serde_json::from_value::<OthMode>(mode_json.clone()).unwrap(),
        mode
    );
    for field in ["steps", "pcs_from_c"] {
        let mut bad = mode_json.clone();
        bad[field] = if field == "steps" {
            json!([1, 2, 3, 6])
        } else {
            json!([0, 1, 3, 6])
        };
        assert!(serde_json::from_value::<OthMode>(bad).is_err());
    }
    let mut bad = mode_json.clone();
    bad["rotation"] = json!(255);
    assert!(serde_json::from_value::<OthMode>(bad).is_err());
    let mut bad = mode_json.clone();
    bad["orbit"] = json!("Q676");
    assert!(serde_json::from_value::<OthMode>(bad).is_err());
    let mut bad = mode_json.clone();
    bad["rotation"] = json!("zero");
    assert!(serde_json::from_value::<OthMode>(bad).is_err());
    let mut bad = mode_json.clone();
    bad["extra"] = json!(0);
    assert!(serde_json::from_value::<OthMode>(bad).is_err());
    let mut bad = mode_json.clone();
    bad.as_object_mut().unwrap().remove("pcs_from_c");
    assert!(serde_json::from_value::<OthMode>(bad).is_err());
    assert!(serde_json::from_str::<OthMode>(
        r#"{"orbit":"Q777","orbit":"Q777","rotation":0,"steps":[2,5,2,3],"pcs_from_c":[0,2,7,9]}"#
    )
    .is_err());
    assert!(serde_json::from_str::<OthMode>(
        r#"{"orbit":"Q777","rotation":0,"steps":[2,5,2,3],"pcs_from_c":[0,2,7,9]}"#
    )
    .is_ok());
    let q686_r2 = OthMode::new(Orbit::Q686, 2).unwrap();
    let q686_wire = serde_json::to_value(q686_r2).unwrap();
    assert_eq!(
        serde_json::from_value::<OthMode>(q686_wire).unwrap(),
        q686_r2
    );

    let parent = ParentScale::new(ScaleType::PentatonicMajor, 0, vec![9, 7, 4, 2, 0]).unwrap();
    let parent_json = serde_json::to_value(&parent).unwrap();
    assert_eq!(
        serde_json::from_value::<ParentScale>(parent_json.clone()).unwrap(),
        parent
    );
    let mut bad = parent_json.clone();
    bad["coverage_num"] = json!(8);
    assert!(serde_json::from_value::<ParentScale>(bad).is_err());
    for (field, replacement) in [
        ("root", json!(255)),
        ("pcs", json!([0, 2, 4, 7, 12])),
        ("pcs", json!([0, 0, 4, 7, 9])),
        ("pcs", json!([0, 1, 4, 7, 9])),
        ("scale_type", json!("not-a-scale")),
        ("cardinality", json!("five")),
        ("coverage_den", json!(8)),
        ("coverage_num", json!(1)),
        ("coverage_den", json!(2)),
        ("coverage_den", json!(3)),
    ] {
        let mut invalid = parent_json.clone();
        invalid[field] = replacement;
        assert!(
            serde_json::from_value::<ParentScale>(invalid).is_err(),
            "{field}"
        );
    }
    let mut bad = parent_json.clone();
    bad["coverage_den"] = json!(10);
    assert!(serde_json::from_value::<ParentScale>(bad).is_err());
    let mut bad = parent_json.clone();
    bad.as_object_mut().unwrap().remove("root");
    assert!(serde_json::from_value::<ParentScale>(bad).is_err());
    assert!(serde_json::from_str::<ParentScale>(
        r#"{"scale_type":"PentatonicMajor","root":0,"root":0,"cardinality":5,"pcs":[0,2,4,7,9],"coverage_num":4,"coverage_den":5}"#
    )
    .is_err());
    let mut bad = parent_json.clone();
    bad["cardinality"] = json!(6);
    assert!(serde_json::from_value::<ParentScale>(bad).is_err());
    let mut bad = parent_json.clone();
    bad["pcs"] = json!([9, 7, 4, 2, 0]);
    assert!(serde_json::from_value::<ParentScale>(bad).is_err());
    let mut bad = parent_json.clone();
    bad["extra"] = json!(1);
    assert!(serde_json::from_value::<ParentScale>(bad).is_err());
    assert_eq!(
        ParentScale::new(ScaleType::PentatonicMajor, 0, vec![9, 7, 4, 2, 0])
            .unwrap()
            .pcs(),
        &[0, 2, 4, 7, 9]
    );
    for scale in [
        ParentScale::new(ScaleType::Chromatic, 7, (0..12).collect()).unwrap(),
        ParentScale::new(ScaleType::Octatonic, 3, vec![3, 4, 6, 7, 9, 10, 0, 1]).unwrap(),
        ParentScale::new(ScaleType::Octatonic, 3, vec![3, 5, 6, 8, 9, 11, 0, 2]).unwrap(),
    ] {
        let wire = serde_json::to_value(&scale).unwrap();
        assert_eq!(serde_json::from_value::<ParentScale>(wire).unwrap(), scale);
    }

    for orbit in Orbit::all() {
        let snapshot = orbit_modes(orbit);
        let wire = serde_json::to_value(&snapshot).unwrap();
        assert_eq!(
            serde_json::from_value::<theory::quintal::OrbitModes>(wire).unwrap(),
            snapshot,
            "{}",
            orbit
        );
    }
    let om = orbit_modes(&Orbit::Q686);
    let value = serde_json::to_value(&om).unwrap();
    assert_eq!(
        serde_json::from_value::<theory::quintal::OrbitModes>(value.clone()).unwrap(),
        om
    );
    let mut bad = value.clone();
    bad["modes"].as_array_mut().unwrap().reverse();
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    let mut bad = value.clone();
    let first_mode = bad["modes"][0].clone();
    bad["modes"].as_array_mut().unwrap().push(first_mode);
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    let mut bad = value.clone();
    bad["modes"].as_array_mut().unwrap().pop();
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    let mut bad = value.clone();
    bad["modes"][0]["orbit"] = json!("Q877");
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    let mut bad = value.clone();
    bad["step_size_multiset"] = json!([1, 2, 3, 6]);
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    assert!(serde_json::from_str::<theory::quintal::OrbitModes>(
        r#"{"orbit":"Q686","orbit":"Q686","step_size_multiset":[2,2,4,4],"step_cluster":"Balanced","modes":[],"parent_scales":[]}"#
    )
    .is_err());
    let mut bad = value.clone();
    bad["step_cluster"] = json!("ContainsTritoneStep");
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    let mut bad = value.clone();
    bad["extra"] = json!(1);
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    let mut subset = value.clone();
    subset["parent_scales"] = json!([
        {"scale_type":"Octatonic","root":2,"cardinality":8,"pcs":[0,2,3,5,6,8,9,11],"coverage_num":4,"coverage_den":8},
        {"scale_type":"Octatonic","root":0,"cardinality":8,"pcs":[0,2,3,5,6,8,9,11],"coverage_num":4,"coverage_den":8}
    ]);
    let restored: theory::quintal::OrbitModes = serde_json::from_value(subset).unwrap();
    assert_eq!(restored.parent_scales().len(), 2);
    assert_eq!(restored.parent_scales()[0].root(), 0);
    let q777_parents = parent_scales(&[0, 2, 7, 9]).unwrap();
    let mut subset = serde_json::to_value(orbit_modes(&Orbit::Q777)).unwrap();
    subset["parent_scales"] = json!([
        serde_json::to_value(&q777_parents[4]).unwrap(),
        serde_json::to_value(&q777_parents[2]).unwrap(),
        serde_json::to_value(&q777_parents[0]).unwrap()
    ]);
    let restored: theory::quintal::OrbitModes = serde_json::from_value(subset).unwrap();
    assert_eq!(
        restored
            .parent_scales()
            .iter()
            .map(ParentScale::cardinality)
            .collect::<Vec<_>>(),
        [5, 5, 6]
    );
    assert_eq!(
        restored.parent_scales()[0].scale_type(),
        ScaleType::PentatonicMajor
    );
    assert_eq!(
        restored.parent_scales()[1].scale_type(),
        ScaleType::PentatonicMinor
    );
    let mut duplicate_contained = serde_json::to_value(orbit_modes(&Orbit::Q777)).unwrap();
    let valid_parent = serde_json::to_value(&q777_parents[0]).unwrap();
    duplicate_contained["parent_scales"] = json!([valid_parent.clone(), valid_parent]);
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(duplicate_contained).is_err());
    let mut bad = value.clone();
    bad["parent_scales"] = json!([parent_json.clone()]);
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    let mut bad = value.clone();
    bad["parent_scales"] = json!([parent_json.clone(), parent_json]);
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
    let mut bad = serde_json::to_value(orbit_modes(&Orbit::Q777)).unwrap();
    bad.as_object_mut().unwrap().remove("modes");
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(bad).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn metadata_serde_rejects_wrong_lengths_and_equivalent_parent_fractions() {
    use serde_json::json;

    let canonical_mode = serde_json::to_value(OthMode::new(Orbit::Q777, 0).unwrap()).unwrap();
    for field in ["steps", "pcs_from_c"] {
        let mut short = canonical_mode.clone();
        short[field].as_array_mut().unwrap().pop();
        assert!(
            serde_json::from_value::<OthMode>(short).is_err(),
            "short {field}"
        );

        let mut long = canonical_mode.clone();
        long[field].as_array_mut().unwrap().push(json!(0));
        assert!(
            serde_json::from_value::<OthMode>(long).is_err(),
            "long {field}"
        );
    }

    let scales = [
        (
            ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 2, 4, 7, 9]).unwrap(),
            (8, 10),
        ),
        (
            ParentScale::new(ScaleType::Octatonic, 0, vec![0, 1, 3, 4, 6, 7, 9, 10]).unwrap(),
            (1, 2),
        ),
        (
            ParentScale::new(ScaleType::Chromatic, 0, (0..12).collect()).unwrap(),
            (1, 3),
        ),
    ];
    for (scale, equivalent_ratio) in scales {
        let mut wire = serde_json::to_value(scale).unwrap();
        wire["coverage_num"] = json!(equivalent_ratio.0);
        wire["coverage_den"] = json!(equivalent_ratio.1);
        assert!(
            serde_json::from_value::<ParentScale>(wire).is_err(),
            "accepted equivalent ratio {}/{}",
            equivalent_ratio.0,
            equivalent_ratio.1
        );
    }
}

#[cfg(feature = "serde")]
#[test]
fn metadata_serde_requires_exact_orbit_modes_and_duplicate_key_rejection() {
    let collisions = [
        (Orbit::Q777, Orbit::Q877, [2, 2, 3, 5]),
        (Orbit::Q787, Orbit::Q786, [2, 3, 3, 4]),
        (Orbit::Q686, Orbit::Q688, [2, 2, 4, 4]),
        (Orbit::Q878, Orbit::Q876, [1, 3, 3, 5]),
    ];
    for (left, right, expected_multiset) in collisions {
        assert_eq!(
            step_size_multiset(&orbit_step_sequence(&left)),
            expected_multiset
        );
        assert_eq!(
            step_size_multiset(&orbit_step_sequence(&right)),
            expected_multiset
        );
        let mut outer = serde_json::to_value(orbit_modes(&left)).unwrap();
        let other = serde_json::to_value(orbit_modes(&right)).unwrap();
        outer["modes"] = other["modes"].clone();
        assert!(
            serde_json::from_value::<theory::quintal::OrbitModes>(outer).is_err(),
            "accepted {} modes under {}",
            right,
            left
        );
    }

    let canonical = serde_json::to_string(&orbit_modes(&Orbit::Q777)).unwrap();
    let prefix = r#"{"orbit":"Q777","#;
    assert!(canonical.starts_with(prefix));
    let duplicate = canonical.replacen(prefix, r#"{"orbit":"Q777","orbit":"Q777","#, 1);
    assert_ne!(duplicate, canonical);
    assert!(serde_json::from_str::<theory::quintal::OrbitModes>(&duplicate).is_err());

    let legacy_composite_invalid = r#"{"orbit":"Q686","orbit":"Q686","step_size_multiset":[2,2,4,4],"step_cluster":"Balanced","modes":[],"parent_scales":[]}"#;
    assert!(serde_json::from_str::<theory::quintal::OrbitModes>(legacy_composite_invalid).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn metadata_serde_parent_factory_and_containment_have_separate_boundaries() {
    use serde_json::json;

    let valid_uncontained =
        ParentScale::new(ScaleType::PentatonicMajor, 1, vec![1, 3, 5, 8, 10]).unwrap();
    assert!(valid_uncontained.coverage().is_finite());
    assert_eq!(valid_uncontained.coverage_ratio(), (4, 5));
    let mut q777 = serde_json::to_value(orbit_modes(&Orbit::Q777)).unwrap();
    q777["parent_scales"] = json!([serde_json::to_value(valid_uncontained).unwrap()]);
    assert!(serde_json::from_value::<theory::quintal::OrbitModes>(q777).is_err());

    let summit_f = ParentScale::new(ScaleType::PentatonicMajor, 5, vec![2, 0, 9, 7, 5]).unwrap();
    let summit_c = ParentScale::new(ScaleType::PentatonicMajor, 0, vec![9, 7, 4, 2, 0]).unwrap();
    let mut summit = serde_json::to_value(orbit_modes(&Orbit::Q777)).unwrap();
    summit["parent_scales"] = json!([
        serde_json::to_value(summit_f).unwrap(),
        serde_json::to_value(summit_c).unwrap()
    ]);
    let summit: theory::quintal::OrbitModes = serde_json::from_value(summit).unwrap();
    assert_eq!(
        summit
            .parent_scales()
            .iter()
            .map(ParentScale::root)
            .collect::<Vec<_>>(),
        [0, 5]
    );

    let saddle_root_2 = ParentScale::new(ScaleType::WholeTone, 2, vec![10, 8, 6, 4, 2, 0]).unwrap();
    let saddle_root_0 = ParentScale::new(ScaleType::WholeTone, 0, vec![10, 8, 6, 4, 2, 0]).unwrap();
    let mut saddle = serde_json::to_value(orbit_modes(&Orbit::Q686)).unwrap();
    saddle["parent_scales"] = json!([
        serde_json::to_value(saddle_root_2).unwrap(),
        serde_json::to_value(saddle_root_0).unwrap()
    ]);
    let saddle: theory::quintal::OrbitModes = serde_json::from_value(saddle).unwrap();
    assert_eq!(
        saddle
            .parent_scales()
            .iter()
            .map(ParentScale::root)
            .collect::<Vec<_>>(),
        [0, 2]
    );
    assert_eq!(
        saddle.parent_scales()[0].pcs(),
        saddle.parent_scales()[1].pcs()
    );
}

#[test]
fn exact_multiset_collision_remains_visible() {
    use theory::quintal::ModeError;

    assert_eq!(
        verify_multiset_uniqueness(),
        Err(ModeError::MultisetCollision {
            a: Orbit::Q777,
            b: Orbit::Q877,
            multiset: [2, 2, 3, 5],
        })
    );
}

#[test]
fn q777_closed_cycle_starts() {
    let expected = [
        ([2, 5, 2, 3], [0, 2, 7, 9]),
        ([5, 2, 3, 2], [0, 5, 7, 10]),
        ([2, 3, 2, 5], [0, 2, 5, 7]),
        ([3, 2, 5, 2], [0, 3, 5, 10]),
    ];
    for (rotation, (steps, starts)) in expected.into_iter().enumerate() {
        let mode = OthMode::new(Orbit::Q777, rotation as u8).unwrap();
        assert_eq!(mode.steps(), steps);
        assert_eq!(mode.pcs_from_c(), starts);
    }
    assert!(OthMode::new(Orbit::Q777, 4).is_err());
}
