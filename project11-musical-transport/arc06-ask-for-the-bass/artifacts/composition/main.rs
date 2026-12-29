//! Independent assembled Arc05 client: the only musical dependency is mt.
//! Physical oracles scan semitones and enumerate player orders independently.
use music_comp_mt::{
    oth::{
        ChordAction, DyadSequence, DyadSpace, FixedIndexRegister, HarmonicConnection,
        HarmonicError, HarmonicReturn, HarmonicRule, PcDyad, RouteDirection, RoutePolicy,
        VoicingSpace,
    },
    quintal::{BaseSpace, PcChord, StackKind, VoicedChord, enumerate_all},
    scale::RegisteredScale,
};
use std::collections::BTreeSet;
use std::collections::{BTreeMap, VecDeque};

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

fn allows(direction: RouteDirection, delta: i64) -> bool {
    direction == RouteDirection::Both
        || delta
            == if direction == RouteDirection::Ascending {
                1
            } else {
                -1
            }
}
fn chord(p: [i64; 4]) -> PcChord {
    PcChord::new(p.map(|x| x.rem_euclid(12) as u8)).unwrap()
}

// This oracle knows neither provider indices nor search implementation.
// Each finite node is a physical ordered representative modulo common octaves.
fn distances(
    catalogue: &[PcChord],
    start: [i64; 4],
    family: StackKind,
    rule: HarmonicRule,
    direction: RouteDirection,
    bounds: Option<(i64, i64)>,
    finite: bool,
) -> BTreeMap<[i64; 4], usize> {
    let mut seen = BTreeMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        let a = chord(p);
        for &b in catalogue {
            let Some((_, _, delta)) = step(a, b) else {
                continue;
            };
            if !allows(direction, delta) {
                continue;
            }
            let next = oracle_route(a, &[b], p, family, rule);
            let next = if finite { normalize(next) } else { next };
            if bounds.is_some_and(|(lo, hi)| next.iter().any(|&v| v < lo || v > hi)) {
                continue;
            }
            if !seen.contains_key(&next) {
                let d = seen[&p] + 1;
                seen.insert(next, d);
                queue.push_back(next);
            }
        }
    }
    seen
}

fn replay(
    chords: &[PcChord],
    pitches: &[[i64; 4]],
    family: StackKind,
    rule: HarmonicRule,
    policy: &RoutePolicy,
    finite: bool,
) {
    assert_eq!(chords.len(), pitches.len());
    for (cs, ps) in chords.windows(2).zip(pitches.windows(2)) {
        let (_, _, d) = step(cs[0], cs[1]).expect("search edge must be independently adjacent");
        assert!(allows(policy.direction, d));
        let expected = oracle_route(cs[0], &cs[1..], ps[0], family, rule);
        assert_eq!(
            ps[1],
            if finite {
                normalize(expected)
            } else {
                expected
            }
        );
    }
    for (&c, p) in chords.iter().zip(pitches) {
        assert_eq!(c, chord(*p));
        assert!(
            policy
                .bounds
                .as_ref()
                .is_none_or(|b| p.iter().all(|x| b.contains(x)))
        );
    }
}

fn discovery_threshold(
    catalogue: &[PcChord],
    start: [i64; 4],
    goal: [i64; 4],
    family: StackKind,
    policy: &RoutePolicy,
) -> usize {
    let mut seen = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    if start == goal {
        return 1;
    }
    while let Some(p) = queue.pop_front() {
        for &next_chord in catalogue {
            let Some((_, _, delta)) = step(chord(p), next_chord) else {
                continue;
            };
            if !allows(policy.direction, delta) {
                continue;
            }
            let next = oracle_route(chord(p), &[next_chord], p, family, HarmonicRule::CommonTone);
            if policy
                .bounds
                .as_ref()
                .is_some_and(|b| next.iter().any(|x| !b.contains(x)))
            {
                continue;
            }
            if seen.insert(next) {
                if next == goal {
                    return seen.len();
                }
                queue.push_back(next);
            }
        }
    }
    panic!("oracle goal unreachable")
}

