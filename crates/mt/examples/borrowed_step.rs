//! The Borrowed Step, a companion to Duncan McGreggor and Sofie's Four Returns.
//! Run with `cargo run -p music-comp-mt --example borrowed_step -- [--midi PATH]`.
//! All pitches are sounding MIDI coordinates. The historical route is a
//! prescribed comparison and is independent of the search's tie selection.

use midly::num::{u15, u28, u4, u7};
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use music_comp_mt::{
    oth::{
        ChordAction, DyadSequence, DyadSpace, HarmonicConnection, HarmonicReturn, HarmonicRule,
        PcDyad, RouteDirection, RoutePolicy, VoicingSpace,
    },
    quintal::{distance, BaseSpace, PcChord},
    scale::RegisteredScale,
};
use std::{error::Error, path::Path};

type Pitch = [i64; 4];
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn reference() -> Result<Vec<Pitch>> {
    include_str!("four_returns/walk.txt")
        .lines()
        .filter_map(|line| {
            let (_, rest) = line.split_once('[')?;
            let (values, _) = rest.split_once(']')?;
            Some((|| -> Result<Pitch> {
                let pitches = values
                    .split(',')
                    .map(|v| v.trim().parse::<i64>())
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                Ok(pitches.try_into().map_err(|_| "expected four pitches")?)
            })())
        })
        .collect()
}

fn chord(p: Pitch) -> Result<PcChord> {
    Ok(PcChord::new(p.map(|v| v.rem_euclid(12) as u8))?)
}

