use music_comp_mt::oth::OthSymbol;
use music_comp_mt::quartal::{self, QuartalError, QuartalIntervalStructure};
use music_comp_mt::quintal::{self, IntervalStructure, PcChord, PcStack, StackError, StackKind};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn all_recipes_and_independent_selections() {
    let mut families = [BTreeMap::<[u8; 4], Vec<[u8; 4]>>::new(), BTreeMap::new()];
    for (family, kind, low) in [(0, StackKind::Quintal, 6_u8), (1, StackKind::Quartal, 4)] {
        for root in 0..12 {
            for a in low..=low + 2 {
                for b in low..=low + 2 {
                    for c in low..=low + 2 {
                        let ordered = [
                            root,
                            (root + a) % 12,
                            (root + a + b) % 12,
                            (root + a + b + c) % 12,
                        ];
                        let distinct = ordered.iter().collect::<BTreeSet<_>>().len() == 4;
                        let result = PcStack::from_intervals(kind, root, [a, b, c]);
                        assert_eq!(result.is_ok(), distinct);
                        if distinct {
                            let stack = result.unwrap();
                            assert_eq!(stack.pitch_classes_in_stack_order(), ordered);
                            let mut set = ordered;
                            set.sort_unstable();
                            families[family].entry(set).or_default().push(ordered);
                            assert_eq!(stack.dual().dual(), stack);
                        }
                    }
                }
            }
        }
        assert_eq!(families[family].values().map(Vec::len).sum::<usize>(), 252);
        assert_eq!(
            families[family].values().filter(|v| v.len() == 1).count(),
            204
        );
        assert_eq!(
            families[family].values().filter(|v| v.len() == 2).count(),
            24
        );
    }
    let mut differences = 0;
    let mut tetrachords = 0;
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    tetrachords += 1;
                    let chord = PcChord::new([a, b, c, d]).unwrap();
                    let expected = |family: usize| {
                        families[family]
                            .get(&[a, b, c, d])
                            .and_then(|orders| orders.iter().min())
                            .copied()
                    };
                    let q = chord
                        .quintal_stack()
                        .map(|s| s.pitch_classes_in_stack_order());
                    let t = chord
                        .quartal_stack()
                        .map(|s| s.pitch_classes_in_stack_order());
                    assert_eq!(q, expected(0));
                    assert_eq!(t, expected(1));
                    if let Some(q) = q {
                        let mut reversed = q;
                        reversed.reverse();
                        assert_eq!(
                            chord
                                .quartal_stack_from_quintal()
                                .unwrap()
                                .pitch_classes_in_stack_order(),
                            reversed
                        );
                        differences += usize::from(Some(reversed) != t);
                    }
                }
            }
        }
    }
    assert_eq!(tetrachords, 495);
    assert_eq!(differences, 13);
}

#[test]
fn raw_errors_and_distinct_reversal() {
    assert_eq!(
        PcStack::from_intervals(StackKind::Quartal, 255, [0, 0, 0]),
        Err(StackError::PitchClassOutOfRange(255))
    );
    assert_eq!(
        PcStack::new(StackKind::Quartal, [0, 0, 12, 1]),
        Err(StackError::PitchClassOutOfRange(12))
    );
    assert_eq!(
        PcStack::new(StackKind::Quartal, [0, 0, 1, 2]),
        Err(StackError::DuplicatePitchClasses)
    );
    assert_eq!(
        quartal::from_stacked_fourths(0, &[4, 4, 4]),
        Err(QuartalError::DuplicatePitchClasses)
    );
    assert_eq!(
        quartal::from_stacked_fourths(255, &[]),
        Err(QuartalError::PitchClassOutOfRange(255))
    );
    assert_eq!(
        quartal::from_stacked_fourths(0, &[255]),
        Err(QuartalError::WrongIntervalCount(1))
    );
    assert_eq!(
        quartal::from_stacked_fourths(0, &[5, 255, 5]),
        Err(QuartalError::IllegalInterval(255))
    );
    for raw in 0..=255_u8 {
        assert_eq!(
            quartal::quintal_to_quartal_interval(raw),
            (12 - raw % 12) % 12
        );
        assert_eq!(
            quartal::quartal_to_quintal_interval(raw),
            (12 - raw % 12) % 12
        );
    }
    let raw = IntervalStructure(255, 12, 0);
    assert_eq!(
        quintal::reverse_interval_structure(&raw),
        IntervalStructure(0, 12, 255)
    );
    assert_eq!(
        quartal::quintal_to_quartal_structure(&raw),
        QuartalIntervalStructure(0, 0, 9)
    );
}

#[test]
fn altered_names_round_trip_with_interior_zero_displacements() {
    for (kind, low) in [(StackKind::Quintal, 6), (StackKind::Quartal, 4)] {
        for root in 0..12 {
            for a in low..=low + 2 {
                for b in low..=low + 2 {
                    for c in low..=low + 2 {
                        if let Ok(stack) = PcStack::from_intervals(kind, root, [a, b, c]) {
                            let name = OthSymbol::from(stack);
                            let parsed: OthSymbol = name.ascii().parse().unwrap();
                            assert_eq!(parsed.stack(), stack, "{}", name.ascii());
                            assert_eq!(parsed.ascii(), name.ascii());
                            for bass in stack.pitch_classes_in_stack_order() {
                                let named = name.with_bass(bass).unwrap();
                                let decoded: OthSymbol = named.ascii().parse().unwrap();
                                assert_eq!(decoded.stack(), stack);
                                assert_eq!(decoded.bass().as_u8(), bass);
                                assert_eq!(decoded.ascii(), named.ascii());
                            }
                        }
                    }
                }
            }
        }
    }
}
