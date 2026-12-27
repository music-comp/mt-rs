use music_comp_mt::acoustics::{AcousticsError, HarmonicSeries, DEFAULT_PARTIALS, MAX_PARTIALS};

#[test]
fn default_and_explicit_series_retain_register() {
    let series = HarmonicSeries::with_default(110.0).unwrap();
    assert_eq!(DEFAULT_PARTIALS, 16);
    assert_eq!(series, HarmonicSeries::new(110.0, 16).unwrap());
    assert_eq!(series.fundamental_hz(), 110.0);
    assert_eq!(series.partials().len(), 16);
    for (index, hz, ratio) in [
        (1, 110.0, (1, 1)),
        (3, 330.0, (3, 2)),
        (7, 770.0, (7, 4)),
        (16, 1760.0, (1, 1)),
    ] {
        let row = series.partials()[index as usize - 1];
        assert_eq!(
            (row.number(), row.frequency_hz(), row.reduced_ratio()),
            (index, hz, ratio)
        );
    }
    let three = HarmonicSeries::new(110.0, 3).unwrap();
    assert_eq!(three.partials().len(), 3);
    assert_eq!(three.partials()[2].number(), 3);
    assert_eq!(HarmonicSeries::new(110.0, 1).unwrap().partials().len(), 1);
    let twelve = HarmonicSeries::new(110.0, 12).unwrap();
    for n in [3, 6, 12] {
        let row = twelve.partials()[n - 1];
        assert_eq!(row.number() as usize, n);
        assert_eq!(row.reduced_ratio(), (3, 2));
    }
}

#[test]
fn every_row_has_an_independent_integer_witness() {
    let hz = 256.25;
    let series = HarmonicSeries::new(hz, 4096).unwrap();
    assert_eq!(series.partials().len(), 4096);
    for (i, row) in series.partials().iter().enumerate() {
        let n = i as u64 + 1;
        assert_eq!(u64::from(row.number()), n);
        assert_eq!(row.frequency_hz(), hz * n as f64);
        let (a, b) = row.reduced_ratio();
        let mut octave = 1_u64;
        while octave * 2 <= n {
            octave *= 2;
        }
        assert_eq!(a * octave, n * b);
        assert!(a >= b && a < 2 * b);
        let (mut x, mut y) = (a, b);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        assert_eq!(x, 1);
    }
}

#[test]
fn off_grid_products_and_error_messages_are_useful() {
    let hz = 0.1;
    let series = HarmonicSeries::new(hz, 100).unwrap();
    for row in series.partials() {
        assert_eq!(row.frequency_hz(), hz * f64::from(row.number()));
    }
    let error = HarmonicSeries::new(hz, MAX_PARTIALS + 1).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "requested {} partials, maximum is {MAX_PARTIALS}",
            MAX_PARTIALS + 1
        )
    );
    assert!(AcousticsError::InvalidFundamental
        .to_string()
        .contains("Hz"));
}

#[test]
fn invalid_inputs_and_limits_are_reported_before_allocation() {
    for hz in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            HarmonicSeries::new(hz, 0),
            Err(AcousticsError::InvalidFundamental)
        );
    }
    assert_eq!(
        HarmonicSeries::new(1.0, 0),
        Err(AcousticsError::ZeroPartials)
    );
    assert_eq!(
        HarmonicSeries::new(1.0, MAX_PARTIALS + 1),
        Err(AcousticsError::TooManyPartials {
            requested: MAX_PARTIALS + 1
        })
    );
    assert_eq!(
        HarmonicSeries::new(1.0, u32::MAX),
        Err(AcousticsError::TooManyPartials {
            requested: u32::MAX
        })
    );
    for n in [MAX_PARTIALS - 1, MAX_PARTIALS] {
        let series = HarmonicSeries::new(1.0, n).unwrap();
        assert_eq!(series.partials().len(), n as usize);
        assert_eq!(series.partials().last().unwrap().number(), n);
    }
    assert_eq!(
        HarmonicSeries::new(f64::MAX, 2),
        Err(AcousticsError::FrequencyOverflow)
    );
    assert_eq!(
        HarmonicSeries::new(f64::MAX, 1).unwrap().partials()[0].frequency_hz(),
        f64::MAX
    );
    let tiny = f64::from_bits(1);
    let series = HarmonicSeries::new(tiny, 2).unwrap();
    assert_eq!(series.partials()[0].frequency_hz(), tiny);
    assert_eq!(series.partials()[1].frequency_hz(), f64::from_bits(2));
}
