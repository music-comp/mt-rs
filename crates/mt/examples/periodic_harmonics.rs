//! Compare physical partials with a caller-labelled two-degree periodic grid.
use music_comp_mt::acoustics::{HarmonicSeries, PeriodicTuning};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tuning = PeriodicTuning::new(100.0, 2.0, &[1.0, 1.5], &["root", "fifth"])?;
    for fundamental in [76.0, 180.0] {
        let series = HarmonicSeries::new(fundamental, 1)?;
        for row in tuning.compare(&series)? {
            println!(
                "{:.3} Hz -> {:.3} Hz, {} period {} ({:+.6} cents)",
                row.partial.frequency_hz(),
                row.frequency_hz,
                row.label,
                row.period_index,
                row.deviation_cents
            );
        }
    }
    Ok(())
}
