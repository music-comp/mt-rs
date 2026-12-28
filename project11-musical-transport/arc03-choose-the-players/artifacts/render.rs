//! Call This Zero. Rust 2024 with midly 0.5.3.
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
    assert_eq!(rows[1], rows[2]);
    assert_eq!(rows[9], rows[10]);
    assert_eq!(rows[3], rows[0].map(|x| x + 12));
    assert_eq!(rows[4], rows[15]);
    let mut parts: [Vec<Note>; 4] = std::array::from_fn(|_| vec![]);
    for (bar, row) in rows.iter().enumerate() {
        let at = bar as u32 * BAR;
        let v = [
            52, 65, 65, 74, 58, 54, 52, 48, 50, 58, 58, 62, 66, 73, 58, 42,
        ][bar];
        // Change zero in bars 3 and 11 without any new attack.
        // A single moving line passes between players in bars 9–10 and 15–16.
        let offsets = match bar {
            0 => [0, 252, 625, 1190],
            1 => [489, 0, 242, 730],
            3 => [735, 487, 243, 0],
            4..=7 => [892, 608, 295, 0],
            8..=10 => [0, 467, 240, 0],
            11 => [4, 496, 247, 967],
            12 => [0, 248, 737, 489],
            13 => [482, 249, 0, 840],
            14..=15 => [121, 0, 479, 0],
            _ => [0; 4],
        };
        for (i, part) in parts.iter_mut().enumerate() {
            let key = row[i];
            let start = at + offsets[i];
            let end = at + BAR - 65;
            let tie = matches!(bar, 2 | 8 | 9 | 10 | 14 | 15) && rows[bar - 1][i] == key;
            if tie {
                let last = part.last_mut().unwrap();
                assert_eq!(last.2, key);
                last.1 = end;
                continue;
            }
            let vel = v + [5, 1, 4, 0][i];
            // Echo the lead in the opposite voice on the last offbeat.
            if (bar == 0 && i == 0)
                || (bar == 3 && i == 3)
                || ((4..=6).contains(&bar) && i == 1)
                || ((11..=12).contains(&bar) && i == 2)
            {
                part.push((start, at + 1030, key, vel));
                part.push((at + 1200, end, key, vel - 13));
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
        ev(0, Meta(TrackName(b"Call This Zero"))),
        ev(0, Meta(TimeSignature(4, 2, 24, 8))),
        ev(0, Meta(Tempo(TEMPO.into()))),
        ev(0, Meta(Marker(b"First zero"))),
        ev(2 * BAR, Meta(Marker(b"Change the reference only"))),
        ev(BAR, Meta(Marker(b"Three degrees forward"))),
        ev(BAR, Meta(Marker(b"The dual descends"))),
        ev(4 * BAR, Meta(Marker(b"Two semitones, two players"))),
        ev(2 * BAR, Meta(Marker(b"Call this zero"))),
        ev(BAR, Meta(Marker(b"Three degrees to the paired root"))),
        ev(3 * BAR, Meta(Marker(b"Back to A"))),
        ev(2 * BAR, Meta(EndOfTrack)),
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
                    ["Cello", "English horn", "Clarinet", "Flute"][i].as_bytes(),
                )),
            ),
            msg(
                0,
                ProgramChange {
                    program: [42u8, 69, 71, 73][i].into(),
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
