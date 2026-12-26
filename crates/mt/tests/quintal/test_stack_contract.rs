use theory::quartal::{
    from_stacked_fourths, from_stacked_fourths_voiced, quartal_root, t_quartal, QuartalError,
    QuartalVoicedChord,
};
use theory::quintal::{
    enumerate_all, inversion_cycle, quintal_root, t1, t_minus1, BaseSpace, PcChord, PcStack,
    QuintalError, StackError, StackKind, VoicedChord,
};

extern crate music_comp_mt as theory;

fn oracle_stack(mut pcs: [u8; 4], kind: StackKind) -> Option<[u8; 4]> {
    pcs.sort_unstable();
    let mut walks = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    if a == b || a == c || a == d || b == c || b == d || c == d {
                        continue;
                    }
                    let walk = [pcs[a], pcs[b], pcs[c], pcs[d]];
                    let legal = walk.windows(2).all(|pair| {
                        let step = (i16::from(pair[1]) - i16::from(pair[0])).rem_euclid(12) as u8;
                        match kind {
                            StackKind::Quintal => (6..=8).contains(&step),
                            StackKind::Quartal => (4..=6).contains(&step),
                        }
                    });
                    if legal {
                        walks.push(walk);
                    }
                }
            }
        }
    }
    walks.sort_unstable();
    walks.into_iter().next()
}

fn expected_physical(octave: i8, walk: [u8; 4]) -> [i32; 4] {
    let mut pitches = [0; 4];
    pitches[0] = 12 * (i32::from(octave) + 1) + i32::from(walk[0]);
    for index in 1..4 {
        let step = (i32::from(walk[index]) - i32::from(walk[index - 1])).rem_euclid(12);
        pitches[index] = pitches[index - 1] + step;
    }
    pitches
}

fn expected_historical_block_four(walk: [u8; 4]) -> [i32; 4] {
    let mut pitches = [0; 4];
    pitches[0] = 48 + i32::from(walk[0]);
    for index in 1..4 {
        let step = (i32::from(walk[index]) - i32::from(walk[index - 1])).rem_euclid(12);
        pitches[index] = pitches[index - 1] + step;
    }
    pitches
}

fn assert_quintal_domain_result(chord: &PcChord, octave: i8, expected: [i32; 4]) {
    let first_invalid = expected.iter().position(|pitch| !(0..=127).contains(pitch));
    match theory::quintal::quintal_root(chord, octave) {
        Ok(actual) => {
            assert_eq!(first_invalid, None, "expected {expected:?}");
            assert_eq!(actual.pitches().map(i32::from), expected);
        }
        Err(QuintalError::MidiPitchOutOfRange { voice, pitch }) => {
            let index = first_invalid.expect("only range failures are expected");
            assert_eq!(voice, index, "expected {expected:?}");
            assert_eq!(i32::from(pitch), expected[index], "expected {expected:?}");
        }
        Err(error) => panic!("unexpected quintal error at {octave}: {error:?}"),
    }
}

fn assert_quartal_domain_result(chord: &PcChord, octave: i8, expected: [i32; 4]) {
    let first_invalid = expected.iter().position(|pitch| !(0..=127).contains(pitch));
    match quartal_root(chord, octave) {
        Ok(actual) => {
            assert_eq!(first_invalid, None, "expected {expected:?}");
            assert_eq!(actual.pitches().map(i32::from), expected);
        }
        Err(QuartalError::MidiPitchOutOfRange { voice, pitch }) => {
            let index = first_invalid.expect("only range failures are expected");
            assert_eq!(voice, index, "expected {expected:?}");
            assert_eq!(i32::from(pitch), expected[index], "expected {expected:?}");
        }
        Err(error) => panic!("unexpected quartal error at {octave}: {error:?}"),
    }
}

