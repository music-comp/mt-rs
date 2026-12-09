//! Geodesic progression example: shortest chord-graph path between two endpoints.
//!
//! Given two endpoint chords (orbit + pitch), finds the shortest chord-graph
//! geodesic and renders it as a voice-led progression with optional MIDI export.
//!
//! Run with:
//!   cargo run -p music-comp-mt --example geodesic -- \
//!       --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3
//!   cargo run -p music-comp-mt --example geodesic -- \
//!       --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3 \
//!       --allow-inversions --export-midi out.mid
//!   cargo run -p music-comp-mt --example geodesic -- \
//!       --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3 --list-all

use std::env;
use std::fs;
use std::path::PathBuf;

use midly::num::{u15, u24, u28, u4, u7};
use midly::{
    Format, Header, MetaMessage, MidiMessage, Smf, Timing, Track, TrackEvent, TrackEventKind,
};

use music_comp_mt::note::parse_midi_pitch;
use music_comp_mt::quintal::{
    classify_orbit, distance, geodesics, inversion_cycle, pc_to_note_name, quintal_root, BaseSpace,
    Orbit, PcChord, VoicedChord,
};
use music_comp_mt::voice_leading::min_voiced_chord_l1;

fn midi_to_name(midi: u8) -> String {
    let pc = midi % 12;
    let octave = (midi / 12) as i8 - 1;
    format!("{}{}", pc_to_note_name(pc), octave)
}

fn translate_bottom(chord: &VoicedChord, target: u8) -> Option<VoicedChord> {
    let pitches = chord.pitches();
    let delta = i16::from(target) - i16::from(pitches[0]);
    let wide = pitches.map(|pitch| i16::from(pitch) + delta);
    if wide.iter().any(|pitch| !(0..=127).contains(pitch)) {
        return None;
    }
    let narrowed = wide
        .map(|pitch| u8::try_from(pitch).ok())
        .into_iter()
        .collect::<Option<Vec<_>>>()?;
    VoicedChord::new(narrowed.try_into().ok()?).ok()
}

fn chords_in_orbit(orbit: Orbit, space: &BaseSpace) -> Vec<PcChord> {
    space
        .chords()
        .iter()
        .filter(|pc| classify_orbit(pc) == Some(orbit))
        .copied()
        .collect()
}

fn resolve_endpoint(
    orbit: Orbit,
    pitch: u8,
    allow_inversions: bool,
    space: &BaseSpace,
) -> Result<(PcChord, VoicedChord), String> {
    let target_pc = pitch % 12;
    let orbit_chords = chords_in_orbit(orbit, space);

    if allow_inversions {
        // Any inversion can match — find a PcChord containing target_pc
        let mut has_matching_pc = false;
        let mut has_matching_inversion = false;
        for pc_chord in &orbit_chords {
            if !pc_chord.pcs().contains(&target_pc) {
                continue;
            }
            has_matching_pc = true;
            let root = quintal_root(pc_chord, 3).map_err(|e| e.to_string())?;
            let cycle = inversion_cycle(&root).map_err(|e| e.to_string())?;
            for inv in cycle {
                if inv.pitches()[0] % 12 == target_pc {
                    has_matching_inversion = true;
                    if let Some(shifted) = translate_bottom(&inv, pitch) {
                        return Ok((*pc_chord, shifted));
                    }
                }
            }
        }
        let valid_pcs: std::collections::BTreeSet<u8> = orbit_chords
            .iter()
            .flat_map(|pc| pc.pcs().into_iter())
            .collect();
        let names: Vec<&str> = valid_pcs.iter().map(|&pc| pc_to_note_name(pc)).collect();
        if has_matching_pc && has_matching_inversion {
            return Err(format!(
                "orbit {:?} has matching inversion bottom PC {}, but pitch {} is outside MIDI range",
                orbit,
                pc_to_note_name(target_pc),
                pitch
            ));
        }
        if has_matching_pc {
            return Err(format!(
                "orbit {:?} contains PC {}, but no permitted inversion has it as bottom voice",
                orbit,
                pc_to_note_name(target_pc)
            ));
        }
        Err(format!(
            "orbit {:?} has no chord with bottom-voice {} (with inversions); valid PCs: {}",
            orbit,
            pc_to_note_name(target_pc),
            names.join(", ")
        ))
    } else {
        // Root position only; search at scientific octave 3 / MIDI 48 and
        // translate exactly to the requested absolute MIDI pitch.
        let mut has_matching_root = false;
        for pc_chord in &orbit_chords {
            let root = quintal_root(pc_chord, 3).map_err(|e| e.to_string())?;
            if root.pitches()[0] % 12 == target_pc {
                has_matching_root = true;
                if let Some(shifted) = translate_bottom(&root, pitch) {
                    return Ok((*pc_chord, shifted));
                }
            }
        }
        if has_matching_root {
            return Err(format!(
                "orbit {:?} has a root-position match for {}, but pitch {} makes every matching voicing unplayable",
                orbit,
                pc_to_note_name(target_pc),
                pitch
            ));
        }
        // Error with valid root-position bottom PCs
        let valid_pcs: std::collections::BTreeSet<u8> = orbit_chords
            .iter()
            .filter_map(|pc| {
                let root = quintal_root(pc, 3).ok()?;
                Some(root.pitches()[0] % 12)
            })
            .collect();
        let names: Vec<&str> = valid_pcs.iter().map(|&pc| pc_to_note_name(pc)).collect();
        Err(format!(
            "orbit {:?} in root position has no chord with bottom-voice {}; valid bottom PCs: {}",
            orbit,
            pc_to_note_name(target_pc),
            names.join(", ")
        ))
    }
}

