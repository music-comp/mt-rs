extern crate music_comp_mt as theory;

use std::collections::BTreeSet;
use theory::harmonize::{
    harmonize_melody, DualityScope, Harmonization, HarmonizationError, HarmonizeError,
    HarmonizeOptions, MelodyInput,
};
use theory::quintal::VoicedChord;

#[test]
fn harmonization_contract_test_harmonize_with_pitches_default_offset() {
    let result = harmonize_melody(
        MelodyInput::Pitches(vec![72, 76, 79]),
        HarmonizeOptions {
            k: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result[0].chords()[0].pitches()[3], 60);
    assert_eq!(result[0].chords()[1].pitches()[3], 64);
    assert_eq!(result[0].chords()[2].pitches()[3], 67);
}

#[test]
fn harmonization_contract_test_harmonize_with_pcs_default_offset() {
    let result = harmonize_melody(
        MelodyInput::PitchClasses(vec![0, 4, 7]),
        HarmonizeOptions {
            k: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result[0].chords()[0].pitches()[3], 60);
    assert_eq!(result[0].chords()[1].pitches()[3], 64);
    assert_eq!(result[0].chords()[2].pitches()[3], 67);
}

#[test]
fn harmonization_contract_test_candidates_for_c4_with_quintal_only() {
    let result = harmonize_melody(
        MelodyInput::Pitches(vec![72]),
        HarmonizeOptions {
            k: 200,
            duality: DualityScope::QuintalOnly,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result.len(), 76);
    for h in &result {
        assert_eq!(h.chords()[0].pitches()[3], 60);
    }
}

#[test]
fn harmonization_contract_test_candidates_for_c4_with_both_dualities() {
    let result = harmonize_melody(
        MelodyInput::Pitches(vec![72]),
        HarmonizeOptions {
            k: 200,
            duality: DualityScope::Both,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result.len(), 152);
    let unique: BTreeSet<_> = result.iter().map(|h| h.chords()[0]).collect();
    assert_eq!(unique.len(), 152);
}

#[test]
fn harmonization_contract_test_top_voice_pinned_for_short_melody() {
    let result = harmonize_melody(
        MelodyInput::PitchClasses(vec![0, 4, 7]),
        HarmonizeOptions::default(),
    )
    .unwrap();
    let expected_tops: [u8; 3] = [60, 64, 67];
    for harmonization in &result {
        for (i, chord) in harmonization.chords().iter().enumerate() {
            assert_eq!(chord.pitches()[3], expected_tops[i]);
        }
    }
}

#[test]
fn harmonization_contract_test_total_movement_is_monotonic_in_returned_order() {
    let result = harmonize_melody(
        MelodyInput::PitchClasses(vec![0, 4, 7, 2]),
        HarmonizeOptions {
            k: 10,
            ..Default::default()
        },
    )
    .unwrap();
    for window in result.windows(2) {
        assert!(window[0].total_movement() <= window[1].total_movement());
    }
}

#[test]
fn harmonization_contract_test_repeated_notes_admit_zero_movement_step() {
    let result = harmonize_melody(
        MelodyInput::Pitches(vec![72, 72]),
        HarmonizeOptions {
            k: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result[0].total_movement(), 0);
    assert_eq!(result[0].chords()[0], result[0].chords()[1]);
}

#[test]
fn harmonization_contract_test_quartal_only_excludes_quintal_voicings() {
    let quartal_result = harmonize_melody(
        MelodyInput::Pitches(vec![72]),
        HarmonizeOptions {
            k: 200,
            duality: DualityScope::QuartalOnly,
            ..Default::default()
        },
    )
    .unwrap();
    let quintal_result = harmonize_melody(
        MelodyInput::Pitches(vec![72]),
        HarmonizeOptions {
            k: 200,
            duality: DualityScope::QuintalOnly,
            ..Default::default()
        },
    )
    .unwrap();

    assert_eq!(quartal_result.len(), 76);
    assert_eq!(quintal_result.len(), 76);

    let quartal_set: BTreeSet<_> = quartal_result.iter().map(|h| h.chords()[0]).collect();
    let quintal_set: BTreeSet<_> = quintal_result.iter().map(|h| h.chords()[0]).collect();

    let overlap: Vec<_> = quartal_set.intersection(&quintal_set).collect();
    assert!(
        overlap.is_empty(),
        "quartal and quintal candidate sets should be disjoint, found {} overlaps",
        overlap.len()
    );
}

#[test]
fn harmonization_contract_test_empty_melody_errors() {
    let result = harmonize_melody(
        MelodyInput::PitchClasses(vec![]),
        HarmonizeOptions::default(),
    );
    assert!(matches!(result, Err(HarmonizeError::EmptyMelody)));
}

#[test]
fn harmonization_contract_test_invalid_pitch_class_errors() {
    let result = harmonize_melody(
        MelodyInput::PitchClasses(vec![13]),
        HarmonizeOptions::default(),
    );
    assert!(matches!(result, Err(HarmonizeError::InvalidPitchClass(13))));
}

#[test]
fn harmonization_contract_test_default_options_match_documented_defaults() {
    let opts = HarmonizeOptions::default();
    assert_eq!(opts.top_voice_offset, -12);
    assert_eq!(opts.melody_octave, 5);
    assert_eq!(opts.duality, DualityScope::Both);
    assert_eq!(opts.k, 10);
}

#[test]
fn harmonization_contract_test_empty_melody_with_k_zero_still_errors() {
    let result = harmonize_melody(
        MelodyInput::PitchClasses(vec![]),
        HarmonizeOptions {
            k: 0,
            ..Default::default()
        },
    );
    assert!(matches!(result, Err(HarmonizeError::EmptyMelody)));
}

#[test]
fn harmonization_contract_test_k_zero_still_validates_raw_input_before_target_arithmetic() {
    let options = HarmonizeOptions {
        k: 0,
        top_voice_offset: -1,
        ..Default::default()
    };
    assert!(matches!(
        harmonize_melody(MelodyInput::Pitches(vec![0, 128]), options.clone()),
        Err(HarmonizeError::InvalidMidiPitch {
            position: 1,
            pitch: 128
        })
    ));
    assert!(matches!(
        harmonize_melody(MelodyInput::PitchClasses(vec![0, 12]), options),
        Err(HarmonizeError::InvalidPitchClass(12))
    ));
    assert!(matches!(
        harmonize_melody(
            MelodyInput::Pitches(vec![132]),
            HarmonizeOptions {
                k: 0,
                top_voice_offset: -12,
                ..Default::default()
            }
        ),
        Err(HarmonizeError::InvalidMidiPitch {
            position: 0,
            pitch: 132
        })
    ));
    assert!(matches!(
        harmonize_melody(
            MelodyInput::Pitches(vec![0]),
            HarmonizeOptions {
                top_voice_offset: -1,
                k: 0,
                ..Default::default()
            }
        ),
        Err(HarmonizeError::TargetMidiOutOfRange {
            position: 0,
            target_midi: -1
        })
    ));
    assert!(matches!(
        harmonize_melody(
            MelodyInput::Pitches(vec![127]),
            HarmonizeOptions {
                top_voice_offset: 1,
                k: 0,
                ..Default::default()
            }
        ),
        Err(HarmonizeError::TargetMidiOutOfRange {
            position: 0,
            target_midi: 128
        })
    ));
    assert!(harmonize_melody(
        MelodyInput::Pitches(vec![0]),
        HarmonizeOptions {
            top_voice_offset: 0,
            k: 0,
            ..Default::default()
        }
    )
    .unwrap()
    .is_empty());
    assert!(matches!(
        harmonize_melody(
            MelodyInput::Pitches(vec![0]),
            HarmonizeOptions {
                top_voice_offset: 0,
                k: 1,
                ..Default::default()
            }
        ),
        Err(HarmonizeError::NoCandidatesForPosition {
            position: 0,
            top_midi: 0
        })
    ));
}

#[test]
fn harmonization_contract_test_k_zero_returns_empty() {
    let result = harmonize_melody(
        MelodyInput::PitchClasses(vec![0, 4, 7]),
        HarmonizeOptions {
            k: 0,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(result.is_empty());
}

#[test]
fn harmonization_contract_test_target_midi_underflow_errors() {
    let result = harmonize_melody(
        MelodyInput::Pitches(vec![5]),
        HarmonizeOptions {
            top_voice_offset: -12,
            ..Default::default()
        },
    );
    assert!(matches!(
        result,
        Err(HarmonizeError::TargetMidiOutOfRange { .. })
    ));
}

#[test]
fn harmonization_contract_test_target_midi_overflow_errors() {
    let result = harmonize_melody(
        MelodyInput::Pitches(vec![127]),
        HarmonizeOptions {
            top_voice_offset: 12,
            ..Default::default()
        },
    );
    assert!(matches!(
        result,
        Err(HarmonizeError::TargetMidiOutOfRange { .. })
    ));
}

#[test]
fn harmonization_contract_test_low_target_skips_unplaceable_quintal_and_keeps_quartal_candidates() {
    let quintal = harmonize_melody(
        MelodyInput::Pitches(vec![14]),
        HarmonizeOptions {
            top_voice_offset: 0,
            k: 200,
            duality: DualityScope::QuintalOnly,
            ..Default::default()
        },
    );
    assert!(matches!(
        quintal,
        Err(HarmonizeError::NoCandidatesForPosition {
            position: 0,
            top_midi: 14
        })
    ));
    for duality in [DualityScope::QuartalOnly, DualityScope::Both] {
        let values = harmonize_melody(
            MelodyInput::Pitches(vec![14]),
            HarmonizeOptions {
                top_voice_offset: 0,
                k: 200,
                duality,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(values.len(), 31);
        assert_eq!(values[0].chords()[0].pitches(), [0, 4, 6, 14]);
    }
}

#[test]
fn harmonization_contract_test_target_fourteen_uses_only_finite_selected_placements() {
    for duality in [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ] {
        let result = harmonize_melody(
            MelodyInput::Pitches(vec![14]),
            HarmonizeOptions {
                top_voice_offset: 0,
                k: 200,
                duality,
                ..Default::default()
            },
        );
        if duality == DualityScope::QuintalOnly {
            assert!(matches!(
                result,
                Err(HarmonizeError::NoCandidatesForPosition {
                    position: 0,
                    top_midi: 14
                })
            ));
        } else {
            let values = result.unwrap();
            assert_eq!(values.len(), 31);
            assert_eq!(values[0].chords()[0].pitches(), [0, 4, 6, 14]);
        }
    }
}

#[test]
fn harmonization_contract_test_harmonization_factory_checks_projection_membership_and_derived_costs(
) {
    let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let b = VoicedChord::new([50, 57, 64, 71]).unwrap();
    let result = Harmonization::new(vec![a, b]).unwrap();
    assert_eq!(result.chords(), &[a, b]);
    assert_eq!(result.per_step_movements(), &[8]);
    assert_eq!(result.total_movement(), 8);
    let broad_spacing = VoicedChord::new([48, 55, 74, 81]).unwrap();
    let broad = Harmonization::new(vec![broad_spacing]).unwrap();
    assert_eq!(broad.chords(), &[broad_spacing]);
    assert!(broad.per_step_movements().is_empty());
    assert_eq!(broad.total_movement(), 0);
    assert!(matches!(
        Harmonization::new(vec![]),
        Err(HarmonizationError::EmptyProgression)
    ));
    assert!(matches!(
        Harmonization::new(vec![VoicedChord::new([0, 12, 24, 36]).unwrap()]),
        Err(HarmonizationError::Projection {
            position: 0,
            source: theory::quintal::QuintalError::DuplicatePitchClasses
        })
    ));
    let duplicate_pc = VoicedChord::new([0, 12, 24, 36]).unwrap();
    let non_oth_chord = VoicedChord::new([60, 61, 62, 63]).unwrap();
    assert!(matches!(
        Harmonization::new(vec![non_oth_chord]),
        Err(HarmonizationError::NotOthChord { position: 0 })
    ));
    let valid = VoicedChord::new([48, 55, 62, 69]).unwrap();
    assert!(matches!(
        Harmonization::new(vec![valid, duplicate_pc, non_oth_chord]),
        Err(HarmonizationError::Projection {
            position: 1,
            source: theory::quintal::QuintalError::DuplicatePitchClasses
        })
    ));
    assert!(matches!(
        Harmonization::new(vec![valid, non_oth_chord, duplicate_pc]),
        Err(HarmonizationError::NotOthChord { position: 1 })
    ));
}

#[test]
fn harmonization_contract_test_error_sources_remain_typed_through_the_public_api() {
    use std::error::Error;
    let error = Harmonization::new(vec![VoicedChord::new([48, 60, 67, 74]).unwrap()]).unwrap_err();
    let source = error.source().unwrap();
    assert!(source.is::<theory::quintal::QuintalError>());
    let harmonize = HarmonizeError::from(HarmonizationError::EmptyProgression);
    assert!(harmonize.source().unwrap().is::<HarmonizationError>());
}

#[cfg(feature = "serde")]
#[test]
fn harmonization_contract_test_harmonization_wire_is_strict_and_recomputes_caches() {
    let valid_a_b_a = r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]},{"pitches":[48,55,62,69]}],"per_step_movements":[8,8],"total_movement":16}"#;
    let decoded_a_b_a: Harmonization = serde_json::from_str(valid_a_b_a).unwrap();
    let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let b = VoicedChord::new([50, 57, 64, 71]).unwrap();
    assert_eq!(decoded_a_b_a.chords(), &[a, b, a]);
    assert_eq!(decoded_a_b_a.per_step_movements(), &[8, 8]);
    assert_eq!(decoded_a_b_a.total_movement(), 16);
    assert_eq!(serde_json::to_string(&decoded_a_b_a).unwrap(), valid_a_b_a);

    let valid = r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[60,67,74,81]}],"per_step_movements":[48],"total_movement":48}"#;
    let value: Harmonization = serde_json::from_str(valid).unwrap();
    assert_eq!(value.total_movement(), 48);
    assert_eq!(serde_json::to_string(&value).unwrap(), valid);
    for invalid in [
        r#"{"chords":[{"pitches":[48,55,62,69]}],"per_step_movements":[],"total_movement":0,"extra":true}"#,
        r#"{"chords":[{"pitches":[48,55,62,69]}],"per_step_movements":[1],"total_movement":1}"#,
        r#"{"chords":[{"pitches":[48,55,62,69]}],"per_step_movements":[],"total_movement":1}"#,
        r#"{"chords":[{"pitches":[48,55,62,69]}],"per_step_movements":[]}"#,
        r#"{"chords":[{"pitches":[48,55,62,69]}],"per_step_movements":[],"total_movement":0,"total_movement":0}"#,
        r#"{"chords":[{"pitches":[48,60,67,74]}],"per_step_movements":[],"total_movement":0}"#,
        r#"{"chords":[{"pitches":[60,55,62,69]}],"per_step_movements":[],"total_movement":0}"#,
        r#"{"chords":[{"pitches":[48,55,62,128]}],"per_step_movements":[],"total_movement":0}"#,
        r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]},{"pitches":[48,55,62,69]}],"per_step_movements":[8],"total_movement":16}"#,
        r#"{"chords":[],"per_step_movements":[],"total_movement":0}"#,
        // Same valid A→B→A chords, edge count, and total; one edge is forged.
        r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]},{"pitches":[48,55,62,69]}],"per_step_movements":[7,9],"total_movement":16}"#,
        // Physically ascending but outside the legal OTH family.
        r#"{"chords":[{"pitches":[60,61,62,63]}],"per_step_movements":[],"total_movement":0}"#,
        // One beyond the u32 edge-cost wire domain.
        r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]}],"per_step_movements":[4294967296],"total_movement":8}"#,
        // One beyond the u64 total-cost wire domain.
        r#"{"chords":[{"pitches":[48,55,62,69]}],"per_step_movements":[],"total_movement":18446744073709551616}"#,
        // Raw JSON string/fractional numbers must not be coerced into integers.
        r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]}],"per_step_movements":["8"],"total_movement":8}"#,
        r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]}],"per_step_movements":[8.0],"total_movement":8}"#,
        r#"{"chords":[{"pitches":[48,55,62,69]}],"per_step_movements":[],"total_movement":0.0}"#,
    ] {
        assert!(
            serde_json::from_str::<Harmonization>(invalid).is_err(),
            "{invalid}"
        );
    }
}

