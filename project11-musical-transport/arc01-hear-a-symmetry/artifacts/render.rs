//! Two Hands of Nine. Rust 2024, midly 0.5.3. Supply listen's score file and MIDI output path.
use midly::{
    Format, Header,
    MetaMessage::*,
    MidiMessage::*,
    Smf, Timing, TrackEvent,
    TrackEventKind::{Meta, Midi},
};
use std::{env, fs};
const E: u32 = 240;
const END: u32 = 18 * 6 * E;
type Part = Vec<(u32, u32, u8, u8)>;
fn main() {
    let paths = env::args_os().skip(1).collect::<Vec<_>>();
    let data = fs::read(&paths[0]).unwrap();
    assert_eq!(data.len(), 36);
    let (t, i, d) = (&data[..4], &data[4..8], &data[8..12]);
    assert_eq!(t, [48, 55, 62, 69]);
    assert!(t.iter().rev().eq(i));
    assert_eq!(d, [62, 69, 76, 83]);
    let mut pairs = data[12..24].as_chunks::<4>().0.to_vec();
    pairs.sort();
    assert_eq!(pairs, [[0, 1, 2, 3], [0, 2, 1, 3], [0, 3, 1, 2]]);
    let mut parts: [Part; 4] = std::array::from_fn(|_| Vec::new());
    // The two borrowed fifths. The missing fifth enters alone in the second bar.
    parts[0].push((0, 6 * E - 35, t[0], 54));
    parts[1].push((E, 6 * E - 35, t[1], 48));
    parts[2].push((3 * E, 6 * E - 50, d[2], 49));
    parts[3].push((4 * E, 6 * E - 50, d[3], 54));
    parts[1].push((6 * E, 12 * E - 35, d[0], 47));
    parts[2].push((7 * E, 12 * E - 35, d[1], 43));
    // Every pair of bars retains one partition, pulse and register.
    // Each second bar inverts the pitches without exchanging players.
    for (n, &partition) in pairs.iter().chain(pairs.iter().rev()).enumerate() {
        let intensity = [51, 58, 69, 74, 60, 47][n];
        for (answer, pitches) in [t, i].into_iter().enumerate() {
            let start = (2 + 2 * n + answer) as u32 * 6 * E;
            for (j, &slot) in partition.iter().enumerate() {
                let at = start + [0, 1, 3, 4][j] * E;
                let off = start + 6 * E - 24;
                let vel = intensity + [8, 0, 5, 1][j];
                let player = usize::from(slot);
                parts[player].push((at, off, pitches[player], vel));
            }
        }
    }
    // Test the apparent equivalence on the second pure parent. Keep a fixed pulse.
    let coda = [&data[24..28], &data[28..32], &data[32..36], t];
    assert_eq!(coda[1], [71, 64, 57, 50]);
    assert_eq!(coda[2], [55, 60, 65, 70]);
    for (j, &keys) in coda.iter().enumerate() {
        let start = (14 + j as u32) * 6 * E;
        for (p, part) in parts.iter_mut().enumerate() {
            let dt = if j == 3 {
                [0, 1, 2, 3][p]
            } else {
                [0, 1, 3, 4][p]
            };
            part.push((
                start + dt * E,
                start + 6 * E - 24,
                keys[p],
                [57, 62, 73, 39][j] + [5, 0, 4, 2][p],
            ));
        }
    }
    let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let ev = |dt: u32, kind| TrackEvent {
        delta: dt.into(),
        kind,
    };
    smf.tracks.push(vec![
        ev(0, Meta(TrackName(b"Two Hands of Nine"))),
        ev(0, Meta(TimeSignature(6, 3, 36, 8))),
        ev(0, Meta(Tempo(720000.into()))),
        ev(2 * 6 * E, Meta(Marker(b"12 | 34"))),
        ev(2 * 6 * E, Meta(Marker(b"13 | 24"))),
        ev(2 * 6 * E, Meta(Marker(b"14 | 23"))),
        ev(4 * 6 * E, Meta(Marker(b"13 | 24"))),
        ev(2 * 6 * E, Meta(Marker(b"12 | 34"))),
        ev(2 * 6 * E, Meta(Marker(b"D | slots | I9 | home"))),
        ev(4 * 6 * E, Meta(EndOfTrack)),
    ]);
    for (k, part) in parts.iter().enumerate() {
        let event = |dt, message| {
            ev(
                dt,
                Midi {
                    channel: (k as u8).into(),
                    message,
                },
            )
        };
        let mut track = vec![
            ev(
                0,
                Meta(TrackName(
                    ["Cello", "Viola", "Clarinet", "Harp"][k].as_bytes(),
                )),
            ),
            event(
                0,
                ProgramChange {
                    program: [42u8, 41, 71, 46][k].into(),
                },
            ),
            event(
                0,
                Controller {
                    controller: 10.into(),
                    value: [26u8, 48, 80, 102][k].into(),
                },
            ),
        ];
        let mut last = 0;
        for &(on, off, key, level) in part {
            assert!(on >= last && on < off && off <= END);
            track.push(event(
                on - last,
                NoteOn {
                    key: key.into(),
                    vel: level.into(),
                },
            ));
            track.push(event(
                off - on,
                NoteOff {
                    key: key.into(),
                    vel: 0.into(),
                },
            ));
            last = off;
        }
        track.push(ev(END - last, Meta(EndOfTrack)));
        smf.tracks.push(track);
    }
    smf.save(&paths[1]).unwrap();
    let bytes = fs::read(&paths[1]).unwrap();
    let score = Smf::parse(&bytes).unwrap();
    assert_eq!(score.tracks, smf.tracks);
    // Recover every player at the last eighth of every question and answer.
    for (p, track) in score.tracks[1..].iter().enumerate() {
        let mut tick = 0;
        let mut active = None;
        let mut count = 0;
        for e in track {
            tick += e.delta.as_int();
            match e.kind {
                Midi {
                    message: NoteOn { key, .. },
                    ..
                } => {
                    assert!(active.replace((tick, key)).is_none());
                }
                Midi {
                    message: NoteOff { key, .. },
                    ..
                } => {
                    let (at, k) = active.take().unwrap();
                    assert_eq!(key, k);
                    let bar = at / (6 * E);
                    if bar >= 2 {
                        let check = (6 * bar + 5) * E;
                        assert!(at <= check && check < tick);
                        assert_eq!(
                            key.as_int(),
                            if bar >= 14 {
                                coda[(bar - 14) as usize][p]
                            } else if bar % 2 == 0 {
                                t[p]
                            } else {
                                i[p]
                            }
                        );
                        count += 1;
                    }
                }
                _ => {}
            }
        }
        assert_eq!(count, 16);
        assert!(active.is_none());
        assert_eq!(tick, END);
    }
    println!("18 bars in 6/8, 70 attacks, six pairs of readings and a coda, 38.88 seconds");
}
