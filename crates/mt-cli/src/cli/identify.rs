use super::CliError;
use music_comp_mt::note::{parse_midi_pitch, Pitch};
use music_comp_mt::oth::{DyadPair, OthReading, OthSymbol};
use music_comp_mt::quintal::{classify_orbit, parent_scales, ParentScale, StackKind, VoicedChord};
use music_comp_mt::scale::ScaleType;

fn oth_error(e: impl std::fmt::Display) -> CliError {
    CliError::Oth(e.to_string())
}

fn pretty(p: Pitch) -> String {
    p.to_string().replace('b', "♭").replace('#', "♯")
}

fn named_notes(notes: [&str; 4]) -> Result<([Pitch; 4], Option<VoicedChord>), CliError> {
    let mut pitches = [Pitch::from_u8(0); 4];
    let mut midi = [0; 4];
    let mut octaves = 0;
    for (i, note) in notes.into_iter().enumerate() {
        let (pitch, token) = Pitch::from_regex(note)
            .map_err(|e| oth_error(format!("invalid note {note:?}: {e}")))?;
        pitches[i] = pitch;
        if token.end() != note.len() {
            midi[i] = parse_midi_pitch(note)
                .map_err(|e| oth_error(format!("invalid note {note:?}: {e}")))?;
            octaves += 1;
        }
    }
    let physical = match octaves {
        0 => None,
        4 => Some(VoicedChord::new(midi).map_err(oth_error)?),
        _ => return Err(oth_error("supply octaves for all four notes or none")),
    };
    Ok((pitches, physical))
}

fn dyad_report(pair: DyadPair, label: &str, spacing: &str) -> String {
    let mut pcs = pair.pitches().map(|p| p.as_u8());
    pcs.sort_unstable();
    let mut out = format!(
        "Notes:              {label}
Pitch classes:      {pcs:?}
Spacing:            {spacing}

Dyads
  Symbol:           {pair}
  Jazz:             {}

Possible parents by dyad (pure stacks and their duals)
",
        pair.jazz()
    );
    for dyad in pair.dyads() {
        let parents = dyad.parents();
        let pure: Vec<_> = parents
            .iter()
            .take_while(|s| s.stack().intervals_upward_mod12() == [7; 3])
            .map(|s| format!("{s} ↔ {}", OthSymbol::from(s.stack().dual())))
            .collect();
        let names = if pure.is_empty() {
            "none pure".to_owned()
        } else {
            pure.join(", ")
        };
        out.push_str(&format!(
            "  {dyad} ({count} sets): {names}\n",
            count = parents.len()
        ));
    }
    out.push_str("\nPossible lineage (shared dyad → lower and upper parents)\n");
    for path in pair.lineages() {
        let [a, b] = path.shared.map(|pc| pretty(Pitch::from_u8(pc)));
        let [low, high] = path.parents;
        let tag = match path.pure_count() {
            2 => " (both pure)",
            1 => " (one pure)",
            _ => "",
        };
        out.push_str(&format!("  {a}–{b} → {low} and {high}{tag}\n"));
    }
    out
}

fn parent_label(scale: &ParentScale) -> String {
    let root = scale.root();
    let tonic = match root {
        1 => "D♭".into(),
        3 => "E♭".into(),
        8 => "A♭".into(),
        10 => "B♭".into(),
        _ => pretty(Pitch::from_u8(root)),
    };
    let family = match scale.scale_type() {
        ScaleType::Diatonic => "major",
        ScaleType::MelodicMinor => "melodic minor",
        ScaleType::HarmonicMinor => "harmonic minor",
        ScaleType::PentatonicMajor => "major pentatonic",
        ScaleType::PentatonicMinor => "minor pentatonic",
        ScaleType::Blues => "blues",
        ScaleType::WholeTone => "whole tone",
        ScaleType::Octatonic if scale.pcs().contains(&((root + 1) % 12)) => {
            "octatonic (half–whole)"
        }
        ScaleType::Octatonic => "octatonic (whole–half)",
        ScaleType::Chromatic => "chromatic",
    };
    format!("{tonic} {family}")
}