fn render_geodesic(
    path: &[PcChord],
    start_vc: &VoicedChord,
    end_vc: &VoicedChord,
    allow_inversions: bool,
) -> Result<(Vec<VoicedChord>, u32), String> {
    if path.len() <= 1 {
        return Ok((vec![*start_vc], 0));
    }
    if path.len() == 2 {
        let cost = min_voiced_chord_l1(start_vc, end_vc);
        return Ok((vec![*start_vc, *end_vc], cost));
    }

    let mut voicings: Vec<VoicedChord> = Vec::with_capacity(path.len());
    voicings.push(*start_vc);

    // Render intermediate positions (1..len-1)
    let last_idx = path.len() - 1;
    for pc_chord in &path[1..last_idx] {
        let prev = voicings.last().unwrap();
        let low_octave = (i16::from(prev.pitches()[0]) / 12 - 2).max(-1);
        let high_octave = i16::from(prev.pitches()[3]) / 12;

        let mut best: Option<(u32, VoicedChord)> = None;

        for base_octave in low_octave..=high_octave {
            let root = match quintal_root(pc_chord, 3) {
                Ok(r) => r,
                Err(_) => continue,
            };

            let candidates: Vec<VoicedChord> = if allow_inversions {
                match inversion_cycle(&root) {
                    Ok(cycle) => cycle.to_vec(),
                    Err(_) => continue,
                }
            } else {
                vec![root]
            };

            let shift = 12i16 * (base_octave - 3);
            for candidate in candidates.into_iter().filter_map(|candidate| {
                let wide = candidate.pitches().map(|pitch| i16::from(pitch) + shift);
                if wide.iter().any(|pitch| !(0..=127).contains(pitch)) {
                    return None;
                }
                VoicedChord::new(wide.map(|pitch| pitch as u8)).ok()
            }) {
                let cost = min_voiced_chord_l1(prev, &candidate);
                let dominated = match &best {
                    Some((best_cost, best_vc)) => {
                        cost < *best_cost
                            || (cost == *best_cost && candidate.pitches()[0] < best_vc.pitches()[0])
                    }
                    None => true,
                };
                if dominated {
                    best = Some((cost, candidate));
                }
            }
        }

        let Some((_, selected)) = best else {
            return Err(format!(
                "no playable voicing for intermediate chord {:?}",
                pc_chord.pcs()
            ));
        };
        voicings.push(selected);
    }

    // Final position: use the resolved end voicing
    voicings.push(*end_vc);

    // Compute total L1
    let total: u32 = voicings
        .windows(2)
        .map(|w| min_voiced_chord_l1(&w[0], &w[1]))
        .sum();

    Ok((voicings, total))
}

fn print_geodesic(voicings: &[VoicedChord], _total_cost: u32, label: &str) {
    println!("{}", label);
    for (i, chord) in voicings.iter().enumerate() {
        let names: Vec<String> = chord.pitches().iter().map(|&p| midi_to_name(p)).collect();
        let pc_chord = chord.to_pc_chord().expect("valid chord");
        let orbit = classify_orbit(&pc_chord)
            .map(|o| format!("{}", o))
            .unwrap_or_else(|| "?".to_string());
        let region = classify_orbit(&pc_chord)
            .map(|o| format!("{}", o.functional_region()))
            .unwrap_or_else(|| "?".to_string());
        let step_cost = if i > 0 {
            let c = min_voiced_chord_l1(&voicings[i - 1], chord);
            format!("  (L1: {})", c)
        } else {
            String::new()
        };
        println!(
            "  Position {}: {} ({}, {}){}",
            i + 1,
            names.join("\u{2013}"),
            orbit,
            region,
            step_cost
        );
    }
    println!();
}

