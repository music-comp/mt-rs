//! Reconcile DM-08's Four Returns representatives with Arc03 bass normalization.
//! The only dependency is music-comp-mt. Pass the staged Four Returns catalogue.txt.
use music_comp_mt::{
    oth::{HarmonicConnection, HarmonicRule, VoicingSpace},
    quintal::{
        BaseSpace, PcChord,
        StackKind::{Quartal, Quintal},
    },
    scale::RegisteredScale,
};
use std::{env, fs};
type Row = [i64; 4];
fn octave(actual: Row, reference: Row) -> i64 {
    let d = actual[0] - reference[0];
    assert_eq!(d % 12, 0);
    assert_eq!(actual, reference.map(|p| p + d));
    d / 12
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let physical = connection.registered()?;
    let catalogue = fs::read_to_string(env::args_os().nth(1).ok_or("catalogue.txt path")?)?;
    let mut seeds = vec![];
    for (idx, line) in catalogue.lines().enumerate() {
        let p: Vec<i64> = line
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        assert_eq!(p.len(), 12);
        let chord = PcChord::new(std::array::from_fn(|i| u8::try_from(p[i]).unwrap()))?;
        assert_eq!(chord, base.chords()[idx]);
        let mut voices = vec![];
        for (family, part) in [(Quintal, &p[4..8]), (Quartal, &p[8..12])] {
            let root: Row = part.try_into()?;
            let scale = RegisteredScale::new(chord.pcs(), root[0])?;
            for k in 0..4 {
                let moved = scale.shift_voices(&root, k, None)?;
                let tuple = std::array::from_fn(|i| moved[i].coordinate);
                let state = space.project_registered(tuple, family)?;
                assert_eq!(state.successor_rank(), k as u8);
                voices.push((state, tuple));
            }
        }
        seeds.push(voices);
    }
    assert_eq!(seeds.len(), 228);
    let mut totals = [0; 4];
    let mut cases = 0;
    for (from, to) in base.arcs() {
        let a = base.chords()[from];
        let b = base.chords()[to];
        let mut historic = vec![];
        let mut normal = vec![];
        let mut perm = vec![];
        for &(source, x) in &seeds[from] {
            let family = source.family();
            let play = |v| {
                physical
                    .trace(v, family, &[b], None)
                    .map(|t| t.pitches()[1])
            };
            let y = play(x)?;
            let target = space.project_registered(y, family)?;
            let dest = seeds[to].iter().find(|(s, _)| *s == target).unwrap().1;
            let h = octave(y, dest);
            let n = octave(play(source.normalized())?, target.normalized());
            let bx = octave(x, source.normalized());
            let by = octave(dest, target.normalized());
            assert_eq!(h, n + bx - by);
            assert_eq!(y, target.normalized().map(|p| p + 12 * (bx + n)));
            assert_eq!(physical.trace(y, family, &[a], None)?.pitches()[1], x);
            assert_eq!(
                octave(physical.trace(dest, family, &[a], None)?.pitches()[1], x),
                -h
            );
            perm.push(target.successor_rank());
            historic.push(h);
            normal.push(n);
            cases += 1;
        }
        let varies = |v: &[i64]| usize::from(v.iter().any(|x| *x != v[0]));
        totals[2 * varies(&historic) + varies(&normal)] += 1;
        if a.pcs() == [0, 1, 4, 7] && b.pcs() == [0, 1, 4, 8] {
            assert_eq!(&perm[..4], &[1, 2, 3, 0]);
            assert_eq!(&historic[..4], &[0, 0, 0, 1]);
            assert_eq!(&normal[..4], &[0; 4]);
            println!(
                "DM-08 quintal [0,1,4,7] -> [0,1,4,8]: successor ranks {:?}, original offsets {:?}, bass-normalized offsets {:?}",
                &perm[..4],
                &historic[..4],
                &normal[..4]
            );
        }
    }
    assert_eq!(cases, 9600);
    assert_eq!(totals[2] + totals[3], 290);
    assert_eq!(totals[1] + totals[3], 100);
    println!("Directed edge counts [neither varies, bass only, original only, both] = {totals:?}");
    println!(
        "All {cases} ordered tuples agree after changing representatives; all reverse offsets checked at destination ranks."
    );
    Ok(())
}