pub(super) fn run(input: &[String], midi: bool, dyads: bool) -> Result<String, CliError> {
    let notes: [&str; 4] = match input {
        [a, b, c, d] => [a.trim(), b.trim(), c.trim(), d.trim()],
        _ => {
            return Err(oth_error(
                "expected exactly four notes in low-to-high voice order",
            ))
        }
    };
    let (pitches, physical, label) = if midi {
        let mut pitches = [0; 4];
        for (i, token) in notes.into_iter().enumerate() {
            pitches[i] = token
                .parse()
                .map_err(|_| oth_error(format!("invalid MIDI pitch {token:?}")))?;
        }
        let v = VoicedChord::new(pitches).map_err(oth_error)?;
        let names = pitches.map(|p| {
            format!(
                "{}{}",
                pretty(Pitch::from_u8(p % 12)),
                i16::from(p / 12) - 1
            )
        });
        (
            v.pitch_classes_in_voice_order().map(Pitch::from_u8),
            Some(v),
            names.join(" "),
        )
    } else {
        let (pitches, physical) = named_notes(notes)?;
        (pitches, physical, notes.join(" "))
    };
    let reading = match (dyads, midi, physical) {
        (false, true, Some(v)) => OthReading::try_from(v).map_err(oth_error)?,
        _ => {
            let reading = if dyads {
                OthReading::Dyads(DyadPair::from_pitch_order(pitches).map_err(oth_error)?)
            } else {
                OthReading::from_pitch_order(pitches).map_err(oth_error)?
            };
            if let Some(v) = physical {
                reading.check_spacing(v).map_err(oth_error)?;
            }
            reading
        }
    };
    let spacing = if physical.is_some() {
        "verified"
    } else {
        "unverified (octaves omitted)"
    };
    let symbol = match reading {
        OthReading::Dyads(pair) => return Ok(dyad_report(pair, &label, spacing)),
        OthReading::Stack(symbol) => symbol,
    };
    let stack = symbol.stack();
    let set = stack.to_pc_chord();
    let orbit = classify_orbit(&set).ok_or_else(|| oth_error("no OTH orbit for this chord"))?;
    let family = match stack.kind() {
        StackKind::Quintal => "Quintal",
        StackKind::Quartal => "Quartal",
    };
    let [a, b, c] = orbit.representative().intervals();
    let mut out = format!(
        "Notes:              {label}
Pitch classes:      {:?}
Spacing:            {spacing}

OTH
  Symbol:           {symbol}
  Generating root:  {}
  Perspective:      {family}
  Inversion:        {}
  Intervals:        {}
  Open position:    {}
  Dual:             {}
  Orbit:            Q{a}{b}{c}

",
        set.pcs(),
        pretty(symbol.root()),
        symbol.inversion(),
        symbol.interval_name(),
        symbol.open_pitches().map(pretty).join(" "),
        symbol.open_dual(),
    );
    if let Some(scale) = symbol.natural_scale() {
        out.push_str(&format!(
            "Natural scale
  Parent key:       {} major
  Mode:             {} {}
  Notes:            {}
",
            pretty(scale.parent),
            pretty(symbol.root()),
            scale.mode,
            scale.pitches.map(pretty).join(" "),
        ));
    } else {
        let parents = parent_scales(&set.pcs()).map_err(oth_error)?;
        out.push_str("Compatible parent scales\n");
        if parents.is_empty() {
            out.push_str("  None in the OTH scale library\n");
        }
        for scale in &parents {
            out.push_str(&format!("  {}\n", parent_label(scale)));
        }
    }
    out.push_str(&format!("\nJazz\n  Symbol:           {}\n", symbol.jazz()));
    Ok(out)
}
