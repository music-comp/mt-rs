//! Independent assembled Arc05 client: the only musical dependency is mt.
//! Physical oracles scan semitones and enumerate player orders independently.
use music_comp_mt::{
    oth::{
        ChordAction, DyadSequence, DyadSpace, FixedIndexRegister, HarmonicConnection,
        HarmonicError, HarmonicReturn, HarmonicRule, LocalLabels, PcDyad, VoicingSpace,
    },
    quintal::{BaseSpace, PcChord, StackKind, VoicedChord, enumerate_all},
    scale::RegisteredScale,
};
use std::collections::BTreeSet;
mod returns;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn walk(pcs: [u8; 4], mut pitch: i64, steps: i64) -> i64 {
    for _ in 0..steps.unsigned_abs() {
        loop {
            pitch += steps.signum();
            if pcs.contains(&(pitch.rem_euclid(12) as u8)) {
                break;
            }
        }
    }
    pitch
}
fn normalize(p: [i64; 4]) -> [i64; 4] {
    p.map(|x| x - 12 * p[0].div_euclid(12))
}
fn sound(order: [u8; 4], bass: i64) -> [i64; 4] {
    assert_eq!(bass.rem_euclid(12), i64::from(order[0]));
    let mut p = [bass; 4];
    for i in 1..4 {
        p[i] = p[i - 1] + 1;
        while p[i].rem_euclid(12) != i64::from(order[i]) {
            p[i] += 1;
        }
    }
    p
}
fn root(chord: PcChord, family: StackKind) -> [i64; 4] {
    let pcs = chord.pcs();
    let mut found = None;
    'orders: for a in pcs {
        for b in pcs {
            for c in pcs {
                for d in pcs {
                    let order = [a, b, c, d];
                    if order.into_iter().collect::<BTreeSet<_>>().len() != 4 {
                        continue;
                    }
                    let p = sound(order, i64::from(a));
                    if p.windows(2).all(|v| (6..=8).contains(&(v[1] - v[0]))) {
                        found = Some(order);
                        break 'orders;
                    }
                }
            }
        }
    }
    let mut order = found.expect("catalogue chord has quintal traversal");
    if family == StackKind::Quartal {
        order.reverse();
    }
    sound(order, i64::from(order[0]))
}
fn representative(chord: PcChord, family: StackKind, native: u8) -> [i64; 4] {
    let direction = if family == StackKind::Quintal { 1 } else { -1 };
    normalize(root(chord, family).map(|p| walk(chord.pcs(), p, direction * i64::from(native))))
}
fn step(source: PcChord, target: PcChord) -> Option<(u8, u8, i64)> {
    let removed: Vec<_> = source
        .pcs()
        .into_iter()
        .filter(|x| !target.pcs().contains(x))
        .collect();
    let added: Vec<_> = target
        .pcs()
        .into_iter()
        .filter(|x| !source.pcs().contains(x))
        .collect();
    if removed.len() != 1 || added.len() != 1 {
        return None;
    }
    let delta = (i64::from(added[0]) - i64::from(removed[0])).rem_euclid(12);
    match delta {
        1 => Some((removed[0], added[0], 1)),
        11 => Some((removed[0], added[0], -1)),
        _ => None,
    }
}
fn physical(source: PcChord, target: PcChord, mut p: [i64; 4]) -> [i64; 4] {
    let (removed, added, delta) = step(source, target).expect("independently adjacent");
    let i = p
        .iter()
        .position(|x| x.rem_euclid(12) == i64::from(removed))
        .expect("source player");
    p[i] += delta;
    assert_eq!(p[i].rem_euclid(12), i64::from(added));
    p
}

fn oracle_route(
    mut chord: PcChord,
    route: &[PcChord],
    mut p: [i64; 4],
    family: StackKind,
    rule: HarmonicRule,
) -> [i64; 4] {
    for &target in route {
        p = match rule {
            HarmonicRule::CommonTone => physical(chord, target, p),
            HarmonicRule::FixedIndex => {
                let rank = (0..4)
                    .find(|&n| representative(chord, family, n) == normalize(p))
                    .expect("independent family state");
                let octave = p[0].div_euclid(12);
                representative(target, family, rank).map(|x| x + 12 * octave)
            }
        };
        chord = target;
    }
    p
}

