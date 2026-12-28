//! Derive the reference population with pre-Arc03 calls. Then compare every MIDI tetrad.
use music_comp_mt::{
    oth::{ChordAction, OthSymbol, VoicingSpace},
    quintal::{PcStack, StackKind, VoicedChord},
    scale::RegisteredScale,
};
use std::collections::BTreeMap;
fn normalize(row: [u8; 4]) -> [u8; 4] {
    row.map(|x| x - 12 * (row[0] / 12))
}
fn main() {
    let chords = ChordAction::catalogue();
    let mut states = BTreeMap::new();
    let mut choice = [0; 4];
    for c in &chords {
        let a = c.quintal_stack().unwrap();
        let b = a.dual();
        let independent = c.quartal_stack().unwrap();
        let scale = RegisteredScale::new(c.pcs(), c.pcs()[0] as i64).unwrap();
        for s in [a, b] {
            let v = OthSymbol::from(s).voicing(3).unwrap();
            for r in 0..4 {
                let physical = scale.shift_chord(&v, r).unwrap().pitches();
                assert!(states.insert(normalize(physical), (s, r)).is_none());
            }
        }
        let row = OthSymbol::from(independent).voicing(3).unwrap().pitches();
        let &(stack, rank) = states.get(&normalize(row)).unwrap();
        assert_eq!(stack, b);
        choice[rank as usize] += 1;
        if b != independent {
            println!(
                "{:?}   {}  →  {}   successor +{}   predecessor +{}",
                c.pcs(),
                OthSymbol::from(b),
                OthSymbol::from(independent),
                rank,
                4 - rank
            );
        }
    }
    println!(
        "{} unique states, independent quartal roots by successor rank {choice:?}",
        states.len()
    );
    assert_eq!(states.len(), 1824);
    assert_eq!(choice, [215, 2, 9, 2]);
    let space = VoicingSpace::new();
    let mut count = BTreeMap::new();
    for k in [StackKind::Quintal, StackKind::Quartal] {
        let mut histogram = [0usize; 5];
        let mut ranks = [0usize; 4];
        let mut off = 0;
        for pc in 0..12u32.pow(4) {
            let row = [pc / 1728, pc / 144 % 12, pc / 12 % 12, pc % 12].map(|x| x as u8);
            let Ok(s) = PcStack::new(k, row) else {
                continue;
            };
            let p = OthSymbol::from(s).voicing(3).unwrap().pitches();
            match states.get(&normalize(p)) {
                Some(&(root, r)) => {
                    assert_eq!(root.kind(), k);
                    ranks[r as usize] += 1;
                    for octave in [i8::MIN, -1, 3, 8, i8::MAX] {
                        let origin = space.origin_from_stack(s, octave).unwrap();
                        let expected = p.map(|x| i64::from(x) + 12 * (i64::from(octave) - 3));
                        assert_eq!(origin.stack(), s);
                        assert_eq!(origin.pitches(), expected);
                        assert_eq!(origin.state().successor_rank(), r as u8);
                        assert_eq!(
                            space.realize(origin.state(), expected[0]).unwrap(),
                            expected
                        );
                    }
                }
                None => off += 1,
            };
            *count.entry(s.to_pc_chord().pcs()).or_insert(0usize) += 1;
        }
        for &n in count.values() {
            histogram[n] += 1;
        }
        println!(
            "{k:?}   chord counts by legal root count {histogram:?}, roots by successor rank {ranks:?}, outside {off}"
        );
        assert_eq!(histogram, [0, 204, 24, 0, 0]);
        assert_eq!(off, 0);
        assert_eq!(ranks, [228, 10, 12, 2]);
        count.clear();
    }

    let mut tested = 0;
    let mut hits = [0usize; 2];
    let mut legal = 0;
    let mut octave_placements = BTreeMap::new();
    // Compare every strictly ascending four-key tuple against the independently
    // listed 1,824 shapes in both families. A key occurs at most once.
    for a in 0..125u8 {
        for b in a + 1..126 {
            for c in b + 1..127 {
                for d in c + 1..128 {
                    let notes = [a, b, c, d];
                    let v = VoicedChord::new(notes).unwrap();
                    let expected = states.get(&normalize(notes));
                    let mut pcs = notes.map(|n| n % 12);
                    pcs.sort_unstable();
                    if chords.binary_search_by_key(&pcs, |x| x.pcs()).is_ok() {
                        legal += 1;
                    }
                    for (i, k) in [StackKind::Quintal, StackKind::Quartal]
                        .into_iter()
                        .enumerate()
                    {
                        let state = space.project(&v, k);
                        if let Some(&(s, r)) = expected.filter(|(s, _)| s.kind() == k) {
                            let state = state.unwrap();
                            assert_eq!(state.family(), k);
                            assert_eq!(state.successor_rank(), r as u8);
                            assert_eq!(space.project_chord(state).unwrap(), s.to_pc_chord());
                            assert_eq!(space.place(state, a).unwrap(), v);
                            *octave_placements.entry(normalize(notes)).or_insert(0usize) += 1;
                            hits[i] += 1;
                        } else {
                            assert!(state.is_err(), "unexpected acceptance {notes:?} {k:?}");
                        }
                    }
                    tested += 1;
                }
            }
        }
    }
    assert_eq!(tested, 10_668_000);
    assert_eq!(octave_placements.len(), 1824);
    assert_eq!(hits, [8132, 8588]);
    assert_eq!(legal, 2_944_777);
    // Derive every family directly from the ordered ladder of keys available
    // to its chord. This reference uses neither scalar stepping nor stack roots.
    let mut predicted = [0; 2];
    let mut exchanges = 0;
    let mut totals = BTreeMap::new();
    for &chord in &chords {
        let keys = (0u8..128)
            .filter(|x| chord.pcs().contains(&(x % 12)))
            .collect::<Vec<_>>();
        let n = keys.len();
        let mut counts = [0; 2];
        for (f, (kind, offsets)) in [
            (StackKind::Quintal, [0, 2, 5, 7]),
            (StackKind::Quartal, [0, 2, 3, 5]),
        ]
        .into_iter()
        .enumerate()
        {
            let mut by_bass = BTreeMap::new();
            for start in 0..n - offsets[3] {
                let row = offsets.map(|j| keys[start + j]);
                let state = space.project_registered(row.map(i64::from), kind).unwrap();
                assert_eq!(state.chord(), chord);
                assert_eq!(state.normalized(), normalize(row).map(i64::from));
                *by_bass.entry(normalize(row)).or_insert(0usize) += 1;
            }
            assert_eq!(by_bass.len(), 4);
            for (row, expected) in by_bass {
                assert_eq!(octave_placements[&row], expected);
                counts[f] += expected;
            }
            assert_eq!(counts[f], n - offsets[3]);
            predicted[f] += counts[f];
        }
        assert_eq!(counts[1], counts[0] + 2);
        for i in 0..n - 7 {
            let fifths = [0, 2, 5, 7].map(|d| keys[i + d]);
            let fourths = [0, 2, 3, 5].map(|d| keys[i + d]);
            let q = space
                .project_registered(fifths.map(i64::from), StackKind::Quintal)
                .unwrap();
            let r = space
                .project_registered(fourths.map(i64::from), StackKind::Quartal)
                .unwrap();
            assert_ne!(q, r);
            assert_eq!(fourths, [fifths[0], fifths[1], fifths[3] - 12, fifths[2]]);
            let scale = RegisteredScale::new(chord.pcs(), i64::from(fifths[0])).unwrap();
            for v in [2, 3] {
                assert_eq!(
                    scale.shift(i64::from(fifths[v]), -2).unwrap().coordinate,
                    i64::from(fourths[v])
                );
            }
            exchanges += 1;
        }
        *totals.entry(n).or_insert(0usize) += 1;
    }
    assert_eq!(hits, predicted);
    assert_eq!(exchanges, hits[0]);
    println!(
        "{exchanges} fixed-bass family exchanges preserve the lower dyad and lower the upper dyad by two degrees"
    );
    println!(
        "All 228 sets obey the two degree patterns. Set counts by available MIDI keys: {totals:?}"
    );
    let mut hist = BTreeMap::new();
    for n in octave_placements.values() {
        *hist.entry(*n).or_insert(0usize) += 1;
    }
    println!(
        "{tested} ascending MIDI tuples, {legal} on legal pitch sets, {} quintal and {} quartal placements; counts of shapes by number of placements {hist:?}",
        hits[0], hits[1]
    );
}
