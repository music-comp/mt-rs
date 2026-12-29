//! Independent project review: public mt only, no historical route input.
use music_comp_mt::{
    oth::{
        ChordAction, DyadSequence, DyadSpace, HarmonicConnection, HarmonicReturn, HarmonicRule,
        PcDyad, RouteDirection, RoutePolicy, SlotPermutation, VoicingSpace,
    },
    quintal::{BaseSpace, PcChord},
    scale::RegisteredScale,
};
use std::error::Error;
type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Pitch = [i64; 4];
fn shifted(scale: &RegisteredScale, p: Pitch, degrees: i64) -> Result<Pitch> {
    Ok(scale
        .shift_voices(&p, degrees, None)?
        .into_iter()
        .map(|m| m.coordinate)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "four voices required")?)
}
fn physical(chords: &[PcChord], tuples: &[Pitch]) {
    assert_eq!(chords.len(), tuples.len());
    for (c, p) in chords.iter().zip(tuples) {
        let mut pcs = p.map(|x| x.rem_euclid(12) as u8);
        pcs.sort();
        assert_eq!(pcs, c.pcs());
    }
    for p in tuples.windows(2) {
        let deltas = std::array::from_fn::<_, 4, _>(|v| p[1][v] - p[0][v]);
        assert_eq!(deltas.iter().filter(|&&d| d != 0).count(), 1);
        assert_eq!(deltas.iter().sum::<i64>(), 1);
    }
}
fn main() -> Result<()> {
    let dyads = DyadSpace::new();
    let first = PcDyad::new([0, 7])?;
    let second = PcDyad::new([4, 11])?;
    let connectors = dyads.connectors(&DyadSequence::new([first, second]), [0, 1])?;
    assert_eq!(connectors.len(), 7);
    let pure = connectors
        .iter()
        .filter(|c| c.lineage.pure_count() == 2)
        .collect::<Vec<_>>();
    assert_eq!(pure.len(), 1);
    let shared = PcDyad::new(pure[0].lineage.shared)?;
    let inversion = ChordAction::invert(9);
    let transformed_dyad = inversion.apply_dyad(first);
    assert_eq!(transformed_dyad, shared);
    let chord = dyads
        .chord(first, transformed_dyad)
        .ok_or("missing parent")?;
    let stack = pure[0]
        .lineage
        .parents
        .iter()
        .map(|p| p.stack())
        .find(|s| s.to_pc_chord() == chord)
        .ok_or("missing selected stack")?;
    let mut reverse = stack.pitch_classes_in_stack_order();
    reverse.reverse();
    assert_eq!(
        inversion.apply_stack(stack).pitch_classes_in_stack_order(),
        reverse
    );
    assert_eq!(
        ChordAction::stabilizer(chord),
        [ChordAction::transpose(0), inversion]
    );
    assert_eq!(
        (
            SlotPermutation::all().len(),
            SlotPermutation::kernel().len(),
            SlotPermutation::image().len()
        ),
        (24, 4, 6)
    );
    let space = VoicingSpace::new();
    let origin = space.origin_from_stack(stack, 3)?;
    let opening = origin.pitches();
    let family = origin.state().family();
    assert_eq!(opening, [48, 55, 62, 69]);
    let scale = RegisteredScale::new(chord.pcs(), opening[0])?;
    let target = shifted(&scale, opening, 1)?;
    assert_eq!(target, [50, 57, 67, 72]);
    assert_eq!(shifted(&scale, target, -1)?, opening);
    let octave = shifted(&scale, opening, 4)?;
    assert_eq!(octave, opening.map(|x| x + 12));
    let target_state = space.project_registered(target, family)?;
    let relative = space.relative(target_state, origin.state())?;
    assert_eq!(
        space.apply(target_state, i64::from(relative))?,
        origin.state()
    );
    assert_eq!(space.realize(origin.state(), opening[0])?, opening);
    let base = BaseSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    let policy = RoutePolicy {
        direction: RouteDirection::Ascending,
        bounds: Some(0..=127),
        limit: 100000,
    };
    let discovered = registered
        .shortest_route(opening, target, family, &policy)?
        .ok_or("unreachable target")?;
    assert_eq!(discovered.edges(), 12);
    physical(discovered.chords(), discovered.trace().pitches());
    let destinations = &discovered.chords()[1..];
    let analysis = HarmonicReturn::new(&connection);
    let walk = analysis.walk(chord, destinations)?;
    let predicted = walk.map().apply(origin.state())?;
    assert_eq!(predicted, target_state);
    assert!(
        connection
            .shortest_route(origin.state(), predicted, &policy)
            .is_err()
    );
    let finite_policy = RoutePolicy {
        bounds: None,
        ..policy.clone()
    };
    let finite = connection
        .shortest_route(origin.state(), predicted, &finite_policy)?
        .ok_or("unreachable predicted state")?;
    assert_eq!(finite.edges(), 12);
    let a = &discovered.chords()[1..=6];
    let b = discovered.chords()[6..12]
        .iter()
        .rev()
        .copied()
        .collect::<Vec<_>>();
    let arrival_a = *registered
        .trace(opening, family, a, None)?
        .pitches()
        .last()
        .ok_or("empty route")?;
    let arrival_b = *registered
        .trace(opening, family, &b, None)?
        .pitches()
        .last()
        .ok_or("empty route")?;
    let comparison = registered.compare(chord, a, &b)?;
    assert_eq!(comparison.apply(&space, arrival_b, family)?, arrival_a);
    assert_eq!(
        comparison.inverse()?.apply(&space, arrival_a, family)?,
        arrival_b
    );
    let mut current = opening;
    let mut basses = vec![opening[0]];
    for _ in 0..4 {
        current = walk.play(&registered, current, family, Some(0..=127))?;
        basses.push(current[0]);
    }
    assert_eq!(current, octave);
    assert_eq!(basses, [48, 50, 55, 57, 60]);
    let octave_state = space.project_registered(octave, family)?;
    assert_eq!(
        connection
            .shortest_route(origin.state(), octave_state, &finite_policy)?
            .ok_or("finite octave")?
            .edges(),
        0
    );
    let high = registered
        .shortest_route(opening, current, family, &policy)?
        .ok_or("registered octave")?;
    assert_eq!(high.edges(), 48);
    physical(high.chords(), high.trace().pitches());
    assert_eq!(analysis.tree(chord, 10000)?.elements().len(), 4);
    let fixed = HarmonicConnection::new(&base, &space, HarmonicRule::FixedIndex)?;
    assert_eq!(
        HarmonicReturn::new(&fixed)
            .tree(chord, 10000)?
            .elements()
            .len(),
        1
    );
    assert!(fixed.registered().is_err());
    println!(
        "PASS: seven connectors -> actual action -> selected stack/origin -> scalar target -> changed origin -> physical route -> destination comparison -> predicted return -> finite/registered goals"
    );
    println!(
        "opening={opening:?} target={target:?} midpoint_a={arrival_a:?} midpoint_b={arrival_b:?} basses={basses:?}"
    );
    println!(
        "successor finite/registered=12/12; octave finite/registered=0/48; groups=4/1; physical edges checked=60"
    );
    Ok(())
}
