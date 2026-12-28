//! External public client. Write one four-key row per bar to the supplied file.
use music_comp_mt::{
    oth::{ChordAction, DyadSequence, DyadSpace, PcDyad},
    scale::{RegisteredMove, RegisteredScale, chromatic_shift},
};
use std::{env, fs};
type Row = [i64; 4];
fn keys(xs: &[RegisteredMove]) -> Row {
    assert_eq!(xs.len(), 4);
    std::array::from_fn(|i| xs[i].coordinate)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dyads = [PcDyad::new([0, 7])?, PcDyad::new([4, 11])?];
    let events = DyadSequence::new(dyads);
    let space = DyadSpace::new();
    let links = space.connectors(&events, [0, 1])?;
    let [link] = links
        .iter()
        .filter(|l| l.lineage.pure_count() == 2)
        .collect::<Vec<_>>()[..]
    else {
        return Err("expected one bridge".into());
    };
    let symbol = link.lineage.parents[0];
    let stack = symbol.stack();
    let voiced = symbol.voicing(3)?;
    let c = voiced.pitches().map(i64::from);
    let a = RegisteredScale::new(stack.to_pc_chord().pcs(), c[0])?;
    let pcs = dyads
        .map(|d| d.pcs())
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let b = RegisteredScale::new(pcs.clone(), c[0])?;
    let high = RegisteredScale::new(pcs, c[0] + 12)?;
    let mut semitone = c;
    for pitch in &mut semitone {
        *pitch = chromatic_shift(*pitch, 1)?.coordinate;
    }
    assert_eq!(
        semitone.map(|x| (x % 12) as u8),
        ChordAction::transpose(1)
            .apply_stack(stack)
            .pitch_classes_in_stack_order()
    );
    let midi = || Some(0..=127);
    let walk = a.played_steps(&c, &[1, 1, 1, 1], midi())?;
    let [one, two, three, octave]: [Row; 4] = walk
        .iter()
        .map(|s| keys(s))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert_eq!(one, a.shift_chord(&voiced, 1)?.pitches().map(i64::from));
    assert_eq!(keys(&a.shift_voices(&one, -1, midi())?), c);
    assert_eq!(keys(&a.shift_voices(&c, 4, midi())?), octave);
    assert_eq!(octave, c.map(|x| x + 12));
    let borrowed = keys(&a.map_voices(&b, &c, 0, midi())?);
    let next = keys(&a.map_voices(&b, &c, 1, midi())?);
    let lifted = keys(&a.map_voices(&high, &c, 0, midi())?);
    assert_eq!(borrowed, [48, 55, 64, 71]);
    assert_eq!(lifted, borrowed.map(|x| x + 12));
    assert_eq!(lifted, keys(&a.map_voices(&b, &octave, 0, midi())?));
    assert_eq!(keys(&b.map_voices(&a, &next, 0, midi())?), one);
    assert_eq!(keys(&high.map_voices(&a, &lifted, 0, midi())?), c);
    // The same endpoints can conceal an unplayable intermediate stop.
    assert_eq!(keys(&a.shift_voices(&c, 0, Some(48..=69))?), c);
    assert!(a.played_steps(&c, &[1, -1], Some(48..=69)).is_err());
    let rows = [
        c, semitone, c, one, c, borrowed, c, borrowed, next, one, two, three, octave, lifted,
        borrowed, c,
    ];
    for (n, row) in rows.iter().enumerate() {
        println!("{:02}  {row:?}", n + 1);
    }
    let data = rows
        .into_iter()
        .flatten()
        .map(u8::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    fs::write(env::args_os().nth(1).ok_or("score path")?, data)?;
    Ok(())
}