#[test]
fn scientific_octave_contract_matches_independent_domain_oracle() {
    let space = BaseSpace::new();
    assert_eq!(space.chords().len(), 228);
    let mut observations = 0;
    for chord in space.chords() {
        let selected = oracle_stack(chord.pcs(), StackKind::Quintal)
            .expect("every BaseSpace chord has a legal quintal stack");
        let derived_quartal = [selected[3], selected[2], selected[1], selected[0]];
        assert_eq!(
            expected_physical(3, selected),
            expected_historical_block_four(selected),
            "scientific octave 3 preserves the historical block-4 quintal tuple"
        );
        assert_eq!(
            expected_physical(3, derived_quartal),
            expected_historical_block_four(derived_quartal),
            "scientific octave 3 preserves the historical block-4 quartal tuple"
        );
        for octave in -1..=9 {
            assert_quintal_domain_result(chord, octave, expected_physical(octave, selected));
            assert_quartal_domain_result(chord, octave, expected_physical(octave, derived_quartal));
            observations += 2;
        }
    }
    assert_eq!(observations, 5_016);
}

#[test]
fn scientific_octave_contract_cgda_signed_i8_sweep_and_first_invalid_order() {
    let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
    for octave in i8::MIN..=i8::MAX {
        let q5 = expected_physical(octave, [0, 7, 2, 9]);
        let q4 = expected_physical(octave, [9, 2, 7, 0]);
        assert_quintal_domain_result(&cgda, octave, q5);
        assert_quartal_domain_result(&cgda, octave, q4);
    }

    let illegal = PcChord::new([0, 1, 2, 3]).unwrap();
    for octave in [i8::MIN, i8::MAX] {
        assert_eq!(
            theory::quintal::quintal_root(&illegal, octave),
            Err(QuintalError::NoLegalStacking)
        );
        assert_eq!(
            quartal_root(&illegal, octave),
            Err(QuartalError::NoLegalStacking)
        );
    }
}

