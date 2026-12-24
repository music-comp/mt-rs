//! Geodesic progression example: shortest chord-graph path between two endpoints.
//!
//! Given two endpoint chords (orbit + pitch), finds the shortest chord-graph
//! geodesic and renders it as a voice-led progression with optional MIDI export.
//!
//! Run with:
//!   cargo run -p music-comp-mt --example geodesic -- --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3
//!   cargo run -p music-comp-mt --example geodesic -- --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3 --allow-inversions --export-midi out.mid
//!   cargo run -p music-comp-mt --example geodesic -- --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3 --list-all

use std::{collections::BTreeSet, env, path::PathBuf};

use midly::num::{u15, u4};
use midly::{
    Format, Header, MetaMessage, MidiMessage, Smf, Timing, Track, TrackEvent, TrackEventKind,
};
use music_comp_mt::note::{parse_midi_pitch, NoteError};
use music_comp_mt::quintal::{
    classify_orbit, distance, geodesics, inversion_cycle, pc_to_note_name, quintal_root, BaseSpace,
    Orbit, PcChord, QuintalError, VoicedChord,
};
use music_comp_mt::voice_leading::min_voiced_chord_l1;

pub mod support;
use support::{
    encode_smf, invalid_value, midi_key, note_duration, parse_value, take_value, tempo_for_bpm,
    write_midi, ArgumentError, ExampleError,
};

#[derive(Debug)]
struct Args {
    start_orbit: Orbit,
    start_pitch: u8,
    end_orbit: Orbit,
    end_pitch: u8,
    export_midi: Option<PathBuf>,
    duration_beats: u32,
    bpm: u32,
    allow_inversions: bool,
    list_all: bool,
}

impl Args {
    /// Parse the existing geodesic example flags with duplicate and value checks.
    ///
    /// # Errors
    ///
    /// Returns a recoverable argument error, preserving numeric and pitch parser sources.
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, ArgumentError> {
        let mut args = args.into_iter().peekable();
        let (mut start_orbit, mut start_pitch, mut end_orbit, mut end_pitch) =
            (None, None, None, None);
        let (mut export_midi, mut duration, mut bpm) = (None, None, None);
        let (mut allow_inversions, mut list_all) = (false, false);
        let (mut saw_allow, mut saw_list) = (false, false);
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--start-orbit" => {
                    if start_orbit.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    let value = take_value(&mut args, "--start-orbit")?;
                    start_orbit = Some(value.parse().map_err(|reason: String| {
                        invalid_value("--start-orbit", &value, reason)
                    })?);
                }
                "--start-pitch" => {
                    if start_pitch.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    let value = take_value(&mut args, "--start-pitch")?;
                    start_pitch = Some(parse_midi_pitch(&value).map_err(|source: NoteError| {
                        ArgumentError::InvalidValue {
                            flag: "--start-pitch".to_owned(),
                            value,
                            reason: source.to_string(),
                            source: Some(Box::new(source)),
                        }
                    })?);
                }
                "--end-orbit" => {
                    if end_orbit.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    let value = take_value(&mut args, "--end-orbit")?;
                    end_orbit =
                        Some(value.parse().map_err(|reason: String| {
                            invalid_value("--end-orbit", &value, reason)
                        })?);
                }
                "--end-pitch" => {
                    if end_pitch.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    let value = take_value(&mut args, "--end-pitch")?;
                    end_pitch = Some(parse_midi_pitch(&value).map_err(|source: NoteError| {
                        ArgumentError::InvalidValue {
                            flag: "--end-pitch".to_owned(),
                            value,
                            reason: source.to_string(),
                            source: Some(Box::new(source)),
                        }
                    })?);
                }
                "--export-midi" => {
                    if export_midi.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    export_midi = Some(PathBuf::from(take_value(&mut args, "--export-midi")?));
                }
                "--duration" => {
                    if duration.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    duration = Some(take_value(&mut args, "--duration")?);
                }
                "--bpm" => {
                    if bpm.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    bpm = Some(parse_value::<u32>(
                        "--bpm",
                        take_value(&mut args, "--bpm")?,
                    )?);
                }
                "--allow-inversions" => {
                    if std::mem::replace(&mut saw_allow, true) {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    allow_inversions = true;
                }
                "--list-all" => {
                    if std::mem::replace(&mut saw_list, true) {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    list_all = true;
                }
                _ => return Err(ArgumentError::UnknownFlag { flag }),
            }
        }
        let start_orbit = start_orbit.ok_or_else(|| ArgumentError::MissingValue {
            flag: "--start-orbit".to_owned(),
        })?;
        let start_pitch = start_pitch.ok_or_else(|| ArgumentError::MissingValue {
            flag: "--start-pitch".to_owned(),
        })?;
        let end_orbit = end_orbit.ok_or_else(|| ArgumentError::MissingValue {
            flag: "--end-orbit".to_owned(),
        })?;
        let end_pitch = end_pitch.ok_or_else(|| ArgumentError::MissingValue {
            flag: "--end-pitch".to_owned(),
        })?;
        let duration_beats = match duration.as_deref().unwrap_or("whole") {
            "whole" => 4,
            "half" => 2,
            "quarter" => 1,
            value => {
                return Err(invalid_value(
                    "--duration",
                    value,
                    "expected whole, half, or quarter",
                ))
            }
        };
        let bpm = bpm.unwrap_or(120);
        tempo_for_bpm(bpm)
            .map_err(|error| invalid_value("--bpm", &bpm.to_string(), error.to_string()))?;
        Ok(Self {
            start_orbit,
            start_pitch,
            end_orbit,
            end_pitch,
            export_midi,
            duration_beats,
            bpm,
            allow_inversions,
            list_all,
        })
    }
}

