//! Sol's independent M1 oracle against the staged public library package.
//! Expected Hz and fractions come from the definition, not provider helpers.
use music_comp_mt::acoustics::{AcousticsError, DEFAULT_PARTIALS, HarmonicSeries, MAX_PARTIALS};

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn verify_series(base: f64, count: u32) -> usize {
    let series = HarmonicSeries::new(base, count).unwrap();
    assert_eq!(series.fundamental_hz().to_bits(), base.to_bits());
    let rows = series.partials();
    assert_eq!(rows.len(), count as usize);
    for (offset, row) in rows.iter().enumerate() {
        let n = (offset + 1) as u32;
        assert_eq!(row.number(), n);
        assert_eq!(
            row.frequency_hz().to_bits(),
            (base * f64::from(n)).to_bits()
        );
        let mut divisor = 1_u64;
        while divisor * 2 <= u64::from(n) {
            divisor *= 2;
        }
        let g = gcd(u64::from(n), divisor);
        let want = (u64::from(n) / g, divisor / g);
        assert_eq!(row.reduced_ratio(), want, "partial {n}");
        let (a, b) = row.reduced_ratio();
        assert_eq!(gcd(a, b), 1);
        assert!(a >= b && u128::from(a) < 2 * u128::from(b));
        assert_eq!(
            u128::from(a) * u128::from(divisor),
            u128::from(n) * u128::from(b)
        );
    }
    rows.len()
}

fn main() {
    fn public_error<E: std::error::Error>() {}
    public_error::<AcousticsError>();
    assert_eq!(DEFAULT_PARTIALS, 16);
    assert_eq!(MAX_PARTIALS, 65_536);
    let default = HarmonicSeries::with_default(110.0).unwrap();
    let explicit = HarmonicSeries::new(110.0, 16).unwrap();
    assert_eq!(default.partials().len(), 16);
    for (a, b) in default.partials().iter().zip(explicit.partials()) {
        assert_eq!(a.number(), b.number());
        assert_eq!(a.frequency_hz().to_bits(), b.frequency_hz().to_bits());
        assert_eq!(a.reduced_ratio(), b.reduced_ratio());
    }
    for (index, hz, ratio) in [
        (1, 110.0, (1, 1)),
        (3, 330.0, (3, 2)),
        (7, 770.0, (7, 4)),
        (16, 1760.0, (1, 1)),
    ] {
        let row = &default.partials()[index - 1];
        assert_eq!(row.number(), index as u32);
        assert_eq!(row.frequency_hz(), hz);
        assert_eq!(row.reduced_ratio(), ratio);
    }
    for n in [3, 6, 12] {
        let row = &default.partials()[n - 1];
        assert_eq!(row.number(), n as u32);
        assert_eq!(row.reduced_ratio(), (3, 2));
        assert_eq!(row.frequency_hz(), 110.0 * n as f64);
    }

    let mut rows = 0;
    for (base, count) in [
        (110.0, 1),
        (110.0, 3),
        (110.0, 16),
        (256.0, 16),
        (256.1, 4096),
        (415.013, 257),
        (110.0, 65535),
        (110.0, 65536),
        (f64::from_bits(1), 4096),
        (f64::MIN_POSITIVE, 4096),
        (f64::MAX, 1),
    ] {
        rows += verify_series(base, count);
    }
    let upper = f64::MAX / 65536.0;
    assert!((upper * 65536.0).is_finite());
    rows += verify_series(upper, 65536);
    for base in [
        0.0,
        -0.0,
        -1.0,
        f64::MIN,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(HarmonicSeries::new(base, 16).is_err());
        assert!(HarmonicSeries::with_default(base).is_err());
    }
    for count in [0, 65537, u32::MAX] {
        assert!(HarmonicSeries::new(110.0, count).is_err());
    }
    assert!(HarmonicSeries::new(f64::MAX, 2).is_err());
    assert!(HarmonicSeries::with_default(f64::MAX).is_err());
    assert!(matches!(
        HarmonicSeries::new(0.0, 0),
        Err(AcousticsError::InvalidFundamental)
    ));
    assert!(matches!(
        HarmonicSeries::new(f64::NAN, u32::MAX),
        Err(AcousticsError::InvalidFundamental)
    ));
    assert!(matches!(
        HarmonicSeries::new(110.0, 0),
        Err(AcousticsError::ZeroPartials)
    ));
    assert!(matches!(
        HarmonicSeries::new(110.0, 65537),
        Err(AcousticsError::TooManyPartials { requested: 65537 })
    ));
    assert!(matches!(
        HarmonicSeries::new(f64::MAX, 2),
        Err(AcousticsError::FrequencyOverflow)
    ));
    let invalid = HarmonicSeries::new(0.0, 16).err().unwrap();
    let zero = HarmonicSeries::new(110.0, 0).err().unwrap();
    let excessive = HarmonicSeries::new(110.0, 65537).err().unwrap();
    let overflow = HarmonicSeries::new(f64::MAX, 2).err().unwrap();
    let errors = [invalid, zero, excessive, overflow];
    for (i, error) in errors.iter().enumerate() {
        assert!(!error.to_string().is_empty());
        for other in &errors[..i] {
            assert_ne!(std::mem::discriminant(error), std::mem::discriminant(other));
        }
    }
    println!(
        "Sol M1 independent public-client oracle: {rows} ordered rows with direct-bit frequencies and exact integer ratio witnesses; defaults, distinct registers, count boundaries, subnormals, extremes and four distinct error categories passed."
    );
}
