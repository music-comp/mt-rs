use super::CliError;
use music_comp_mt::note::{parse_midi_pitch, Pitch};
use music_comp_mt::oth::{OthSymbol, SymbolError};
use music_comp_mt::quintal::{classify_orbit, parent_scales, ParentScale, StackKind, VoicedChord};
use music_comp_mt::scale::ScaleType;

fn oth_error(e: impl std::fmt::Display) -> CliError {
    CliError::Oth(e.to_string())
}

fn pretty(p: Pitch) -> String {
    p.to_string().replace('b', "♭").replace('#', "♯")
}

fn named_notes(notes: [&str; 4]) -> Result<(OthSymbol, bool), CliError> {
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
    let symbol = OthSymbol::from_pitch_order(pitches).map_err(|e| match e {
        SymbolError::OutsideCycle => oth_error("not a formal OTH ordering of these four pitches"),
        _ => oth_error(e),
    })?;
    if let Some(v) = physical {
        symbol.check_spacing(v).map_err(oth_error)?;
    }
    Ok((symbol, physical.is_some()))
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

pub(super) fn run(input: &[String], midi: bool) -> Result<String, CliError> {
    let notes: [&str; 4] = match input {
        [a, b, c, d] => [a.trim(), b.trim(), c.trim(), d.trim()],
        _ => {
            return Err(oth_error(
                "expected exactly four notes in low-to-high voice order",
            ))
        }
    };
    let (symbol, verified, label) = if midi {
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
            OthSymbol::try_from(v).map_err(oth_error)?,
            true,
            names.join(" "),
        )
    } else {
        let (symbol, verified) = named_notes(notes)?;
        (symbol, verified, notes.join(" "))
    };
    let stack = symbol.stack();
    let set = stack.to_pc_chord();
    let orbit = classify_orbit(&set).ok_or_else(|| oth_error("no OTH orbit for this chord"))?;
    let family = match stack.kind() {
        StackKind::Quintal => "Quintal",
        StackKind::Quartal => "Quartal",
    };
    let spacing = if verified {
        "verified"
    } else {
        "unverified (octaves omitted)"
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