fn midi_to_name(midi: u8) -> String {
    format!("{}{}", pc_to_note_name(midi % 12), (midi / 12) as i8 - 1)
}

fn domain_error(
    context: impl Into<String>,
    source: impl std::error::Error + Send + Sync + 'static,
) -> ExampleError {
    ExampleError::Domain {
        context: context.into(),
        source: Box::new(source),
    }
}

/// Translate a chord by a requested number of octaves; an out-of-range tuple
/// is an expected finite placement absence, while checked construction failures propagate.
///
/// # Errors
///
/// Returns the actual checked `VoicedChord` error if an in-range tuple fails construction.
fn translate_octaves(
    chord: &VoicedChord,
    octaves: i16,
) -> Result<Option<VoicedChord>, ExampleError> {
    let shift = 12_i16 * octaves;
    let wide = chord.pitches().map(|pitch| i16::from(pitch) + shift);
    if wide.iter().any(|pitch| !(0..=127).contains(pitch)) {
        return Ok(None);
    }
    let pitches = wide.map(|pitch| pitch as u8);
    VoicedChord::new(pitches)
        .map(Some)
        .map_err(|source| domain_error("translated physical voicing", source))
}

fn chords_in_orbit(orbit: Orbit, space: &BaseSpace) -> Vec<PcChord> {
    space
        .chords()
        .iter()
        .filter(|pc| classify_orbit(pc) == Some(orbit))
        .copied()
        .collect()
}

