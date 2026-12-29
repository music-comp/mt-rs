//! Independently check the two MIDI files against the reference and a physical quartet.
//! Usage: performance walk.txt Four-returns.mid [Borrowed.mid preview.wav]
use midly::{MetaMessage as Meta, MidiMessage as Msg, Smf, Timing, TrackEventKind as Kind};
use std::{env, ffi::OsStr, fs};
mod audio;
mod pair;
type Quartet = [u8; 4];
type Note = (u32, u32, u8, u8);
type Parts = [Vec<Note>; 4];
type Stop = (u32, u32, Quartet);
const Q: u32 = 480;
const END: u32 = 52 * Q;
const TEMPO: u32 = 60_000_000 / 76;
fn chord(p: Quartet) -> Quartet {
    let mut c = p.map(|k| k % 12);
    c.sort_unstable();
    assert!(c.windows(2).all(|w| w[0] < w[1]));
    c
}
// Work in absolute semitones. No mt-rs operation contributes to the expected notes.
fn step(mut p: Quartet, base: Quartet, rise: bool) -> Quartet {
    let to = chord(base);
    let mut changes = 0;
    for x in &mut p {
        if !to.contains(&(*x % 12)) {
            *x = if rise { *x + 1 } else { *x - 1 };
            changes += 1;
        }
    }
    assert_eq!(changes, 1);
    assert_eq!(chord(p), to);
    p
}
fn reference(path: &OsStr) -> Vec<Quartet> {
    let rows: Vec<Quartet> = fs::read_to_string(path)
        .unwrap()
        .lines()
        .skip(1)
        .enumerate()
        .map(|(i, line)| {
            let (labels, rest) = line.split_once('[').unwrap();
            let pair = labels
                .split_whitespace()
                .map(|x| x.parse::<usize>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(
                pair,
                if i == 0 {
                    [0, 0]
                } else {
                    [i.div_ceil(12), (i - 1) % 12 + 1]
                }
            );
            rest.split_once(']')
                .unwrap()
                .0
                .split(',')
                .map(|x| x.trim().parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!(rows.len(), 49);
    assert_eq!(rows[0], [48, 55, 62, 69]);
    for i in 1..=48 {
        assert_eq!(step(rows[i - 1], rows[i % 12], true), rows[i]);
    }
    assert_eq!(
        rows.iter().step_by(12).map(|p| p[0]).collect::<Vec<_>>(),
        [48, 50, 55, 57, 60]
    );
    assert_eq!(rows[48], rows[0].map(|x| x + 12));
    rows
}
fn performance(rows: &[Quartet]) -> Vec<Stop> {
    let mut stops = vec![];
    let mut beat = 0;
    for phrase in 0..3 {
        let mut v = vec![rows[0]];
        for i in 1..=6 {
            let base = if phrase == 2 { i } else { 12 - i };
            v.push(step(*v.last().unwrap(), rows[base], phrase == 2));
        }
        if phrase == 1 {
            let pcs = chord(v[6]);
            v.push(v[6].map(|x| (x + 1..=x + 12).find(|p| pcs.contains(&(p % 12))).unwrap()));
            assert_eq!(v[7], rows[6]);
        }
        for base in &rows[7..=12] {
            v.push(step(*v.last().unwrap(), *base, true));
        }
        assert_eq!(
            v[6],
            if phrase == 2 {
                [48, 56, 65, 71]
            } else {
                [47, 53, 60, 68]
            }
        );
        assert_eq!(
            *v.last().unwrap(),
            if phrase == 0 { rows[0] } else { rows[12] }
        );
        assert_eq!(beat, [0, 17, 36][phrase]);
        println!("Phrase {} begins on beat {beat}", phrase + 1);
        for (i, &p) in v.iter().enumerate() {
            let held = i == 0 || i == 6 || (phrase == 1 && i == 7) || i == v.len() - 1;
            let next = beat + if held { 2 } else { 1 };
            stops.push((beat * Q, next * Q, p));
            println!("  {beat:>2}..{next:>2}   {p:?}");
            beat = next;
        }
        beat += 1;
    }
    assert_eq!(stops.len(), 40);
    assert_eq!(stops.last().unwrap().1, END);
    stops
}
fn decode(path: &OsStr, stops: &[Stop], tempo: u32) -> Parts {
    let mut parts: Parts = Default::default();
    let mut program = [None; 4];
    let mut tempos = Vec::new();
    let bytes = fs::read(path).unwrap();
    let smf = Smf::parse(&bytes).unwrap();
    assert_eq!(
        smf.header.timing,
        Timing::Metrical(Q.try_into().map(midly::num::u15::new).unwrap())
    );
    let mut last = 0;
    for track in smf.tracks {
        let mut t = 0;
        let mut open = [None; 4];
        assert!(matches!(
            track.last().unwrap().kind,
            Kind::Meta(Meta::EndOfTrack)
        ));
        for event in track {
            t += event.delta.as_int();
            match event.kind {
                Kind::Midi { channel, message } => {
                    let k = channel.as_int() as usize;
                    match message {
                        Msg::ProgramChange { program: p } => {
                            assert_eq!(t, 0);
                            assert!(program[k].replace(p.as_int()).is_none());
                        }
                        Msg::NoteOn { key, vel } if vel.as_int() != 0 => {
                            assert!(open[k].replace((t, key.as_int(), vel.as_int())).is_none());
                        }
                        Msg::NoteOff { key, .. } | Msg::NoteOn { key, .. } => {
                            let (on, p, velocity) = open[k].take().expect("unpaired note release");
                            assert_eq!(p, key.as_int());
                            assert!(t > on);
                            parts[k].push((on, t, p, velocity));
                        }
                        _ => panic!("unexpected MIDI controls"),
                    }
                }
                Kind::Meta(Meta::Tempo(us)) => tempos.push((t, us.as_int())),
                Kind::Meta(_) => {}
                _ => panic!("external events"),
            }
        }
        assert_eq!(open, [None; 4]);
        last = last.max(t);
    }
    assert_eq!(program.map(Option::unwrap), [70, 71, 68, 73]);
    assert_eq!(tempos.len(), 1);
    assert_eq!(tempos[0].0, 0);
    assert!(tempos[0].1.abs_diff(tempo) <= 1);
    assert_eq!(last, stops.last().unwrap().1);
    let mut count = 0;
    for (k, part) in parts.iter().enumerate() {
        let mut expected: Vec<(u32, u32, u8)> = vec![];
        for &(a, b, row) in stops {
            if let Some(prev) = expected.last_mut()
                && prev.1 == a
                && prev.2 == row[k]
            {
                prev.1 = b;
                continue;
            }
            expected.push((a, b, row[k]));
        }
        let actual = part
            .iter()
            .map(|&(on, off, key, _)| (on, off, key))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "part {k}");
        count += part.len();
    }
    assert_eq!(count, if stops.len() == 26 { 32 } else { 52 });
    println!(
        "{} stops, {} attacks, {} paired releases, cutoff tick {last}, tempo {} us/quarter",
        stops.len(),
        count,
        count,
        tempos[0].1
    );
    parts
}
fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let rows = reference(&args[0]);
    let mut original = Vec::<Stop>::new();
    for (i, &p) in rows.iter().enumerate() {
        let beat = ((i / 12) * 16 + i % 12) as u32;
        if let Some(prev) = original.last_mut() {
            prev.1 = beat * Q;
        }
        original.push((beat * Q, 68 * Q, p));
    }
    decode(&args[1], &original, 500000);

    if args.len() == 5 {
        assert_eq!(args[2], "--pair");
        pair::write(&rows, &args[3], &args[4]);
    } else if args.len() == 4 {
        let notes = decode(&args[2], &performance(&rows), TEMPO);
        audio::render(&notes, &args[3], END);
    } else {
        assert_eq!(args.len(), 2);
    }
}
