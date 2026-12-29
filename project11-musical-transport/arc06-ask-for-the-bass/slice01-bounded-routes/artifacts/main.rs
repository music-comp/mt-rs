mod oracle;
use music_comp_mt::{
    oth::{
        ChordAction, DyadSequence, DyadSpace, FixedIndexRegister, HarmonicConnection,
        HarmonicError, HarmonicReturn, HarmonicRule, PcDyad, RouteDirection, RoutePolicy,
        VoicingSpace,
    },
    quintal::{BaseSpace, PcChord, StackKind, VoicedChord},
    scale::RegisteredScale,
};
use oracle::*;

fn policy(p: Policy, limit: usize) -> RoutePolicy {
    RoutePolicy {
        direction: match p.direction {
            -1 => RouteDirection::Descending,
            0 => RouteDirection::Both,
            1 => RouteDirection::Ascending,
            _ => unreachable!(),
        },
        bounds: p.bounds.map(|(a, b)| a..=b),
        limit,
    }
}
fn expect_limit<T: std::fmt::Debug>(got: Result<Option<T>, HarmonicError>) {
    let error = got.unwrap_err();
    assert!(
        matches!(error, HarmonicError::DiscoveryLimit { .. }),
        "unexpected error {error}"
    );
}
fn finite_check(
    model: &Model,
    connection: &HarmonicConnection<'_>,
    space: &VoicingSpace,
    start: [i64; 4],
    goal: [i64; 4],
    family: StackKind,
    p: Policy,
    expected: Answer,
) {
    let source = space.project_registered(start, family).unwrap();
    let target = space.project_registered(goal, family).unwrap();
    let actual = connection
        .shortest_route(source, target, &policy(p, 100000))
        .unwrap();
    match (expected, actual) {
        (Answer::Unreachable, None) => (),
        (Answer::Found(expected), Some(actual)) => {
            assert_eq!(actual.edges() + 1, expected.len());
            assert_eq!(actual.chords().len(), expected.len());
            assert_eq!(actual.chords()[0], source.chord());
            assert_eq!(*actual.chords().last().unwrap(), target.chord());
            let states = actual.trace().states();
            assert_eq!(states.len(), expected.len());
            assert_eq!(states[0], source);
            assert_eq!(*states.last().unwrap(), target);
            let mut current = (model.index(start), normalized(start));
            for (i, &chord) in actual.chords().iter().enumerate().skip(1) {
                let next = model.chords.iter().position(|&c| c == chord).unwrap();
                assert!(model.graph[current.0].contains(&next));
                current = model.next(current, next, family, p).unwrap();
                assert_eq!(states[i].normalized(), current.1);
                assert_eq!(states[i].chord(), chord);
                assert_eq!(states[i].family(), family)
            }
        }
        other => panic!("finite mismatch {other:?}"),
    }
}
fn registered_check(
    model: &Model,
    connection: &HarmonicConnection<'_>,
    start: [i64; 4],
    goal: [i64; 4],
    family: StackKind,
    p: Policy,
    limit: usize,
    expected: Answer,
) {
    let registered = if p.fixed {
        connection
            .registered_with(FixedIndexRegister::NormalizedBass)
            .unwrap()
    } else {
        connection.registered().unwrap()
    };
    let result = registered.shortest_route(start, goal, family, &policy(p, limit));
    if expected == Answer::Limit {
        expect_limit(result);
        return;
    }
    let actual = result.unwrap();
    match (expected, actual) {
        (Answer::Unreachable, None) => (),
        (Answer::Found(expected), Some(actual)) => {
            assert_eq!(actual.edges() + 1, expected.len());
            assert_eq!(actual.chords().len(), expected.len());
            let pitches = actual.trace().pitches();
            assert_eq!(pitches.len(), expected.len());
            assert_eq!(pitches[0], start);
            assert_eq!(*pitches.last().unwrap(), goal);
            let mut current = (model.index(start), start);
            for (i, &chord) in actual.chords().iter().enumerate().skip(1) {
                let next = model.chords.iter().position(|&c| c == chord).unwrap();
                assert!(model.graph[current.0].contains(&next));
                current = model.next(current, next, family, p).unwrap();
                assert_eq!(pitches[i], current.1)
            }
            if let Some((lo, hi)) = p.bounds {
                assert!(pitches.iter().flatten().all(|&n| (lo..=hi).contains(&n)))
            }
        }
        other => panic!("registered mismatch {other:?}"),
    }
}
fn main() {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let model = Model::new(base.chords());
    assert_eq!(model.chords.len(), 228);
    let start = [48, 55, 62, 69];
    let root = PcChord::new([0, 2, 7, 9]).unwrap();
    let mut finite_cases = 0;
    let mut registered_cases = 0;
    let mut alternatives = 0;
    for fixed in [false, true] {
        let connection = HarmonicConnection::new(
            &base,
            &space,
            if fixed {
                HarmonicRule::FixedIndex
            } else {
                HarmonicRule::CommonTone
            },
        )
        .unwrap();
        for direction in [-1, 0, 1] {
            for family in [StackKind::Quintal, StackKind::Quartal] {
                for rank in 0..4 {
                    let opening = representative(root, family, rank).map(|p| p + 48);
                    let finite = Policy {
                        direction,
                        bounds: None,
                        finite: true,
                        fixed,
                    };
                    let domain = model.domain(opening, family, finite);
                    assert_eq!(domain.len(), if fixed { 228 } else { 912 });
                    for (i, &(goal, distance, ways)) in domain.iter().enumerate() {
                        if rank != 0 && i % 53 != 0 && i + 1 != domain.len() {
                            continue;
                        }
                        let expected = model.search(opening, goal, family, finite, 100000);
                        if let Answer::Found(path) = &expected {
                            assert_eq!(path.len() - 1, distance)
                        } else {
                            panic!("domain search failed")
                        }
                        finite_check(
                            &model,
                            &connection,
                            &space,
                            opening,
                            goal,
                            family,
                            finite,
                            expected,
                        );
                        finite_cases += 1;
                        if ways > 1 {
                            alternatives += 1
                        }
                    }
                    // Fixed-index preserves rank and cannot reach a different one even
                    // when its base chord is already satisfied.
                    if fixed {
                        finite_check(
                            &model,
                            &connection,
                            &space,
                            opening,
                            representative(root, family, (rank + 1) % 4),
                            family,
                            finite,
                            Answer::Unreachable,
                        );
                        finite_cases += 1;
                    }
                    let reg = Policy {
                        direction,
                        bounds: Some((36, 84)),
                        finite: false,
                        fixed,
                    };
                    let domain = model.domain(opening, family, reg);
                    for (i, &(goal, distance, _)) in domain.iter().enumerate() {
                        if i % 79 != 0 && i + 1 != domain.len() {
                            continue;
                        }
                        let expected = model.search(opening, goal, family, reg, 100000);
                        if let Answer::Found(path) = &expected {
                            assert_eq!(path.len() - 1, distance)
                        } else {
                            panic!("registered domain search failed")
                        }
                        registered_check(
                            &model,
                            &connection,
                            opening,
                            goal,
                            family,
                            reg,
                            100000,
                            expected,
                        );
                        registered_cases += 1;
                    }
                    let goal = domain.last().unwrap().0;
                    for limit in [0, 1, 2, 7, 37, 100] {
                        let expected = model.search(opening, goal, family, reg, limit);
                        registered_check(
                            &model,
                            &connection,
                            opening,
                            goal,
                            family,
                            reg,
                            limit,
                            expected,
                        );
                        registered_cases += 1;
                    }
                }
            }
        }
    }
    println!(
        "independent exact finite cases={finite_cases}; registered bounded/budget cases={registered_cases}; finite equal-minimum alternative goals={alternatives}"
    );
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone).unwrap();
    let family = StackKind::Quintal;
    let target = scalar(start, root, 1);
    assert_eq!(target, [50, 57, 67, 72]);
    let octave = start.map(|p| p + 12);
    for (goal, n) in [(target, 12), (octave, 48)] {
        let p = Policy {
            direction: 1,
            bounds: Some((48, 84)),
            finite: false,
            fixed: false,
        };
        let expected = model.search(start, goal, family, p, 100000);
        if let Answer::Found(path) = &expected {
            assert_eq!(path.len() - 1, n)
        } else {
            panic!("reference route absent")
        };
        registered_check(
            &model,
            &connection,
            start,
            goal,
            family,
            p,
            100000,
            expected,
        )
    }
    let finite = Policy {
        direction: 1,
        bounds: None,
        finite: true,
        fixed: false,
    };
    finite_check(
        &model,
        &connection,
        &space,
        start,
        octave,
        family,
        finite,
        Answer::Found(vec![(model.index(start), normalized(start))]),
    );
    let state = space.project_registered(start, family).unwrap();
    let mut p = policy(finite, 0);
    expect_limit(connection.shortest_route(state, state, &p));
    p.limit = 1;
    assert_eq!(
        connection
            .shortest_route(state, state, &p)
            .unwrap()
            .unwrap()
            .edges(),
        0
    );
    p.bounds = Some(0..=127);
    assert!(connection.shortest_route(state, state, &p).is_err());
    p.bounds = Some(10..=5);
    assert!(connection.shortest_route(state, state, &p).is_err());
    let registered = connection.registered().unwrap();
    let mut p = policy(
        Policy {
            direction: 0,
            bounds: Some((48, 69)),
            finite: false,
            fixed: false,
        },
        10000,
    );
    assert_eq!(
        registered
            .shortest_route(start, start, family, &p)
            .unwrap()
            .unwrap()
            .edges(),
        0
    );
    p.bounds = Some(49..=69);
    assert!(registered.shortest_route(start, start, family, &p).is_err());
    p.bounds = Some(0..=127);
    p.limit = 0;
    assert!(
        registered
            .shortest_route([48, 55, 62, 81], start, family, &p)
            .is_err()
    );
    // Both endpoint tuples are valid and bounded. An ascending-only route
    // cannot reach a lower common octave, so complete bounded exploration
    // must return unreachable rather than a budget or endpoint error.
    let p = Policy {
        direction: 1,
        bounds: Some((36, 69)),
        finite: false,
        fixed: false,
    };
    let goal = start.map(|n| n - 12);
    assert_eq!(
        model.search(start, goal, family, p, 10000),
        Answer::Unreachable
    );
    registered_check(
        &model,
        &connection,
        start,
        goal,
        family,
        p,
        10000,
        Answer::Unreachable,
    );
    // Exact physical replay of the independently prescribed three phrases.
    let route = ROUTE.map(|p| PcChord::new(p).unwrap());
    let outward: Vec<_> = std::iter::once(route[0])
        .chain(route[7..12].iter().rev().copied())
        .chain(std::iter::once(route[6]))
        .collect();
    let reverse: Vec<_> = outward.iter().rev().copied().collect();
    let expected = play(start, &outward);
    assert_eq!(
        registered
            .trace(start, family, &outward[1..], Some(0..=127))
            .unwrap()
            .pitches(),
        expected
    );
    let midpoint = *expected.last().unwrap();
    assert_eq!(midpoint, [47, 53, 60, 68]);
    let borrowed = scalar(midpoint, *outward.last().unwrap(), 1);
    assert_eq!(borrowed, [48, 56, 65, 71]);
    for (opening, endpoint) in [(midpoint, start), (borrowed, target)] {
        let expected = play(opening, &reverse);
        assert_eq!(*expected.last().unwrap(), endpoint);
        assert_eq!(
            registered
                .trace(opening, family, &reverse[1..], Some(0..=127))
                .unwrap()
                .pitches(),
            expected
        )
    }
    let expected = play(start, &route);
    assert_eq!(*expected.last().unwrap(), target);
    assert_eq!(
        registered
            .trace(start, family, &route[1..], Some(0..=127))
            .unwrap()
            .pitches(),
        expected
    );
    let returns = HarmonicReturn::new(&connection);
    let walk = returns.walk(root, &route[1..]).unwrap();
    let mut current = start;
    let mut all = vec![start];
    let mut bass = vec![start[0]];
    for _ in 0..4 {
        let expected = play(current, &route);
        all.extend_from_slice(&expected[1..]);
        current = walk
            .play(&registered, current, family, Some(0..=127))
            .unwrap();
        assert_eq!(current, *expected.last().unwrap());
        bass.push(current[0])
    }
    assert_eq!(all.len(), 49);
    assert_eq!(bass, [48, 50, 55, 57, 60]);
    assert_eq!(current, octave);
    println!(
        "reference=49 stops bass={bass:?}; exact three-phrase traces and 0/12/48 edge examples passed"
    );
    composition(&base, &space);
    boundaries(&model, &base, &space);
}