fn main() -> Result<()> {
    let dyads = DyadSpace::new();
    let cg = PcDyad::new([0, 7])?;
    let eb = PcDyad::new([4, 11])?;
    let links = dyads.connectors(&DyadSequence::new([cg, eb]), [0, 1])?;
    let pure: Vec<_> = links
        .iter()
        .filter(|l| l.lineage.pure_count() == 2)
        .collect();
    assert_eq!(pure.len(), 1);
    let lineage = pure[0].lineage;
    let da = PcDyad::new(lineage.shared)?;
    let [parent, other] = lineage.parents;
    let inversion = ChordAction::invert(9);
    let action_dyad = inversion.apply_dyad(cg);
    assert_eq!(action_dyad, da);
    let root = dyads.chord(cg, action_dyad).ok_or("missing formal chord")?;
    assert_eq!(root, parent.stack().to_pc_chord());
    assert_eq!(
        dyads.chord(action_dyad, eb),
        Some(other.stack().to_pc_chord())
    );
    assert!(ChordAction::stabilizer(root).contains(&inversion));
    let transformed = inversion.apply_stack(parent.stack());
    println!(
        "{} connectors, pure bridge {:?}, parents {parent} and {other}",
        links.len(),
        da.pcs()
    );
    println!(
        "Action {inversion:?}: {:?} -> {:?}",
        parent.stack().pitch_classes_in_stack_order(),
        transformed.pitch_classes_in_stack_order()
    );

    let space = VoicingSpace::new();
    let origin = space.origin_from_stack(parent.stack(), 3)?;
    let family = origin.state().family();
    let opening = origin.pitches();
    assert_eq!(opening, [48, 55, 62, 69]);
    let scale = RegisteredScale::new(root.pcs(), opening[0])?;
    let target: Pitch = scale
        .shift_voices(&opening, 1, None)?
        .into_iter()
        .map(|m| m.coordinate)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "four voices")?;
    let octave = opening.map(|p| p + 12);
    let base = BaseSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    let state = origin.state();
    let goal = space.project_registered(target, family)?;
    let octave_state = space.project_registered(octave, family)?;
    let reference = reference()?;
    assert_eq!(reference.len(), 49);
    let chords = reference
        .iter()
        .copied()
        .map(chord)
        .collect::<Result<Vec<_>>>()?;
    assert_eq!(chords[0], root);
    let lap = &chords[1..=12];
    let walk = HarmonicReturn::new(&connection).walk(root, lap)?;
    let predicted = walk.map().apply(state)?;
    assert_eq!(predicted, goal);
    println!("Origin {state:?} {opening:?}; scalar successor {goal:?} {target:?}");
    let finite_policy = RoutePolicy {
        direction: RouteDirection::Both,
        bounds: None,
        limit: 10000,
    };
    let finite = connection
        .shortest_route(state, predicted, &finite_policy)?
        .ok_or("finite unreachable")?;
    let finite_octave = connection
        .shortest_route(state, octave_state, &finite_policy)?
        .ok_or("octave unreachable")?;
    let base_distance = distance(&base, &state.chord(), &goal.chord());
    let octave_distance = distance(&base, &state.chord(), &octave_state.chord());
    assert_eq!((base_distance, octave_distance), (Some(0), Some(0)));
    let ascending = RoutePolicy {
        direction: RouteDirection::Ascending,
        bounds: Some(0..=127),
        limit: 100000,
    };
    let rise = registered
        .shortest_route(opening, target, family, &ascending)?
        .ok_or("successor unreachable")?;
    let high = registered
        .shortest_route(opening, octave, family, &ascending)?
        .ok_or("octave unreachable")?;
    assert_eq!(
        (
            finite.edges(),
            rise.edges(),
            finite_octave.edges(),
            high.edges()
        ),
        (12, 12, 0, 48)
    );
    println!("Base chord distances {base_distance:?}, {octave_distance:?}; finite rank {}, registered successor {}, finite octave {}, registered octave {}",
        finite.edges(), rise.edges(), finite_octave.edges(), high.edges());
    println!(
        "Returned shortest successor route {:?}",
        rise.trace().pitches()
    );
    println!(
        "Returned shortest octave route {:?}",
        high.trace().pitches()
    );

    // Four Returns is the separately prescribed historical comparison.
    let mut replay = vec![opening];
    let mut current = opening;
    for lap in 1..=4 {
        let trace = registered.trace(current, family, walk.destinations(), Some(0..=127))?;
        replay.extend_from_slice(&trace.pitches()[1..]);
        current = *trace.pitches().last().ok_or("empty trace")?;
        assert_eq!(
            current,
            walk.play(&registered, replay[(lap - 1) * 12], family, Some(0..=127))?
        );
        println!("Reference lap {lap}: {current:?}");
    }
    assert_eq!(replay, reference);
    assert_eq!(current, octave);
    println!("Closed-walk prediction {predicted:?}; Four Returns by Duncan McGreggor and Sofie");
    for (i, p) in replay.iter().enumerate() {
        println!("Reference {i:02}: {p:?}");
    }

    let backwards: Vec<_> = chords[6..12].iter().rev().copied().collect();
    let outward = registered.trace(opening, family, &backwards, Some(0..=127))?;
    let middle = *outward.pitches().last().ok_or("empty trace")?;
    assert_eq!(middle, [47, 53, 60, 68]);
    let reverse_back: Vec<_> = chords[7..=12].to_vec();
    let retrace = registered.trace(middle, family, &reverse_back, Some(0..=127))?;
    let midpoint_scale = RegisteredScale::new(chord(middle)?.pcs(), middle[0])?;
    let borrowed: Pitch = midpoint_scale
        .shift_voices(&middle, 1, None)?
        .into_iter()
        .map(|m| m.coordinate)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "four voices")?;
    let after_borrow = registered.trace(borrowed, family, &reverse_back, Some(0..=127))?;
    let mut a = outward.pitches().to_vec();
    a.extend_from_slice(&retrace.pitches()[1..]);
    let mut b = outward.pitches().to_vec();
    b.extend_from_slice(after_borrow.pitches());
    let forward = registered.trace(opening, family, lap, Some(0..=127))?;
    let c = forward.pitches().to_vec();
    assert_eq!(a.last(), Some(&opening));
    assert_eq!(b[7], [48, 56, 65, 71]);
    assert_eq!(b.last(), Some(&target));
    assert_eq!(c.last(), Some(&target));
    println!("The Borrowed Step: does the middle gesture sound like a suspension?");
    let phrases = [a, b, c];
    for (i, phrase) in phrases.iter().enumerate() {
        println!("Phrase {}: {}", i + 1, ["Retrace", "Borrow", "Go round"][i]);
        for (beat, pitches) in timed(phrase, i == 1) {
            println!("  beat {beat:2}: {pitches:?}");
        }
    }
    println!("Hold openings, midpoints and arrivals for two beats. One beat of silence between phrases. Final release at beat 52. Tempo 76 BPM.");
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => (),
        [flag, path] if flag == "--midi" => write_midi(Path::new(path), &phrases)?,
        _ => return Err("usage: borrowed_step [--midi PATH]".into()),
    }
    Ok(())
}

