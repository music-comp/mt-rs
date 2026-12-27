//! An external composer using only the public, untempered API.
use music_comp_mt::acoustics::HarmonicSeries;

fn main() {
    let mut cases = 0;
    for hz in [110., 123.456789, 415., f64::from_bits(1), f64::MIN_POSITIVE] {
        let full = HarmonicSeries::new(hz, 65536).unwrap();
        assert_eq!(full.partials().len(), 65536);
        assert_eq!(full.fundamental_hz().to_bits(), hz.to_bits());
        let mut power = 1u64;
        for (i, row) in full.partials().iter().enumerate() {
            let n = i as u64 + 1;
            if n == 2 * power {
                power *= 2;
            }
            let (a, b) = row.reduced_ratio();
            assert_eq!(a * power, n * b);
            assert!(b > 0 && b <= a && a < 2 * b && b.is_power_of_two());
            assert!(b == 1 || a % 2 == 1);
            assert_eq!(u64::from(row.number()), n);
            assert_eq!(row.frequency_hz().to_bits(), (hz * n as f64).to_bits());
            cases += 1;
        }
    }
    let raw = HarmonicSeries::with_default(110.).unwrap();
    assert_eq!(raw.partials().len(), 16);
    for p in raw.partials() {
        let (a, b) = p.reduced_ratio();
        println!("{:2}  {:7.2} Hz  {}/{}", p.number(), p.frequency_hz(), a, b);
    }
    for n in [3, 6, 12] {
        let p = &raw.partials()[n - 1];
        assert_eq!(p.reduced_ratio(), (3, 2));
        assert_eq!(p.frequency_hz(), 110. * n as f64);
    }
    assert_eq!(raw.partials()[6].reduced_ratio(), (7, 4));
    for max in [0u32, 65537, u32::MAX] {
        assert!(HarmonicSeries::new(110., max).is_err());
    }
    for bad in [0., -0., -1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(HarmonicSeries::with_default(bad).is_err());
    }
    assert!(HarmonicSeries::new(f64::MAX, 1).is_ok());
    assert!(HarmonicSeries::new(f64::MAX, 2).is_err());
    println!(
        "{cases} exact index, ratio and product comparisons, plus defaults, octave partners and boundaries."
    );
}