/// Resolve an exact physical endpoint from its orbit and requested bottom MIDI pitch.
///
/// # Errors
///
/// Propagates actual root/cycle/construction sources and reports a typed argument
/// error when the requested pitch cannot be represented by an allowed placement.
fn resolve_endpoint(
    orbit: Orbit,
    pitch: u8,
    allow_inversions: bool,
    space: &BaseSpace,
) -> Result<(PcChord, VoicedChord), ExampleError> {
    let target_pc = pitch % 12;
    let orbit_chords = chords_in_orbit(orbit, space);
    if allow_inversions {
        let mut has_matching_pc = false;
        let mut has_matching_inversion = false;
        for pc_chord in &orbit_chords {
            if !pc_chord.pcs().contains(&target_pc) {
                continue;
            }
            has_matching_pc = true;
            let root = quintal_root(pc_chord, 3)
                .map_err(|source: QuintalError| domain_error("reference quintal root", source))?;
            let cycle = inversion_cycle(&root).map_err(|source: QuintalError| {
                domain_error("reference inversion cycle", source)
            })?;
            for inversion in cycle {
                if inversion.pitches()[0] % 12 == target_pc {
                    has_matching_inversion = true;
                    if let Some(shifted) = translate_octaves(
                        &inversion,
                        i16::from(pitch) / 12 - i16::from(inversion.pitches()[0]) / 12,
                    )? {
                        if shifted.pitches()[0] == pitch {
                            return Ok((*pc_chord, shifted));
                        }
                    }
                }
            }
        }
        let valid_pcs: BTreeSet<u8> = orbit_chords.iter().flat_map(|pc| pc.pcs()).collect();
        let names: Vec<&str> = valid_pcs.iter().map(|&pc| pc_to_note_name(pc)).collect();
        let reason = if has_matching_pc && has_matching_inversion {
            format!(
                "matching inversion bottom PC {} has no finite placement",
                pc_to_note_name(target_pc)
            )
        } else if has_matching_pc {
            format!(
                "orbit contains PC {}, but no permitted inversion has it as bottom voice",
                pc_to_note_name(target_pc)
            )
        } else {
            format!(
                "orbit has no chord with bottom-voice {} (with inversions); valid PCs: {}",
                pc_to_note_name(target_pc),
                names.join(", ")
            )
        };
        return Err(ExampleError::Arguments(invalid_value(
            "endpoint pitch",
            &pitch.to_string(),
            reason,
        )));
    }

    let mut has_matching_root = false;
    let mut valid_bottom_pcs = BTreeSet::new();
    for pc_chord in &orbit_chords {
        let root = quintal_root(pc_chord, 3)
            .map_err(|source: QuintalError| domain_error("reference quintal root", source))?;
        let root_pc = root.pitches()[0] % 12;
        valid_bottom_pcs.insert(root_pc);
        if root_pc == target_pc {
            has_matching_root = true;
            let octave_shift = i16::from(pitch) / 12 - i16::from(root.pitches()[0]) / 12;
            if let Some(shifted) = translate_octaves(&root, octave_shift)? {
                if shifted.pitches()[0] == pitch {
                    return Ok((*pc_chord, shifted));
                }
            }
        }
    }
    let names: Vec<&str> = valid_bottom_pcs
        .iter()
        .map(|&pc| pc_to_note_name(pc))
        .collect();
    let reason = if has_matching_root {
        format!(
            "root-position match for {} has no finite placement",
            pc_to_note_name(target_pc)
        )
    } else {
        format!(
            "root-position orbit has no bottom voice {}; valid bottom PCs: {}",
            pc_to_note_name(target_pc),
            names.join(", ")
        )
    };
    Err(ExampleError::Arguments(invalid_value(
        "endpoint pitch",
        &pitch.to_string(),
        reason,
    )))
}

/// Add one graph edge to the accumulated path movement.
///
/// # Errors
///
/// Returns `ExampleError::MovementOverflow` if widening the edge to `u64` and
/// adding it would exceed the representable total.
fn checked_total(total: u64, edge: u32) -> Result<u64, ExampleError> {
    music_comp_discrete_maths::optimisation::add_cost(total, u64::from(edge))
        .map_err(|_| ExampleError::MovementOverflow)
}

