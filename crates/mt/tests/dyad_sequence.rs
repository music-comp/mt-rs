use music_comp_mt::oth::{DyadEvent, DyadSequence, DyadSpace, PcDyad, SequenceError};
use music_comp_mt::quintal::enumerate_all;
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
};

fn sorted<T: Ord, const N: usize>(mut a: [T; N]) -> [T; N] {
    a.sort();
    a
}

fn dyad(a: u8, b: u8) -> PcDyad {
    PcDyad::new([a, b]).unwrap()
}

fn catalogue() -> BTreeMap<[[u8; 2]; 2], ([u8; 4], bool)> {
    enumerate_all()
        .into_iter()
        .map(|c| {
            let [a, b, c, d] = c.pcs();
            let pure = (0..12)
                .any(|r| sorted([r, (r + 7) % 12, (r + 14) % 12, (r + 21) % 12]) == [a, b, c, d]);
            (sorted([[a, c], [b, d]]), ([a, b, c, d], pure))
        })
        .collect()
}

#[test]
fn supplied_events_preserve_evidence_and_validate() {
    let cg = dyad(0, 7);
    let da = dyad(2, 9);
    let event = |dyad, span, part| DyadEvent { dyad, span, part };
    let events = vec![
        event(cg, Some(8..12), Some(9)),
        event(da, Some(4..9), Some(2)),
        event(cg, Some(12..15), Some(9)),
        event(da, None, None),
    ];
    let seq = DyadSequence::from_events(events.clone()).unwrap();
    assert_eq!(seq.events(), events);
    let space = DyadSpace::default();
    assert_eq!(space.analyse(&seq, [0, 1]).unwrap().overlap, Some(true));
    assert_eq!(space.analyse(&seq, [0, 2]).unwrap().overlap, Some(false));
    assert_eq!(space.analyse(&seq, [1, 3]).unwrap().overlap, None);
    assert_eq!(
        space.analyse(&seq, [3, 4]),
        Err(SequenceError::Index { index: 4, len: 4 })
    );
    assert_eq!(
        space.analyse(&seq, [9, 8]),
        Err(SequenceError::Index { index: 9, len: 4 })
    );
    assert_eq!(
        space.analyse(&seq, [2, 1]),
        Err(SequenceError::Order { indices: [2, 1] })
    );
    assert_eq!(
        space.analyse(&seq, [1, 1]),
        Err(SequenceError::Order { indices: [1, 1] })
    );
    assert_eq!(space.implied_chords(&seq).len(), 3);
    assert_eq!(
        space.at_stride(&seq, NonZeroUsize::new(2).unwrap()).len(),
        2
    );
    assert!(space.at_stride(&seq, NonZeroUsize::MAX).is_empty());
    assert!(space.within_gap(&seq, 0).is_empty());
    assert_eq!(space.within_gap(&seq, usize::MAX).len(), 6);
    for span in [3..3, std::ops::Range { start: 5, end: 2 }] {
        let input = [event(cg, None, None), event(da, Some(span), None)];
        assert_eq!(
            DyadSequence::from_events(input),
            Err(SequenceError::InvalidSpan { index: 1 })
        );
    }
    let mut calls = 0;
    let iter = std::iter::from_fn(|| {
        calls += 1;
        assert!(calls <= 2);
        Some(event(cg, if calls == 2 { Some(1..1) } else { None }, None))
    });
    assert!(DyadSequence::from_events(iter).is_err());
    assert_eq!(calls, 2);
}

#[test]
fn all_ordered_vertex_comparisons_and_connectors_match_catalogue() {
    let space = DyadSpace::default();
    let cat = catalogue();
    assert_eq!(cat.len(), 228);
    let vertices = space.dyads();
    assert_eq!(vertices.len(), 30);
    for &a in vertices {
        let parents = space.parents(a);
        let mut expected_parents: Vec<_> = vertices
            .iter()
            .filter_map(|&b| {
                cat.get(&sorted([a.pcs(), b.pcs()]))
                    .map(|(_, pure)| (b, *pure))
            })
            .collect();
        expected_parents.sort_by_key(|(_, pure)| !pure);
        assert_eq!(parents.len(), expected_parents.len());
        for (p, (b, _)) in parents.iter().zip(expected_parents) {
            assert_eq!(
                p.stack().to_pc_chord().pcs(),
                cat[&sorted([a.pcs(), b.pcs()])].0
            );
        }
        for &b in vertices {
            let seq = DyadSequence::new([a, a, b, b]);
            let reading = space.analyse(&seq, [0, 3]).unwrap();
            let edge = cat.get(&sorted([a.pcs(), b.pcs()]));
            assert_eq!(reading.chord.map(|c| c.pcs()), edge.map(|x| x.0));
            assert_eq!(reading.is_pure(), edge.is_some_and(|x| x.1));
            assert_eq!(reading.overlap, None);
            let connectors = space.connectors(&seq, [0, 3]).unwrap();
            let mut expected: Vec<_> = vertices
                .iter()
                .filter_map(|&c| {
                    let left = cat.get(&sorted([a.pcs(), c.pcs()]))?;
                    let right = cat.get(&sorted([b.pcs(), c.pcs()]))?;
                    Some((
                        c,
                        left.0,
                        right.0,
                        usize::from(left.1) + usize::from(right.1),
                    ))
                })
                .collect();
            expected.sort_by_key(|x| std::cmp::Reverse(x.3));
            assert_eq!(connectors.len(), expected.len());
            for (got, (c, left, right, _)) in connectors.iter().zip(expected) {
                assert_eq!(got.lineage.shared, c.pcs());
                assert_eq!(
                    got.lineage.parents.map(|p| p.stack().to_pc_chord().pcs()),
                    [left, right]
                );
                let between: Vec<_> = [(1, a), (2, b)]
                    .into_iter()
                    .filter_map(|(i, d)| (d == c).then_some(i))
                    .collect();
                assert_eq!(got.between, between);
            }
        }
    }
}

