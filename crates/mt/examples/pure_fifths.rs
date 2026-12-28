//! Compare a stack of pure fifths with 12-EDO.
//! Partial numbers 1, 3, 9 and 27 are lowered independently by 0, 1, 2 and
//! 3 octaves. Their ratios to C3 become 1, 3/2, 9/4 and 27/8, each a pure
//! fifth above the previous level. The octave-reduced 27/16 lies at A3,
//! while 27/8 retains the rising stack at A4. MIDI rounding would hide
//! the accumulated frequency and cents differences from 12-EDO.
use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions, HarmonicSeries};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = HarmonicOptions {
        max_partial: 1,
        ..HarmonicOptions::default()
    };
    let c3 = HarmonicAnalysis::from_note("C3", options)?
        .metadata
        .fundamental
        .frequency_hz;
    let physical = HarmonicSeries::new(c3, 27)?;
    for (number, shift, numerator, denominator) in
        [(1, 0, 1, 1), (3, 1, 3, 2), (9, 2, 9, 4), (27, 3, 27, 8)]
    {
        let partial = physical.partials()[number - 1];
        let shifted = partial.frequency_hz() / 2.0_f64.powi(shift);
        let comparison = HarmonicAnalysis::from_frequency(shifted, options)?;
        let row = &comparison.series[0];
        println!(
            "partial {:>2}, octave shift {:+}, {}/{}, {}{}, {:.6} Hz, {:+.6} cents",
            number,
            -shift,
            numerator,
            denominator,
            row.note.name,
            row.note.octave,
            shifted,
            row.deviation_cents
        );
    }
    println!("27/16 is the octave-reduced A3; 27/8 retains the rising stack at A4.");
    Ok(())
}
