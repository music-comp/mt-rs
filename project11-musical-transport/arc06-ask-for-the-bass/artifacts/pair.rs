//! A short listening comparison of a lap from Four Returns and its reversed I9 partner.
use super::{Q, Quartet, Stop, TEMPO, audio, chord, decode};
use midly::{
    Format, Header, MetaMessage as Meta, MidiMessage as Msg, Smf, Timing, TrackEvent,
    TrackEventKind as Kind,
};
use std::ffi::OsStr;

fn play(p: &[Quartet], offset: u32, stops: &mut Vec<Stop>) {
    let mut beat = offset;
    for (i, &row) in p.iter().enumerate() {
        let duration = if i % 6 == 0 { 2 } else { 1 };
        stops.push((beat * Q, (beat + duration) * Q, row));
        beat += duration;
    }
}
pub(super) fn write(rows: &[Quartet], path: &OsStr, wav: &OsStr) {
    let original = &rows[..13];
    let answer = original
        .iter()
        .rev()
        .map(|&[a, b, c, d]| [105 - b, 105 - a, 129 - c, 141 - d])
        .collect::<Vec<_>>();
    assert_eq!(answer[0], rows[0]);
    assert_eq!(answer[12], rows[12]);
    for (i, &p) in answer.iter().enumerate() {
        let mut pcs = chord(original[12 - i]).map(|n| (21 - n) % 12);
        pcs.sort_unstable();
        assert_eq!(chord(p), pcs);
        if i > 0 {
            assert_eq!(super::step(answer[i - 1], p, true), p);
        }
    }
    let mut stops = Vec::new();
    play(original, 0, &mut stops);
    play(&answer, 17, &mut stops);
    let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let mut conductor = vec![];
    for (beat, msg) in [
        (0, Meta::Tempo(TEMPO.into())),
        (
            0,
            Meta::TrackName(b"Four Returns: lap and reversed I9 partner"),
        ),
        (
            0,
            Meta::Marker(b"Four Returns - Duncan McGreggor and Sofie"),
        ),
        (17, Meta::Marker(b"Answer - reversed I9")),
        (16, Meta::EndOfTrack),
    ] {
        conductor.push(TrackEvent {
            delta: (beat * Q).into(),
            kind: Kind::Meta(msg),
        });
    }
    smf.tracks.push(conductor);
    for (k, program) in [70u8, 71, 68, 73].into_iter().enumerate() {
        let mut part = vec![];
        let channel = (k as u8).into();
        let mut prev = 0u32;
        let mut emit = |tick: u32, message: Msg| {
            part.push(TrackEvent {
                delta: (tick - prev).into(),
                kind: Kind::Midi { channel, message },
            });
            prev = tick;
        };
        emit(
            0,
            Msg::ProgramChange {
                program: program.into(),
            },
        );
        for (i, &(on, off, p)) in stops.iter().enumerate() {
            let key = p[k].into();
            if i == 0 || stops[i - 1].1 != on || stops[i - 1].2[k] != p[k] {
                let vel = ([80u8, 73, 67, 72][k] + (6 - (i % 13).abs_diff(6)) as u8).into();
                emit(on, Msg::NoteOn { key, vel });
            }
            if stops
                .get(i + 1)
                .is_none_or(|&(next, _, q)| next != off || q[k] != p[k])
            {
                emit(off, Msg::NoteOff { key, vel: 0.into() });
            }
        }
        part.push(TrackEvent {
            delta: 0.into(),
            kind: Kind::Meta(Meta::EndOfTrack),
        });
        smf.tracks.push(part);
    }
    smf.save(path).unwrap();
    for &(on, off, p) in &stops {
        println!("  {}..{} {p:?}", on / Q, off / Q);
    }
    let notes = decode(path, &stops, TEMPO);
    audio::render(&notes, wav, 33 * Q);
}