#[test]
fn exhaustive_stack_selection_matches_independent_495_set_oracle() {
    let mut q5 = 0;
    let mut q4 = 0;
    let mut distinct_dual_roots = 0;
    for a in 0..9 {
        for b in (a + 1)..10 {
            for c in (b + 1)..11 {
                for d in (c + 1)..12 {
                    let chord = PcChord::new([a, b, c, d]).unwrap();
                    let expected5 = oracle_stack([a, b, c, d], StackKind::Quintal);
                    let expected4 = oracle_stack([a, b, c, d], StackKind::Quartal);
                    assert_eq!(
                        chord
                            .quintal_stack()
                            .map(|s| s.pitch_classes_in_stack_order()),
                        expected5
                    );
                    assert_eq!(
                        chord
                            .quartal_stack()
                            .map(|s| s.pitch_classes_in_stack_order()),
                        expected4
                    );
                    if let Some(walk) = expected5 {
                        let rendered = walk.map(theory::quintal::pc_to_note_name).join("–");
                        assert_eq!(theory::quintal::render_chord_dashed(&chord), rendered);
                    }
                    if let Some(walk) = expected4 {
                        let rendered = walk.map(theory::quartal::pc_to_note_name).join("–");
                        assert_eq!(
                            theory::quartal::render_quartal_chord_dashed(&chord),
                            rendered
                        );
                    }
                    q5 += usize::from(expected5.is_some());
                    q4 += usize::from(expected4.is_some());
                    if let Some(stack) = chord.quintal_stack() {
                        let dual = stack.dual();
                        assert_eq!(dual.to_pc_chord(), chord);
                        assert_eq!(dual.dual(), stack);
                        if chord.quartal_stack() != Some(dual) {
                            distinct_dual_roots += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(q5, 228);
    assert_eq!(q4, 228);
    assert_eq!(distinct_dual_roots, 13);
    assert_eq!(enumerate_all().len(), 228);
}

#[test]
fn stack_order_and_set_order_are_separate() {
    let chord = PcChord::new([0, 2, 7, 9]).unwrap();
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9]).unwrap();
    assert_eq!(chord.pcs(), [0, 2, 7, 9]);
    assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
    assert_eq!(stack.to_pc_chord(), chord);
    let chord_notes: Vec<_> = stack
        .pitch_classes_in_stack_order()
        .into_iter()
        .map(theory::quintal::pc_to_note_name)
        .collect();
    assert_eq!(chord_notes, ["C", "G", "D", "A"]);
    assert_eq!(
        PcStack::new(StackKind::Quintal, [0, 6, 1, 9])
            .unwrap()
            .dual()
            .intervals_upward_mod12(),
        [4, 5, 6]
    );
    assert_eq!(
        PcStack::from_intervals(StackKind::Quintal, 0, [7, 7, 8])
            .unwrap()
            .dual()
            .intervals_upward_mod12(),
        [4, 5, 5]
    );
}

#[test]
fn validation_order_and_raw_interval_errors_are_preserved() {
    assert_eq!(
        PcStack::new(StackKind::Quintal, [12, 12, 0, 0]),
        Err(StackError::PitchClassOutOfRange(12))
    );
    assert_eq!(
        PcStack::new(StackKind::Quintal, [0, 0, 7, 2]),
        Err(StackError::DuplicatePitchClasses)
    );
    assert!(matches!(
        PcStack::new(StackKind::Quintal, [0, 1, 2, 3]),
        Err(StackError::IllegalStep {
            index: 0,
            semitones: 1,
            ..
        })
    ));
    assert!(matches!(
        PcStack::from_intervals(StackKind::Quintal, 0, [19, 7, 7]),
        Err(StackError::IllegalStep {
            index: 0,
            semitones: 19,
            ..
        })
    ));
}

#[test]
fn quartal_error_conversions_preserve_source_and_legacy_precedence() {
    let stack_error = StackError::IllegalStep {
        kind: StackKind::Quartal,
        index: 2,
        semitones: 19,
    };
    let converted = QuartalError::from(stack_error);
    assert_eq!(converted, QuartalError::StackValidation(stack_error));
    assert_eq!(
        std::error::Error::source(&converted)
            .unwrap()
            .downcast_ref::<StackError>(),
        Some(&stack_error)
    );
    assert_eq!(
        QuartalError::from(QuintalError::WrongCardinality(2)),
        QuartalError::WrongCardinality(2)
    );

    assert_eq!(
        from_stacked_fourths(12, &[3]),
        Err(QuartalError::PitchClassOutOfRange(12))
    );
    assert_eq!(
        from_stacked_fourths(0, &[3]),
        Err(QuartalError::WrongIntervalCount(1))
    );
    assert_eq!(
        from_stacked_fourths(0, &[19, 5, 5]),
        Err(QuartalError::IllegalInterval(19))
    );
}

#[test]
fn physical_direction_is_not_stack_duality() {
    let vc = VoicedChord::new([48, 54, 61, 69]).unwrap();
    assert_eq!(vc.adjacent_intervals_upward(), [6, 7, 8]);
    assert_eq!(vc.pitch_classes_in_voice_order(), [0, 6, 1, 9]);
    assert_eq!(vc.pitches_descending(), [69, 61, 54, 48]);
    assert_eq!(vc.signed_intervals_descending(), [-8, -7, -6]);
    let modular_dual = PcStack::new(StackKind::Quintal, [0, 6, 1, 9])
        .unwrap()
        .dual();
    assert_eq!(modular_dual.intervals_upward_mod12(), [4, 5, 6]);
    assert_ne!(
        vc.signed_intervals_descending(),
        modular_dual.intervals_upward_mod12().map(i16::from)
    );

    let qvc = QuartalVoicedChord::new([48, 54, 61, 69]).unwrap();
    assert_eq!(qvc.adjacent_intervals_upward(), [6, 7, 8]);
}

#[test]
fn native_fourth_and_nonroot_fiber_values_remain_physical_carriers() {
    let native = from_stacked_fourths_voiced(48, &[4, 5, 6]).unwrap();
    assert_eq!(native.pitches(), [48, 52, 57, 63]);
    assert_eq!(native.adjacent_intervals_upward(), [4, 5, 6]);

    let root = from_stacked_fourths_voiced(57, &[5, 5, 5]).unwrap();
    let nonroot = t_quartal(&root).unwrap();
    assert_eq!(root.pitches(), [57, 62, 67, 72]);
    assert_eq!(nonroot.pitches(), [55, 60, 62, 69]);
    assert_eq!(nonroot.adjacent_intervals_upward(), [5, 2, 7]);
}

#[test]
fn checked_storage_keeps_repeated_pitch_classes_physical_only() {
    assert_eq!(PcChord::new([9, 0, 7, 2]).unwrap().pcs(), [0, 2, 7, 9]);
    assert_eq!(
        PcChord::new([0, 0, 7, 9]),
        Err(QuintalError::DuplicatePitchClasses)
    );
    assert!(VoicedChord::new([0, 1, 126, 127]).is_ok());
    assert!(matches!(
        VoicedChord::new([0, 1, 2, 128]),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 3,
            pitch: 128
        })
    ));
    assert_eq!(
        VoicedChord::new([128, 0, 2, 3]),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: 128,
        })
    );
    assert_eq!(
        QuartalVoicedChord::new([128, 0, 2, 3]),
        Err(QuartalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: 128,
        })
    );
    let physical = VoicedChord::new([0, 12, 24, 36]).unwrap();
    assert_eq!(
        physical.to_pc_chord(),
        Err(QuintalError::DuplicatePitchClasses)
    );
    assert_eq!(
        theory::quintal::chord_scale(&physical),
        Err(QuintalError::DuplicatePitchClasses)
    );
}