#[test]
fn finite_and_cyclic_generators_preserve_positions() {
    let space = DyadSpace::default();
    let cat = catalogue();
    for step in [5u8, 7] {
        for root in 0..12 {
            let pitches: Vec<_> = (0..12).map(|i| (root + i * step) % 12).collect();
            let frames = space.cyclic_reading_frames(&pitches).unwrap();
            assert_eq!(frames.len(), 2);
            for (offset, frame) in frames.iter().enumerate() {
                assert_eq!(frame.pairs.len(), 6);
                assert_eq!(frame.chords.len(), 6);
                assert!(frame.leftovers.is_empty());
                for (j, pair) in frame.pairs.iter().enumerate() {
                    let i = offset + 2 * j;
                    assert_eq!(pair.indices, [i, (i + 1) % 12]);
                    assert_eq!(pair.dyad, dyad(pitches[i], pitches[(i + 1) % 12]));
                    let next = frame.pairs[(j + 1) % 6].dyad;
                    let expected = cat.get(&sorted([pair.dyad.pcs(), next.pcs()])).map(|v| v.0);
                    assert_eq!(frame.chords[j].map(|c| c.pcs()), expected);
                    assert!(cat[&sorted([pair.dyad.pcs(), next.pcs()])].1);
                }
            }
            let short = space.reading_frames(&pitches[..7]).unwrap();
            assert_eq!(short[0].leftovers, [6]);
            assert_eq!(short[1].leftovers, [0]);
            for frame in short {
                assert_eq!(frame.pairs.len(), 3);
                assert_eq!(frame.chords.len(), 2);
                assert!(frame.chords.iter().all(Option::is_some));
            }
        }
    }
    assert_eq!(space.reading_frames(&[]).unwrap().len(), 2);
    assert_eq!(space.reading_frames(&[0]).unwrap()[0].leftovers, [0]);
    assert!(space.cyclic_reading_frames(&[]).unwrap().is_empty());
    assert_eq!(
        space.reading_frames(&[0, 7, 14]),
        Err(SequenceError::Pitch {
            index: 2,
            value: 14
        })
    );
    assert_eq!(
        space.cyclic_reading_frames(&[0]),
        Err(SequenceError::Pair { indices: [0, 0] })
    );
    assert_eq!(
        space.reading_frames(&[0, 0]),
        Err(SequenceError::Pair { indices: [0, 1] })
    );
    let odd = space.cyclic_reading_frames(&[0, 4, 8]).unwrap();
    assert_eq!(odd.len(), 1);
    assert_eq!(
        odd[0].pairs.iter().map(|p| p.indices).collect::<Vec<_>>(),
        [[0, 1], [2, 0], [1, 2]]
    );
    assert_eq!(odd[0].chords.len(), 3);
    assert!(odd[0].chords.iter().all(Option::is_none));
    let singleton = space.cyclic_reading_frames(&[0, 7]).unwrap();
    assert_eq!(singleton.len(), 2);
    assert!(singleton.iter().all(|f| f.chords == [None]));
    let _: BTreeSet<_> = space.dyads().iter().collect();
}

#[test]
fn landmarks_and_six_event_study_keep_generated_notes_out() {
    let space = DyadSpace::default();
    let stack = [0, 7, 2, 9, 4, 11, 6];
    let frames = space.reading_frames(&stack).unwrap();
    assert_eq!(frames[0].leftovers, [6]);
    assert_eq!(frames[1].leftovers, [0]);
    let moving = [dyad(2, 9), dyad(9, 4), dyad(4, 11), dyad(11, 6)];
    let seq = DyadSequence::new(moving);
    assert!(space.implied_chords(&seq).iter().all(|r| r.chord.is_none()));
    assert!(space
        .at_stride(&seq, NonZeroUsize::new(2).unwrap())
        .iter()
        .all(|r| r.is_pure()));
    let cg = dyad(0, 7);
    let vertical: Vec<_> = moving
        .into_iter()
        .map(|d| {
            let s = DyadSequence::new([cg, d]);
            space.analyse(&s, [0, 1]).unwrap()
        })
        .collect();
    assert!(vertical[0].is_pure());
    assert!(vertical[1].chord.is_some() && !vertical[1].is_pure());
    assert!(vertical[2].chord.is_none());
    assert!(vertical[3].chord.is_some() && !vertical[3].is_pure());
    let study = DyadSequence::new([
        cg,
        dyad(7, 2),
        dyad(9, 4),
        dyad(4, 11),
        dyad(11, 6),
        dyad(2, 9),
    ]);
    let readings = space.within_gap(&study, usize::MAX);
    assert_eq!(readings.len(), 15);
    let pure: Vec<_> = readings
        .iter()
        .filter(|r| r.is_pure())
        .map(|r| r.indices)
        .collect();
    assert_eq!(pure, [[0, 5], [1, 2], [2, 4], [3, 5]]);
    let absent = DyadSequence::new([cg, dyad(4, 11), dyad(2, 9)]);
    let present = DyadSequence::new([cg, dyad(2, 9), dyad(2, 9), dyad(4, 11)]);
    let before = space.connectors(&absent, [0, 1]).unwrap();
    let after = space.connectors(&present, [0, 3]).unwrap();
    assert_eq!(before.len(), 7);
    assert!(before
        .iter()
        .find(|c| c.lineage.shared == [2, 9])
        .unwrap()
        .between
        .is_empty());
    assert_eq!(
        after
            .iter()
            .find(|c| c.lineage.shared == [2, 9])
            .unwrap()
            .between,
        [1, 2]
    );
}