/// Render one graph path into exact physical voicings using the accepted finite
/// placement and first-encountered tie policy.
///
/// # Errors
///
/// Returns `NoPath`, rejects a zero-edge physical tuple mismatch, propagates
/// genuine checked domain sources, and reports checked aggregate overflow.
fn render_geodesic(
    path: &[PcChord],
    start_vc: &VoicedChord,
    end_vc: &VoicedChord,
    allow_inversions: bool,
) -> Result<(Vec<VoicedChord>, u64), ExampleError> {
    if path.is_empty() {
        return Err(ExampleError::NoPath);
    }
    if path.len() == 1 {
        if start_vc.pitches() != end_vc.pitches() {
            return Err(ExampleError::ZeroEdgeEndpointMismatch {
                start: start_vc.pitches(),
                end: end_vc.pitches(),
            });
        }
        return Ok((vec![*start_vc], 0));
    }
    if path.len() == 2 {
        let cost = u64::from(min_voiced_chord_l1(start_vc, end_vc));
        return Ok((vec![*start_vc, *end_vc], cost));
    }

    let mut voicings = Vec::with_capacity(path.len());
    voicings.push(*start_vc);
    let last_idx = path.len() - 1;
    for pc_chord in &path[1..last_idx] {
        let prev = *voicings.last().expect("start chord was inserted");
        let low_octave = (i16::from(prev.pitches()[0]) / 12 - 2).max(-1);
        let high_octave = i16::from(prev.pitches()[3]) / 12;
        let root = quintal_root(pc_chord, 3)
            .map_err(|source: QuintalError| domain_error("intermediate reference root", source))?;
        let candidates = if allow_inversions {
            inversion_cycle(&root)
                .map_err(|source: QuintalError| {
                    domain_error("intermediate inversion cycle", source)
                })?
                .to_vec()
        } else {
            vec![root]
        };
        let mut best: Option<(u32, VoicedChord)> = None;
        for base_octave in low_octave..=high_octave {
            for candidate in &candidates {
                let Some(placed) = translate_octaves(candidate, base_octave - 3)? else {
                    continue;
                };
                let cost = min_voiced_chord_l1(&prev, &placed);
                let replace = match &best {
                    Some((best_cost, best_chord)) => {
                        cost < *best_cost
                            || (cost == *best_cost && placed.pitches()[0] < best_chord.pitches()[0])
                    }
                    None => true,
                };
                if replace {
                    best = Some((cost, placed));
                }
            }
        }
        let Some((_, selected)) = best else {
            return Err(ExampleError::Arguments(invalid_value(
                "intermediate chord",
                &format!("{:?}", pc_chord.pcs()),
                "no playable finite voicing",
            )));
        };
        voicings.push(selected);
    }
    voicings.push(*end_vc);
    let mut total = 0_u64;
    for pair in voicings.windows(2) {
        total = checked_total(total, min_voiced_chord_l1(&pair[0], &pair[1]))?;
    }
    Ok((voicings, total))
}

fn render_geodesic_text(voicings: &[VoicedChord], label: &str) -> String {
    let mut text = format!("{label}\n");
    for (index, chord) in voicings.iter().enumerate() {
        let names: Vec<String> = chord
            .pitches()
            .iter()
            .map(|&pitch| midi_to_name(pitch))
            .collect();
        let pc_chord = chord
            .to_pc_chord()
            .expect("rendered physical chord has four distinct PCs");
        let orbit = classify_orbit(&pc_chord)
            .map(|value| format!("{value}"))
            .unwrap_or_else(|| "?".to_owned());
        let region = classify_orbit(&pc_chord)
            .map(|value| format!("{}", value.functional_region()))
            .unwrap_or_else(|| "?".to_owned());
        let step = if index > 0 {
            format!(
                "  (L1: {})",
                min_voiced_chord_l1(&voicings[index - 1], chord)
            )
        } else {
            String::new()
        };
        text.push_str(&format!(
            "  Position {}: {} ({}, {}){}\n",
            index + 1,
            names.join("\u{2013}"),
            orbit,
            region,
            step
        ));
    }
    text.push('\n');
    text
}