#[test]
fn native_quartal_pc_and_physical_constructors_keep_distinct_contracts() {
    assert_eq!(
        from_stacked_fourths(0, &[6, 6, 6]),
        Err(QuartalError::DuplicatePitchClasses)
    );
    let physical = from_stacked_fourths_voiced(48, &[6, 6, 6]).unwrap();
    assert_eq!(physical.pitches(), [48, 54, 60, 66]);
    assert_eq!(
        physical.to_pc_chord(),
        Err(QuartalError::DuplicatePitchClasses)
    );
    assert_eq!(
        from_stacked_fourths_voiced(120, &[5, 5, 5]),
        Err(QuartalError::MidiPitchOutOfRange {
            voice: 2,
            pitch: 130
        })
    );
}

#[test]
fn finite_fiber_operations_report_exact_range_and_preserve_input() {
    let low = VoicedChord::new([0, 7, 14, 21]).unwrap();
    let low_before = low;
    assert_eq!(
        t_minus1(&low),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: -3
        })
    );
    assert_eq!(low, low_before);
    let high = VoicedChord::new([120, 122, 124, 126]).unwrap();
    let before = high;
    assert_eq!(
        inversion_cycle(&high),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 3,
            pitch: 132
        })
    );
    assert_eq!(high, before);
    assert_eq!(
        t1(&VoicedChord::new([48, 55, 62, 69]).unwrap())
            .unwrap()
            .pitches(),
        [50, 57, 67, 72]
    );
}

#[test]
fn modular_transforms_normalize_every_u8_input() {
    let chord = PcChord::new([0, 2, 7, 9]).unwrap();
    let complement_oracle = |n: u8| (-i16::from(n)).rem_euclid(12) as u8;
    for n in 0..=u8::MAX {
        let expected = chord.pcs().map(|pc| (pc + n % 12) % 12);
        let mut expected = expected;
        expected.sort_unstable();
        assert_eq!(theory::quintal::transpose(&chord, n).pcs(), expected);
        let complement = theory::quartal::quintal_to_quartal_interval(n);
        assert_eq!(complement, complement_oracle(n));
        assert_eq!(
            theory::quartal::quartal_to_quintal_interval(n),
            complement_oracle(n)
        );
        assert_eq!(
            theory::quartal::quartal_to_quintal_interval(complement),
            n % 12
        );
        let reflected = chord.pcs().map(|pc| (12 - pc % 12 + n % 12) % 12);
        let mut reflected = reflected;
        reflected.sort_unstable();
        assert_eq!(
            theory::quintal::invert_transpose(&chord, n).pcs(),
            reflected
        );

        let raw = theory::quintal::IntervalStructure(n, 17, u8::MAX - n);
        let quartal = theory::quartal::quintal_to_quartal_structure(&raw);
        assert_eq!(
            quartal.intervals(),
            [
                complement_oracle(u8::MAX - n),
                complement_oracle(17),
                complement_oracle(n),
            ]
        );
        let round_trip = theory::quartal::quartal_to_quintal_structure(&quartal);
        assert_eq!(
            round_trip,
            theory::quintal::IntervalStructure(n % 12, 5, (u8::MAX - n) % 12)
        );
    }
    assert_eq!(theory::quartal::quintal_to_quartal_interval(13), 11);
    assert_eq!(theory::quartal::quartal_to_quintal_interval(13), 11);
    assert_eq!(theory::quartal::quintal_to_quartal_interval(255), 9);
    assert_eq!(theory::quartal::quartal_to_quintal_interval(255), 9);
}

