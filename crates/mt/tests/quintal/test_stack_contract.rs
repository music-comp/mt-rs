use theory::quartal::{from_stacked_fourths_voiced, t_quartal, QuartalVoicedChord};
use theory::quintal::VoicedChord;
use theory::quintal::{enumerate_all, PcChord, PcStack, StackError, StackKind};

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
    let nonroot = t_quartal(&root);
    assert_eq!(root.pitches(), [57, 62, 67, 72]);
    assert_eq!(nonroot.pitches(), [55, 60, 62, 69]);
    assert_eq!(nonroot.adjacent_intervals_upward(), [5, 2, 7]);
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
