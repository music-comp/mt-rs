//! Orbit progression example: orbit sequence → voice-led chord progression.
//!
//! Given an input file with one OTH orbit per line, generates a chord
//! progression by greedily picking minimum-L1 voice-led representatives
//! through the sequence, anchored at a user-specified root pitch.
//!
//! Run with:
//!   cargo run -p music-comp-mt --example orbit_progression -- --input <file>
//!   cargo run -p music-comp-mt --example orbit_progression -- --input <file> --root-pitch C3
//!   cargo run -p music-comp-mt --example orbit_progression -- --input <file> --root-pitch C3 --inversion 2
//!   cargo run -p music-comp-mt --example orbit_progression -- --input <file> --export-midi out.mid

use std::{collections::BTreeSet, env, fs, path::PathBuf};

use midly::num::{u15, u4};
use midly::{
    Format, Header, MetaMessage, MidiMessage, Smf, Timing, Track, TrackEvent, TrackEventKind,
};
use music_comp_mt::note::{parse_midi_pitch, NoteError};
use music_comp_mt::quintal::{
    classify_orbit, inversion_cycle, pc_to_note_name, quintal_root, t1, BaseSpace, Orbit, PcChord,
    QuintalError, VoicedChord,
};
use music_comp_mt::voice_leading::min_voiced_chord_l1;

pub mod support;
use support::{
    encode_smf, invalid_value, midi_key, note_duration, parse_value, take_value, tempo_for_bpm,
    write_midi, ArgumentError, ExampleError,
};

#[derive(Debug)]
struct Args {
    input: String,
    root_pitch: u8,
    export_midi: Option<PathBuf>,
    duration_beats: u32,
    bpm: u32,
    inversion: usize,
}

