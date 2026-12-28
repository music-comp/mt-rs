//! Six Each Way. Rust 2024 with midly 0.5.3.
use midly::{
    Format, Header,
    MetaMessage::*,
    MidiMessage::*,
    Smf, Timing, TrackEvent,
    TrackEventKind::{Meta, Midi},
};
use std::{env, fs};
type Note = (u32, u32, u8, u8);
const Q: u32 = 480;
const BAR: u32 = 4 * Q;
const END: u32 = 16 * BAR;
const TEMPO: u32 = 750000;

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let data = fs::read(&args[0]).unwrap();
    let (rows, left) = data.as_chunks::<4>();
    assert_eq!(rows.len(), 16);
    assert!(left.is_empty());
    assert_eq!(rows[0], rows[8]);
    assert_eq!(rows[6], rows[7]);
    assert_eq!(rows[6], rows[15]);
    assert_eq!(rows[14], [47, 53, 60, 68]);
    let mut parts: [Vec<Note>; 4] = std::array::from_fn(|_| vec![]);
    // Two statements of the same six-pulse subject, one rising, one falling.
    // A short, soft echo from a held player answers the moving voice.
    for (bar, row) in rows.iter().enumerate() {
        let n = bar % 8;
        let at = bar as u32 * BAR;
        let ascending = bar < 8;
        let dynamic = [
            54, 63, 66, 58, 69, 76, 61, 43, 49, 54, 59, 67, 72, 65, 51, 61,
        ][bar];
        if n == 0 || n == 7 {
            let entries = match bar {
                0 => [0, 348, 710, 954],
                7 => [730, 486, 241, 0],
                8 => [962, 712, 351, 0],
                15 => [0, 0, 0, 0],
                _ => unreachable!(),
            };
            for (i, part) in parts.iter_mut().enumerate() {
                let end = at
                    + if bar == 7 {
                        1551
                    } else if bar == 15 {
                        1905
                    } else {
                        1840
                    };
                part.push((at + entries[i], end, row[i], dynamic + [5, 1, 3, 0][i]));
            }
            continue;
        }
        let changed = (0..4)
            .filter(|&i| row[i] != rows[bar - 1][i])
            .collect::<Vec<_>>();
        assert_eq!(changed.len(), 1);
        let solo = changed[0];
        let answer = if ascending {
            (solo + 3) % 4
        } else {
            (solo + 1) % 4
        };
        let pickup = [0, 0, 240, 0, 475, 0, 238][n];
        for (i, part) in parts.iter_mut().enumerate() {
            let end = at + if n == 6 { 1810 } else { 1840 };
            let last = part.last_mut().unwrap();
            if i == solo {
                last.1 = at + pickup - 68;
                let start = at + pickup;
                if n == 1 || n == 4 {
                    part.push((start, at + 889, row[i], dynamic + 9));
                    part.push((at + 966, end, row[i], dynamic - 7));
                } else {
                    part.push((start, end, row[i], dynamic + 7));
                }
            } else if i == answer && n != 6 {
                last.1 = at + 595;
                part.push((at + 714, at + 1065, row[i], dynamic - 11));
                part.push((at + 1195, end, row[i], dynamic - 16));
            } else if i == (solo + 2) % 4 || n == 6 {
                last.1 = end;
            } else {
                last.1 = at + 175;
                part.push((at + 348, end, row[i], dynamic - 10));
            }
        }
    }
    let mut smf = Smf::new(Header::new(
        Format::Parallel,
        Timing::Metrical((Q as u16).into()),
    ));
    let ev = |dt: u32, kind| TrackEvent {
        delta: dt.into(),
        kind,
    };
    smf.tracks.push(vec![
        ev(0, Meta(TrackName(b"Six Each Way"))),
        ev(0, Meta(TimeSignature(4, 2, 24, 8))),
        ev(0, Meta(Tempo(TEMPO.into()))),
        ev(0, Meta(Marker(b"Six up"))),
        ev(6 * BAR, Meta(Marker(b"First arrival"))),
        ev(2 * BAR, Meta(Marker(b"Six down"))),
        ev(6 * BAR, Meta(Marker(b"Same chord, different players"))),
        ev(BAR, Meta(Marker(b"All four together"))),
        ev(BAR, Meta(EndOfTrack)),
    ]);
    for (i, part) in parts.iter().enumerate() {
        let msg = |dt, message| {
            ev(
                dt,
                Midi {
                    channel: (i as u8).into(),
                    message,
                },
            )
        };
        let mut track = vec![
            ev(
                0,
                Meta(TrackName(
                    ["Bassoon", "Viola", "Clarinet", "Flute"][i].as_bytes(),
                )),
            ),
            msg(
                0,
                ProgramChange {
                    program: [70u8, 41, 71, 73][i].into(),
                },
            ),
            msg(
                0,
                Controller {
                    controller: 10.into(),
                    value: [38u8, 82, 24, 101][i].into(),
                },
            ),
        ];
        let mut last = 0;
        for &(on, off, key, vel) in part {
            assert!(last <= on && on < off && off <= END);
            track.push(msg(
                on - last,
                NoteOn {
                    key: key.into(),
                    vel: vel.into(),
                },
            ));
            track.push(msg(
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
    smf.save(&args[1]).unwrap();
    let bytes = fs::read(&args[1]).unwrap();
    let parsed = Smf::parse(&bytes).unwrap();
    assert_eq!(parsed.tracks, smf.tracks);
    for (i, track) in parsed.tracks.iter().skip(1).enumerate() {
        let mut tick = 0;
        let mut live = None;
        let mut measured = vec![];
        for event in track {
            tick += event.delta.as_int();
            match event.kind {
                Midi {
                    message: NoteOn { key, .. },
                    ..
                } => assert!(live.replace((tick, key.as_int())).is_none()),
                Midi {
                    message: NoteOff { key, .. },
                    ..
                } => {
                    let (on, played) = live.take().unwrap();
                    assert_eq!(played, key.as_int());
                    for j in 0..16 {
                        let sample = j * BAR + 1550;
                        if (on..tick).contains(&sample) {
                            measured.push(played);
                        }
                    }
                }
                _ => {}
            }
        }
        assert!(live.is_none());
        assert_eq!(tick, END);
        assert!(measured.iter().copied().eq(rows.iter().map(|r| r[i])));
    }
    println!(
        "Checked all 64 score positions and {} attacks",
        parts.iter().map(Vec::len).sum::<usize>()
    );
    audio::render(&parts, &args[2]);
}
mod audio;