// Beats relative to the opening. Hold each opening, midpoint and arrival
// for two beats. Borrow holds both sides of its extra midpoint step.
fn timed(phrase: &[Pitch], borrow: bool) -> Vec<(u32, Pitch)> {
    let mut beat = 0;
    phrase
        .iter()
        .enumerate()
        .map(|(i, &pitch)| {
            let at = beat;
            beat += 1 + u32::from(i == 0 || i == 6 || (borrow && i == 7) || i + 1 == phrase.len());
            (at, pitch)
        })
        .collect()
}

fn write_midi(path: &Path, phrases: &[Vec<Pitch>; 3]) -> Result<()> {
    // Sort note-offs before note-ons at a shared tick. Unchanged players
    // retain their notes until their next attack or the phrase cutoff.
    let mut events: Vec<(u32, bool, u8, u8, u8)> = Vec::new();
    for (phrase_idx, phrase) in phrases.iter().enumerate() {
        let start = [0, 17, 36][phrase_idx];
        let steps = timed(phrase, phrase_idx == 1);
        let mut previous: Option<Pitch> = None;
        for (index, &(beat, pitches)) in steps.iter().enumerate() {
            let tick = (start + beat) * 480;
            for voice in 0..4 {
                if previous.is_some_and(|p| p[voice] == pitches[voice]) {
                    continue;
                }
                if let Some(p) = previous {
                    events.push((tick, false, voice as u8, u8::try_from(p[voice])?, 0));
                }
                let velocity = 72 + voice as u8 * 3 + (index % 4) as u8 * 2;
                events.push((
                    tick,
                    true,
                    voice as u8,
                    u8::try_from(pitches[voice])?,
                    velocity,
                ));
            }
            previous = Some(pitches);
        }
        let end = [16, 35, 52][phrase_idx] * 480;
        for (voice, pitch) in previous.ok_or("empty phrase")?.into_iter().enumerate() {
            events.push((end, false, voice as u8, u8::try_from(pitch)?, 0));
        }
    }
    events.sort();
    let mut track = vec![TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::Tempo(u24_tempo())),
    }];
    for (channel, program) in [70, 71, 68, 73].into_iter().enumerate() {
        track.push(TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Midi {
                channel: u4::new(channel as u8),
                message: MidiMessage::ProgramChange {
                    program: u7::new(program),
                },
            },
        });
    }
    let mut last = 0;
    for (tick, on, channel, pitch, velocity) in events {
        let message = if on {
            MidiMessage::NoteOn {
                key: u7::new(pitch),
                vel: u7::new(velocity),
            }
        } else {
            MidiMessage::NoteOff {
                key: u7::new(pitch),
                vel: u7::new(0),
            }
        };
        track.push(TrackEvent {
            delta: u28::new(tick - last),
            kind: TrackEventKind::Midi {
                channel: u4::new(channel),
                message,
            },
        });
        last = tick;
    }
    track.push(TrackEvent {
        delta: u28::new(52 * 480 - last),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    let smf = Smf {
        header: Header {
            format: Format::SingleTrack,
            timing: Timing::Metrical(u15::new(480)),
        },
        tracks: vec![track],
    };
    let mut bytes = Vec::new();
    smf.write_std(&mut bytes)?;
    std::fs::write(path, bytes)?;
    Ok(())
}

fn u24_tempo() -> midly::num::u24 {
    midly::num::u24::new(60_000_000 / 76)
}
