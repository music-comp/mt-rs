//! Compare a stack of pure fifths with 12-EDO.
//! Partial numbers 1, 3, 9 and 27 are lowered independently by 0, 1, 2 and
//! 3 octaves. Their ratios to C3 retain the rising stack at A4, while
//! the octave-reduced 27/16 lies at A3.
use std::fmt::Write;

use music_comp_discrete_maths::ratio::PositiveRatio;
use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions, HarmonicSeries};

fn render() -> Result<String, Box<dyn std::error::Error>> {
    let options = HarmonicOptions {
        max_partial: 1,
        ..HarmonicOptions::default()
    };
    let c3 = HarmonicAnalysis::from_note("C3", options)?
        .metadata
        .fundamental
        .frequency_hz;
    let physical = HarmonicSeries::new(c3, 27)?;
    let fifth = PositiveRatio::new(3, 2)?;
    let mut rising = PositiveRatio::new(1, 1)?;
    let mut output = String::new();
    for (step, number) in [1, 3, 9, 27].into_iter().enumerate() {
        let shift = step as i32;
        let partial = physical.partials()[number - 1];
        let shifted = partial.frequency_hz() / 2.0_f64.powi(shift);
        let comparison = HarmonicAnalysis::from_frequency(shifted, options)?;
        let row = &comparison.series[0];
        writeln!(
            output,
            "partial {:>2}, octave shift {:+}, {}/{}, {}{}, {:.6} Hz, {:+.6} cents",
            number,
            -shift,
            rising.numerator(),
            rising.denominator(),
            row.note.name,
            row.note.octave,
            shifted,
            row.deviation_cents
        )?;
        if step < 3 {
            rising = rising.checked_mul(fifth)?;
        }
    }
    let folded = rising.reduce(PositiveRatio::new(2, 1)?)?.ratio();
    writeln!(
        output,
        "{}/{} is the octave-reduced A3; {}/{} retains the rising stack at A4.",
        folded.numerator(),
        folded.denominator(),
        rising.numerator(),
        rising.denominator()
    )?;
    Ok(output)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("{}", render()?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendered_legacy_output() {
        let expected = concat!(
            "partial  1, octave shift +0, 1/1, C3, 130.812783 Hz, +0.000000 cents\n",
            "partial  3, octave shift -1, 3/2, G3, 196.219174 Hz, +1.955001 cents\n",
            "partial  9, octave shift -2, 9/4, D4, 294.328761 Hz, +3.910002 cents\n",
            "partial 27, octave shift -3, 27/8, A4, 441.493141 Hz, +5.865003 cents\n",
            "27/16 is the octave-reduced A3; 27/8 retains the rising stack at A4.\n",
        );
        assert_eq!(render().unwrap(), expected);
    }
}
