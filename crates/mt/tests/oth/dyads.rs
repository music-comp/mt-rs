use super::read_jazz;
use music_comp_mt::note::Pitch;
use music_comp_mt::oth::{Dyad, DyadLineage, DyadPair, OthReading, OthSymbol, SymbolError};
use music_comp_mt::quintal::{enumerate_all, PcChord, VoicedChord};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn spellings_and_explicit_pairs_round_trip() {
    for (text, name, notes) in [
        ("C[4 b2]", "C[4 ♭2]", ["C", "Fb"]),
        ("C[4]", "C[4]", ["C", "F"]),
        ("C[4 #2]", "C[4 ♯2]", ["C", "F#"]),
        ("C[5 b2]", "C[5 ♭2]", ["C", "Gb"]),
        ("Bb[5]", "B♭[5]", ["Bb", "F"]),
        ("C[5 #2]", "C[5 ♯2]", ["C", "G#"]),
    ] {
        let d: Dyad = text.parse().unwrap();
        assert_eq!(d.ascii(), text);
        assert_eq!(d.to_string(), name);
        assert_eq!(name.parse::<Dyad>().unwrap(), d);
        let written = notes.map(|p| Pitch::try_parse(p).unwrap());
        assert_eq!(d.pitches(), written);
        assert_eq!(Dyad::from_pitch_order(written).unwrap(), d);
    }
    let named: OthReading = " C[5] | D[5] ".parse().unwrap();
    assert_eq!(named.to_string(), "C[5]|D[5]");
    assert!(matches!(named, OthReading::Dyads(_)));
    for invalid in [
        "G[4]",
        "G[4]|B[4]|E[4]",
        "G[4]|C[5]",
        "C[4]|B#[5]",
        "G[4 #3]|B[4]",
        "G[4 b2 b2]|B[4]",
        "H[4]|B[4]",
        "G[3]|B[4]",
        "G[4]|B[4]/G",
    ] {
        assert!(invalid.parse::<OthReading>().is_err(), "{invalid}");
    }
}

