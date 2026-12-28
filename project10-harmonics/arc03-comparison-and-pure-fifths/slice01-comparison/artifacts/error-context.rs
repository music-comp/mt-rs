//! Exercise the public error context and nested cause on the staged library.
use music_comp_mt::acoustics::{HarmonicSeries, PeriodicError, PeriodicTuning};
use std::error::Error;

fn main() {
    let count = PeriodicTuning::new(100., 2., &[1., 1.5], &["root"]).unwrap_err();
    assert_eq!(count.to_string(), "2 degrees require 2 labels, got 1");
    assert!(count.source().is_none());

    let invalid = PeriodicTuning::new(100., 2., &[1., 1.], &["x", "y"]).unwrap_err();
    let grid = PeriodicTuning::new(1., 1. + 1e-9, &[1.], &["x"]).unwrap();
    let series = HarmonicSeries::new(1., 16).unwrap();
    let outside = grid.compare(&series).unwrap_err();
    for err in [invalid, outside] {
        assert!(matches!(err, PeriodicError::Grid(_)));
        let cause = err.source().unwrap();
        assert_eq!(err.to_string(), format!("periodic grid: {cause}"));
        println!("{err}");
    }
    assert_eq!(series.partials().len(), 16);
    println!("Both error variants, both sources and a comparison failure passed.");
}