#[test]
fn root_factories_report_exact_high_register_errors() {
    let chord = PcChord::new([0, 2, 7, 9]).unwrap();
    assert_eq!(
        quintal_root(&chord, 21),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: 264,
        })
    );
    assert_eq!(
        from_stacked_fourths_voiced(250, &[5, 5, 5]),
        Err(theory::quartal::QuartalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: 250,
        })
    );
    assert_eq!(
        from_stacked_fourths_voiced(120, &[5, 5, 5]),
        Err(theory::quartal::QuartalError::MidiPitchOutOfRange {
            voice: 2,
            pitch: 130,
        })
    );
}

#[test]
fn scientific_octave_contract_raw_midi_constructor_stays_absolute() {
    for root in 0u8..=127 {
        let expected = [
            i16::from(root),
            i16::from(root) + 5,
            i16::from(root) + 10,
            i16::from(root) + 15,
        ];
        let first_invalid = expected.iter().position(|pitch| !(0..=127).contains(pitch));
        match from_stacked_fourths_voiced(root, &[5, 5, 5]) {
            Ok(actual) => {
                assert_eq!(first_invalid, None);
                assert_eq!(actual.pitches().map(i16::from), expected);
            }
            Err(QuartalError::MidiPitchOutOfRange { voice, pitch }) => {
                let index = first_invalid.expect("only range failures are expected");
                assert_eq!(voice, index);
                assert_eq!(pitch, expected[index]);
            }
            Err(error) => panic!("unexpected absolute-MIDI error: {error:?}"),
        }
    }
    assert_eq!(
        from_stacked_fourths_voiced(57, &[5, 5, 5])
            .unwrap()
            .pitches(),
        [57, 62, 67, 72]
    );
}

