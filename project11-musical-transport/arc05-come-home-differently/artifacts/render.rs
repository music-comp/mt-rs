//! Home on D. Rust 2024 with midly 0.5.3.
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
const UNIT: u32 = BAR / 2;
const END: u32 = 16 * BAR;
const TEMPO: u32 = 750000;

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let data = fs::read(&args[0]).unwrap();
    let (rows, left) = data.as_chunks::<4>();
    assert_eq!(rows.len(), 32);
    assert!(left.is_empty());
    assert_eq!(rows[0], rows[31]);
    assert_eq!(rows[13], [50, 57, 67, 72]);
    let mut parts: [Vec<Note>; 4] = std::array::from_fn(|_| vec![]);
    // Two beats per harmonic stop. The moving line passes between players.
    // Short repeated notes in a stationary part answer across the beat.
    let swell = [
        48u8, 53, 57, 61, 60, 63, 61, 67, 68, 65, 68, 70, 75, 77, 62, 54, 47, 51, 57, 57, 59, 62,
        65, 61, 63, 68, 63, 61, 55, 50, 44, 38,
    ];
    for (n, row) in rows.iter().enumerate() {
        let t = n as u32 * UNIT;
        let dynamic = swell[n];
        let upper = n < 16;
        let lead = if n == 0 {
            None
        } else {
            (0..4).find(|&p| rows[n - 1][p] != row[p])
        };
        let answering = [0, 2, 3, 1, 3, 0, 2, 1][n % 8];
        for (i, part) in parts.iter_mut().enumerate() {
            let key = row[i];
            let end = t + UNIT - 39;
            let strength = dynamic + [6, 1, 4, 0][i];
            if n == 0 || n == 16 || n == 30 {
                let offsets = match n {
                    0 => [0, 227, 452, 337],
                    16 => [336, 450, 225, 0],
                    _ => [0, 6, 0, 10],
                };
                part.push((t + offsets[i], end, key, strength));
                continue;
            }
            let prior = part.last_mut().unwrap();
            if lead == Some(i) {
                let offset = [0, 107, 0, 38, 0, 0, 95, 0][n % 8];
                prior.1 = t + offset - 31;
                part.push((t + offset, end, key, strength + 7));
            } else if (n == 14 || n == 15 || n == 31) || (answering != i && (i + n) % 5 != 0) {
                assert_eq!(prior.2, key);
                prior.1 = if n == 15 { t + 803 } else { end };
            } else if i == answering && n % 3 != 0 {
                prior.1 = t + 75;
                let attack = if upper { 168 } else { 224 };
                part.push((t + attack, t + 351, key, strength - 10));
                part.push((t + 486, end, key, strength - 6));
            } else {
                prior.1 = t + 125;
                part.push((t + 238, end, key, strength - 8));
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
        ev(0, Meta(TrackName(b"Home on D"))),
        ev(0, Meta(TimeSignature(4, 2, 24, 8))),
        ev(0, Meta(Tempo(TEMPO.into()))),
        ev(0, Meta(Marker(b"C in the bass"))),
        ev(BAR, Meta(Marker(b"First circuit"))),
        ev(6 * BAR, Meta(Marker(b"Home on D"))),
        ev(2 * BAR, Meta(Marker(b"Another way down"))),
        ev(6 * BAR, Meta(Marker(b"Back to C"))),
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
                    for j in 0..32 {
                        let sample = j * UNIT + 632;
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
        "Checked all 128 score positions and {} attacks",
        parts.iter().map(Vec::len).sum::<usize>()
    );
    audio::render(&parts, &args[2]);
}
mod audio;