fn export_midi(
    path: &PathBuf,
    chords: &[VoicedChord],
    bpm: u32,
    duration_beats: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let ticks_per_quarter: u16 = 480;
    let note_duration = ticks_per_quarter as u32 * duration_beats;

    let mut conductor: Track = Vec::new();
    conductor.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::TimeSignature(4, 2, 24, 8)),
    });
    let microseconds_per_beat = 60_000_000 / bpm;
    conductor.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(microseconds_per_beat))),
    });
    conductor.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });

    let mut track: Track = Vec::new();
    track.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Midi {
            channel: u4::new(0),
            message: MidiMessage::ProgramChange {
                program: u7::new(0),
            },
        },
    });

    for chord in chords {
        for &pitch in chord.pitches().iter() {
            track.push(TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Midi {
                    channel: u4::new(0),
                    message: MidiMessage::NoteOn {
                        key: u7::new(pitch),
                        vel: u7::new(80),
                    },
                },
            });
        }
        for (i, &pitch) in chord.pitches().iter().enumerate() {
            let delta = if i == 0 { note_duration } else { 0 };
            track.push(TrackEvent {
                delta: u28::new(delta),
                kind: TrackEventKind::Midi {
                    channel: u4::new(0),
                    message: MidiMessage::NoteOff {
                        key: u7::new(pitch),
                        vel: u7::new(0),
                    },
                },
            });
        }
    }

    track.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });

    let smf = Smf {
        header: Header {
            format: Format::Parallel,
            timing: Timing::Metrical(u15::new(ticks_per_quarter)),
        },
        tracks: vec![conductor, track],
    };

    let mut buf = Vec::new();
    smf.write(&mut buf)?;
    fs::write(path, &buf)?;
    println!("Exported {} chords to {:?}", chords.len(), path);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let get_flag = |name: &str| -> Option<&str> {
        args.iter()
            .position(|a| a == name)
            .map(|i| args[i + 1].as_str())
    };

    let start_orbit_str = get_flag("--start-orbit").ok_or("--start-orbit is required")?;
    let start_pitch_str = get_flag("--start-pitch").ok_or("--start-pitch is required")?;
    let end_orbit_str = get_flag("--end-orbit").ok_or("--end-orbit is required")?;
    let end_pitch_str = get_flag("--end-pitch").ok_or("--end-pitch is required")?;

    let allow_inversions = args.iter().any(|a| a == "--allow-inversions");
    let list_all = args.iter().any(|a| a == "--list-all");

    let midi_path = get_flag("--export-midi").map(PathBuf::from);

    let duration_str = get_flag("--duration").unwrap_or("whole");
    let bpm: u32 = get_flag("--bpm")
        .map(|s| s.parse().expect("--bpm must be an integer"))
        .unwrap_or(120);

    let duration_beats: u32 = match duration_str {
        "whole" => 4,
        "half" => 2,
        "quarter" => 1,
        other => {
            eprintln!(
                "unknown --duration: {:?} (expected: whole, half, quarter)",
                other
            );
            std::process::exit(1);
        }
    };

    let start_orbit: Orbit = start_orbit_str
        .parse()
        .map_err(|e| format!("invalid --start-orbit: {}", e))?;
    let end_orbit: Orbit = end_orbit_str
        .parse()
        .map_err(|e| format!("invalid --end-orbit: {}", e))?;
    let start_pitch = parse_midi_pitch(start_pitch_str)
        .map_err(|_| format!("invalid --start-pitch: {:?}", start_pitch_str))?;
    let end_pitch = parse_midi_pitch(end_pitch_str)
        .map_err(|_| format!("invalid --end-pitch: {:?}", end_pitch_str))?;

    let space = BaseSpace::new();

    // Resolve endpoints
    let (start_pc, start_vc) =
        resolve_endpoint(start_orbit, start_pitch, allow_inversions, &space)?;
    let (end_pc, end_vc) = resolve_endpoint(end_orbit, end_pitch, allow_inversions, &space)?;

    // Find geodesics
    let dist = distance(&space, &start_pc, &end_pc);
    let paths = geodesics(&space, &start_pc, &end_pc);

    let start_names: Vec<String> = start_vc
        .pitches()
        .iter()
        .map(|&p| midi_to_name(p))
        .collect();
    let end_names: Vec<String> = end_vc.pitches().iter().map(|&p| midi_to_name(p)).collect();

    println!(
        "Start: {} ({}, PCs {:?})",
        start_names.join("\u{2013}"),
        start_orbit,
        start_pc.pcs()
    );
    println!(
        "End:   {} ({}, PCs {:?})",
        end_names.join("\u{2013}"),
        end_orbit,
        end_pc.pcs()
    );
    println!(
        "Chord-graph distance: {} edge{}",
        dist.unwrap_or(0),
        if dist == Some(1) { "" } else { "s" }
    );
    println!("Geodesics found: {}\n", paths.len());

    if paths.is_empty() {
        println!("No geodesic found (chords may not be in the base space).");
        return Ok(());
    }

    // Render all geodesics
    let mut rendered: Vec<(Vec<VoicedChord>, u32)> = paths
        .iter()
        .map(|path| render_geodesic(path, &start_vc, &end_vc, allow_inversions))
        .collect::<Result<_, _>>()?;

    // Sort by total cost
    rendered.sort_by_key(|(_, cost)| *cost);

    if list_all {
        for (i, (voicings, total)) in rendered.iter().enumerate() {
            print_geodesic(
                voicings,
                *total,
                &format!(
                    "Geodesic {} (total voice movement: {} semitones):",
                    i + 1,
                    total
                ),
            );
        }
    } else {
        let (best_voicings, best_cost) = &rendered[0];
        print_geodesic(
            best_voicings,
            *best_cost,
            &format!(
                "Best geodesic (total voice movement: {} semitones):",
                best_cost
            ),
        );
    }

    // MIDI export (best geodesic only)
    if let Some(path) = midi_path {
        let (best_voicings, _) = &rendered[0];
        export_midi(&path, best_voicings, bpm, duration_beats)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientific_octave_contract_endpoint_uses_absolute_c3_and_lowest_c() {
        let space = BaseSpace::new();
        let (set, c3) = resolve_endpoint(Orbit::Q777, 48, false, &space).unwrap();
        assert_eq!(c3.pitches(), [48, 55, 62, 69]);
        assert_eq!(classify_orbit(&set), Some(Orbit::Q777));

        let (_, low_c) = resolve_endpoint(Orbit::Q777, 0, false, &space).unwrap();
        assert_eq!(low_c.pitches(), [0, 7, 14, 21]);

        for allow_inversions in [false, true] {
            let (c4_set, c4) = resolve_endpoint(Orbit::Q777, 60, allow_inversions, &space).unwrap();
            assert_eq!(c4.pitches()[0], 60);
            assert_eq!(c4.to_pc_chord().unwrap(), c4_set);
            assert_eq!(classify_orbit(&c4_set), Some(Orbit::Q777));
            if !allow_inversions {
                assert_eq!(c4.pitches(), [60, 67, 74, 81]);
            }

            let (low_set, low) =
                resolve_endpoint(Orbit::Q777, 0, allow_inversions, &space).unwrap();
            assert_eq!(low.pitches()[0], 0);
            assert_eq!(low.to_pc_chord().unwrap(), low_set);
            assert_eq!(classify_orbit(&low_set), Some(Orbit::Q777));

            assert!(resolve_endpoint(Orbit::Q777, 127, allow_inversions, &space).is_err());
        }
    }

    #[test]
    fn scientific_octave_contract_render_search_preserves_each_path_set() {
        let space = BaseSpace::new();
        let (start, start_vc) = resolve_endpoint(Orbit::Q777, 0, false, &space).unwrap();
        let (end, end_vc) = resolve_endpoint(Orbit::Q686, 0, false, &space).unwrap();
        let path = geodesics(&space, &start, &end).remove(0);
        let (voicings, _) = render_geodesic(&path, &start_vc, &end_vc, false).unwrap();
        assert_eq!(voicings.len(), path.len());
        for (voicing, expected_set) in voicings.iter().zip(path) {
            assert_eq!(voicing.to_pc_chord().unwrap(), expected_set);
        }

        let fixed_path = [
            PcChord::new([0, 2, 7, 9]).unwrap(),
            PcChord::new([0, 2, 6, 9]).unwrap(),
            PcChord::new([0, 2, 6, 8]).unwrap(),
        ];
        let fixed_start = VoicedChord::new([0, 7, 14, 21]).unwrap();
        let fixed_end = VoicedChord::new([0, 6, 14, 20]).unwrap();
        let (fixed_voicings, total_movement) =
            render_geodesic(&fixed_path, &fixed_start, &fixed_end, false).unwrap();
        assert_eq!(fixed_voicings.len(), 3);
        assert_eq!(
            fixed_voicings
                .iter()
                .map(VoicedChord::pitches)
                .collect::<Vec<_>>(),
            vec![[0, 7, 14, 21], [0, 6, 14, 21], [0, 6, 14, 20]]
        );
        assert_eq!(total_movement, 2);
    }
}