#[cfg(feature = "serde")]
#[test]
fn harmonization_contract_test_diagnostic_errors_serde_round_trip() {
    use std::error::Error;
    use theory::quartal::QuartalError as QE;
    use theory::quintal::{QuintalError as Qe, StackError as Se, StackKind};

    macro_rules! round_trip {
        ($type:ty, $value:expr) => {{
            let value: $type = $value;
            let json = serde_json::to_string(&value).unwrap();
            assert_eq!(
                serde_json::from_str::<$type>(&json).unwrap(),
                value,
                "{json}"
            );
        }};
    }
    round_trip!(Qe, Qe::PitchClassOutOfRange(12));
    round_trip!(Qe, Qe::DuplicatePitchClasses);
    round_trip!(Qe, Qe::WrongCardinality(3));
    round_trip!(
        Qe,
        Qe::MidiPitchOutOfRange {
            voice: 3,
            pitch: 129
        }
    );
    round_trip!(
        Qe,
        Qe::MidiPitchOutOfRange {
            voice: 0,
            pitch: -1
        }
    );
    round_trip!(Qe, Qe::NotAscending);
    round_trip!(Qe, Qe::NoLegalStacking);

    round_trip!(QE, QE::IllegalInterval(7));
    round_trip!(QE, QE::WrongIntervalCount(2));
    round_trip!(QE, QE::NotAscending);
    round_trip!(QE, QE::DuplicatePitchClasses);
    round_trip!(QE, QE::PitchClassOutOfRange(12));
    round_trip!(QE, QE::NoLegalStacking);
    round_trip!(
        QE,
        QE::MidiPitchOutOfRange {
            voice: 2,
            pitch: 129
        }
    );
    round_trip!(
        QE,
        QE::MidiPitchOutOfRange {
            voice: 0,
            pitch: -1
        }
    );
    round_trip!(QE, QE::WrongCardinality(2));
    round_trip!(
        QE,
        QE::StackValidation(Se::IllegalStep {
            kind: StackKind::Quartal,
            index: 1,
            semitones: 19,
        })
    );

    round_trip!(Se, Se::PitchClassOutOfRange(12));
    round_trip!(Se, Se::DuplicatePitchClasses);
    round_trip!(
        Se,
        Se::IllegalStep {
            kind: StackKind::Quintal,
            index: 2,
            semitones: 5,
        }
    );

    let q_operation = HarmonizeError::QuintalOperation {
        position: 0,
        source: Qe::MidiPitchOutOfRange {
            voice: 3,
            pitch: 129,
        },
    };
    let q_json = serde_json::to_string(&q_operation).unwrap();
    assert_eq!(
        q_json,
        r#"{"QuintalOperation":{"position":0,"source":{"MidiPitchOutOfRange":{"voice":3,"pitch":129}}}}"#
    );
    let q_decoded = serde_json::from_str::<HarmonizeError>(&q_json).unwrap();
    assert_eq!(serde_json::to_string(&q_decoded).unwrap(), q_json);
    let q_expected = Qe::MidiPitchOutOfRange {
        voice: 3,
        pitch: 129,
    };
    assert!(matches!(
        &q_decoded,
        HarmonizeError::QuintalOperation { position: 0, source } if source == &q_expected
    ));
    let q_source = q_decoded.source().unwrap();
    assert_eq!(q_source.downcast_ref::<Qe>(), Some(&q_expected));

    let q4_operation = HarmonizeError::QuartalOperation {
        position: 2,
        source: QE::StackValidation(Se::IllegalStep {
            kind: StackKind::Quartal,
            index: 1,
            semitones: 19,
        }),
    };
    let q4_json = serde_json::to_string(&q4_operation).unwrap();
    assert_eq!(
        q4_json,
        r#"{"QuartalOperation":{"position":2,"source":{"StackValidation":{"IllegalStep":{"kind":"quartal","index":1,"semitones":19}}}}}"#
    );
    let q4_decoded = serde_json::from_str::<HarmonizeError>(&q4_json).unwrap();
    assert_eq!(serde_json::to_string(&q4_decoded).unwrap(), q4_json);
    let q4_expected = QE::StackValidation(Se::IllegalStep {
        kind: StackKind::Quartal,
        index: 1,
        semitones: 19,
    });
    assert!(matches!(
        &q4_decoded,
        HarmonizeError::QuartalOperation { position: 2, source } if source == &q4_expected
    ));
    let q4_source = q4_decoded.source().unwrap();
    assert_eq!(q4_source.downcast_ref::<QE>(), Some(&q4_expected));
    let q4_leaf = q4_source.source().unwrap();
    assert_eq!(
        q4_leaf.downcast_ref::<Se>(),
        Some(&Se::IllegalStep {
            kind: StackKind::Quartal,
            index: 1,
            semitones: 19,
        })
    );

    let projection = HarmonizeError::InvalidHarmonization {
        source: HarmonizationError::Projection {
            position: 4,
            source: Qe::DuplicatePitchClasses,
        },
    };
    let projection_json = serde_json::to_string(&projection).unwrap();
    let projection_decoded = serde_json::from_str::<HarmonizeError>(&projection_json).unwrap();
    assert_eq!(
        serde_json::to_string(&projection_decoded).unwrap(),
        projection_json
    );
    assert!(matches!(
        &projection_decoded,
        HarmonizeError::InvalidHarmonization {
            source: HarmonizationError::Projection {
                position: 4,
                source: Qe::DuplicatePitchClasses,
            }
        }
    ));
    let decoded_projection_source = projection_decoded.source().unwrap();
    let decoded_projection = decoded_projection_source
        .downcast_ref::<HarmonizationError>()
        .unwrap();
    assert!(matches!(
        decoded_projection,
        HarmonizationError::Projection {
            position: 4,
            source: Qe::DuplicatePitchClasses,
        }
    ));
    let decoded_projection_leaf = decoded_projection_source.source().unwrap();
    assert_eq!(
        decoded_projection_leaf.downcast_ref::<Qe>(),
        Some(&Qe::DuplicatePitchClasses)
    );

    round_trip!(HarmonizationError, HarmonizationError::EmptyProgression);
    round_trip!(
        HarmonizationError,
        HarmonizationError::Projection {
            position: 3,
            source: Qe::DuplicatePitchClasses,
        }
    );
    round_trip!(
        HarmonizationError,
        HarmonizationError::NotOthChord { position: 1 }
    );
    round_trip!(
        HarmonizationError,
        HarmonizationError::MovementOverflow { position: 2 }
    );

    let harmonize_variants = vec![
        HarmonizeError::EmptyMelody,
        HarmonizeError::InvalidPitchClass(12),
        HarmonizeError::InvalidMidiPitch {
            position: 1,
            pitch: 128,
        },
        HarmonizeError::TargetMidiOutOfRange {
            position: 2,
            target_midi: -1,
        },
        HarmonizeError::CandidatePitchClassMismatch {
            position: 3,
            target_midi: 69,
            actual_top_pitch_class: 8,
        },
        q_operation,
        q4_operation,
        projection,
        HarmonizeError::NoCandidatesForPosition {
            position: 5,
            top_midi: 14,
        },
    ];
    for value in harmonize_variants {
        let json = serde_json::to_string(&value).unwrap();
        let decoded = serde_json::from_str::<HarmonizeError>(&json).unwrap();
        assert_eq!(serde_json::to_string(&decoded).unwrap(), json);
    }
}
#[test]
fn harmonization_contract_test_errors_compose_through_standard_boxed_error() {
    fn boxed_success() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let _ = harmonize_melody(
            MelodyInput::Pitches(vec![72]),
            HarmonizeOptions {
                k: 0,
                ..Default::default()
            },
        )?;
        Ok(())
    }
    fn boxed_invalid_raw() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let _ = harmonize_melody(
            MelodyInput::Pitches(vec![128]),
            HarmonizeOptions {
                k: 0,
                ..Default::default()
            },
        )?;
        Ok(())
    }

    boxed_success().unwrap();
    let error = boxed_invalid_raw().unwrap_err();
    let harmonize_error = error.downcast_ref::<HarmonizeError>().unwrap();
    assert!(matches!(
        harmonize_error,
        HarmonizeError::InvalidMidiPitch {
            position: 0,
            pitch: 128,
        }
    ));
}
