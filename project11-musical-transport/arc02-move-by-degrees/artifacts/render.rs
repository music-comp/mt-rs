//! The Fifth That Stayed. Rust 2024 with midly 0.5.3.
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
    assert_eq!(rows[1], [49, 56, 63, 70]);
    assert_eq!(rows[3], [50, 57, 67, 72]);
    assert_eq!(rows[5], [48, 55, 64, 71]);
    assert_eq!(rows[13], rows[5].map(|p| p + 12));
    let mut parts: [Vec<Note>; 4] = std::array::from_fn(|_| vec![]);
    for (bar, row) in rows.iter().enumerate() {
        let at = bar as u32 * BAR;
        let v = [
            61, 56, 58, 68, 47, 56, 49, 60, 63, 55, 65, 73, 78, 64, 46, 38,
        ][bar];
        // Stagger the opening in dotted eighths. At the crest, let the high voice lead.
        let offsets = match bar {
            4..=7 => [0, 230, 710, 1040],
            8..=9 => [0, 345, 735, 985],
            10..=12 => [1040, 750, 356, 0],
            13..=14 => [6, 83, 167, 257],
            15 => [0, 492, 968, 1194],
            _ => [0, 360, 720, 1080],
        };
        for (i, part) in parts.iter_mut().enumerate() {
            let key = row[i];
            let start = at + offsets[i];
            let end = at + BAR - 38;
            let held =
                (i < 2 && (5..=7).contains(&bar)) || (i >= 2 && bar == 9) || (i < 2 && bar == 15);
            if held {
                let last = part.last_mut().unwrap();
                assert_eq!(last.2, key);
                last.1 = end;
                continue;
            }
            let vel = v + [7, 0, 5, 2][i];
            // A quiet offbeat re-attack in the inner moving part.
            if (i == 2 && (4..=7).contains(&bar)) || (i == 1 && (8..=9).contains(&bar)) {
                part.push((start, at + 1194, key, vel));
                part.push((at + 1320, end, key, vel - 16));
            } else if i == 0 && bar < 4 {
                part.push((start, at + 601, key, vel));
                part.push((at + 840, end, key, vel - 19));
            } else {
                part.push((start, end, key, vel));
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
        ev(0, Meta(TrackName(b"The Fifth That Stayed"))),
        ev(0, Meta(TimeSignature(4, 2, 24, 8))),
        ev(0, Meta(Tempo(TEMPO.into()))),
        ev(0, Meta(Marker(b"Semitone / degree"))),
        ev(4 * BAR, Meta(Marker(b"Hold C G"))),
        ev(4 * BAR, Meta(Marker(b"Hold G C"))),
        ev(2 * BAR, Meta(Marker(b"Staircase"))),
        ev(3 * BAR, Meta(Marker(b"Lift the origin"))),
        ev(3 * BAR, Meta(EndOfTrack)),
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
                    ["Cello", "Viola", "Harp", "Celesta"][i].as_bytes(),
                )),
            ),
            msg(
                0,
                ProgramChange {
                    program: [42u8, 41, 46, 8][i].into(),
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