#[test]
fn bar_38_and_the_ending_have_different_relationships_to_the_formal_space() {
    let bar: DyadPair = "G[4]|B[4]".parse().unwrap();
    let paths = bar.lineages();
    assert_eq!(
        paths.iter().map(|p| p.shared).collect::<Vec<_>>(),
        [[2, 9], [1, 8], [1, 9], [2, 8], [2, 10], [3, 9], [3, 10]]
    );
    assert_eq!(
        paths[0].parents.map(|s| s.open_dual().ascii()),
        ["A<4>", "B<4>"]
    );
    assert_eq!(bar.jazz(), "Cmaj7/G");
    assert_eq!("C[5]|E[5]".parse::<DyadPair>().unwrap().jazz(), "Cmaj7");
    assert!(OthSymbol::from_pitch_order(bar.pitches()).is_err());
    for midi in [[43, 48, 59, 64], [43, 48, 71, 76]] {
        let v = VoicedChord::new(midi).unwrap();
        assert_eq!(OthReading::try_from(v), Ok(OthReading::Dyads(bar)));
    }
    let wide = VoicedChord::new([43, 48, 59, 76]).unwrap();
    assert_eq!(OthReading::try_from(wide), Err(SymbolError::DyadSpacing));
    let ending: DyadPair = "C[5]|B[5]".parse().unwrap();
    assert_eq!(ending.jazz(), "Cmaj7(#11,no3)");
    let paths = ending.lineages();
    assert_eq!(
        paths.iter().map(|p| p.pure_count()).collect::<Vec<_>>(),
        [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        OthReading::from_pitch_order(ending.pitches())
            .unwrap()
            .to_string(),
        "G⟨4 ♯3 ♯4⟩/C"
    );
    let displaced = VoicedChord::new([48, 55, 71, 78]).unwrap();
    assert!(ending.check_spacing(displaced).is_ok());
    assert_eq!(
        OthReading::try_from(displaced),
        Err(SymbolError::OutsideCycle)
    );
}

fn sorted(mut pair: [u8; 2]) -> [u8; 2] {
    pair.sort_unstable();
    pair
}

#[test]
fn all_ordered_pairs_preserve_pitches_bass_and_formal_precedence() {
    let mut counts = [0; 3];
    for a in 0..12 {
        for b in 0..12 {
            for c in 0..12 {
                for d in 0..12 {
                    let pcs = [a, b, c, d];
                    let pitches = pcs.map(Pitch::from_u8);
                    let pair = DyadPair::from_pitch_order(pitches);
                    let reading = OthReading::from_pitch_order(pitches);
                    let Ok(set) = PcChord::new(pcs) else {
                        assert!(pair.is_err() && reading.is_err());
                        continue;
                    };
                    let valid = |x: u8, y: u8| (4..=8).contains(&((y + 12 - x) % 12));
                    if !valid(a, b) || !valid(c, d) {
                        assert!(pair.is_err() && reading.is_err());
                        continue;
                    }
                    let pair = pair.unwrap();
                    assert_eq!(pair.pitches().map(|p| p.as_u8()), pcs);
                    assert_eq!(pair.to_string().parse::<DyadPair>().unwrap(), pair);
                    assert_eq!(pair.ascii().parse::<DyadPair>().unwrap(), pair);
                    let (_, bass, tones) = read_jazz(&pair.jazz());
                    assert_eq!(bass, a);
                    assert_eq!(tones, set.pcs());
                    if let Ok(stack) = OthSymbol::from_pitch_order(pitches) {
                        assert_eq!(reading, Ok(OthReading::Stack(stack)));
                        counts[0] += 1;
                    } else {
                        assert_eq!(reading, Ok(OthReading::Dyads(pair)));
                        counts[if set.is_legal() { 1 } else { 2 }] += 1;
                    }
                }
            }
        }
    }
    assert_eq!(counts, [1824, 48 * 8, 39 * 8]);
}

#[test]
fn lineages_match_the_actual_stack_pairs_for_every_disjoint_combination() {
    // Build an independent index from the stacks, without the rank formula.
    let mut graph = BTreeMap::<_, BTreeMap<_, _>>::new();
    for chord in enumerate_all() {
        let stack = chord.quintal_stack().unwrap();
        let [a, b, c, d] = stack.pitch_classes_in_stack_order();
        let [x, y] = [sorted([a, b]), sorted([c, d])];
        graph.entry(x).or_default().insert(y, stack);
        graph.entry(y).or_default().insert(x, stack);
    }
    assert_eq!(graph.len(), 30);
    let mut total = 0;
    for (&x, xs) in &graph {
        let lower = Dyad::from_pitch_order(x.map(Pitch::from_u8)).unwrap();
        let parents = lower.parents();
        let stacks: BTreeSet<_> = parents.iter().map(|p| p.stack()).collect();
        assert_eq!(stacks, xs.values().copied().collect());
        assert!(parents
            .iter()
            .map(|s| s.natural_scale().is_none())
            .is_sorted());
        for (&y, ys) in &graph {
            if x >= y || x.iter().any(|p| y.contains(p)) {
                continue;
            }
            total += 1;
            let upper = Dyad::from_pitch_order(y.map(Pitch::from_u8)).unwrap();
            let pair = DyadPair::new(lower, upper).unwrap();
            let paths = pair.lineages();
            let common: BTreeSet<_> = xs.keys().filter(|k| ys.contains_key(*k)).copied().collect();
            assert_eq!(paths.len(), common.len());
            assert_eq!(
                paths.iter().map(|p| p.shared).collect::<BTreeSet<_>>(),
                common
            );
            assert!(paths
                .iter()
                .map(|p| (2 - p.pure_count(), p.shared))
                .is_sorted());
            for path in paths {
                assert_eq!(
                    path.parents.map(|p| p.stack()),
                    [xs[&path.shared], ys[&path.shared]]
                );
            }
        }
    }
    assert_eq!(total, 315);
}

#[test]
fn checked_pc_dyads_cover_every_byte_pair() {
    use music_comp_mt::oth::{DyadSpace, PcDyad};
    use music_comp_mt::quintal::QuintalError;

    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            let result = PcDyad::new([a, b]);
            let expected = if a > 11 || b > 11 {
                Err(SymbolError::Voice(QuintalError::PitchClassOutOfRange(
                    if a > 11 { a } else { b },
                )))
            } else if a == b {
                Err(SymbolError::Voice(QuintalError::DuplicatePitchClasses))
            } else {
                let gap = a.abs_diff(b);
                if (4..=8).contains(&gap) {
                    Ok(sorted([a, b]))
                } else {
                    Err(SymbolError::DyadStep(gap))
                }
            };
            assert_eq!(result.map(PcDyad::pcs), expected, "{a},{b}");
        }
    }
    let space = DyadSpace::new();
    assert_eq!(space.dyads().len(), 30);
    assert!(space.dyads().windows(2).all(|p| p[0] < p[1]));
    assert_eq!(space.dyads(), DyadSpace::default().dyads());
    for text in ["C[4]", "C[5]", "C[4 b2]", "C[4 #2]", "C[5 b2]", "C[5 #2]"] {
        let dyad: Dyad = text.parse().unwrap();
        let mut pcs = dyad.pitches().map(|p| p.as_u8());
        pcs.sort_unstable();
        assert_eq!(PcDyad::from(dyad).pcs(), pcs);
    }
}

