//! Harmonic comparison command and renderers.

use clap::{Args, ValueEnum};
use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions};

use super::CliError;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Format {
    Table,
    Md,
    Json,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Temperament {
    #[value(name = "12-edo")]
    TwelveEdo,
}

#[derive(Debug, Args)]
pub struct HarmonicsArgs {
    /// Registered note, such as A2 or B♭3
    #[arg(required_unless_present = "frequency", conflicts_with = "frequency")]
    note: Option<String>,
    /// Physical fundamental in Hz
    #[arg(long, value_name = "HZ")]
    frequency: Option<f64>,
    /// Inclusive partial count, including the fundamental (1–65536)
    #[arg(long, default_value_t = 16)]
    max_partial: u32,
    /// Frequency of A4 in Hz
    #[arg(long, default_value_t = 440.0, value_name = "HZ")]
    reference_pitch: f64,
    /// Comparison temperament
    #[arg(long, value_enum, default_value = "12-edo")]
    temperament: Temperament,
    /// Include conventional A4=440 MIDI projections at alternate references
    #[arg(long)]
    with_midi: bool,
    /// Output format
    #[arg(long, value_enum, default_value = "table")]
    format: Format,
}

fn cents(value: f64) -> String {
    let displayed = format!("{value:+.2}");
    if displayed == "+0.00" || displayed == "-0.00" {
        "0.00".into()
    } else {
        displayed
    }
}

pub(super) fn run(args: HarmonicsArgs) -> Result<String, CliError> {
    let options = HarmonicOptions {
        max_partial: args.max_partial,
        reference_pitch: args.reference_pitch,
        with_midi: args.with_midi,
    };
    let Temperament::TwelveEdo = args.temperament;
    let result = match (args.note, args.frequency) {
        (Some(note), None) => HarmonicAnalysis::from_note(&note, options),
        (None, Some(hz)) => HarmonicAnalysis::from_frequency(hz, options),
        _ => return Err(CliError::Harmonics("supply one note or --frequency".into())),
    }
    .map_err(|error| CliError::Harmonics(error.to_string()))?;
    if matches!(args.format, Format::Json) {
        return serde_json::to_string_pretty(&result)
            .map(|mut json| {
                json.push('\n');
                json
            })
            .map_err(|error| CliError::Harmonics(error.to_string()));
    }
    let mut output = String::new();
    let midi = result.metadata.midi_included;
    match (args.format, midi) {
        (Format::Md, true) => output.push_str("| Partial | Frequency (Hz) | Note | MIDI | Cents |\n| ---: | ---: | :--- | :--- | ---: |\n"),
        (Format::Md, false) => output.push_str("| Partial | Frequency (Hz) | Note | Cents |\n| ---: | ---: | :--- | ---: |\n"),
        (_, true) => output.push_str(&format!("{:>7}  {:>14}  {:<4}  {:<4} {:>6}\n", "Partial", "Frequency (Hz)", "Note", "MIDI", "Cents")),
        (_, false) => output.push_str(&format!("{:>7}  {:>14}  {:<4} {:>6}\n", "Partial", "Frequency (Hz)", "Note", "Cents")),
    }
    for row in &result.series {
        let projection = row
            .midi
            .as_ref()
            .and_then(Option::as_ref)
            .map_or("—", |m| m.name.as_str());
        let cents = cents(row.deviation_cents);
        match (args.format, midi) {
            (Format::Md, true) => output.push_str(&format!(
                "| {} | {:.3} | {} | {} | {} |\n",
                row.partial, row.frequency_hz, row.note.name, projection, cents
            )),
            (Format::Md, false) => output.push_str(&format!(
                "| {} | {:.3} | {} | {} |\n",
                row.partial, row.frequency_hz, row.note.name, cents
            )),
            (_, true) => output.push_str(&format!(
                "{:>7}  {:>14.3}  {:<4}  {:<4} {:>6}\n",
                row.partial, row.frequency_hz, row.note.name, projection, cents
            )),
            (_, false) => output.push_str(&format!(
                "{:>7}  {:>14.3}  {:<4} {:>6}\n",
                row.partial, row.frequency_hz, row.note.name, cents
            )),
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::cents;

    #[test]
    fn rounded_zero_has_no_sign() {
        assert_eq!(cents(-0.001), "0.00");
        assert_eq!(cents(0.001), "0.00");
        assert_eq!(cents(-0.006), "-0.01");
        assert_eq!(cents(0.006), "+0.01");
    }
}
