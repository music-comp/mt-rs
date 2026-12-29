//! Compare a quintal stack and its quartal dual in one harmonic series.
//! Run with `cargo run --locked -p music-comp-mt --example two_routes_to_e`.
//! Partial 16 is C3 at A4 = 440 Hz. The two stacks meet at partial 54.
//! Continue the fifth to 81 and compare it with the fifth harmonic of C3,
//! partial 80. Both project to E5, with different signed deviations.
use std::fmt::Write;

use music_comp_discrete_maths::{logarithmic::log2_ratio, ratio::PositiveRatio};
use music_comp_mt::{
    acoustics::{HarmonicAnalysis, HarmonicOptions},
    note::Pitch,
    oth::OthSymbol,
};

struct Study {
    fifths: [u64; 4],
    fourths: [u64; 4],
    fifth: PositiveRatio,
    fourth: PositiveRatio,
    p80: PositiveRatio,
    p81: PositiveRatio,
    e80: PositiveRatio,
    e81: PositiveRatio,
    comma: PositiveRatio,
    reverse: PositiveRatio,
    analysis: HarmonicAnalysis,
}

fn stack(start: u64, step: PositiveRatio) -> Result<[u64; 4], Box<dyn std::error::Error>> {
    let mut partials = [start; 4];
    for i in 1..4 {
        let next = PositiveRatio::new(partials[i - 1], 1)?.checked_mul(step)?;
        assert_eq!(next.denominator(), 1);
        partials[i] = next.numerator();
    }
    Ok(partials)
}

fn study() -> Result<Study, Box<dyn std::error::Error>> {
    let fifth = PositiveRatio::new(3, 2)?;
    let octave = PositiveRatio::new(2, 1)?;
    let fourth = octave.checked_div(fifth)?;
    let fifths = stack(16, fifth)?;
    let fourths = stack(fifths[3], fourth)?;
    let p81 = PositiveRatio::new(fifths[3], 1)?.checked_mul(fifth)?;
    let p80 = PositiveRatio::new(fifths[0], 1)?.checked_mul(PositiveRatio::new(5, 1)?)?;
    assert_eq!((p80.denominator(), p81.denominator()), (1, 1));
    let comma = p81.checked_div(p80)?;
    let reverse = p80.checked_div(p81)?;
    let base = PositiveRatio::new(fifths[0], 1)?;
    let e80 = p80.checked_div(base)?.reduce(octave)?.ratio();
    let e81 = p81.checked_div(base)?.reduce(octave)?.ratio();
    let options = HarmonicOptions {
        max_partial: 128,
        ..HarmonicOptions::default()
    };
    let c3 = HarmonicAnalysis::from_note("C3", options)?
        .metadata
        .fundamental
        .frequency_hz;
    let analysis = HarmonicAnalysis::from_frequency(c3 / 16.0, options)?;
    Ok(Study {
        fifths,
        fourths,
        fifth,
        fourth,
        p80,
        p81,
        e80,
        e81,
        comma,
        reverse,
        analysis,
    })
}

impl Study {
    fn midi(&self, partial: u64) -> u8 {
        self.analysis.series[partial as usize - 1]
            .midi
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .number
    }

    fn symbol(&self, partials: [u64; 4]) -> Result<OthSymbol, Box<dyn std::error::Error>> {
        let pitches = partials.map(|n| Pitch::from_u8(self.midi(n) % 12));
        OthSymbol::from_pitch_order(pitches).map_err(|e| format!("{e:?}").into())
    }