/// Build a full geodesic SMF buffer before any destination is opened.
///
/// # Errors
///
/// Returns finite MIDI range failures, checked tick errors, or the exact midly encoding leaf.
fn encode_midi(
    chords: &[VoicedChord],
    bpm: u32,
    duration_beats: u32,
) -> Result<Vec<u8>, ExampleError> {
    let note_ticks = note_duration(
        480_u64
            .checked_mul(u64::from(duration_beats))
            .ok_or(ExampleError::MovementOverflow)?,
    )?;
    let tempo = tempo_for_bpm(bpm)?;
    let conductor: Track = vec![
        TrackEvent {
            delta: midly::num::u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::TimeSignature(4, 2, 24, 8)),
        },
        TrackEvent {
            delta: midly::num::u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::Tempo(tempo)),
        },
        TrackEvent {
            delta: midly::num::u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        },
    ];
    let mut track: Track = vec![TrackEvent {
        delta: midly::num::u28::new(0),
        kind: TrackEventKind::Midi {
            channel: u4::new(0),
            message: MidiMessage::ProgramChange {
                program: midi_key(0)?,
            },
        },
    }];
    for chord in chords {
        for &pitch in chord.pitches().iter() {
            track.push(TrackEvent {
                delta: midly::num::u28::new(0),
                kind: TrackEventKind::Midi {
                    channel: u4::new(0),
                    message: MidiMessage::NoteOn {
                        key: midi_key(u16::from(pitch))?,
                        vel: midi_key(80)?,
                    },
                },
            });
        }
        for (index, &pitch) in chord.pitches().iter().enumerate() {
            track.push(TrackEvent {
                delta: if index == 0 {
                    note_ticks
                } else {
                    midly::num::u28::new(0)
                },
                kind: TrackEventKind::Midi {
                    channel: u4::new(0),
                    message: MidiMessage::NoteOff {
                        key: midi_key(u16::from(pitch))?,
                        vel: midi_key(0)?,
                    },
                },
            });
        }
    }
    track.push(TrackEvent {
        delta: midly::num::u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    let smf = Smf {
        header: Header {
            format: Format::Parallel,
            timing: Timing::Metrical(u15::new(480)),
        },
        tracks: vec![conductor, track],
    };
    encode_smf(&smf)
}

/// Execute a fully validated geodesic request and prepare its complete text.
///
/// # Errors
///
/// Returns argument, domain, path, MIDI, and physical endpoint errors before stdout.
fn run(args: Args) -> Result<String, ExampleError> {
    let space = BaseSpace::new();
    let (start_pc, start_vc) = resolve_endpoint(
        args.start_orbit,
        args.start_pitch,
        args.allow_inversions,
        &space,
    )?;
    let (end_pc, end_vc) = resolve_endpoint(
        args.end_orbit,
        args.end_pitch,
        args.allow_inversions,
        &space,
    )?;
    let path = geodesics(&space, &start_pc, &end_pc);
    if path.is_empty() {
        return Err(ExampleError::NoPath);
    }
    let graph_distance = distance(&space, &start_pc, &end_pc).ok_or(ExampleError::NoPath)?;
    let start_names: Vec<String> = start_vc
        .pitches()
        .iter()
        .map(|&pitch| midi_to_name(pitch))
        .collect();
    let end_names: Vec<String> = end_vc
        .pitches()
        .iter()
        .map(|&pitch| midi_to_name(pitch))
        .collect();
    let mut text = format!(
        "Start: {} ({}, PCs {:?})\n",
        start_names.join("\u{2013}"),
        args.start_orbit,
        start_pc.pcs()
    );
    text.push_str(&format!(
        "End:   {} ({}, PCs {:?})\n",
        end_names.join("\u{2013}"),
        args.end_orbit,
        end_pc.pcs()
    ));
    text.push_str(&format!(
        "Chord-graph distance: {} edge{}\n",
        graph_distance,
        if graph_distance == 1 { "" } else { "s" }
    ));
    text.push_str(&format!("Geodesics found: {}\n\n", path.len()));
    let mut rendered = path
        .iter()
        .map(|one_path| render_geodesic(one_path, &start_vc, &end_vc, args.allow_inversions))
        .collect::<Result<Vec<_>, _>>()?;
    rendered.sort_by_key(|(_, cost)| *cost);
    let selected = if args.list_all {
        let mut sections = String::new();
        for (index, (voicings, cost)) in rendered.iter().enumerate() {
            sections.push_str(&render_geodesic_text(
                voicings,
                &format!(
                    "Geodesic {} (total voice movement: {} semitones):",
                    index + 1,
                    cost
                ),
            ));
        }
        sections
    } else {
        let (voicings, cost) = rendered.first().ok_or(ExampleError::NoPath)?;
        render_geodesic_text(
            voicings,
            &format!("Best geodesic (total voice movement: {} semitones):", cost),
        )
    };
    text.push_str(&selected);
    if let Some(destination) = &args.export_midi {
        let bytes = encode_midi(&rendered[0].0, args.bpm, args.duration_beats)?;
        write_midi(destination, &bytes)?;
        text.push_str(&format!(
            "Exported {} chords to {:?}\n",
            rendered[0].0.len(),
            destination
        ));
    }
    Ok(text)
}

fn main() -> std::process::ExitCode {
    let args = match Args::parse(env::args().skip(1)) {
        Ok(args) => args,
        Err(error) => return support::finish(Err(ExampleError::Arguments(error))),
    };
    support::finish(run(args))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_keep_required_values_boolean_adjacency_and_reject_bad_values() {
        let required = [
            "--start-orbit",
            "--start-pitch",
            "--end-orbit",
            "--end-pitch",
        ];
        let base = [
            "--start-orbit",
            "Q777",
            "--start-pitch",
            "C3",
            "--end-orbit",
            "Q686",
            "--end-pitch",
            "C3",
        ];
        for missing in required {
            let mut args = Vec::new();
            for pair in base.chunks_exact(2) {
                if pair[0] != missing {
                    args.extend(pair.iter().map(|value| (*value).to_owned()));
                }
            }
            assert!(
                matches!(
                    Args::parse(args),
                    Err(ArgumentError::MissingValue { flag }) if flag == missing
                ),
                "{missing}"
            );
        }
        for flag in ["--export-midi", "--duration", "--bpm"] {
            let mut values = base.map(str::to_owned).to_vec();
            values.push(flag.to_owned());
            assert!(matches!(
                Args::parse(values),
                Err(ArgumentError::MissingValue { flag: actual }) if actual == flag
            ));
            let mut before_next = base.map(str::to_owned).to_vec();
            before_next.extend([flag.to_owned(), "--allow-inversions".to_owned()]);
            assert!(matches!(
                Args::parse(before_next),
                Err(ArgumentError::MissingValue { flag: actual }) if actual == flag
            ));
        }
        for (flag, value) in [
            ("--start-orbit", "Q787"),
            ("--start-pitch", "D3"),
            ("--end-orbit", "Q777"),
            ("--end-pitch", "D3"),
            ("--export-midi", "again.mid"),
            ("--duration", "half"),
            ("--bpm", "121"),
        ] {
            let mut args = base.map(str::to_owned).to_vec();
            args.extend([flag.to_owned(), value.to_owned()]);
            if !base.contains(&flag) {
                args.extend([flag.to_owned(), value.to_owned()]);
            }
            assert!(matches!(
                Args::parse(args),
                Err(ArgumentError::DuplicateFlag { flag: duplicate }) if duplicate == flag
            ));
        }
        let mut adjacent = base.map(str::to_owned).to_vec();
        adjacent.extend(
            [
                "--allow-inversions",
                "--bpm",
                "120",
                "--list-all",
                "--duration",
                "half",
            ]
            .map(str::to_owned),
        );
        let parsed = Args::parse(adjacent).unwrap();
        assert!(parsed.allow_inversions && parsed.list_all);
        assert_eq!(parsed.bpm, 120);
        assert_eq!(parsed.duration_beats, 2);

        assert!(Args::parse(
            base.into_iter()
                .chain(["--list-all", "--bpm"])
                .map(str::to_owned)
        )
        .is_err());
        assert!(Args::parse(base.into_iter().chain(["--wat"]).map(str::to_owned)).is_err());
        assert!(Args::parse(base.into_iter().chain(["--bpm", "-1"]).map(str::to_owned)).is_err());
        for bpm in [0, 1, 2, 3] {
            assert!(Args::parse(
                base.into_iter()
                    .chain(["--bpm", &bpm.to_string()])
                    .map(str::to_owned)
            )
            .is_err());
        }
        for bpm in [4, 120, 60_000_000] {
            assert_eq!(
                Args::parse(
                    base.into_iter()
                        .chain(["--bpm", &bpm.to_string()])
                        .map(str::to_owned)
                )
                .unwrap()
                .bpm,
                bpm
            );
        }
        for bpm in [60_000_001_u32, u32::MAX] {
            assert!(Args::parse(
                base.into_iter()
                    .chain(["--bpm", &bpm.to_string()])
                    .map(str::to_owned)
            )
            .is_err());
        }
        assert!(matches!(Args::parse(
            base.into_iter()
                .chain(["--list-all", "--list-all"])
                .map(str::to_owned)
        ), Err(ArgumentError::DuplicateFlag { flag }) if flag == "--list-all"));
    }

    #[test]
    fn scientific_octave_contract_endpoint_uses_absolute_c3_and_lowest_c() {
        let space = BaseSpace::new();
        let (set, c3) = resolve_endpoint(Orbit::Q777, 48, false, &space).unwrap();
        assert_eq!(c3.pitches(), [48, 55, 62, 69]);
        assert_eq!(classify_orbit(&set), Some(Orbit::Q777));
        let (_, low_c) = resolve_endpoint(Orbit::Q777, 0, false, &space).unwrap();
        assert_eq!(low_c.pitches(), [0, 7, 14, 21]);
        for allow in [false, true] {
            let (c4_set, c4) = resolve_endpoint(Orbit::Q777, 60, allow, &space).unwrap();
            assert_eq!(c4.pitches()[0], 60);
            assert_eq!(c4.to_pc_chord().unwrap(), c4_set);
            assert_eq!(classify_orbit(&c4_set), Some(Orbit::Q777));
            let (low_set, low) = resolve_endpoint(Orbit::Q777, 0, allow, &space).unwrap();
            assert_eq!(low.pitches()[0], 0);
            assert_eq!(low.to_pc_chord().unwrap(), low_set);
            assert_eq!(classify_orbit(&low_set), Some(Orbit::Q777));
            assert!(resolve_endpoint(Orbit::Q777, 127, allow, &space).is_err());
        }
        let (_, false_inversion_c4) = resolve_endpoint(Orbit::Q777, 60, false, &space).unwrap();
        assert_eq!(false_inversion_c4.pitches(), [60, 67, 74, 81]);
    }

    #[test]
    fn same_vertex_requires_identical_physical_tuples_and_empty_path_fails() {
        let set = PcChord::new([0, 2, 7, 9]).unwrap();
        let c3 = VoicedChord::new([48, 55, 62, 69]).unwrap();
        assert_eq!(
            render_geodesic(&[set], &c3, &c3, false).unwrap(),
            (vec![c3], 0)
        );
        let c4 = VoicedChord::new([60, 67, 74, 81]).unwrap();
        assert!(matches!(
            render_geodesic(&[set], &c3, &c4, false),
            Err(ExampleError::ZeroEdgeEndpointMismatch { .. })
        ));
        assert!(matches!(
            render_geodesic(&[], &c3, &c3, false),
            Err(ExampleError::NoPath)
        ));
    }

    #[test]
    fn checked_construction_error_from_intermediate_is_not_skipped() {
        let path = [
            PcChord::new([0, 2, 7, 9]).unwrap(),
            PcChord::new([0, 1, 2, 3]).unwrap(),
            PcChord::new([0, 2, 6, 8]).unwrap(),
        ];
        let start = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let end = VoicedChord::new([48, 54, 62, 68]).unwrap();
        let error = render_geodesic(&path, &start, &end, false).unwrap_err();
        let mut source = std::error::Error::source(&error);
        let mut found = false;
        while let Some(current) = source {
            if current
                .downcast_ref::<QuintalError>()
                .is_some_and(|error| matches!(error, QuintalError::NoLegalStacking { .. }))
            {
                found = true;
                break;
            }
            source = current.source();
        }
        assert!(
            found,
            "source chain did not retain NoLegalStacking: {error}"
        );
    }

    #[test]
    fn fixed_physical_path_and_checked_cost_are_preserved() {
        let fixed_path = [
            PcChord::new([0, 2, 7, 9]).unwrap(),
            PcChord::new([0, 2, 6, 9]).unwrap(),
            PcChord::new([0, 2, 6, 8]).unwrap(),
        ];
        let start = VoicedChord::new([0, 7, 14, 21]).unwrap();
        let end = VoicedChord::new([0, 6, 14, 20]).unwrap();
        let (voicings, total) = render_geodesic(&fixed_path, &start, &end, false).unwrap();
        assert_eq!(
            voicings
                .iter()
                .map(VoicedChord::pitches)
                .collect::<Vec<_>>(),
            vec![[0, 7, 14, 21], [0, 6, 14, 21], [0, 6, 14, 20]]
        );
        assert_eq!(total, 2);
        for (voiced, projected) in voicings.iter().zip(fixed_path.iter()) {
            assert_eq!(voiced.to_pc_chord().unwrap(), *projected);
        }
        assert!(matches!(
            checked_total(u64::MAX, 1),
            Err(ExampleError::MovementOverflow)
        ));
    }

    #[test]
    fn graph_selected_path_preserves_each_physical_projection() {
        let space = BaseSpace::new();
        let (start, start_vc) = resolve_endpoint(Orbit::Q777, 0, false, &space).unwrap();
        let (end, end_vc) = resolve_endpoint(Orbit::Q686, 0, false, &space).unwrap();
        let path = geodesics(&space, &start, &end).remove(0);
        let (voicings, _) = render_geodesic(&path, &start_vc, &end_vc, false).unwrap();
        assert_eq!(voicings.len(), path.len());
        for (voicing, expected_set) in voicings.iter().zip(path) {
            assert_eq!(voicing.to_pc_chord().unwrap(), expected_set);
        }
    }

    #[test]
    fn decoded_smf_has_literal_a7_chord_events() {
        let chord = VoicedChord::new([105, 112, 119, 126]).unwrap();
        let bytes = encode_midi(&[chord], 120, 4).unwrap();
        let parsed = Smf::parse(&bytes).unwrap();
        assert_eq!(parsed.header.format, Format::Parallel);
        assert_eq!(parsed.header.timing, Timing::Metrical(u15::new(480)));
        assert_eq!(parsed.tracks.len(), 2);
        let events = &parsed.tracks[1];
        let notes: Vec<_> = events
            .iter()
            .filter_map(|event| match event.kind {
                TrackEventKind::Midi {
                    channel,
                    message: MidiMessage::NoteOn { key, vel },
                } if vel.as_int() == 80 => Some((channel.as_int(), key.as_int())),
                _ => None,
            })
            .collect();
        assert_eq!(notes, [(0, 105), (0, 112), (0, 119), (0, 126)]);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event.kind,
                    TrackEventKind::Midi {
                        message: MidiMessage::NoteOff { .. },
                        ..
                    }
                ))
                .count(),
            4
        );
    }
}