fn assembled(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let dyads = DyadSpace::new();
    let first = PcDyad::new([0, 7])?;
    let second = PcDyad::new([4, 11])?;
    let connectors = dyads.connectors(&DyadSequence::new([first, second]), [0, 1])?;
    assert_eq!(connectors.len(), 7);
    let chosen: Vec<_> = connectors
        .iter()
        .filter(|c| c.lineage.pure_count() == 2)
        .collect();
    assert_eq!(chosen.len(), 1);
    let shared = PcDyad::new(chosen[0].lineage.shared)?;
    assert_eq!(shared.pcs(), [2, 9]);
    let chord = dyads.chord(first, shared).ok_or("selected parent")?;
    let stack = chosen[0]
        .lineage
        .parents
        .iter()
        .map(|p| p.stack())
        .find(|s| s.to_pc_chord() == chord)
        .ok_or("selected stack")?;
    let inversion = ChordAction::invert(9);
    assert_eq!(
        ChordAction::stabilizer(chord),
        [ChordAction::transpose(0), inversion]
    );
    let mut reverse = stack.pitch_classes_in_stack_order();
    reverse.reverse();
    assert_eq!(
        inversion.apply_stack(stack).pitch_classes_in_stack_order(),
        reverse
    );
    let opening =
        VoicedChord::new(sound(stack.pitch_classes_in_stack_order(), 48).map(|p| p as u8))?;
    let scale = RegisteredScale::new(chord.pcs(), 48)?;
    let scalar = scale.shift_chord(&opening, 1)?;
    assert_eq!(scalar.pitches(), [50, 57, 67, 72]);
    assert_eq!(scale.shift_chord(&opening, 4)?.pitches(), [60, 67, 74, 81]);
    let family = StackKind::Quintal;
    let origin = space.origin_from_stack(stack, 3)?;
    assert_eq!(origin.pitches(), opening.pitches().map(i64::from));
    let zero = space.project(&scalar, family)?;
    let selected = space.project(&opening, family)?;
    assert_eq!(
        space.apply(zero, i64::from(space.relative(zero, selected)?))?,
        selected
    );
    let recovered = space.recover(&scalar, family, -1)?;
    assert_eq!(recovered, opening);
    let connection = HarmonicConnection::new(base, space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    // The reference is supplied locally by the accepted provider, not fetched.
    let text = include_str!("four_returns_walk.txt");
    let tuples: Vec<[i64; 4]> = text
        .lines()
        .filter_map(|line| {
            let (_, tail) = line.split_once('[')?;
            let (notes, _) = tail.split_once(']')?;
            notes
                .split(',')
                .map(|x| x.trim().parse::<i64>().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .ok()
        })
        .collect();
    assert_eq!(tuples.len(), 49);
    let loop_chords: Vec<_> = tuples[..=12]
        .iter()
        .map(|p| PcChord::new(p.map(|x| x.rem_euclid(12) as u8)).unwrap())
        .collect();
    assert_eq!(loop_chords[0], chord);
    assert_eq!(loop_chords[12], chord);
    let forward = &loop_chords[1..=6];
    let backward: Vec<_> = loop_chords[6..12].iter().rev().copied().collect();
    for rule in [HarmonicRule::CommonTone, HarmonicRule::FixedIndex] {
        let c = HarmonicConnection::new(base, space, rule)?;
        let r = match rule {
            HarmonicRule::CommonTone => c.registered()?,
            HarmonicRule::FixedIndex => c.registered_with(FixedIndexRegister::NormalizedBass)?,
        };
        let reverse_backward: Vec<_> = backward[..5].iter().rev().copied().chain([chord]).collect();
        let midpoint = loop_chords[6];
        let cmp = r.compare(chord, forward, &backward)?;
        let swap = r.compare(chord, &backward, forward)?;
        let finite = c.compare(chord, forward, &backward)?;
        for fam in [StackKind::Quintal, StackKind::Quartal] {
            for native in 0..4 {
                for shift in [-24, 0, 60] {
                    let p = representative(midpoint, fam, native).map(|x| x + shift);
                    let source = oracle_route(midpoint, &reverse_backward, p, fam, rule);
                    let expected = oracle_route(chord, forward, source, fam, rule);
                    assert_eq!(cmp.apply(space, p, fam)?, expected);
                    assert_eq!(cmp.inverse()?.apply(space, expected, fam)?, p);
                    assert_eq!(swap.apply(space, expected, fam)?, p);
                    let s = space.project_registered(p, fam)?;
                    assert_eq!(
                        finite.apply(space, s)?,
                        space.project_registered(expected, fam)?
                    );
                }
                let p = representative(chord, fam, native).map(|x| x + 48);
                let four: Vec<_> = (0..4)
                    .flat_map(|_| loop_chords[1..].iter().copied())
                    .collect();
                let expected = oracle_route(chord, &four, p, fam, rule);
                assert_eq!(
                    r.trace(p, fam, &four, None)?.pitches().last(),
                    Some(&expected)
                );
                assert_eq!(
                    expected,
                    p.map(|x| x + if rule == HarmonicRule::CommonTone {
                        12
                    } else {
                        0
                    })
                );
            }
        }
    }
    println!(
        "destination comparisons: all eight arbitrary destination states, three octave shifts, both rules; inverse/swapped/finite agreement and four laps in both families PASS"
    );
    let input = recovered.pitches().map(i64::from);
    let f = registered.trace(input, family, forward, None)?;
    let b = registered.trace(input, family, &backward, None)?;
    assert_eq!(f.pitches().last(), Some(&[48, 56, 65, 71]));
    assert_eq!(b.pitches().last(), Some(&[47, 53, 60, 68]));
    assert_eq!(f.pitches(), &tuples[..=6]);
    let finite_f = connection.trace(selected, forward)?;
    let finite_b = connection.trace(selected, &backward)?;
    let comparison = connection.compare(chord, forward, &backward)?;
    assert_eq!(
        comparison.apply(space, *finite_b.states().last().unwrap())?,
        *finite_f.states().last().unwrap()
    );
    assert_eq!(
        comparison
            .inverse()
            .apply(space, *finite_f.states().last().unwrap())?,
        *finite_b.states().last().unwrap()
    );
    let comparison = registered.compare(chord, forward, &backward)?;
    let swapped = registered.compare(chord, &backward, forward)?;
    assert_eq!(
        comparison.apply(space, *b.pitches().last().unwrap(), family)?,
        *f.pitches().last().unwrap()
    );
    assert_eq!(
        comparison
            .inverse()?
            .apply(space, *f.pitches().last().unwrap(), family)?,
        *b.pitches().last().unwrap()
    );
    assert_eq!(
        swapped.apply(space, *f.pitches().last().unwrap(), family)?,
        *b.pitches().last().unwrap()
    );
    for octave in [-3, 0, 4] {
        let bp = b.pitches().last().unwrap().map(|p| p + 12 * octave);
        assert_eq!(
            comparison.apply(space, bp, family)?,
            f.pitches().last().unwrap().map(|p| p + 12 * octave)
        );
    }
    assert!(comparison.apply(space, input, family).is_err());
    assert!(
        registered
            .compare(chord, forward, &loop_chords[1..=5])
            .is_err()
    );
    assert!(
        connection
            .compare(chord, forward, &loop_chords[1..=5])
            .is_err()
    );
    let four: Vec<_> = (0..4)
        .flat_map(|_| loop_chords[1..].iter().copied())
        .collect();
    let trace = registered.trace(input, family, &four, None)?;
    assert_eq!(trace.pitches(), tuples);
    let basses: Vec<_> = trace.pitches().iter().step_by(12).map(|p| p[0]).collect();
    assert_eq!(basses, [48, 50, 55, 57, 60]);
    assert_eq!(trace.pitches().last(), Some(&[60, 67, 74, 81]));
    assert_eq!(
        space.project_registered(*trace.pitches().last().unwrap(), family)?,
        selected
    );
    let left = &loop_chords[1..=4];
    let right = &loop_chords[5..];
    assert_eq!(
        connection.join(chord, left, loop_chords[4], right)?,
        loop_chords[1..]
    );
    assert!(connection.join(chord, left, chord, right).is_err());
    let rev: Vec<_> = loop_chords[..12].iter().rev().copied().collect();
    let end = *registered
        .trace(input, family, &loop_chords[1..], None)?
        .pitches()
        .last()
        .unwrap();
    assert_eq!(
        registered.trace(end, family, &rev, None)?.pitches().last(),
        Some(&input)
    );
    println!(
        "assembled: seven connectors -> D-A parent/actions -> scalar -> reselected origin/recovery -> F/B destination comparison; 49 reference stops; basses {basses:?}; four laps +12"
    );
    returns::assembled_return(
        space,
        &connection,
        chord,
        &loop_chords[1..],
        input,
        scalar.pitches().map(i64::from),
    )?;
    Ok(())
}

fn exhaustive(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let chords = enumerate_all();
    assert_eq!(chords.len(), 228);
    assert_eq!(base.chords(), chords);
    let mut edges = Vec::new();
    for (i, &a) in chords.iter().enumerate() {
        for &b in &chords[i + 1..] {
            if step(a, b).is_some() {
                edges.push((a, b));
            }
        }
    }
    assert_eq!(edges.len(), 600);
    let mut rank_dependent = 0;
    let mut intermediate = false;
    for rule in [HarmonicRule::CommonTone, HarmonicRule::FixedIndex] {
        let connection = HarmonicConnection::new(base, space, rule)?;
        let registered = match rule {
            HarmonicRule::CommonTone => {
                assert!(matches!(
                    connection.registered_with(FixedIndexRegister::NormalizedBass),
                    Err(HarmonicError::UnexpectedRegisterPolicy)
                ));
                connection.registered()?
            }
            HarmonicRule::FixedIndex => {
                assert!(matches!(
                    connection.registered(),
                    Err(HarmonicError::RegisterPolicyRequired)
                ));
                connection.registered_with(FixedIndexRegister::NormalizedBass)?
            }
        };
        let mut cases = 0;
        let mut shifted = 0;
        let mut joins = 0;
        for &(a, b) in &edges {
            for (source, target) in [(a, b), (b, a)] {
                let mut carries = Vec::new();
                let onward = *chords
                    .iter()
                    .find(|&&c| c != source && step(target, c).is_some())
                    .ok_or("onward independent neighbor")?;
                for family in [StackKind::Quintal, StackKind::Quartal] {
                    for native in 0..4 {
                        let input = representative(source, family, native);
                        let state = space
                            .states(source, family)?
                            .into_iter()
                            .find(|s| s.rank() == native)
                            .ok_or("native rank")?;
                        assert_eq!(state.normalized(), input);
                        let expected = match rule {
                            HarmonicRule::CommonTone => physical(source, target, input),
                            HarmonicRule::FixedIndex => representative(target, family, native),
                        };
                        let next = space.project_registered(expected, family)?;
                        assert_eq!(next.chord(), target);
                        assert_eq!(next.family(), family);
                        if rule == HarmonicRule::FixedIndex {
                            assert_eq!(next.rank(), native);
                        }
                        assert_eq!(connection.trace(state, &[target])?.states(), [state, next]);
                        assert_eq!(connection.trace(next, &[source])?.states(), [next, state]);
                        carries.push(expected[0].div_euclid(12));
                        let onward_expected =
                            oracle_route(target, &[onward], expected, family, rule);
                        assert_eq!(
                            registered
                                .trace(input, family, &[target, onward], None)?
                                .pitches(),
                            [input, expected, onward_expected]
                        );
                        assert_eq!(
                            connection.join(source, &[target], target, &[onward])?,
                            [target, onward]
                        );
                        for shift in [-36, 0, 48] {
                            let opening = input.map(|p| p + shift);
                            let arrival = expected.map(|p| p + shift);
                            let got = registered.trace(opening, family, &[target], None)?;
                            assert_eq!(got.pitches(), [opening, arrival]);
                            assert_eq!(
                                registered
                                    .trace(arrival, family, &[source], None)?
                                    .pitches(),
                                [arrival, opening]
                            );
                            assert_eq!(
                                registered.trace(opening, family, &[], None)?.pitches(),
                                [opening]
                            );
                            assert_eq!(
                                registered
                                    .trace(opening, family, &[target, source], None)?
                                    .pitches(),
                                [opening, arrival, opening]
                            );
                            assert_eq!(
                                connection.join(source, &[target], target, &[source])?,
                                [target, source]
                            );
                            shifted += 1;
                            joins += 1;
                        }
                        if rule == HarmonicRule::CommonTone && expected[0] < 0 {
                            assert!(matches!(
                                registered.trace(input, family, &[target, source], Some(0..=127)),
                                Err(HarmonicError::Bounds { stop: 1, .. })
                            ));
                            intermediate = true;
                        }
                        let cmp = registered.compare(source, &[target, source], &[])?;
                        assert_eq!(cmp.apply(space, input, family)?, input);
                        cases += 1;
                    }
                }
                if carries.iter().copied().collect::<BTreeSet<_>>().len() > 1 {
                    rank_dependent += 1;
                }
            }
        }
        assert_eq!(cases, 9600);
        println!(
            "{rule:?}: {cases} directed independent representative cases; {shifted} shifted forward/inverse/empty/two-step cases; {joins} joins"
        );
    }
    assert!(rank_dependent > 0);
    assert!(intermediate);
    println!(
        "rank-dependent directed common-tone edges: {rank_dependent}; intermediate-only bound regression PASS"
    );
    Ok(())
}

fn negatives(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let connection = HarmonicConnection::new(base, space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    let chord = PcChord::new([0, 2, 7, 9])?;
    let family = StackKind::Quintal;
    let input = [48, 55, 62, 69];
    let state = space.project_registered(input, family)?;
    assert_eq!(connection.trace(state, &[])?.states(), [state]);
    assert!(connection.trace(state, &[chord]).is_err());
    assert!(registered.trace(input, family, &[chord], None).is_err());
    let far = *base
        .chords()
        .iter()
        .find(|&&c| c != chord && step(chord, c).is_none())
        .ok_or("nonneighbor")?;
    assert!(connection.trace(state, &[far]).is_err());
    assert!(registered.trace(input, family, &[far], None).is_err());
    let outside = PcChord::new([0, 1, 2, 3])?;
    assert!(matches!(
        connection.join(outside, &[], outside, &[]),
        Err(HarmonicError::OutsideBase(_))
    ));
    assert!(connection.trace(state, &[outside]).is_err());
    assert!(
        registered
            .trace([48, 55, 62, 70], family, &[], Some(100..=90))
            .is_err()
    );
    assert!(matches!(
        registered.trace(input, family, &[], Some(100..=90)),
        Err(HarmonicError::InvalidBounds)
    ));
    assert!(matches!(
        registered.trace(input, family, &[], Some(49..=127)),
        Err(HarmonicError::Bounds { stop: 0, .. })
    ));
    assert!(
        registered
            .trace([48, 55, 62, 67], family, &[], None)
            .is_err()
    );
    assert!(
        registered
            .trace([48, 55, 62, 81], family, &[], None)
            .is_err()
    );
    assert!(
        registered
            .trace(input, StackKind::Quartal, &[], None)
            .is_err()
    );
    let mut saw_overflow = false;
    // Exercise representable source tuples at both signed edges. The tuple
    // itself must be accepted before testing an edge's overflowing arrival.
    for &source in base.chords() {
        for family in [StackKind::Quintal, StackKind::Quartal] {
            for native in 0..4 {
                let p = representative(source, family, native);
                for upper in [false, true] {
                    let k = if upper {
                        (i128::from(i64::MAX) - i128::from(p[3])) / 12
                    } else {
                        (i128::from(i64::MIN) - i128::from(p[0]) + 11).div_euclid(12)
                    };
                    let v = p.map(|x| i64::try_from(i128::from(x) + 12 * k).unwrap());
                    assert_eq!(registered.trace(v, family, &[], None)?.pitches(), [v]);
                    for &target in base.chords() {
                        if step(source, target).is_none() {
                            continue;
                        }
                        let mathematical =
                            physical(source, target, p).map(|x| i128::from(x) + 12 * k);
                        if mathematical
                            .iter()
                            .any(|&x| x < i128::from(i64::MIN) || x > i128::from(i64::MAX))
                        {
                            let actual = registered.trace(v, family, &[target], None);
                            assert!(
                                matches!(
                                    actual,
                                    Err(HarmonicError::Overflow | HarmonicError::Voicing(_))
                                ),
                                "source={source:?} target={target:?} family={family:?} native={native} v={v:?} expected={mathematical:?} actual={actual:?}"
                            );
                            saw_overflow = true;
                        }
                    }
                }
            }
        }
    }
    assert!(saw_overflow);
    assert_eq!(input, [48, 55, 62, 69]);
    println!(
        "negative: nonedge/self edge, outside catalogue, wrong family/tuple, mismatched join/endpoints, policy, opening/intermediate/inverted bounds, signed i64 overflow; no partial tuple mutation PASS"
    );
    Ok(())
}

fn historical_carries(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let text = include_str!("four_returns_catalogue.txt");
    let mut table = Vec::new();
    for line in text.lines() {
        let values = line
            .split_whitespace()
            .map(str::parse::<i64>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert_eq!(values.len(), 12);
        let chord = PcChord::new(
            values[..4]
                .iter()
                .map(|&p| p as u8)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap(),
        )?;
        let seeds: [[i64; 4]; 2] = [
            values[4..8].try_into().unwrap(),
            values[8..12].try_into().unwrap(),
        ];
        let states: Vec<_> = seeds
            .into_iter()
            .flat_map(|seed| (0..4).map(move |r| seed.map(|p| walk(chord.pcs(), p, r))))
            .collect();
        table.push((chord, states));
    }
    assert_eq!(table.len(), 228);
    let c = HarmonicConnection::new(base, space, HarmonicRule::CommonTone)?;
    let registered = c.registered()?;
    let named_source = PcChord::new([0, 1, 4, 7])?;
    let named_target = PcChord::new([0, 1, 4, 8])?;
    let mut varying = 0;
    let mut directed = 0;
    let mut checked = 0;
    for (source, starts) in &table {
        for (target, ends) in &table {
            if step(*source, *target).is_none() {
                continue;
            }
            let mut carries = Vec::new();
            let mut images = Vec::new();
            for (r, &p) in starts.iter().enumerate() {
                let family = if r < 4 {
                    StackKind::Quintal
                } else {
                    StackKind::Quartal
                };
                let expected = physical(*source, *target, p);
                let options: Vec<_> = ends
                    .iter()
                    .enumerate()
                    .filter(|(rank, tuple)| {
                        rank / 4 == r / 4 && normalize(**tuple) == normalize(expected)
                    })
                    .collect();
                assert_eq!(options.len(), 1);
                let (rank, &representative) = options[0];
                let raw_carry = (expected[0] - representative[0]) / 12;
                assert_eq!(expected, representative.map(|x| x + 12 * raw_carry));
                let normalized_carry = physical(*source, *target, normalize(p))[0].div_euclid(12);
                assert_eq!(
                    raw_carry,
                    normalized_carry + p[0].div_euclid(12) - representative[0].div_euclid(12)
                );
                assert_eq!(
                    registered.trace(p, family, &[*target], None)?.pitches(),
                    [p, expected]
                );
                carries.push(raw_carry);
                images.push(rank % 4);
                checked += 1;
            }
            if carries.iter().copied().collect::<BTreeSet<_>>().len() > 1 {
                varying += 1;
            }
            if *source == named_source && *target == named_target {
                assert_eq!(&images[..4], [1, 2, 3, 0]);
                assert_eq!(&carries[..4], [0, 0, 0, 1]);
                println!(
                    "DM-08 named raw successor witness: images {:?}, carry {:?}",
                    &images[..4],
                    &carries[..4]
                );
            }
            directed += 1;
        }
    }
    assert_eq!((directed, checked, varying), (1200, 9600, 290));
    println!(
        "historical crossover: {directed} edges, {checked} registered raw-state checks; {varying} raw-seed varying carries versus 100 normalized; representative-shift equation and identical physical playback PASS"
    );
    Ok(())
}
fn main() -> Result<()> {
    let space = VoicingSpace::new();
    let base = BaseSpace::new();
    assembled(&space, &base)?;
    exhaustive(&space, &base)?;
    historical_carries(&space, &base)?;
    negatives(&space, &base)?;
    returns::exhaustive_returns(&space, &base)?;
    println!("Independent assembled Arc05 mt-only gate PASS");
    Ok(())
}
