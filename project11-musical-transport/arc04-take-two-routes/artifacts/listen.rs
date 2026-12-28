//! Six Each Way. The base itinerary follows the first circuit of Four Returns,
//! discrete-maths examples/four_returns/walk.txt at 7d25076, in opposite directions.
//! The mt-only client computes the players' parts, including the final comparison.
use music_comp_mt::{
    oth::{
        ChordAction, DyadSequence, DyadSpace, HarmonicConnection, HarmonicRule, PcDyad,
        VoicingSpace,
    },
    quintal::{
        BaseSpace, PcChord,
        StackKind::{Quartal, Quintal},
    },
    scale::RegisteredScale,
};
use std::{env, fs};
type Row = [i64; 4];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn height(v: Row) -> i64 {
    v.into_iter().sum()
}
fn main() -> Result<()> {
    let events = DyadSequence::new([PcDyad::new([0, 7])?, PcDyad::new([4, 11])?]);
    let space = DyadSpace::new();
    let links = space.connectors(&events, [0, 1])?;
    let [bridge] = links
        .iter()
        .filter(|x| x.lineage.pure_count() == 2)
        .collect::<Vec<_>>()[..]
    else {
        return Err("expected one pure bridge".into());
    };
    let symbol = bridge.lineage.parents[0];
    let chord = symbol.stack().to_pc_chord();
    assert!(
        ChordAction::stabilizer(chord)
            .into_iter()
            .any(|g| g.apply_stack(symbol.stack()) == symbol.stack().dual())
    );
    let first = symbol.voicing(3)?;
    let base = BaseSpace::new();
    let v = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &v, HarmonicRule::CommonTone)?;
    let sound = connection.registered()?;
    let route = [
        [0, 2, 7, 10],
        [0, 2, 8, 10],
        [0, 3, 8, 10],
        [0, 3, 8, 11],
        [0, 4, 8, 11],
        [0, 5, 8, 11],
        [0, 6, 8, 11],
        [1, 6, 8, 11],
        [0, 1, 6, 8],
        [0, 1, 6, 9],
        [0, 1, 7, 9],
    ]
    .map(PcChord::new)
    .into_iter()
    .collect::<std::result::Result<Vec<_>, _>>()?;
    let up = &route[..6];
    let down = route[5..].iter().rev().copied().collect::<Vec<_>>();
    let target = up[5];
    let adjust = sound.compare(chord, up, &down)?;
    let opening = first.pitches().map(i64::from);
    let mut increments = 0;
    for from in base.chords() {
        let scale = RegisteredScale::new(from.pcs(), i64::from(from.pcs()[0]))?;
        for family in [Quintal, Quartal] {
            for state in v.states(*from, family)? {
                let actual = state.normalized();
                let next = scale.shift_voices(&actual, 1, None)?;
                let higher = std::array::from_fn(|i| next[i].coordinate);
                assert_eq!(height(higher) - height(actual), 12);
                assert_eq!(v.project_registered(higher, family)?, v.apply(state, 1)?);
                increments += 1;
            }
        }
    }
    assert_eq!(increments, 1824);
    println!("{increments} scalar successors each add twelve semitones in total");
    for family in [Quintal, Quartal] {
        for state in v.states(chord, family)? {
            let start = state.normalized().map(|p| p + 48);
            let f = sound.trace(start, family, up, None)?;
            let b = sound.trace(start, family, &down, None)?;
            for (trace, direction) in [(&f, 1), (&b, -1)] {
                for pair in trace.pitches().windows(2) {
                    assert_eq!(height(pair[1]) - height(pair[0]), direction);
                    assert_eq!((0..4).filter(|&i| pair[0][i] != pair[1][i]).count(), 1);
                }
            }
            let (hi, lo) = (f.pitches()[6], b.pitches()[6]);
            let scale = RegisteredScale::new(target.pcs(), lo[0])?;
            let next = scale.shift_voices(&lo, 1, None)?;
            assert_eq!(hi, std::array::from_fn(|i| next[i].coordinate));
            assert_eq!(adjust.apply(&v, lo, family)?, hi);
            assert_eq!(adjust.inverse()?.apply(&v, hi, family)?, lo);
            let step: [i64; 4] = std::array::from_fn(|i| hi[i] - lo[i]);
            println!(
                "{family:?} rank {}   {lo:?} + {step:?} = {hi:?}",
                state.rank()
            );
        }
    }
    let f = sound.trace_midi(&first, Quintal, up)?;
    let b = sound.trace_midi(&first, Quintal, &down)?;
    let high = f.pitches()[6];
    let low = b.pitches()[6];
    assert_eq!(opening, [48, 55, 62, 69]);
    assert_eq!(high, [48, 56, 65, 71]);
    assert_eq!(low, [47, 53, 60, 68]);
    let coda = adjust.apply(&v, low, Quintal)?;
    assert_eq!(coda, high);
    let rows = f
        .pitches()
        .iter()
        .copied()
        .chain([high])
        .chain(b.pitches().iter().copied())
        .chain([coda]);
    let mut keys = vec![];
    for (i, row) in rows.enumerate() {
        println!("bar {:02}  {row:?}   total {}", i + 1, height(row));
        for p in row {
            let k = u8::try_from(p)?;
            assert!(k <= 127);
            keys.push(k);
        }
    }
    fs::write(env::args_os().nth(1).ok_or("score output path")?, keys)?;
    Ok(())
}