fn boundaries(model: &Model, base: &BaseSpace, space: &VoicingSpace) {
    let mut extremes = 0;
    let mut seam_cases = 0;
    for fixed in [false, true] {
        let connection = HarmonicConnection::new(
            base,
            space,
            if fixed {
                HarmonicRule::FixedIndex
            } else {
                HarmonicRule::CommonTone
            },
        )
        .unwrap();
        let registered = if fixed {
            connection
                .registered_with(FixedIndexRegister::NormalizedBass)
                .unwrap()
        } else {
            connection.registered().unwrap()
        };
        for family in [StackKind::Quintal, StackKind::Quartal] {
            for high in [false, true] {
                // Find an actual selected-family tuple touching the exact signed
                // endpoint. Compute all construction arithmetic independently in
                // i128 so that overflow cannot be hidden by the oracle itself.
                let mut specimen = None;
                'catalogue: for &chord in &model.chords {
                    for rank in 0..4 {
                        let norm = representative(chord, family, rank);
                        let min = i128::from(*norm.iter().min().unwrap());
                        let max = i128::from(*norm.iter().max().unwrap());
                        let k = if high {
                            (i128::from(i64::MAX) - max).div_euclid(12)
                        } else {
                            -((min - i128::from(i64::MIN)).div_euclid(12))
                        };
                        let p = norm.map(|n| i64::try_from(i128::from(n) + k * 12).unwrap());
                        if p.contains(&if high { i64::MAX } else { i64::MIN }) {
                            specimen = Some(p);
                            break 'catalogue;
                        }
                    }
                }
                let opening = specimen.expect("exact extreme specimen");
                space.project_registered(opening, family).unwrap();
                let lo = if high { i64::MAX - 48 } else { i64::MIN };
                let hi = if high { i64::MAX } else { i64::MIN + 48 };
                for direction in [-1, 0, 1] {
                    let p = Policy {
                        direction,
                        bounds: Some((lo, hi)),
                        finite: false,
                        fixed,
                    };
                    let domain = model.domain(opening, family, p);
                    assert!(domain.len() > 1);
                    for (i, &(goal, _, _)) in domain.iter().enumerate() {
                        if i % 47 != 0 && i + 1 != domain.len() {
                            continue;
                        }
                        registered_check(
                            model,
                            &connection,
                            opening,
                            goal,
                            family,
                            p,
                            100000,
                            model.search(opening, goal, family, p, 100000),
                        );
                        extremes += 1
                    }
                    let goal = domain.last().unwrap().0;
                    for limit in [0, 1, 7] {
                        registered_check(
                            model,
                            &connection,
                            opening,
                            goal,
                            family,
                            p,
                            limit,
                            model.search(opening, goal, family, p, limit),
                        );
                        extremes += 1
                    }
                }
                let p = RoutePolicy {
                    direction: RouteDirection::Both,
                    bounds: None,
                    limit: 1,
                };
                assert_eq!(
                    registered
                        .shortest_route(opening, opening, family, &p)
                        .unwrap()
                        .unwrap()
                        .edges(),
                    0
                );
            }
            let chord = PcChord::new([0, 2, 7, 9]).unwrap();
            for rank in 0..4 {
                let opening = representative(chord, family, rank).map(|n| n - 12);
                for direction in [-1, 0, 1] {
                    let p = Policy {
                        direction,
                        bounds: Some((-24, 24)),
                        finite: false,
                        fixed,
                    };
                    let nodes = model.domain(opening, family, p);
                    for (i, &(goal, _, _)) in nodes.iter().enumerate() {
                        if i % 101 != 0 && i + 1 != nodes.len() {
                            continue;
                        }
                        registered_check(
                            model,
                            &connection,
                            opening,
                            goal,
                            family,
                            p,
                            100000,
                            model.search(opening, goal, family, p, 100000),
                        );
                        seam_cases += 1
                    }
                }
            }
        }
    }
    let connection = HarmonicConnection::new(base, space, HarmonicRule::CommonTone).unwrap();
    let root = PcChord::new([0, 2, 7, 9]).unwrap();
    let a = space.states(root, StackKind::Quintal).unwrap()[0];
    let b = space.states(root, StackKind::Quartal).unwrap()[0];
    let p = RoutePolicy {
        direction: RouteDirection::Both,
        bounds: None,
        limit: 0,
    };
    assert!(matches!(
        connection.shortest_route(a, b, &p),
        Err(HarmonicError::FamilyMismatch)
    ));
    let p = RoutePolicy {
        direction: RouteDirection::Both,
        bounds: Some(10..=5),
        limit: 0,
    };
    assert!(matches!(
        connection.shortest_route(a, a, &p),
        Err(HarmonicError::FiniteBounds)
    ));
    assert!(matches!(
        connection.registered().unwrap().shortest_route(
            [48, 55, 62, 69],
            [48, 55, 62, 69],
            StackKind::Quintal,
            &p
        ),
        Err(HarmonicError::InvalidBounds)
    ));
    println!(
        "near-i64 minimum/maximum cases={extremes}; negative/seam bounded cases={seam_cases}; typed invalid family/bounds-before-limit=passed"
    );
}

