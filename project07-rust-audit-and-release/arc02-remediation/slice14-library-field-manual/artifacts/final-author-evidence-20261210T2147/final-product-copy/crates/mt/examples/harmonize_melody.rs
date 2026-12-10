//! Melody harmonization example with optional MIDI export and functional analysis.
//!
//! Run with:
//!   cargo run -p music-comp-mt --example harmonize_melody
//!   cargo run -p music-comp-mt --example harmonize_melody -- --sort=functional
//!   cargo run -p music-comp-mt --example harmonize_melody -- --export-midi output.mid
//!   cargo run -p music-comp-mt --example harmonize_melody -- --sort=functional --export-midi output.mid

use std::{env, path::PathBuf};

use midly::num::{u15, u4};
use midly::{
    Format, Header, MetaMessage, MidiMessage, Smf, Timing, Track, TrackEvent, TrackEventKind,
};
use music_comp_mt::harmonize::{
    classify_trajectory, harmonize_melody, match_functional_pathways, DualityScope, Harmonization,
    HarmonizeOptions, MelodyInput,
};
use music_comp_mt::quartal::{quartal_inversion_cycle, quartal_root};
use music_comp_mt::quintal::FunctionalRegion;
use music_comp_mt::quintal::{
    classify_orbit, inversion_cycle, pc_to_note_name, quintal_root, VoicedChord,
};

pub mod support;
use support::{encode_smf, invalid_value, midi_key, note_duration, ArgumentError, ExampleError};

const MELODY: [u8; 7] = [60, 62, 64, 62, 67, 69, 72];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    Movement,
    Functional,
}

#[derive(Debug)]
struct Args {
    sort: SortMode,
    export_midi: Option<PathBuf>,
}