#[test]
fn formal_space_and_ordered_queries_match_selected_stack_oracle() {
    use music_comp_mt::oth::{DyadSpace, PcDyad};
    let space = DyadSpace::new();
    let mut edges = BTreeMap::new();
    for chord in enumerate_all() {
        let stack = chord.quintal_stack().unwrap();
        let [a, b, c, d] = stack.pitch_classes_in_stack_order();
        let x = PcDyad::new([a, b]).unwrap();
        let y = PcDyad::new([c, d]).unwrap();
        assert!(edges
            .insert((x.min(y), x.max(y)), OthSymbol::from(stack))
            .is_none());
    }
    assert_eq!(edges.len(), 228);
    let edge = |x: PcDyad, y: PcDyad| edges.get(&(x.min(y), x.max(y))).copied();
    let pure = |s: OthSymbol| matches!(s.stack().intervals_upward_mod12(), [7, 7, 7] | [5, 5, 5]);
    let mut disjoint = [0; 3];
    let mut ordered_lineages = 0;
    for &x in space.dyads() {
        let neighbours: Vec<_> = space
            .dyads()
            .iter()
            .copied()
            .filter(|&y| edge(x, y).is_some())
            .collect();
        assert_eq!(space.neighbours(x), neighbours);
        assert_eq!(space.common_neighbours(x, x), neighbours);
        let degree = neighbours.len();
        let [a, b] = x.pcs();
        let expected_degree = match b - a {
            4 | 8 => 13,
            5 | 7 => 16,
            6 => 18,
            _ => unreachable!(),
        };
        assert_eq!(degree, expected_degree, "{x:?}");
        let lower = Dyad::from_pitch_order(x.pcs().map(Pitch::from_u8)).unwrap();
        let mut expected_parents: Vec<_> =
            neighbours.iter().map(|&y| edge(x, y).unwrap()).collect();
        expected_parents.sort_by_key(|&s| !pure(s));
        assert_eq!(lower.parents(), expected_parents);
        for &y in space.dyads() {
            assert_eq!(
                space.chord(x, y),
                edge(x, y).map(|s| s.stack().to_pc_chord())
            );
            assert_eq!(space.chord(x, y), space.chord(y, x));
            let shared: Vec<_> = space
                .dyads()
                .iter()
                .copied()
                .filter(|&z| edge(x, z).is_some() && edge(y, z).is_some())
                .collect();
            assert_eq!(space.common_neighbours(x, y), shared);
            if x.pcs().iter().any(|p| y.pcs().contains(p)) {
                assert!(edge(x, y).is_none());
                continue;
            }
            if x < y {
                let [a, b] = x.pcs();
                let [c, d] = y.pcs();
                let chord = PcChord::new([a, b, c, d]).unwrap();
                disjoint[if edge(x, y).is_some() {
                    0
                } else if chord.is_legal() {
                    1
                } else {
                    2
                }] += 1;
            }
            let upper = Dyad::from_pitch_order(y.pcs().map(Pitch::from_u8)).unwrap();
            let mut expected: Vec<_> = shared
                .iter()
                .map(|&z| DyadLineage {
                    shared: z.pcs(),
                    parents: [edge(x, z).unwrap(), edge(y, z).unwrap()],
                })
                .collect();
            expected.sort_by_key(|p| std::cmp::Reverse(p.pure_count()));
            let actual = DyadPair::new(lower, upper).unwrap().lineages();
            assert_eq!(actual, expected);
            ordered_lineages += actual.len();
        }
    }
    assert_eq!(disjoint, [228, 48, 39]);
    assert_eq!(ordered_lineages, 4260);
    let cg = PcDyad::new([0, 7]).unwrap();
    let eb = PcDyad::new([4, 11]).unwrap();
    assert_eq!(
        space
            .common_neighbours(cg, eb)
            .into_iter()
            .map(PcDyad::pcs)
            .collect::<Vec<_>>(),
        [[1, 8], [1, 9], [2, 8], [2, 9], [2, 10], [3, 9], [3, 10]]
    );
}