fn composition(base: &BaseSpace, space: &VoicingSpace) {
    let dyads = DyadSpace::new();
    let first = PcDyad::new([0, 7]).unwrap();
    let second = PcDyad::new([4, 11]).unwrap();
    let connectors = dyads
        .connectors(&DyadSequence::new([first, second]), [0, 1])
        .unwrap();
    assert_eq!(connectors.len(), 7);
    let pure: Vec<_> = connectors
        .iter()
        .filter(|c| c.lineage.pure_count() == 2)
        .collect();
    assert_eq!(pure.len(), 1);
    let lineage = pure[0].lineage;
    let connector = PcDyad::new(lineage.shared).unwrap();
    let parent = dyads.chord(first, connector).unwrap();
    let inversion = ChordAction::stabilizer(parent)
        .into_iter()
        .find(|a| a.is_inversion())
        .unwrap();
    let action_parent = dyads
        .chord(inversion.apply_dyad(connector), inversion.apply_dyad(first))
        .unwrap();
    assert_eq!(action_parent, parent);
    let stack = lineage
        .parents
        .iter()
        .map(|p| p.stack())
        .find(|s| s.to_pc_chord() == action_parent)
        .unwrap();
    let origin = space.origin_from_stack(stack, 3).unwrap();
    let voiced = VoicedChord::new(origin.pitches().map(|p| p as u8)).unwrap();
    let scale = RegisteredScale::new(action_parent.pcs(), origin.pitches()[0]).unwrap();
    let successor = scale.shift_chord(&voiced, 1).unwrap();
    let successor_pitches = successor.pitches().map(i64::from);
    let goal = space.project(&successor, stack.kind()).unwrap();
    assert_eq!(space.relative(origin.state(), goal).unwrap(), 1);
    let route = ROUTE.map(|p| PcChord::new(p).unwrap());
    assert_eq!(route[0], action_parent);
    let connection = HarmonicConnection::new(base, space, HarmonicRule::CommonTone).unwrap();
    let registered = connection.registered().unwrap();
    let returns = HarmonicReturn::new(&connection);
    let walk = returns.walk(action_parent, &route[1..]).unwrap();
    let predicted = walk.map().apply(origin.state()).unwrap();
    assert_eq!(predicted, goal);
    let finite = connection
        .shortest_route(
            origin.state(),
            predicted,
            &RoutePolicy {
                direction: RouteDirection::Ascending,
                bounds: None,
                limit: 10000,
            },
        )
        .unwrap()
        .unwrap();
    assert_eq!(finite.edges(), 12);
    let searched = registered
        .shortest_route(
            origin.pitches(),
            successor_pitches,
            stack.kind(),
            &RoutePolicy {
                direction: RouteDirection::Ascending,
                bounds: Some(0..=127),
                limit: 10000,
            },
        )
        .unwrap()
        .unwrap();
    assert_eq!(searched.edges(), 12);
    assert_eq!(
        *searched.trace().pitches().last().unwrap(),
        successor_pitches
    );
    let octave = scale
        .shift_chord(&voiced, 4)
        .unwrap()
        .pitches()
        .map(i64::from);
    let zero = connection
        .shortest_route(
            origin.state(),
            space.project_registered(octave, stack.kind()).unwrap(),
            &RoutePolicy {
                direction: RouteDirection::Ascending,
                bounds: None,
                limit: 1,
            },
        )
        .unwrap()
        .unwrap();
    assert_eq!(zero.edges(), 0);
    let forty_eight = registered
        .shortest_route(
            origin.pitches(),
            octave,
            stack.kind(),
            &RoutePolicy {
                direction: RouteDirection::Ascending,
                bounds: Some(0..=127),
                limit: 100000,
            },
        )
        .unwrap()
        .unwrap();
    assert_eq!(forty_eight.edges(), 48);
    println!(
        "six-arc flow: connector={:?}; actual action={inversion:?}; origin={:?}; target={successor_pitches:?}; prediction={predicted:?}; registered={} octave={} finite_octave={}",
        connector.pcs(),
        origin.pitches(),
        searched.edges(),
        forty_eight.edges(),
        zero.edges()
    );
}
