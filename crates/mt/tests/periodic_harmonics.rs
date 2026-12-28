use music_comp_discrete_maths::logarithmic::LogarithmicError;
use music_comp_mt::acoustics::{
    HarmonicAnalysis, HarmonicOptions, HarmonicSeries, PeriodicError, PeriodicTuning,
};

fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} != {b}");
}

#[test]
fn validation_and_seams() {
    assert!(matches!(
        PeriodicTuning::new(100.0, 2.0, &[1.0, 1.5], &["x"]),
        Err(PeriodicError::LabelCount {
            degrees: 2,
            labels: 1
        })
    ));
    assert!(matches!(
        PeriodicTuning::new(100.0, 2.0, &[1.0, 1.0], &["x", "y"]),
        Err(PeriodicError::Grid(LogarithmicError::InvalidRatios))
    ));
    assert!(matches!(
        PeriodicTuning::new(0.0, 2.0, &[1.0], &["x"]),
        Err(PeriodicError::Grid(LogarithmicError::InvalidQuantity))
    ));
    let grid = PeriodicTuning::new(100.0, 2.0, &[1.0, 1.5], &["root", "fifth"]).unwrap();
    for (target, index, degree, period, hz, label) in [
        (76.0, -1, 1, -1, 75.0, "fifth"),
        (180.0, 2, 0, 1, 200.0, "root"),
    ] {
        let series = HarmonicSeries::new(target, 1).unwrap();
        let row = &grid.compare(&series).unwrap()[0];
        assert_eq!(
            (
                row.index,
                row.degree,
                row.period_index,
                row.frequency_hz,
                row.label.as_str()
            ),
            (index, degree, period, hz, label)
        );
        assert_eq!(row.partial, series.partials()[0]);
        close(row.deviation_cents, 1200.0 * (target / hz).log2(), 1e-8);
    }
    let ties = PeriodicTuning::new(1.0, 16.0, &[1.0, 4.0], &["a", "b"]).unwrap();
    for (target, index) in [(2.0, 0), (8.0, 1), (0.5, -1), (0.125, -2)] {
        let rows = ties
            .compare(&HarmonicSeries::new(target, 1).unwrap())
            .unwrap();
        assert_eq!(rows[0].index, index);
    }
    let singleton = PeriodicTuning::new(100.0, 3.0, &[1.0], &["one"]).unwrap();
    assert_eq!(
        singleton
            .compare(&HarmonicSeries::new(34.0, 1).unwrap())
            .unwrap()[0]
            .period_index,
        -1
    );
}

#[test]
fn equal_spacing_agrees_with_standard_comparison() {
    let ratios: Vec<_> = (0..12).map(|n| 2.0_f64.powf(f64::from(n) / 12.0)).collect();
    let labels: Vec<_> = (0..12).map(|n| format!("degree {n}")).collect();
    let labels: Vec<_> = labels.iter().map(String::as_str).collect();
    let tuning = PeriodicTuning::new(440.0, 2.0, &ratios, &labels).unwrap();
    let series = HarmonicSeries::new(110.0, 64).unwrap();
    let rows = tuning.compare(&series).unwrap();
    let edo = HarmonicAnalysis::from_frequency(
        110.0,
        HarmonicOptions {
            max_partial: 64,
            ..HarmonicOptions::default()
        },
    )
    .unwrap();
    for ((row, physical), reference) in rows.iter().zip(series.partials()).zip(edo.series) {
        assert_eq!(&row.partial, physical);
        assert_eq!(row.partial.number(), reference.partial);
        assert_eq!(
            row.partial.reduced_ratio(),
            (
                reference.reduced_ratio.numerator,
                reference.reduced_ratio.denominator
            )
        );
        close(row.frequency_hz / reference.note.frequency_hz, 1.0, 1e-12);
        close(row.deviation_cents, reference.deviation_cents, 1e-8);
        assert_eq!(row.label, labels[row.degree]);
    }
}

#[test]
fn pure_fifths_are_independently_registered() {
    let options = HarmonicOptions {
        max_partial: 1,
        ..HarmonicOptions::default()
    };
    let c3 = HarmonicAnalysis::from_note("C3", options)
        .unwrap()
        .metadata
        .fundamental
        .frequency_hz;
    close(c3 / (440.0 * 2.0_f64.powf(-21.0 / 12.0)), 1.0, 1e-12);
    let series = HarmonicSeries::new(c3, 27).unwrap();
    assert_eq!(series.partials()[26].reduced_ratio(), (27, 16));
    for (steps, number, shift, name, octave) in [
        (0, 1, 0, "C", 3),
        (1, 3, 1, "G", 3),
        (2, 9, 2, "D", 4),
        (3, 27, 3, "A", 4),
    ] {
        let shifted = series.partials()[number - 1].frequency_hz() / 2.0_f64.powi(shift);
        close(shifted / (c3 * 1.5_f64.powi(steps)), 1.0, 1e-12);
        let result = HarmonicAnalysis::from_frequency(shifted, options).unwrap();
        let row = &result.series[0];
        assert_eq!((row.note.name.as_str(), row.note.octave), (name, octave));
        let expected = 1200.0 * f64::from(steps) * (1.5_f64.log2() - 7.0 / 12.0);
        close(row.deviation_cents, expected, 1e-8);
        if steps == 3 {
            close(shifted, 441.493141, 1e-6);
        }
    }
}