#[cfg(feature = "serde")]
#[test]
fn semantic_serde_keeps_shapes_and_checks_derived_facts() {
    let pc: PcChord = serde_json::from_str(r#"{"pcs":[9,0,7,2]}"#).unwrap();
    assert_eq!(pc.pcs(), [0, 2, 7, 9]);
    assert_eq!(
        serde_json::to_value(pc).unwrap(),
        serde_json::json!({"pcs":[0,2,7,9]})
    );
    assert!(serde_json::from_str::<PcChord>(r#"{"pcs":[0,0,7,9]}"#).is_err());
    assert!(serde_json::from_str::<PcChord>(r#"{"pcs":[0,2,7,9],"extra":1}"#).is_err());

    let voice: VoicedChord = serde_json::from_str(r#"{"pitches":[0,12,24,36]}"#).unwrap();
    assert_eq!(voice.pitches(), [0, 12, 24, 36]);
    assert!(serde_json::from_str::<VoicedChord>(r#"{"pitches":[0,2,1,3]}"#).is_err());
    assert!(serde_json::from_str::<VoicedChord>(r#"{"pitches":[0,1,2,128]}"#).is_err());

    let scale = theory::quintal::ChordScale::new([0, 2, 7, 9]).unwrap();
    let scale_json = serde_json::to_value(scale).unwrap();
    assert_eq!(
        serde_json::from_value::<theory::quintal::ChordScale>(scale_json.clone()).unwrap(),
        scale
    );
    assert!(serde_json::from_value::<theory::quintal::ChordScale>(
        serde_json::json!({"pcs":[0,2,7,9],"steps":[2,5,2,2]})
    )
    .is_err());
    assert!(
        serde_json::from_value::<QuartalVoicedChord>(serde_json::json!({"pitches":[0,2,1,3]}))
            .is_err()
    );
}

#[cfg(feature = "serde")]
#[test]
fn serde_preserves_stack_order_and_validates_payloads() {
    let value = PcStack::new(StackKind::Quintal, [0, 7, 2, 9]).unwrap();
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(
        json,
        r#"{"kind":"quintal","pitch_classes_in_stack_order":[0,7,2,9]}"#
    );
    assert_eq!(serde_json::from_str::<PcStack>(&json).unwrap(), value);

    let quintal = PcStack::from_intervals(StackKind::Quintal, 2, [6, 7, 8]).unwrap();
    assert_eq!(quintal.pitch_classes_in_stack_order(), [2, 8, 3, 11]);
    let quintal_json = serde_json::to_value(quintal).unwrap();
    assert_eq!(
        quintal_json,
        serde_json::json!({
            "kind": "quintal",
            "pitch_classes_in_stack_order": [2, 8, 3, 11]
        })
    );
    assert_eq!(
        serde_json::from_value::<PcStack>(quintal_json).unwrap(),
        quintal
    );

    let quartal = PcStack::new(StackKind::Quartal, [11, 3, 8, 2]).unwrap();
    assert_eq!(quartal.intervals_upward_mod12(), [4, 5, 6]);
    let quartal_json = serde_json::to_value(quartal).unwrap();
    assert_eq!(
        quartal_json,
        serde_json::json!({
            "kind": "quartal",
            "pitch_classes_in_stack_order": [11, 3, 8, 2]
        })
    );
    assert_eq!(
        serde_json::from_value::<PcStack>(quartal_json).unwrap(),
        quartal
    );

    for invalid in [
        r#"{"kind":"bad","pitch_classes_in_stack_order":[0,7,2,9]}"#,
        r#"{"kind":"quintal","pitch_classes_in_stack_order":[0,7,2]}"#,
        r#"{"kind":"quintal","pitch_classes_in_stack_order":[0,7,2,12]}"#,
        r#"{"kind":"quintal","pitch_classes_in_stack_order":[0,7,0,9]}"#,
        r#"{"kind":"quintal","pitch_classes_in_stack_order":[0,1,2,3]}"#,
        r#"{"kind":"quintal","pitch_classes_in_stack_order":[0,7,2,9],"extra":1}"#,
    ] {
        assert!(
            serde_json::from_str::<PcStack>(invalid).is_err(),
            "accepted {invalid}"
        );
    }
}

#[test]
fn directed_selection_keeps_independent_quartal_choice() {
    let chord = PcChord::new([0, 1, 6, 7]).unwrap();
    let quintal = chord.quintal_stack().unwrap();
    let quartal = chord.quartal_stack().unwrap();
    assert_eq!(quintal.pitch_classes_in_stack_order(), [0, 6, 1, 7]);
    assert_eq!(quartal.pitch_classes_in_stack_order(), [1, 7, 0, 6]);
    assert_eq!(quintal.dual().pitch_classes_in_stack_order(), [7, 1, 6, 0]);
    assert_ne!(quartal, quintal.dual());
}

#[test]
fn inversion_errors_follow_required_upward_states_first() {
    let chord = VoicedChord::new([0, 1, 126, 127]).unwrap();
    assert_eq!(
        theory::quintal::t1_reversal_equivalence(&chord),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 3,
            pitch: 132
        })
    );
    assert_eq!(
        t_minus1(&chord),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: -5
        })
    );
    let duplicate = VoicedChord::new([0, 12, 13, 14]).unwrap();
    assert_eq!(
        inversion_cycle(&duplicate),
        Err(QuintalError::DuplicatePitchClasses)
    );
}

#[test]
fn cycle_requires_three_destinations_only() {
    let chord = VoicedChord::new([96, 103, 110, 117]).unwrap();
    let cycle = inversion_cycle(&chord).unwrap();
    assert_eq!(cycle[3].pitches(), [105, 110, 120, 127]);
    assert_eq!(
        t1(&cycle[3]),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 3,
            pitch: 129
        })
    );
}