/// Parse the example's optional output sort and MIDI destination arguments.
///
/// # Errors
///
/// Returns `MissingValue` for a bare `--sort`, `--sort=`, or a missing export
/// path; `DuplicateFlag` for repeated logical options; `UnknownFlag` for other
/// flags; and `InvalidValue` for a nonempty unsupported sort value.
fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Args, support::ArgumentError> {
    let mut args = args.into_iter().peekable();
    let mut sort = None;
    let mut export_midi = None;
    while let Some(arg) = args.next() {
        if let Some(value) = arg.strip_prefix("--sort=") {
            if sort.is_some() {
                return Err(support::ArgumentError::DuplicateFlag {
                    flag: "--sort".to_owned(),
                });
            }
            sort = Some(match value {
                "" => {
                    return Err(ArgumentError::MissingValue {
                        flag: "--sort".to_owned(),
                    });
                }
                "movement" => SortMode::Movement,
                "functional" => SortMode::Functional,
                other => {
                    return Err(invalid_value(
                        "--sort",
                        other,
                        "expected movement or functional",
                    ))
                }
            });
        } else if arg == "--sort" {
            return Err(support::ArgumentError::MissingValue {
                flag: "--sort".to_owned(),
            });
        } else if arg == "--export-midi" {
            if export_midi.is_some() {
                return Err(support::ArgumentError::DuplicateFlag { flag: arg });
            }
            export_midi = Some(PathBuf::from(support::take_value(
                &mut args,
                "--export-midi",
            )?));
        } else {
            return Err(support::ArgumentError::UnknownFlag { flag: arg });
        }
    }
    Ok(Args {
        sort: sort.unwrap_or(SortMode::Movement),
        export_midi,
    })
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

/// Describe a physical OTH chord's orbit and matching inversion cycle.
///
/// # Errors
///
/// Returns original projection, root, or cycle errors rather than panicking.
fn orbit_and_inversion(chord: &VoicedChord) -> Result<(String, String), ExampleError> {
    let pc_chord = chord
        .to_pc_chord()
        .map_err(|source| domain_error("project harmonized chord", source))?;
    let orbit = classify_orbit(&pc_chord).ok_or_else(|| {
        ExampleError::Arguments(invalid_value(
            "harmonization result",
            &format!("{:?}", pc_chord.pcs()),
            "not classified in the OTH space",
        ))
    })?;
    let chord_pcs = chord.pitches().map(|pitch| pitch % 12);
    let q_root = quintal_root(&pc_chord, 3)
        .map_err(|source| domain_error("display quintal root", source))?;
    let q_cycle =
        inversion_cycle(&q_root).map_err(|source| domain_error("display quintal cycle", source))?;
    if let Some(index) = q_cycle
        .iter()
        .position(|value| value.pitches().map(|pitch| pitch % 12) == chord_pcs)
    {
        return Ok((format!("{}", orbit), format!("quintal inv {index}")));
    }
    let quartal_root = quartal_root(&pc_chord, 3)
        .map_err(|source| domain_error("display quartal root", source))?;
    let quartal_cycle = quartal_inversion_cycle(&quartal_root)
        .map_err(|source| domain_error("display quartal cycle", source))?;
    if let Some(index) = quartal_cycle
        .iter()
        .position(|value| value.as_voiced().pitches().map(|pitch| pitch % 12) == chord_pcs)
    {
        return Ok((format!("{}", orbit), format!("quartal inv {index}")));
    }
    Ok((format!("{}", orbit), "unknown inv".to_owned()))
}

/// Classify the chord's projected pitch-class set into a functional region.
///
/// # Errors
///
/// Returns `ExampleError::Domain` with the original projection error if the
/// physical voicing cannot form a pitch-class set. `Ok(None)` is a valid
/// projection whose set is outside the OTH orbit classification.
fn chord_region(chord: &VoicedChord) -> Result<Option<FunctionalRegion>, ExampleError> {
    let pc = chord
        .to_pc_chord()
        .map_err(|source| domain_error("classify harmonized chord", source))?;
    Ok(classify_orbit(&pc).map(|orbit| orbit.functional_region()))
}

/// Render movement-ranked progressions and their physical voice positions.
///
/// # Errors
///
/// Returns the original typed projection, root, or inversion-cycle failure
/// encountered while describing a chord.
fn print_harmonization(results: &[Harmonization], label: &str) -> Result<String, ExampleError> {
    let mut text = format!("=== {} ===\n\n", label);
    for (index, harmonization) in results.iter().enumerate() {
        text.push_str(&format!(
            "Progression {} (total movement: {} semitones)\n",
            index + 1,
            harmonization.total_movement()
        ));
        for (position, chord) in harmonization.chords().iter().enumerate() {
            let names: Vec<String> = chord
                .pitches()
                .iter()
                .map(|&pitch| midi_to_name(pitch))
                .collect();
            let (orbit, inversion) = orbit_and_inversion(chord)?;
            text.push_str(&format!(
                "  Position {}: {} (Orbit: {}, {})\n",
                position + 1,
                names.join("\u{2013}"),
                orbit,
                inversion
            ));
        }
        if !harmonization.per_step_movements().is_empty() {
            text.push_str(&format!(
                "  Step costs: {:?}\n",
                harmonization.per_step_movements()
            ));
        }
        text.push('\n');
    }
    Ok(text)
}

/// Render progression pathways, trajectories, and per-chord functional labels.
///
/// # Errors
///
/// Returns the original typed projection, root, or inversion-cycle failure
/// encountered while describing a chord or functional region.
fn print_harmonization_functional(
    results: &[Harmonization],
    label: &str,
) -> Result<String, ExampleError> {
    let mut text = format!("=== {} ===\n\n", label);
    for (index, harmonization) in results.iter().enumerate() {
        let matches = match_functional_pathways(harmonization);
        let trajectory = classify_trajectory(harmonization);
        let pathway_summary = if matches.is_empty() {
            "no pathways".to_owned()
        } else {
            matches
                .iter()
                .map(|matched| {
                    format!(
                        "{}@{}\u{2013}{}",
                        matched.pathway,
                        matched.start_position + 1,
                        matched.end_position + 1
                    )
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        text.push_str(&format!(
            "Progression {} (total movement: {} semitones | {}, {})\n",
            index + 1,
            harmonization.total_movement(),
            pathway_summary,
            trajectory
        ));
        for (position, chord) in harmonization.chords().iter().enumerate() {
            let names: Vec<String> = chord
                .pitches()
                .iter()
                .map(|&pitch| midi_to_name(pitch))
                .collect();
            let (orbit, inversion) = orbit_and_inversion(chord)?;
            let region = chord_region(chord)?
                .map(|value| format!("{value}"))
                .unwrap_or_else(|| "?".to_owned());
            text.push_str(&format!(
                "  Position {}: {} [{}] (Orbit: {}, {})\n",
                position + 1,
                names.join("\u{2013}"),
                region,
                orbit,
                inversion
            ));
        }
        if !harmonization.per_step_movements().is_empty() {
            text.push_str(&format!(
                "  Step costs: {:?}\n",
                harmonization.per_step_movements()
            ));
        }
        text.push('\n');
    }
    Ok(text)
}

/// Build and encode the complete fixed-melody MIDI export before opening a path.
///
/// # Errors
///
/// Returns raw-key, numerator, tick-duration, or midly encoding failures.
fn encode_midi(melody: &[u8], results: &[&Harmonization]) -> Result<Vec<u8>, ExampleError> {
    for &pitch in melody {
        midi_key(u16::from(pitch))?;
    }
    let numerator = support::time_signature_numerator(melody.len())?;
    let eighth_note = note_duration(240)?;
    let conductor = vec![
        TrackEvent {
            delta: midly::num::u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::TimeSignature(numerator, 3, 24, 8)),
        },
        TrackEvent {
            delta: midly::num::u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::Tempo(support::midi_tempo(500_000)?)),
        },
        TrackEvent {
            delta: midly::num::u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        },
    ];
    let mut treble: Track = vec![TrackEvent {
        delta: midly::num::u28::new(0),
        kind: TrackEventKind::Midi {
            channel: u4::new(0),
            message: MidiMessage::ProgramChange {
                program: midi_key(0)?,
            },
        },
    }];
    for _ in results {
        for &pitch in melody {
            treble.push(TrackEvent {
                delta: midly::num::u28::new(0),
                kind: TrackEventKind::Midi {
                    channel: u4::new(0),
                    message: MidiMessage::NoteOn {
                        key: midi_key(u16::from(pitch))?,
                        vel: midi_key(80)?,
                    },
                },
            });
            treble.push(TrackEvent {
                delta: eighth_note,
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
    treble.push(TrackEvent {
        delta: midly::num::u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    let mut bass: Track = vec![TrackEvent {
        delta: midly::num::u28::new(0),
        kind: TrackEventKind::Midi {
            channel: u4::new(1),
            message: MidiMessage::ProgramChange {
                program: midi_key(0)?,
            },
        },
    }];
    for result in results {
        for chord in result.chords() {
            for &pitch in chord.pitches().iter() {
                bass.push(TrackEvent {
                    delta: midly::num::u28::new(0),
                    kind: TrackEventKind::Midi {
                        channel: u4::new(1),
                        message: MidiMessage::NoteOn {
                            key: midi_key(u16::from(pitch))?,
                            vel: midi_key(70)?,
                        },
                    },
                });
            }
            for (voice, &pitch) in chord.pitches().iter().enumerate() {
                bass.push(TrackEvent {
                    delta: if voice == 0 {
                        eighth_note
                    } else {
                        midly::num::u28::new(0)
                    },
                    kind: TrackEventKind::Midi {
                        channel: u4::new(1),
                        message: MidiMessage::NoteOff {
                            key: midi_key(u16::from(pitch))?,
                            vel: midi_key(0)?,
                        },
                    },
                });
            }
        }
    }
    bass.push(TrackEvent {
        delta: midly::num::u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    let smf = Smf {
        header: Header {
            format: Format::Parallel,
            timing: Timing::Metrical(u15::new(480)),
        },
        tracks: vec![conductor, treble, bass],
    };
    encode_smf(&smf)
}

/// Run all three fixed teaching scopes, prepare text, and only then write optional MIDI.
///
/// # Errors
///
/// Returns the original typed harmonization/presentation/MIDI/file errors before stdout.
fn run(args: Args) -> Result<String, ExampleError> {
    for &pitch in &MELODY {
        midi_key(u16::from(pitch))?;
    }
    let melody = MELODY.to_vec();
    let mut results = harmonize_melody(
        MelodyInput::Pitches(melody.clone()),
        HarmonizeOptions {
            k: 5,
            ..Default::default()
        },
    )
    .map_err(|source| domain_error("harmonize both dualities", source))?;
    let mut quintal_results = harmonize_melody(
        MelodyInput::Pitches(melody.clone()),
        HarmonizeOptions {
            k: 3,
            duality: DualityScope::QuintalOnly,
            ..Default::default()
        },
    )
    .map_err(|source| domain_error("harmonize quintal scope", source))?;
    let mut quartal_results = harmonize_melody(
        MelodyInput::Pitches(melody.clone()),
        HarmonizeOptions {
            k: 3,
            duality: DualityScope::QuartalOnly,
            ..Default::default()
        },
    )
    .map_err(|source| domain_error("harmonize quartal scope", source))?;
    if args.sort == SortMode::Functional {
        results.sort_by(|a, b| {
            match_functional_pathways(b)
                .len()
                .cmp(&match_functional_pathways(a).len())
                .then(a.total_movement().cmp(&b.total_movement()))
        });
        quintal_results.sort_by(|a, b| {
            match_functional_pathways(b)
                .len()
                .cmp(&match_functional_pathways(a).len())
                .then(a.total_movement().cmp(&b.total_movement()))
        });
        quartal_results.sort_by(|a, b| {
            match_functional_pathways(b)
                .len()
                .cmp(&match_functional_pathways(a).len())
                .then(a.total_movement().cmp(&b.total_movement()))
        });
    }
    let mut text = "Melody: C4\u{2013}D4\u{2013}E4\u{2013}D4\u{2013}G4\u{2013}A4\u{2013}C5 (MIDI 60, 62, 64, 62, 67, 69, 72)\n\n".to_owned();
    let present = if args.sort == SortMode::Movement {
        print_harmonization
    } else {
        print_harmonization_functional
    };
    text.push_str(&present(
        &results,
        "Both dualities (quintal + quartal), K=5",
    )?);
    text.push_str(&present(&quintal_results, "Quintal only, K=3")?);
    text.push_str(&present(&quartal_results, "Quartal only, K=3")?);
    if let Some(path) = &args.export_midi {
        let mut all_results: Vec<&Harmonization> = Vec::new();
        all_results.extend(results.iter());
        all_results.extend(quintal_results.iter());
        all_results.extend(quartal_results.iter());
        let bytes = encode_midi(&melody, &all_results)?;
        support::write_midi(path, &bytes)?;
        text.push_str(&format!(
            "Exported {} progressions ({} measures of {}/8) to {:?}\n",
            all_results.len(),
            all_results.len(),
            melody.len(),
            path
        ));
    }
    Ok(text)
}

fn main() -> std::process::ExitCode {
    let args = match parse_args(env::args().skip(1)) {
        Ok(args) => args,
        Err(error) => return support::finish(Err(ExampleError::Arguments(error))),
    };
    support::finish(run(args))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sort_mode_preserves_equals_grammar_and_recovers_errors() {
        assert_eq!(
            parse_args(Vec::<String>::new()).unwrap().sort,
            SortMode::Movement
        );
        assert_eq!(
            parse_args(["--sort=functional"].map(str::to_owned))
                .unwrap()
                .sort,
            SortMode::Functional
        );
        for args in [
            vec!["--sort"],
            vec!["--sort movement"],
            vec!["--sort=movement", "--sort=functional"],
            vec!["--bad"],
        ] {
            assert!(parse_args(args.into_iter().map(str::to_owned)).is_err());
        }
        assert!(matches!(
            parse_args(["--sort="].map(str::to_owned)),
            Err(ArgumentError::MissingValue { flag }) if flag == "--sort"
        ));
        assert!(parse_args(["--export-midi"].map(str::to_owned)).is_err());
        assert!(
            parse_args(["--export-midi", "a", "--export-midi", "b"].map(str::to_owned)).is_err()
        );
    }

    #[test]
    fn scientific_octave_contract_keeps_both_stack_labels_on_midi_seed() {
        let quintal = VoicedChord::new([60, 67, 74, 81]).unwrap();
        assert_eq!(
            orbit_and_inversion(&quintal).unwrap(),
            ("Q(7,7,7) [major]".into(), "quintal inv 0".into())
        );
        let quartal = VoicedChord::new([69, 74, 79, 84]).unwrap();
        assert_eq!(
            orbit_and_inversion(&quartal).unwrap(),
            ("Q(7,7,7) [major]".into(), "quartal inv 0".into())
        );
    }

    #[test]
    fn fixed_harmonization_has_both_dualities_and_expected_scopes() {
        let text = run(Args {
            sort: SortMode::Movement,
            export_midi: None,
        })
        .unwrap();
        assert!(text.contains("Both dualities (quintal + quartal), K=5"));
        assert!(text.contains("Quintal only, K=3"));
        assert!(text.contains("Quartal only, K=3"));
        assert_eq!(text.matches("Progression ").count(), 11);
    }

    #[test]
    fn decoded_harmonize_smf_retains_seven_note_melody_tracks_and_timing() {
        let both = harmonize_melody(
            MelodyInput::Pitches(MELODY.to_vec()),
            HarmonizeOptions {
                k: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let refs: Vec<_> = both.iter().collect();
        let bytes = encode_midi(&MELODY, &refs).unwrap();
        let smf = Smf::parse(&bytes).unwrap();
        assert_eq!(smf.header.format, Format::Parallel);
        assert_eq!(smf.header.timing, Timing::Metrical(u15::new(480)));
        assert_eq!(smf.tracks.len(), 3);
        assert!(matches!(
            smf.tracks[0][0].kind,
            TrackEventKind::Meta(MetaMessage::TimeSignature(7, 3, 24, 8))
        ));
        assert!(
            matches!(smf.tracks[0][1].kind, TrackEventKind::Meta(MetaMessage::Tempo(value)) if value.as_int() == 500_000)
        );
        let melody_notes: Vec<_> = smf.tracks[1]
            .iter()
            .filter_map(|event| match event.kind {
                TrackEventKind::Midi {
                    channel,
                    message: MidiMessage::NoteOn { key, vel },
                } if channel.as_int() == 0 && vel.as_int() == 80 => Some(key.as_int()),
                _ => None,
            })
            .collect();
        assert_eq!(melody_notes, MELODY);
        assert_eq!(
            smf.tracks[1]
                .iter()
                .filter(|event| matches!(
                    event.kind,
                    TrackEventKind::Midi {
                        message: MidiMessage::NoteOff { .. },
                        ..
                    }
                ))
                .count(),
            7
        );
        assert!(matches!(
            smf.tracks[0].last().unwrap().kind,
            TrackEventKind::Meta(MetaMessage::EndOfTrack)
        ));
    }

    #[test]
    fn numerator_conversion_checks_before_narrowing() {
        assert_eq!(support::time_signature_numerator(7).unwrap(), 7);
        assert_eq!(support::time_signature_numerator(255).unwrap(), 255);
        assert!(support::time_signature_numerator(256).is_err());
    }
}