impl Args {
    /// Parse the existing private example interface once, rejecting duplicate,
    /// missing, unknown, and invalid values before doing musical work.
    ///
    /// # Errors
    ///
    /// Returns a recoverable argument error with the responsible flag and,
    /// where parsing failed, its original standard-library source error.
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, ArgumentError> {
        let mut args = args.into_iter().peekable();
        let mut input = None;
        let mut root_pitch = None;
        let mut export_midi = None;
        let mut duration = None;
        let mut bpm = None;
        let mut inversion = None;

        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--input" => {
                    if input.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    input = Some(take_value(&mut args, "--input")?);
                }
                "--root-pitch" => {
                    if root_pitch.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    let value = take_value(&mut args, "--root-pitch")?;
                    root_pitch = Some(parse_midi_pitch(&value).map_err(|source: NoteError| {
                        ArgumentError::InvalidValue {
                            flag: "--root-pitch".to_owned(),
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
                "--inversion" => {
                    if inversion.is_some() {
                        return Err(ArgumentError::DuplicateFlag { flag });
                    }
                    inversion = Some(parse_value::<usize>(
                        "--inversion",
                        take_value(&mut args, "--inversion")?,
                    )?);
                }
                _ => return Err(ArgumentError::UnknownFlag { flag }),
            }
        }

        let input = input.ok_or_else(|| ArgumentError::MissingValue {
            flag: "--input".to_owned(),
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
        let inversion = inversion.unwrap_or(0);
        if inversion > 3 {
            return Err(invalid_value(
                "--inversion",
                &inversion.to_string(),
                "expected 0, 1, 2, or 3",
            ));
        }
        let bpm = bpm.unwrap_or(120);
        tempo_for_bpm(bpm)
            .map_err(|error| invalid_value("--bpm", &bpm.to_string(), error.to_string()))?;

        Ok(Self {
            input,
            root_pitch: root_pitch.unwrap_or(48),
            export_midi,
            duration_beats,
            bpm,
            inversion,
        })
    }
}

fn midi_to_name(midi: u8) -> String {
    let pc = midi % 12;
    let octave = (midi / 12) as i8 - 1;
    format!("{}{}", pc_to_note_name(pc), octave)
}

/// Translate a physical chord so its bottom voice reaches a target key.
///
/// # Errors
///
/// Returns the original checked `VoicedChord` construction error if an
/// in-range translated tuple is not a valid ascending MIDI chord. A widened
/// tuple outside MIDI range is the expected finite-search absence (`Ok(None)`).
fn translate_bottom(chord: &VoicedChord, target: u8) -> Result<Option<VoicedChord>, ExampleError> {
    let pitches = chord.pitches();
    let translated = match music_comp_discrete_maths::geometry::align(
        pitches.map(i64::from),
        0,
        i64::from(target),
        0..=127,
    ) {
        Ok(translated) => translated.map(|pitch| pitch as u8),
        Err(music_comp_discrete_maths::geometry::GeometryError::OutOfBounds { .. }) => {
            return Ok(None)
        }
        Err(source) => {
            return Err(ExampleError::Domain {
                context: "translate bottom voice".to_owned(),
                source: Box::new(source),
            })
        }
    };
    VoicedChord::new(translated)
        .map(Some)
        .map_err(|source| ExampleError::Domain {
            context: format!("checked translated voicing {translated:?}"),
            source: Box::new(source),
        })
}

/// Read exact named orbits from a UTF-8 text file, skipping blanks and comments.
///
/// # Errors
///
/// Returns `ExampleError::FileIo` with the original path and I/O source when
/// reading fails, or `ExampleError::Arguments(InvalidValue)` with the line
/// number and original orbit text for malformed or empty input.
fn parse_input_file(path: &str) -> Result<Vec<(Orbit, usize)>, ExampleError> {
    let content = fs::read_to_string(path).map_err(|source| ExampleError::FileIo {
        operation: "read orbit input",
        path: PathBuf::from(path),
        source,
    })?;
    let mut orbits = Vec::new();
    for (line_num, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let orbit: Orbit = trimmed.parse().map_err(|reason: String| {
            ExampleError::Arguments(ArgumentError::InvalidValue {
                flag: format!("--input line {}", line_num + 1),
                value: trimmed.to_owned(),
                reason,
                source: None,
            })
        })?;
        orbits.push((orbit, line_num + 1));
    }
    if orbits.is_empty() {
        return Err(ExampleError::Arguments(invalid_value(
            "--input",
            path,
            "file contains no orbit lines",
        )));
    }
    Ok(orbits)
}

fn chords_in_orbit(orbit: Orbit, space: &BaseSpace) -> Vec<PcChord> {
    space
        .chords()
        .iter()
        .filter(|pc| classify_orbit(pc) == Some(orbit))
        .copied()
        .collect()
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

fn unplayable_error(orbit: Orbit, root_pc: u8, root_pitch: u8, detail: &str) -> ExampleError {
    ExampleError::Arguments(invalid_value(
        "--root-pitch",
        &root_pitch.to_string(),
        format!(
            "{detail} for orbit {orbit:?} at pitch class {}",
            pc_to_note_name(root_pc)
        ),
    ))
}

/// Select the requested orbit's first matching legal physical placement.
///
/// # Errors
///
/// Returns a typed domain error from root/cycle construction or a named
/// recoverable argument error when no permitted physical placement exists.
fn place_first_chord(
    orbit: Orbit,
    root_pitch: u8,
    space: &BaseSpace,
) -> Result<VoicedChord, ExampleError> {
    let root_pc = root_pitch % 12;
    let orbit_chords = chords_in_orbit(orbit, space);
    let mut matching_chords = Vec::new();
    for pc_chord in &orbit_chords {
        let root = quintal_root(pc_chord, 3)
            .map_err(|source: QuintalError| domain_error("reference quintal root", source))?;
        if root.pitches()[0] % 12 == root_pc {
            matching_chords.push(pc_chord);
        }
    }
    matching_chords.sort_by_key(|pc| pc.pcs());
    for pc_chord in &matching_chords {
        let root = quintal_root(pc_chord, 3)
            .map_err(|source: QuintalError| domain_error("reference quintal root", source))?;
        if let Some(shifted) = translate_bottom(&root, root_pitch)? {
            return Ok(shifted);
        }
    }
    if !matching_chords.is_empty() {
        return Err(unplayable_error(
            orbit,
            root_pc,
            root_pitch,
            "all root-position matches are outside MIDI range",
        ));
    }

    let mut has_pc: Vec<&PcChord> = orbit_chords
        .iter()
        .filter(|pc| pc.pcs().contains(&root_pc))
        .collect();
    has_pc.sort_by_key(|pc| pc.pcs());
    if has_pc.is_empty() {
        let valid_pcs: BTreeSet<u8> = orbit_chords.iter().flat_map(|pc| pc.pcs()).collect();
        let names: Vec<&str> = valid_pcs.iter().map(|&pc| pc_to_note_name(pc)).collect();
        return Err(unplayable_error(
            orbit,
            root_pc,
            root_pitch,
            &format!(
                "no chord contains requested pitch class; valid PCs: {}",
                names.join(", ")
            ),
        ));
    }
    let mut had_matching_inversion = false;
    for pc_chord in has_pc {
        let root = quintal_root(pc_chord, 3)
            .map_err(|source: QuintalError| domain_error("reference quintal root", source))?;
        let cycle = inversion_cycle(&root)
            .map_err(|source: QuintalError| domain_error("reference inversion cycle", source))?;
        if let Some(candidate) = cycle.iter().find(|inv| inv.pitches()[0] % 12 == root_pc) {
            had_matching_inversion = true;
            if let Some(shifted) = translate_bottom(candidate, root_pitch)? {
                return Ok(shifted);
            }
        }
    }
    let detail = if had_matching_inversion {
        "all permitted matching inversions are outside MIDI range"
    } else {
        "no permitted inversion has the requested bottom pitch class"
    };
    Err(unplayable_error(orbit, root_pc, root_pitch, detail))
}

/// Add a finite per-edge movement to the accumulated total.
///
/// # Errors
///
/// Returns `ExampleError::MovementOverflow` if the widened `u32` edge cannot
/// be added to the current `u64` total.
fn checked_total(total: u64, edge: u32) -> Result<u64, ExampleError> {
    music_comp_discrete_maths::optimisation::add_cost(total, u64::from(edge))
        .map_err(|_| ExampleError::MovementOverflow)
}

/// Pick the least-cost root-position chord using the existing cost/bottom/set tie order.
///
/// # Errors
///
/// Propagates actual checked root, translation, and cycle construction errors;
/// returns a recoverable argument error only when no finite candidate exists.
fn pick_next_chord(
    prev: &VoicedChord,
    orbit: Orbit,
    space: &BaseSpace,
) -> Result<VoicedChord, ExampleError> {
    let orbit_chords = chords_in_orbit(orbit, space);
    let low_octave = (i16::from(prev.pitches()[0]) / 12 - 2).max(-1);
    let high_octave = i16::from(prev.pitches()[3]) / 12;
    let mut best: Option<(u64, VoicedChord, [u8; 4])> = None;

    for pc_chord in &orbit_chords {
        let reference = quintal_root(pc_chord, 3)
            .map_err(|source: QuintalError| domain_error("reference quintal root", source))?;
        for base_octave in low_octave..=high_octave {
            let bottom = 12 * (base_octave + 1) + i16::from(reference.pitches()[0] % 12);
            if !(0..=127).contains(&bottom) {
                continue;
            }
            let Some(root) = translate_bottom(&reference, bottom as u8)? else {
                continue;
            };
            let edge = min_voiced_chord_l1(prev, &root);
            let cost = u64::from(edge);
            let pcs = pc_chord.pcs();
            let dominated = match &best {
                Some((best_cost, best_chord, best_pcs)) => {
                    cost < *best_cost
                        || (cost == *best_cost && root.pitches()[0] < best_chord.pitches()[0])
                        || (cost == *best_cost
                            && root.pitches()[0] == best_chord.pitches()[0]
                            && pcs < *best_pcs)
                }
                None => true,
            };
            if dominated {
                best = Some((cost, root, pcs));
            }
        }
    }
    best.map(|(_, chord, _)| chord).ok_or_else(|| {
        ExampleError::Arguments(invalid_value(
            "orbit",
            &format!("{orbit:?}"),
            "no finite root-position candidate",
        ))
    })
}

/// Build and fully encode a MIDI file in memory.
///
/// # Errors
///
/// Returns finite MIDI validation or the exact midly encoding error.
fn encode_midi(
    chords: &[VoicedChord],
    bpm: u32,
    duration_beats: u32,
) -> Result<Vec<u8>, ExampleError> {
    let ticks_per_quarter: u16 = 480;
    let note_ticks = 480_u64
        .checked_mul(u64::from(duration_beats))
        .ok_or(ExampleError::MovementOverflow)?;
    let note_ticks = note_duration(note_ticks)?;
    let tempo = tempo_for_bpm(bpm)?;
    let mut conductor: Track = vec![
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
            timing: Timing::Metrical(u15::new(ticks_per_quarter)),
        },
        tracks: vec![std::mem::take(&mut conductor), track],
    };
    encode_smf(&smf)
}

/// Execute the requested orbit progression and prepare its complete output text.
///
/// # Errors
///
/// Returns `ExampleError::Arguments` for malformed or empty input and when no
/// permitted finite chord placement exists. Input and requested MIDI file
/// failures are returned as `ExampleError::FileIo` with their path, operation,
/// and original I/O source. Checked root, cycle, translation, or requested
/// inversion failures retain their source in `ExampleError::Domain`; checked
/// aggregate movement overflow returns `ExampleError::MovementOverflow`.
/// When export is requested, finite-domain failures propagate as
/// `MidiValidation` and midly serialization failures as `MidiEncoding` before
/// the destination is opened for writing. This function returns the completed
/// text and does not write stdout. A later file write is not transactional.
fn run(args: Args) -> Result<String, ExampleError> {
    let orbit_sequence = parse_input_file(&args.input)?;
    let space = BaseSpace::new();
    let mut progression = Vec::with_capacity(orbit_sequence.len());
    progression.push(place_first_chord(
        orbit_sequence[0].0,
        args.root_pitch,
        &space,
    )?);
    for (orbit, _) in orbit_sequence.iter().skip(1) {
        let next = pick_next_chord(
            progression.last().expect("one initial chord exists"),
            *orbit,
            &space,
        )?;
        progression.push(next);
    }
    for chord in &mut progression {
        for _ in 0..args.inversion {
            *chord = t1(chord).map_err(|source| domain_error("requested inversion", source))?;
        }
    }

    let mut text = String::new();
    let mut total_cost = 0_u64;
    for (index, chord) in progression.iter().enumerate() {
        let orbit = orbit_sequence[index].0;
        let region = orbit.functional_region();
        let names: Vec<String> = chord
            .pitches()
            .iter()
            .map(|&pitch| midi_to_name(pitch))
            .collect();
        let step = if index > 0 {
            let edge = min_voiced_chord_l1(&progression[index - 1], chord);
            total_cost = checked_total(total_cost, edge)?;
            format!("  (L1: {})", edge)
        } else {
            String::new()
        };
        text.push_str(&format!(
            "Position {}: {} ({}, {}){}\n",
            index + 1,
            names.join("\u{2013}"),
            orbit,
            region,
            step
        ));
    }
    text.push_str(&format!(
        "\nTotal voice-leading cost: {} semitones\n",
        total_cost
    ));

    if let Some(path) = &args.export_midi {
        let bytes = encode_midi(&progression, args.bpm, args.duration_beats)?;
        write_midi(path, &bytes)?;
        text.push_str(&format!(
            "Exported {} chords to {:?}\n",
            progression.len(),
            path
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

    fn args(input: String, rest: &[&str]) -> Args {
        let mut values = vec!["--input".to_owned(), input];
        values.extend(rest.iter().map(|value| (*value).to_owned()));
        Args::parse(values).unwrap()
    }

    fn one_orbit_file() -> PathBuf {
        let path = env::temp_dir().join(format!("mt-orbit-progression-{}.txt", std::process::id()));
        fs::write(&path, "Q777\n").unwrap();
        path
    }

    #[test]
    fn scientific_octave_contract_places_c4_and_c_minus_one_and_rejects_g9() {
        let space = BaseSpace::new();
        assert_eq!(
            place_first_chord(Orbit::Q777, 60, &space)
                .unwrap()
                .pitches(),
            [60, 67, 74, 81]
        );
        assert_eq!(
            place_first_chord(Orbit::Q777, 48, &space)
                .unwrap()
                .pitches(),
            [48, 55, 62, 69]
        );
        assert_eq!(
            place_first_chord(Orbit::Q777, 0, &space).unwrap().pitches(),
            [0, 7, 14, 21]
        );
        assert!(place_first_chord(Orbit::Q777, 127, &space).is_err());
    }

    #[test]
    fn scientific_octave_contract_dynamic_search_includes_lowest_octave() {
        let space = BaseSpace::new();
        let previous = VoicedChord::new([0, 7, 14, 21]).unwrap();
        assert_eq!(
            pick_next_chord(&previous, Orbit::Q777, &space)
                .unwrap()
                .pitches(),
            [0, 7, 14, 21]
        );
        let high_previous = VoicedChord::new([106, 113, 120, 127]).unwrap();
        assert_eq!(
            pick_next_chord(&high_previous, Orbit::Q777, &space)
                .unwrap()
                .pitches(),
            [106, 113, 120, 127]
        );
        assert_eq!(
            pick_next_chord(&high_previous, Orbit::Q777, &space)
                .unwrap()
                .to_pc_chord()
                .unwrap()
                .pcs(),
            [0, 5, 7, 10]
        );
    }

    #[test]
    fn finite_selection_uses_bottom_pitch_after_cost_for_q878() {
        let space = BaseSpace::new();
        let previous = VoicedChord::new([52, 60, 66, 73]).unwrap();
        let selected = pick_next_chord(&previous, Orbit::Q878, &space).unwrap();
        let lexically_earlier_tie = VoicedChord::new([52, 60, 67, 75]).unwrap();
        assert_eq!(selected.pitches(), [51, 59, 66, 74]);
        assert_eq!(selected.to_pc_chord().unwrap().pcs(), [2, 3, 6, 11]);
        assert_eq!(min_voiced_chord_l1(&previous, &selected), 3);
        assert_eq!(min_voiced_chord_l1(&previous, &lexically_earlier_tie), 3);
        assert!(selected.pitches()[0] < lexically_earlier_tie.pitches()[0]);
    }

    #[test]
    fn fixed_q686_selection_matches_the_independent_cost_two_witness() {
        let previous = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let selected = pick_next_chord(&previous, Orbit::Q686, &BaseSpace::new()).unwrap();
        assert_eq!(selected.pitches(), [48, 54, 62, 68]);
        assert_eq!(selected.to_pc_chord().unwrap().pcs(), [0, 2, 6, 8]);
        assert_eq!(min_voiced_chord_l1(&previous, &selected), 2);
    }

    #[test]
    fn args_reject_every_missing_or_duplicate_value_recoverably() {
        let value_flags = [
            "--input",
            "--root-pitch",
            "--export-midi",
            "--duration",
            "--bpm",
            "--inversion",
        ];
        for flag in value_flags {
            let parsed = if flag == "--input" {
                Args::parse([flag].map(str::to_owned))
            } else {
                Args::parse(["--input", "file", flag].map(str::to_owned))
            };
            assert!(
                matches!(parsed, Err(ArgumentError::MissingValue { .. })),
                "{flag}"
            );
            let before_next = if flag == "--input" {
                vec![flag.to_owned(), "--root-pitch".to_owned(), "C3".to_owned()]
            } else {
                vec![
                    "--input".into(),
                    "file".into(),
                    flag.into(),
                    "--inversion".into(),
                    "0".into(),
                ]
            };
            assert!(matches!(
                Args::parse(before_next),
                Err(ArgumentError::MissingValue { flag: missing }) if missing == flag
            ));
        }
        let duplicate_cases = [
            ("--input", vec!["--input", "file", "--input", "again"]),
            (
                "--root-pitch",
                vec![
                    "--input",
                    "file",
                    "--root-pitch",
                    "C3",
                    "--root-pitch",
                    "D3",
                ],
            ),
            (
                "--export-midi",
                vec![
                    "--input",
                    "file",
                    "--export-midi",
                    "a.mid",
                    "--export-midi",
                    "b.mid",
                ],
            ),
            (
                "--duration",
                vec![
                    "--input",
                    "file",
                    "--duration",
                    "whole",
                    "--duration",
                    "half",
                ],
            ),
            (
                "--bpm",
                vec!["--input", "file", "--bpm", "120", "--bpm", "121"],
            ),
            (
                "--inversion",
                vec!["--input", "file", "--inversion", "0", "--inversion", "1"],
            ),
        ];
        for (flag, values) in duplicate_cases {
            assert!(matches!(
                Args::parse(values.into_iter().map(str::to_owned)),
                Err(ArgumentError::DuplicateFlag { flag: duplicate }) if duplicate == flag
            ));
        }
        assert!(matches!(
            Args::parse(["--input", "file", "--wat"].map(str::to_owned)),
            Err(ArgumentError::UnknownFlag { .. })
        ));
        for (flag, value) in [
            ("--bpm", "-1"),
            ("--bpm", "999999999999"),
            ("--inversion", "4"),
            ("--duration", "eighth"),
        ] {
            assert!(Args::parse(["--input", "file", flag, value].map(str::to_owned)).is_err());
        }
        for bpm in [0, 1, 2, 3] {
            assert!(
                Args::parse(["--input", "file", "--bpm", &bpm.to_string()].map(str::to_owned))
                    .is_err()
            );
        }
        for bpm in [4, 120, 60_000_000] {
            assert_eq!(
                Args::parse(["--input", "file", "--bpm", &bpm.to_string()].map(str::to_owned))
                    .unwrap()
                    .bpm,
                bpm
            );
        }
        for bpm in [60_000_001_u32, u32::MAX] {
            assert!(
                Args::parse(["--input", "file", "--bpm", &bpm.to_string()].map(str::to_owned))
                    .is_err()
            );
        }
    }

    #[test]
    fn default_and_named_duration_values_are_preserved() {
        assert_eq!(
            Args::parse(["--input", "f"].map(str::to_owned))
                .unwrap()
                .duration_beats,
            4
        );
        for (duration, beats) in [("whole", 4), ("half", 2), ("quarter", 1)] {
            assert_eq!(
                Args::parse(["--input", "f", "--duration", duration].map(str::to_owned))
                    .unwrap()
                    .duration_beats,
                beats
            );
        }
        for inversion in 0..=3 {
            assert_eq!(
                Args::parse(
                    ["--input", "f", "--inversion", &inversion.to_string()].map(str::to_owned)
                )
                .unwrap()
                .inversion,
                inversion
            );
        }
    }

    #[test]
    fn translated_expected_absence_is_separate_from_checked_errors() {
        let root = quintal_root(&PcChord::new([0, 2, 7, 9]).unwrap(), 3).unwrap();
        assert!(translate_bottom(&root, 127).unwrap().is_none());
        let nonlegal = PcChord::new([0, 1, 2, 3]).unwrap();
        let error = quintal_root(&nonlegal, 3).unwrap_err();
        let propagated = domain_error("nonlegal root", error);
        assert!(std::error::Error::source(&propagated)
            .unwrap()
            .is::<QuintalError>());
    }

    #[test]
    fn movement_uses_checked_wide_total() {
        assert_eq!(checked_total(2, 3).unwrap(), 5);
        assert!(matches!(
            checked_total(u64::MAX, 1),
            Err(ExampleError::MovementOverflow)
        ));
    }

    #[test]
    fn literal_q777_a7_smf_and_invalid_inversion_preserve_destination() {
        let bytes =
            encode_midi(&[VoicedChord::new([105, 112, 119, 126]).unwrap()], 120, 4).unwrap();
        let smf = Smf::parse(&bytes).unwrap();
        assert_eq!(smf.header.format, Format::Parallel);
        assert_eq!(smf.tracks.len(), 2);
        let keys: Vec<u8> = smf.tracks[1]
            .iter()
            .filter_map(|event| match event.kind {
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, vel },
                    ..
                } if vel.as_int() == 80 => Some(key.as_int()),
                _ => None,
            })
            .collect();
        assert_eq!(keys, [105, 112, 119, 126]);

        let input = one_orbit_file();
        let output = env::temp_dir().join(format!("mt-orbit-inv-{}.mid", std::process::id()));
        fs::write(&output, b"sentinel").unwrap();
        let result = run(args(
            input.display().to_string(),
            &[
                "--root-pitch",
                "A7",
                "--inversion",
                "1",
                "--export-midi",
                output.to_str().unwrap(),
            ],
        ));
        let error = result.unwrap_err();
        let mut source = std::error::Error::source(&error);
        let mut midi_error = false;
        while let Some(current) = source {
            if current
                .downcast_ref::<QuintalError>()
                .is_some_and(|source| {
                    matches!(
                        source,
                        QuintalError::MidiPitchOutOfRange {
                            voice: 3,
                            pitch: 129
                        }
                    )
                })
            {
                midi_error = true;
                break;
            }
            source = current.source();
        }
        assert!(midi_error, "lost nested voice-3 pitch-129 source: {error}");
        assert_eq!(fs::read(&output).unwrap(), b"sentinel");
        let absent =
            env::temp_dir().join(format!("mt-orbit-inv-absent-{}.mid", std::process::id()));
        let _ = fs::remove_file(&absent);
        assert!(run(args(
            input.display().to_string(),
            &[
                "--root-pitch",
                "A7",
                "--inversion",
                "1",
                "--export-midi",
                absent.to_str().unwrap()
            ],
        ))
        .is_err());
        assert!(!absent.exists());
        let _ = fs::remove_file(input);
        let _ = fs::remove_file(output);
        let _ = fs::remove_file(absent);
    }
}