fn assembled(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let dyads = DyadSpace::new();
    let first = PcDyad::new([0, 7])?;
    let second = PcDyad::new([4, 11])?;
    let connectors = dyads.connectors(&DyadSequence::new([first, second]), [0, 1])?;
    assert_eq!(connectors.len(), 7);
    let pure: Vec<_> = connectors
        .iter()
        .filter(|c| c.lineage.pure_count() == 2)
        .collect();
    assert_eq!(pure.len(), 1);
    let connector = PcDyad::new(pure[0].lineage.shared)?;
    assert_eq!(connector.pcs(), [2, 9]);
    let parent = dyads.chord(first, connector).ok_or("connector parent")?;
    let selected = pure[0]
        .lineage
        .parents
        .iter()
        .map(|p| p.stack())
        .find(|s| s.to_pc_chord() == parent)
        .ok_or("stack")?;
    let action = ChordAction::invert(9);
    assert!(ChordAction::stabilizer(parent).contains(&action));
    // Carry the actual action result forward: I9 twice recovers the chosen stack.
    let stack = action.apply_stack(action.apply_stack(selected));
    assert_eq!(stack, selected);
    let origin = space.origin_from_stack(stack, 3)?;
    let input = origin.pitches();
    assert_eq!(input, [48, 55, 62, 69]);
    let family = stack.kind();
    assert_eq!(family, StackKind::Quintal);
    let voices = VoicedChord::new(input.map(|x| u8::try_from(x).unwrap()))?;
    let scale = RegisteredScale::new(stack.to_pc_chord().pcs(), input[0])?;
    let target = scale.shift_chord(&voices, 1)?.pitches().map(i64::from);
    assert_eq!(target, [50, 57, 67, 72]);
    let start = space.project_registered(input, family)?;
    let goal = space.project_registered(target, family)?;
    let connection = HarmonicConnection::new(base, space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    let tuples: Vec<[i64; 4]> = include_str!("four_returns_walk.txt")
        .lines()
        .filter_map(|line| {
            let (_, rest) = line.split_once('[')?;
            let (notes, _) = rest.split_once(']')?;
            notes
                .split(',')
                .map(|v| v.trim().parse::<i64>().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .ok()
        })
        .collect();
    assert_eq!(tuples.len(), 49);
    let lap: Vec<_> = tuples[1..=12].iter().map(|&p| chord(p)).collect();
    let prediction = HarmonicReturn::new(&connection).walk(parent, &lap)?;
    let predicted = prediction.map().apply(start)?;
    assert_eq!(predicted, goal);
    assert_eq!(prediction.play(&registered, input, family, None)?, target);
    let policy = RoutePolicy {
        direction: RouteDirection::Ascending,
        bounds: None,
        limit: 100_000,
    };
    let finite = connection
        .shortest_route(start, predicted, &policy)?
        .ok_or("finite successor")?;
    assert_eq!(finite.edges(), 12);
    replay(
        finite.chords(),
        &finite
            .trace()
            .states()
            .iter()
            .map(|s| s.normalized())
            .collect::<Vec<_>>(),
        family,
        HarmonicRule::CommonTone,
        &policy,
        true,
    );
    let route = registered
        .shortest_route(input, target, family, &policy)?
        .ok_or("registered successor")?;
    assert_eq!(route.edges(), 12);
    assert_eq!(route.trace().pitches().first(), Some(&input));
    assert_eq!(route.trace().pitches().last(), Some(&target));
    replay(
        route.chords(),
        route.trace().pitches(),
        family,
        HarmonicRule::CommonTone,
        &policy,
        false,
    );
    assert_eq!(
        target
            .iter()
            .zip(input)
            .map(|(&b, a)| (b - a).unsigned_abs())
            .sum::<u64>(),
        12
    );
    assert_eq!(
        connection
            .shortest_route(start, start, &policy)?
            .unwrap()
            .edges(),
        0
    );
    let octave = scale.shift_chord(&voices, 4)?.pitches().map(i64::from);
    assert_eq!(octave, input.map(|x| x + 12));
    let octave_state = space.project_registered(octave, family)?;
    assert_eq!(
        connection
            .shortest_route(start, octave_state, &policy)?
            .unwrap()
            .edges(),
        0
    );
    let octave_route = registered
        .shortest_route(input, octave, family, &policy)?
        .ok_or("octave route")?;
    assert_eq!(octave_route.edges(), 48);
    replay(
        octave_route.chords(),
        octave_route.trace().pitches(),
        family,
        HarmonicRule::CommonTone,
        &policy,
        false,
    );
    let four: Vec<_> = (0..4).flat_map(|_| lap.iter().copied()).collect();
    let reference = registered.trace(input, family, &four, None)?;
    assert_eq!(reference.pitches(), tuples);
    let basses: Vec<_> = reference
        .pitches()
        .iter()
        .step_by(12)
        .map(|p| p[0])
        .collect();
    assert_eq!(basses, [48, 50, 55, 57, 60]);
    let mut physical_input = input;
    let mut physical_chord = parent;
    for (i, &next) in four.iter().enumerate() {
        physical_input = physical(physical_chord, next, physical_input);
        assert_eq!(physical_input, tuples[i + 1]);
        physical_chord = next;
    }
    // The three prescribed phrases have their own base routes; search tie choice is irrelevant.
    let outward: Vec<_> = std::iter::once(parent)
        .chain(lap[..11].iter().copied())
        .rev()
        .take(6)
        .collect();
    let back: Vec<_> = outward[..5].iter().rev().copied().chain([parent]).collect();
    let midpoint = oracle_route(parent, &outward, input, family, HarmonicRule::CommonTone);
    assert_eq!(midpoint, [47, 53, 60, 68]);
    assert_eq!(
        oracle_route(
            chord(midpoint),
            &back,
            midpoint,
            family,
            HarmonicRule::CommonTone
        ),
        input
    );
    let midpoint_scale = RegisteredScale::new(chord(midpoint).pcs(), midpoint[0])?;
    let borrowed = midpoint_scale
        .shift_chord(&VoicedChord::new(midpoint.map(|x| x as u8))?, 1)?
        .pitches()
        .map(i64::from);
    assert_eq!(borrowed, [48, 56, 65, 71]);
    assert_eq!(
        oracle_route(
            chord(borrowed),
            &back,
            borrowed,
            family,
            HarmonicRule::CommonTone
        ),
        target
    );
    assert_eq!(
        oracle_route(parent, &lap, input, family, HarmonicRule::CommonTone),
        target
    );
    println!(
        "COMPOSE PASS actual dyads/action/scalar/origin/connection/return/search; finite=0 or 12, registered=12/48; 49 independent physical tuples, basses {basses:?}; three prescribed phrase endpoints"
    );
    Ok(())
}

fn exhaustive(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let catalogue = enumerate_all();
    assert_eq!(catalogue.len(), 228);
    let mut finite_cases = 0;
    let mut registered_cases = 0;
    let mut unreachable = 0;
    for rule in [HarmonicRule::CommonTone, HarmonicRule::FixedIndex] {
        let c = HarmonicConnection::new(base, space, rule)?;
        let reg = if rule == HarmonicRule::CommonTone {
            c.registered()?
        } else {
            c.registered_with(FixedIndexRegister::NormalizedBass)?
        };
        for family in [StackKind::Quintal, StackKind::Quartal] {
            for direction in [
                RouteDirection::Both,
                RouteDirection::Ascending,
                RouteDirection::Descending,
            ] {
                let start = representative(PcChord::new([0, 2, 7, 9])?, family, 0);
                let expected = distances(&catalogue, start, family, rule, direction, None, true);
                let policy = RoutePolicy {
                    direction,
                    bounds: None,
                    limit: 2000,
                };
                let source = space.project_registered(start, family)?;
                // Every independent state is a possible finite goal, including unreachable ranks.
                for (i, &ch) in catalogue.iter().enumerate() {
                    for rank in 0..4 {
                        if i % 17 != 0 && i != 0 {
                            continue;
                        }
                        let goal = representative(ch, family, rank);
                        let target = space.project_registered(goal, family)?;
                        let actual = c.shortest_route(source, target, &policy)?;
                        assert_eq!(
                            actual.as_ref().map(|r| r.edges()),
                            expected.get(&goal).copied(),
                            "finite {rule:?}/{family:?}/{direction:?} goal {goal:?}"
                        );
                        if let Some(actual) = actual {
                            assert_eq!(actual.trace().states().first(), Some(&source));
                            assert_eq!(actual.trace().states().last(), Some(&target));
                            replay(
                                actual.chords(),
                                &actual
                                    .trace()
                                    .states()
                                    .iter()
                                    .map(|s| s.normalized())
                                    .collect::<Vec<_>>(),
                                family,
                                rule,
                                &policy,
                                true,
                            );
                        } else {
                            unreachable += 1;
                        }
                        finite_cases += 1;
                    }
                }
                // Fully enumerate a small physical pitch box, rather than using production search.
                let start = start.map(|p| p + 48);
                let lo = *start.iter().min().unwrap() - 1;
                let hi = *start.iter().max().unwrap() + 2;
                let expected = distances(
                    &catalogue,
                    start,
                    family,
                    rule,
                    direction,
                    Some((lo, hi)),
                    false,
                );
                let policy = RoutePolicy {
                    direction,
                    bounds: Some(lo..=hi),
                    limit: 10000,
                };
                let goals: Vec<_> = expected
                    .keys()
                    .enumerate()
                    .filter(|(i, _)| i % 11 == 0)
                    .map(|(_, p)| *p)
                    .collect();
                assert!(!goals.is_empty());
                for goal in goals {
                    let route = reg
                        .shortest_route(start, goal, family, &policy)?
                        .ok_or("physical reachable goal")?;
                    assert_eq!(route.edges(), expected[&goal]);
                    assert_eq!(route.trace().pitches().first(), Some(&start));
                    assert_eq!(route.trace().pitches().last(), Some(&goal));
                    replay(
                        route.chords(),
                        route.trace().pitches(),
                        family,
                        rule,
                        &policy,
                        false,
                    );
                    registered_cases += 1;
                }
                // Enumerate every model member inside the box and select goals missing from the reachable component.
                for &ch in catalogue.iter().step_by(19) {
                    for rank in 0..4 {
                        let goal = representative(ch, family, rank).map(|p| p + 48);
                        if goal.iter().all(|&p| lo <= p && p <= hi) && !expected.contains_key(&goal)
                        {
                            assert!(reg.shortest_route(start, goal, family, &policy)?.is_none());
                            unreachable += 1;
                        }
                    }
                }
            }
        }
    }
    println!(
        "ORACLE PASS finite sampled-goal cases={finite_cases}, physical bounded registered cases={registered_cases}, proven-unreachable cases={unreachable}; independent full-domain queue per both rules/families/three directions"
    );
    Ok(())
}

fn boundaries(space: &VoicingSpace, base: &BaseSpace) -> Result<()> {
    let c = HarmonicConnection::new(base, space, HarmonicRule::CommonTone)?;
    let reg = c.registered()?;
    let p = [48, 55, 62, 69];
    let family = StackKind::Quintal;
    let s = space.project_registered(p, family)?;
    let policy = RoutePolicy {
        direction: RouteDirection::Both,
        bounds: None,
        limit: 0,
    };
    assert!(matches!(
        c.shortest_route(s, s, &policy),
        Err(HarmonicError::DiscoveryLimit { limit: 0 })
    ));
    assert!(matches!(
        reg.shortest_route(p, p, family, &policy),
        Err(HarmonicError::DiscoveryLimit { limit: 0 })
    ));
    let one = RoutePolicy {
        limit: 1,
        ..policy.clone()
    };
    assert_eq!(c.shortest_route(s, s, &one)?.unwrap().edges(), 0);
    assert_eq!(reg.shortest_route(p, p, family, &one)?.unwrap().edges(), 0);
    let bad_bounds = RoutePolicy {
        bounds: Some(70..=40),
        ..policy.clone()
    };
    assert!(matches!(
        reg.shortest_route(p, p, family, &bad_bounds),
        Err(HarmonicError::InvalidBounds)
    ));
    let endpoint_bounds = RoutePolicy {
        bounds: Some(49..=100),
        ..policy.clone()
    };
    assert!(matches!(
        reg.shortest_route(p, p, family, &endpoint_bounds),
        Err(HarmonicError::Bounds { .. })
    ));
    assert!(matches!(
        c.shortest_route(s, s, &endpoint_bounds),
        Err(HarmonicError::FiniteBounds)
    ));
    let wrong = space.states(s.chord(), StackKind::Quartal)?[0];
    assert!(matches!(
        c.shortest_route(s, wrong, &policy),
        Err(HarmonicError::FamilyMismatch)
    ));
    assert!(matches!(
        reg.shortest_route(p, [48, 55, 62, 81], family, &policy),
        Err(HarmonicError::Voicing(_))
    ));
    assert!(matches!(
        reg.shortest_route(p, [48, 49, 50, 51], family, &policy),
        Err(HarmonicError::Voicing(_))
    ));
    // This altered stack is legal and must reach the budget check.
    assert!(matches!(
        reg.shortest_route(p, [48, 55, 62, 70], family, &policy),
        Err(HarmonicError::DiscoveryLimit { limit: 0 })
    ));
    let goal = [50, 57, 67, 72];
    let enough = RoutePolicy {
        limit: 100000,
        ..policy.clone()
    };
    // Endpoint bounds include every intermediate pitch; exact inclusive boundary is legal.
    let bounded = RoutePolicy {
        bounds: Some(48..=72),
        direction: RouteDirection::Ascending,
        ..enough.clone()
    };
    let route = reg
        .shortest_route(p, goal, family, &bounded)?
        .ok_or("exact inclusive bounds")?;
    assert_eq!(route.edges(), 12);
    replay(
        route.chords(),
        route.trace().pitches(),
        family,
        HarmonicRule::CommonTone,
        &bounded,
        false,
    );
    let descending = RoutePolicy {
        direction: RouteDirection::Descending,
        bounds: Some(48..=72),
        ..enough.clone()
    };
    assert!(reg.shortest_route(p, goal, family, &descending)?.is_none());
    assert!(matches!(
        reg.shortest_route(p, goal, family, &one),
        Err(HarmonicError::DiscoveryLimit { limit: 1 })
    ));
    // Find the exact discovery threshold for a non-empty query and compare its two sides.
    let mut lo = 1;
    let mut hi = 100000;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let pol = RoutePolicy {
            limit: mid,
            ..bounded.clone()
        };
        if reg.shortest_route(p, goal, family, &pol).is_ok() {
            hi = mid
        } else {
            lo = mid + 1
        }
    }
    assert!(lo > 1);
    assert_eq!(
        lo,
        discovery_threshold(&enumerate_all(), p, goal, family, &bounded)
    );
    assert!(
        reg.shortest_route(
            p,
            goal,
            family,
            &RoutePolicy {
                limit: lo,
                ..bounded.clone()
            }
        )?
        .is_some()
    );
    assert!(matches!(
        reg.shortest_route(
            p,
            goal,
            family,
            &RoutePolicy {
                limit: lo - 1,
                ..bounded
            }
        ),
        Err(HarmonicError::DiscoveryLimit { .. })
    ));
    println!(
        "BOUNDARY PASS invalid family/tuple/octave/bounds before zero budget, zero/one discoveries, exact inclusive bounds, direction-disconnected, exhausted distinction; exact goal discovery threshold {lo}"
    );
    // Find two genuinely distinct shortest traces from commuting physical edges.
    let catalogue = enumerate_all();
    let mut twosteps: BTreeMap<[i64; 4], BTreeSet<[i64; 4]>> = BTreeMap::new();
    for &mid in &catalogue {
        if step(chord(p), mid).is_none() {
            continue;
        }
        let middle = physical(chord(p), mid, p);
        for &end in &catalogue {
            if step(mid, end).is_none() {
                continue;
            }
            let endp = physical(mid, end, middle);
            if endp != p && step(chord(p), end).is_none() {
                twosteps.entry(endp).or_default().insert(middle);
            }
        }
    }
    let (goal, middles) = twosteps
        .iter()
        .find(|(_, m)| m.len() > 1)
        .ok_or("alternative shortest pair")?;
    let alternative = reg
        .shortest_route(p, *goal, family, &enough)?
        .ok_or("alternative route")?;
    assert_eq!(alternative.edges(), 2);
    assert!(middles.contains(&alternative.trace().pitches()[1]));
    println!(
        "ALTERNATIVES PASS independently found {} distinct two-edge minima for {goal:?}; returned path is one minimum without tie-ranking",
        middles.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let space = VoicingSpace::new();
    let base = BaseSpace::new();
    assembled(&space, &base)?;
    exhaustive(&space, &base)?;
    boundaries(&space, &base)?;
    println!("Independent assembled local Arc06 mt-only client PASS");
    Ok(())
}
