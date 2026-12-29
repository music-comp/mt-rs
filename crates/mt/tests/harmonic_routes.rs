//! Public route contracts for finite and registered musical goals.
use music_comp_mt::{
    oth::{
        FixedIndexRegister, HarmonicConnection, HarmonicError, HarmonicRule, RouteDirection,
        RoutePolicy, VoicingSpace,
    },
    quintal::{BaseSpace, StackKind},
    scale::RegisteredScale,
};

fn policy(
    direction: RouteDirection,
    bounds: Option<std::ops::RangeInclusive<i64>>,
    limit: usize,
) -> RoutePolicy {
    RoutePolicy {
        direction,
        bounds,
        limit,
    }
}

#[test]
fn common_tone_routes_replay_and_reach_registered_goals() -> Result<(), Box<dyn std::error::Error>>
{
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    for family in [StackKind::Quintal, StackKind::Quartal] {
        let opening = if family == StackKind::Quintal {
            [48, 55, 62, 69]
        } else {
            [48, 53, 58, 63]
        };
        let chord = music_comp_mt::quintal::PcChord::new(opening.map(|p| p as u8 % 12))?;
        let scale = RegisteredScale::new(chord.pcs(), opening[0])?;
        let goal: [i64; 4] = scale
            .shift_voices(&opening, 1, None)?
            .into_iter()
            .map(|m| m.coordinate)
            .collect::<Vec<_>>()
            .try_into()
            .expect("four voices");
        let ascending = policy(RouteDirection::Ascending, Some(0..=127), 100000);
        for target in [goal, opening.map(|p| p + 12)] {
            let route = registered
                .shortest_route(opening, target, family, &ascending)?
                .expect("ascending route");
            let pitches = route.trace().pitches();
            assert_eq!(pitches.first(), Some(&opening));
            assert_eq!(pitches.last(), Some(&target));
            assert_eq!(route.edges(), pitches.len() - 1);
            assert_eq!(
                route.edges() as i64,
                target.iter().zip(opening).map(|(a, b)| a - b).sum::<i64>()
            );
            for pair in pitches.windows(2) {
                let moves: Vec<_> = pair[0].iter().zip(pair[1]).map(|(a, b)| b - a).collect();
                assert_eq!(moves.iter().filter(|&&d| d == 1).count(), 1);
                assert!(moves.iter().all(|&d| d == 0 || d == 1));
            }
            let replay = registered.trace(opening, family, &route.chords()[1..], Some(0..=127))?;
            assert_eq!(replay.pitches(), pitches);
            let descending = policy(RouteDirection::Descending, Some(0..=127), 100000);
            let back = registered
                .shortest_route(target, opening, family, &descending)?
                .expect("descending route");
            assert_eq!(back.edges(), route.edges());
        }
        let start = space.project_registered(opening, family)?;
        let same = connection
            .shortest_route(start, start, &policy(RouteDirection::Both, None, 1))?
            .expect("empty route");
        assert_eq!(same.edges(), 0);
        assert_eq!(same.trace().states(), &[start]);
    }
    Ok(())
}

#[test]
fn policy_validation_and_budget_are_distinct() -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let c = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let r = c.registered()?;
    let p = [48, 55, 62, 69];
    let f = StackKind::Quintal;
    let s = space.project_registered(p, f)?;
    let zero = policy(RouteDirection::Both, None, 0);
    assert!(matches!(
        c.shortest_route(s, s, &zero),
        Err(HarmonicError::DiscoveryLimit { limit: 0 })
    ));
    assert!(matches!(
        r.shortest_route(p, p, f, &zero),
        Err(HarmonicError::DiscoveryLimit { limit: 0 })
    ));
    let bad_bounds = policy(
        RouteDirection::Both,
        Some(std::ops::RangeInclusive::new(70, 48)),
        0,
    );
    assert!(matches!(
        r.shortest_route(p, p, f, &bad_bounds),
        Err(HarmonicError::InvalidBounds)
    ));
    let bounds = policy(RouteDirection::Both, Some(49..=69), 0);
    assert!(matches!(
        r.shortest_route(p, p, f, &bounds),
        Err(HarmonicError::Bounds { .. })
    ));
    assert!(matches!(
        c.shortest_route(s, s, &bounds),
        Err(HarmonicError::FiniteBounds)
    ));
    let invalid = [48, 55, 62, 81];
    assert!(matches!(
        r.shortest_route(p, invalid, f, &zero),
        Err(HarmonicError::Voicing(_))
    ));
    let other = space.project_registered([48, 53, 58, 63], StackKind::Quartal)?;
    assert!(matches!(
        c.shortest_route(s, other, &zero),
        Err(HarmonicError::FamilyMismatch)
    ));
    let target = [50, 57, 67, 72];
    let tiny = policy(RouteDirection::Ascending, Some(0..=127), 1);
    assert!(matches!(
        r.shortest_route(p, target, f, &tiny),
        Err(HarmonicError::DiscoveryLimit { limit: 1 })
    ));
    let descending = policy(RouteDirection::Descending, Some(48..=72), 100000);
    assert!(r.shortest_route(p, target, f, &descending)?.is_none());
    Ok(())
}

#[test]
fn fixed_index_requires_explicit_register() -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let c = HarmonicConnection::new(&base, &space, HarmonicRule::FixedIndex)?;
    assert!(matches!(
        c.registered(),
        Err(HarmonicError::RegisterPolicyRequired)
    ));
    let r = c.registered_with(FixedIndexRegister::NormalizedBass)?;
    for f in [StackKind::Quintal, StackKind::Quartal] {
        let start = if f == StackKind::Quintal {
            [48, 55, 62, 69]
        } else {
            [48, 53, 58, 63]
        };
        let policy = policy(RouteDirection::Both, Some(0..=127), 1);
        let route = r
            .shortest_route(start, start, f, &policy)?
            .expect("empty route");
        assert_eq!(route.edges(), 0);
        assert_eq!(route.trace().pitches(), &[start]);
        let impossible = start.map(|p| p + 12);
        let policy = RoutePolicy {
            limit: 10000,
            ..policy
        };
        assert!(r.shortest_route(start, impossible, f, &policy)?.is_none());
    }
    let common = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    assert!(matches!(
        common.registered_with(FixedIndexRegister::NormalizedBass),
        Err(HarmonicError::UnexpectedRegisterPolicy)
    ));
    Ok(())
}

#[test]
fn signed_register_boundary_prunes_unrepresentable_neighbours(
) -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let c = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let r = c.registered()?;
    let opening = [48_i64, 55, 62, 69];
    let shift = (i64::MAX - 69).div_euclid(12) * 12;
    let start = opening.map(|p| p + shift);
    let below = start.map(|p| p - 12);
    let policy = policy(RouteDirection::Ascending, None, 10000);
    assert!(r
        .shortest_route(start, below, StackKind::Quintal, &policy)?
        .is_none());
    let back = r
        .shortest_route(
            start,
            below,
            StackKind::Quintal,
            &RoutePolicy {
                direction: RouteDirection::Descending,
                ..policy
            },
        )?
        .expect("descending octave");
    assert_eq!(back.edges(), 48);
    assert_eq!(back.trace().pitches().last(), Some(&below));
    Ok(())
}
