//! Call This Zero. A score derived with the public music-comp-mt crate only.
use music_comp_mt::{
    oth::{ChordAction, DyadSequence, DyadSpace, OthSymbol, PcDyad, VoicingSpace},
    quintal::{
        PcChord,
        StackKind::{Quartal, Quintal},
    },
    scale::RegisteredScale,
};
use std::{env, fs};
type Row = [u8; 4];
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let events = DyadSequence::new([PcDyad::new([0, 7])?, PcDyad::new([4, 11])?]);
    let ds = DyadSpace::new();
    let links = ds.connectors(&events, [0, 1])?;
    let [bridge] = links
        .iter()
        .filter(|x| x.lineage.pure_count() == 2)
        .collect::<Vec<_>>()[..]
    else {
        return Err("missing bridge".into());
    };
    let symbol = bridge.lineage.parents[0];
    let stack = symbol.stack();
    let chord = stack.to_pc_chord();
    let [_, mirror]: [_; 2] = ChordAction::stabilizer(chord).try_into().unwrap();
    assert_eq!(mirror.apply_stack(stack), stack.dual());
    let opening = symbol.voicing(3)?;
    let scale = RegisteredScale::new(chord.pcs(), i64::from(opening.pitches()[0]))?;
    let step = scale.shift_chord(&opening, 1)?;
    let space = VoicingSpace::new();
    let zero = space.project(&opening, Quintal)?;
    let new_zero = space.project(&step, Quintal)?;
    assert_eq!(space.relative(zero, new_zero)?, 1);
    let back = space.relative(new_zero, zero)?;
    assert_eq!(back, 3);
    let repeated = space.place(space.apply(new_zero, 0)?, step.pitches()[0])?;
    assert_eq!(repeated, step);
    let high = space.recover(&step, Quintal, back.into())?;
    assert_eq!(high.pitches(), opening.pitches().map(|p| p + 12));
    assert_eq!(space.project(&high, Quintal)?, zero);
    assert_eq!(
        space.place(space.apply(new_zero, back.into())?, opening.pitches()[0])?,
        opening
    );
    assert_eq!(space.recover(&step, Quintal, -1)?, opening);
    let mut rows = vec![
        opening.pitches(),
        step.pitches(),
        repeated.pitches(),
        high.pitches(),
    ];
    // Traverse the native predecessor cycle on the actual mirror of the opening.
    let dual = OthSymbol::from(mirror.apply_stack(stack)).voicing(3)?;
    for n in 0..4 {
        let sounding = space.recover(&dual, Quartal, -i64::from(n))?;
        assert_eq!(space.project(&sounding, Quartal)?.rank(), n);
        rows.push(sounding.pitches());
    }
    let mut passing = rows[7];
    passing[2] += 1;
    let _ = space.project_registered(passing.map(i64::from), Quartal)?;
    rows.push(passing);
    let mut arrival = passing;
    arrival[1] -= 1;
    let altered = PcChord::new(arrival.map(|p| p % 12))?;
    let chosen = space.origin_from_stack(altered.quartal_stack_from_quintal().unwrap(), 3)?;
    let independent = space.origin_from_stack(altered.quartal_stack().unwrap(), 3)?;
    assert_ne!(chosen.stack(), independent.stack());
    assert_eq!(space.relative(chosen.state(), independent.state())?, 1);
    let at = space.project_registered(arrival.map(i64::from), Quartal)?;
    assert_eq!(at.rank(), 3);
    assert_eq!(independent.state(), at);
    assert_eq!(independent.pitches(), arrival.map(i64::from));
    rows.push(arrival);
    rows.push(
        space
            .place(space.apply(independent.state(), 0)?, arrival[0])?
            .pitches(),
    );
    let origin = space.place(independent.state(), arrival[0])?;
    for offset in 1..=3 {
        rows.push(space.recover(&origin, Quartal, offset)?.pitches());
    }
    assert_eq!(rows[13].map(i64::from), chosen.pitches());
    let mut release = rows[13];
    release[0] -= 1;
    let _ = space.project_registered(release.map(i64::from), Quartal)?;
    rows.extend([release, dual.pitches()]);
    println!(
        "Default {}  Alternate {}",
        OthSymbol::from(chosen.stack()),
        OthSymbol::from(independent.stack())
    );
    for (i, row) in rows.iter().enumerate() {
        let family = if i < 4 { Quintal } else { Quartal };
        let state = space.project_registered(row.map(i64::from), family)?;
        assert_eq!(space.place(state, row[0])?.pitches(), *row);
        println!(
            "{:02}  {row:?}  {family:?}  native {}  successor {}",
            i + 1,
            state.rank(),
            state.successor_rank()
        );
    }
    let score: Vec<Row> = rows;
    fs::write(
        env::args_os().nth(1).ok_or("score file")?,
        score.as_flattened(),
    )?;
    Ok(())
}