    fn render(&self) -> Result<String, Box<dyn std::error::Error>> {
        let mut out = String::new();
        let product = self.fifth.checked_mul(self.fourth)?;
        writeln!(
            out,
            "Fifth × fourth = {}/{}",
            product.numerator(),
            product.denominator()
        )?;
        for partials in [self.fifths, self.fourths] {
            let midi = partials.map(|n| self.midi(n));
            writeln!(
                out,
                "{}  partials {partials:?}  nearest MIDI {midi:?}",
                self.symbol(partials)?
            )?;
        }
        writeln!(out, "E5 ratios: octave-reduced relative to C")?;
        for (partial, ratio) in [(self.p80, self.e80), (self.p81, self.e81)] {
            let n = partial.numerator() as usize;
            let row = &self.analysis.series[n - 1];
            writeln!(
                out,
                "{n}  {}{}  {}/{}  {:.6} Hz  {:+.6} cents",
                row.note.name,
                row.note.octave,
                ratio.numerator(),
                ratio.denominator(),
                row.frequency_hz,
                row.deviation_cents
            )?;
        }
        let cents = 1200.0
            * log2_ratio(
                self.comma.numerator() as f64,
                self.comma.denominator() as f64,
            )?;
        writeln!(
            out,
            "Comma {}/{} ({cents:.6} cents); reverse {}/{}",
            self.comma.numerator(),
            self.comma.denominator(),
            self.reverse.numerator(),
            self.reverse.denominator()
        )?;
        Ok(out)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("{}", study()?.render()?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratio(n: u64, d: u64) -> PositiveRatio {
        PositiveRatio::new(n, d).unwrap()
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn registered_stacks_and_exact_comma() {
        let s = study().unwrap();
        assert_eq!(s.fifths, [16, 24, 36, 54]);
        assert_eq!(s.fourths, [54, 72, 96, 128]);
        assert_eq!(s.fifth, ratio(3, 2));
        assert_eq!(s.fourth, ratio(4, 3));
        assert_eq!(s.fifth.checked_mul(s.fourth), Ok(ratio(2, 1)));
        for (stack, step, keys, symbol) in [
            (s.fifths, ratio(3, 2), [48, 55, 62, 69], "C⟨5⟩"),
            (s.fourths, ratio(4, 3), [69, 74, 79, 84], "A⟨4⟩"),
        ] {
            assert_eq!(stack.map(|n| s.midi(n)), keys);
            assert_eq!(s.symbol(stack).unwrap().to_string(), symbol);
            for pair in stack.windows(2) {
                assert_eq!(ratio(pair[1], pair[0]), step);
            }
        }
        assert_eq!(ratio(128, 16), ratio(8, 1));
        assert_eq!(s.e80, ratio(5, 4));
        assert_eq!(s.e81, ratio(81, 64));
        let e81 = ratio(81, 16).reduce(ratio(2, 1)).unwrap();
        let e80 = ratio(80, 16).reduce(ratio(2, 1)).unwrap();
        assert_eq!((e81.ratio(), e81.periods()), (ratio(81, 64), 2));
        assert_eq!((e80.ratio(), e80.periods()), (ratio(5, 4), 2));
        assert_eq!(e81.ratio().checked_div(e80.ratio()), Ok(ratio(81, 80)));
        assert_eq!(e80.ratio().checked_div(e81.ratio()), Ok(ratio(80, 81)));
        assert_eq!((s.comma, s.reverse), (ratio(81, 80), ratio(80, 81)));
        close(1200.0 * (81.0_f64 / 80.0).log2(), 21.50628959671478);
        let c3 = 440.0 * 2.0_f64.powf(-21.0 / 12.0);
        for n in [80, 81] {
            let row = &s.analysis.series[n - 1];
            assert_eq!(
                (row.note.name.as_str(), row.note.octave, s.midi(n as u64)),
                ("E", 5, 76)
            );
            let hz = c3 * n as f64 / 16.0;
            close(row.frequency_hz, hz);
            close(
                row.deviation_cents,
                1200.0 * (hz / (440.0 * 2.0_f64.powf(7.0 / 12.0))).log2(),
            );
        }
        let rendered = s.render().unwrap();
        assert!(rendered.contains("C⟨5⟩  partials [16, 24, 36, 54]  nearest MIDI [48, 55, 62, 69]"));
        assert!(
            rendered.contains("A⟨4⟩  partials [54, 72, 96, 128]  nearest MIDI [69, 74, 79, 84]")
        );
        assert!(rendered.contains("80  E5  5/4  654.063913 Hz  -13.686286 cents"));
        assert!(rendered.contains("81  E5  81/64  662.239712 Hz  +7.820003 cents"));
        assert!(rendered.contains("Comma 81/80 (21.506290 cents); reverse 80/81"));
    }
}
