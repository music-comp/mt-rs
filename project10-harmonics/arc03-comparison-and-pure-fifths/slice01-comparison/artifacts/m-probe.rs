mod m2 {
    // Independent oracle: bounded exhaustive search, not an index rounding formula.
    use std::cmp::Ordering;

    fn parts(x: f64) -> (u128, i32) {
        assert!(x.is_finite() && x > 0.0);
        let bits = x.to_bits();
        let raw = ((bits >> 52) & 0x7ff) as i32;
        let fraction = bits & ((1_u64 << 52) - 1);
        if raw == 0 {
            (fraction as u128, -1074)
        } else {
            (((1_u64 << 52) | fraction) as u128, raw - 1075)
        }
    }

    fn positive_product_cmp(a: f64, b: f64, c: f64, d: f64) -> Ordering {
        let (am, ae) = parts(a);
        let (bm, be) = parts(b);
        let (cm, ce) = parts(c);
        let (dm, de) = parts(d);
        let (left, right) = (am * bm, cm * dm);
        let (le, re) = (ae + be, ce + de);
        let (lb, rb) = (128 - left.leading_zeros(), 128 - right.leading_zeros());
        let rank = (le + lb as i32).cmp(&(re + rb as i32));
        if rank != Ordering::Equal {
            return rank;
        }
        if lb < rb {
            (left << (rb - lb)).cmp(&right)
        } else {
            left.cmp(&(right << (lb - rb)))
        }
    }

    fn signed_distance(x: f64, y: f64) -> f64 {
        // Normalized mantissas prevent extreme ratio overflow and preserve close inputs.
        let (xm, xe) = parts(x);
        let (ym, ye) = parts(y);
        let shift = xm.ilog2() as i32 - ym.ilog2() as i32;
        let xs = (xm as f64) / 2.0_f64.powi(xm.ilog2() as i32);
        let ys = (ym as f64) / 2.0_f64.powi(ym.ilog2() as i32);
        (xe - ye + shift) as f64 + ((xs - ys) / ys).ln_1p() / std::f64::consts::LN_2
    }

    fn degree(anchor: f64, period: f64, divisions: u32, j: i64) -> f64 {
        anchor * period.powf(j as f64 / divisions as f64)
    }

    fn nearest_bounded(
        anchor: f64,
        period: f64,
        divisions: u32,
        x: f64,
        lo: i64,
        hi: i64,
    ) -> (i64, f64, f64) {
        let mut points = Vec::new();
        for j in lo..=hi {
            let y = degree(anchor, period, divisions, j);
            assert!(y.is_finite() && y > 0.0);
            points.push((j, y));
        }
        assert!(points.first().unwrap().1 < x && points.last().unwrap().1 > x);
        for pair in points.windows(2) {
            let (lower, upper) = (pair[0], pair[1]);
            if x >= lower.1 && x <= upper.1 {
                let chosen = if positive_product_cmp(x, x, lower.1, upper.1) == Ordering::Greater {
                    upper
                } else {
                    lower
                };
                return (chosen.0, chosen.1, signed_distance(x, chosen.1));
            }
        }
        panic!("target not bracketed");
    }

    fn next_up(x: f64) -> f64 {
        assert!(x > 0.0);
        f64::from_bits(x.to_bits() + 1)
    }
    fn next_down(x: f64) -> f64 {
        assert!(x > 0.0);
        f64::from_bits(x.to_bits() - 1)
    }
    fn close(actual: f64, expected: f64, relative: f64, absolute: f64) {
        assert!(actual.is_finite() && expected.is_finite());
        assert!(
            (actual - expected).abs() <= absolute.max(relative * expected.abs()),
            "{actual:.17e} != {expected:.17e}"
        );
    }

    use music_comp_mt::{
        acoustics::{HarmonicAnalysis, HarmonicOptions, HarmonicSeries},
        note::midi_name,
    };
    pub fn run() {
        let defaults = HarmonicOptions::default();
        assert_eq!(defaults.max_partial, 16);
        assert_eq!(defaults.reference_pitch, 440.0);
        assert!(!defaults.with_midi);
        for reference in [415.0, 432.0, 440.0] {
            for with_midi in [false, true] {
                for hz in [110.0, 256.0, 415.0] {
                    let analysis = HarmonicAnalysis::from_frequency(
                        hz,
                        HarmonicOptions {
                            max_partial: 32,
                            reference_pitch: reference,
                            with_midi,
                        },
                    )
                    .unwrap();
                    assert_eq!(analysis.metadata.schema_version, 1);
                    assert_eq!(analysis.metadata.max_partial, 32);
                    assert_eq!(
                        analysis.metadata.midi_included,
                        with_midi || reference == 440.0
                    );
                    assert_eq!(analysis.series.len(), 32);
                    for (i, row) in analysis.series.iter().enumerate() {
                        let physical = hz * (i + 1) as f64;
                        assert_eq!(row.partial, (i + 1) as u32);
                        assert_eq!(row.frequency_hz, physical);
                        let (j, frequency, error) =
                            nearest_bounded(reference, 2.0, 12, physical, -300, 300);
                        assert_eq!(row.note.octave as i64, (j + 69).div_euclid(12) - 1);
                        close(row.note.frequency_hz, frequency, 1e-12, 0.0);
                        close(row.deviation_cents, 1200.0 * error, 0.0, 1e-8);
                        assert_eq!(row.midi.is_some(), with_midi || reference == 440.0);
                    }
                }
            }
        }
        for (name, reference, hz) in [
            ("A2", 415.0, 103.75),
            ("A3", 415.0, 207.5),
            ("A2", 440.0, 110.0),
        ] {
            let result = HarmonicAnalysis::from_note(
                name,
                HarmonicOptions {
                    max_partial: 1,
                    reference_pitch: reference,
                    with_midi: false,
                },
            )
            .unwrap();
            assert_eq!(result.series[0].frequency_hz, hz);
        }
        let names = [
            "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B",
        ];
        for midi in 0..=127_i32 {
            let name = format!(
                "{}{}",
                names[midi.rem_euclid(12) as usize],
                midi.div_euclid(12) - 1
            );
            assert_eq!(midi_name(midi).unwrap(), name);
            let a = HarmonicAnalysis::from_note(
                &name,
                HarmonicOptions {
                    max_partial: 1,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(
                a.series[0].midi.as_ref().unwrap().as_ref().unwrap().number as i32,
                midi
            );
        }
        assert!(midi_name(-1).is_err());
        assert!(midi_name(128).is_err());
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(HarmonicAnalysis::from_frequency(bad, Default::default()).is_err());
            assert!(
                HarmonicAnalysis::from_frequency(
                    110.0,
                    HarmonicOptions {
                        reference_pitch: bad,
                        ..Default::default()
                    }
                )
                .is_err()
            );
        }
        for n in [0, 65_537, u32::MAX] {
            assert!(
                HarmonicAnalysis::from_frequency(
                    110.0,
                    HarmonicOptions {
                        max_partial: n,
                        ..Default::default()
                    }
                )
                .is_err()
            );
        }
        for name in ["A", "A2junk", "H2", "A999999999999999999999999999999"] {
            assert!(HarmonicAnalysis::from_note(name, Default::default()).is_err());
        }
        assert!(
            HarmonicAnalysis::from_frequency(
                f64::MAX,
                HarmonicOptions {
                    max_partial: 2,
                    ..Default::default()
                }
            )
            .is_err()
        );
        let maximum = HarmonicAnalysis::from_frequency(
            1.0,
            HarmonicOptions {
                max_partial: 65_536,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(maximum.series.len(), 65_536);
        assert_eq!(maximum.series[65_535].partial, 65_536);
        assert_eq!(maximum.series[65_535].frequency_hz, 65_536.0);
        // Earlier M1 remains a physical operation without note or comparison policy.
        let physical = HarmonicSeries::new(110.125, 16).unwrap();
        for (i, p) in physical.partials().iter().enumerate() {
            assert_eq!(p.number(), (i + 1) as u32);
            assert_eq!(p.frequency_hz(), 110.125 * (i + 1) as f64);
        }
        assert_eq!(physical.partials()[6].reduced_ratio(), (7, 4));
        println!(
            "pair02 M2 typed public client passed: independent rows, reference/MIDI policy, all 128 names, validation, 65536 endpoint and M1 continuity"
        );
    }
}
// Sol03 public M3 client, independent physical/frequency expectations.
use music_comp_mt::acoustics::{
    HarmonicAnalysis, HarmonicOptions, HarmonicSeries, PeriodicError, PeriodicTuning,
};
fn close(got: f64, want: f64, rel: f64, abs: f64) {
    assert!(got.is_finite() && want.is_finite());
    assert!(
        (got - want).abs() <= abs.max(rel * want.abs()),
        "{got:.17e} != {want:.17e}"
    );
}
fn main() {
    m2::run();
    let tuning = PeriodicTuning::new(100.0, 2.0, &[1.0, 1.5], &["home", "fifth"]).unwrap();
    for (x, j, i, k, label, y) in [
        (76.0, -1, 1, -1, "fifth", 75.0),
        (180.0, 2, 0, 1, "home", 200.0),
    ] {
        let physical = HarmonicSeries::new(x, 1).unwrap();
        let before = physical.clone();
        let got = tuning.compare(&physical).unwrap();
        assert_eq!(physical, before);
        assert_eq!(got.len(), 1);
        let row = &got[0];
        assert_eq!(row.partial, physical.partials()[0]);
        assert_eq!(
            (
                row.index,
                row.degree,
                row.period_index,
                row.label.as_str(),
                row.frequency_hz
            ),
            (j, i, k, label, y)
        );
        close(row.deviation_cents, 1200.0 * (x / y).log2(), 0.0, 1e-8);
    }
    let physical = HarmonicSeries::new(110.0, 256).unwrap();
    let before = physical.clone();
    let got = tuning.compare(&physical).unwrap();
    assert_eq!(physical, before);
    assert_eq!(got.len(), physical.partials().len());
    for (row, partial) in got.iter().zip(physical.partials()) {
        assert_eq!(row.partial, *partial);
        assert_eq!(
            row.partial.frequency_hz(),
            110.0 * f64::from(partial.number())
        );
        assert_eq!(row.label, ["home", "fifth"][row.degree]);
        assert_eq!(
            i64::from(row.index),
            2 * i64::from(row.period_index) + row.degree as i64
        );
        close(
            row.frequency_hz,
            100.0 * [1.0, 1.5][row.degree] * 2.0_f64.powi(row.period_index),
            1e-12,
            0.0,
        );
        close(
            row.deviation_cents,
            1200.0 * (partial.frequency_hz() / row.frequency_hz).log2(),
            0.0,
            1e-8,
        );
    }
    let labels = [
        "A", "A-sharp", "B", "C", "C-sharp", "D", "D-sharp", "E", "F", "F-sharp", "G", "G-sharp",
    ];
    let ratios: Vec<_> = (0..12).map(|i| 2.0_f64.powf(f64::from(i) / 12.0)).collect();
    for reference in [415.0, 440.0] {
        let explicit = PeriodicTuning::new(reference, 2.0, &ratios, &labels).unwrap();
        for hz in [76.0, 110.0, 180.0, 256.0, 256.123, 415.0] {
            let physical = HarmonicSeries::new(hz, 32).unwrap();
            let rows = explicit.compare(&physical).unwrap();
            let normal = HarmonicAnalysis::from_frequency(
                hz,
                HarmonicOptions {
                    max_partial: 32,
                    reference_pitch: reference,
                    with_midi: false,
                },
            )
            .unwrap();
            for (new, old) in rows.iter().zip(&normal.series) {
                assert_eq!(new.partial.number(), old.partial);
                assert_eq!(new.partial.frequency_hz(), old.frequency_hz);
                assert_eq!(
                    new.partial.reduced_ratio(),
                    (old.reduced_ratio.numerator, old.reduced_ratio.denominator)
                );
                assert_eq!(new.label, labels[new.degree]);
                close(new.frequency_hz, old.note.frequency_hz, 1e-12, 0.0);
                close(new.deviation_cents, old.deviation_cents, 0.0, 1e-8);
            }
        }
    }
    let binary = PeriodicTuning::new(1.0, 16.0, &[1.0, 4.0], &["lo", "hi"]).unwrap();
    for (x, j) in [
        (f64::from_bits(2.0_f64.to_bits() - 1), 0),
        (2.0, 0),
        (f64::from_bits(2.0_f64.to_bits() + 1), 1),
        (8.0, 1),
        (0.5, -1),
    ] {
        let rows = binary.compare(&HarmonicSeries::new(x, 1).unwrap()).unwrap();
        assert_eq!(rows[0].index, j);
    }
    let singleton = PeriodicTuning::new(100.0, 2.0, &[1.0], &["only"]).unwrap();
    assert_eq!(
        singleton
            .compare(&HarmonicSeries::new(145.0, 1).unwrap())
            .unwrap()[0]
            .frequency_hz,
        200.0
    );
    for labels in [vec![], vec!["one"], vec!["one", "two", "three"]] {
        assert!(
            matches!(PeriodicTuning::new(100.0,2.0,&[1.0,1.5],&labels),Err(PeriodicError::LabelCount {degrees:2,labels:n}) if n==labels.len())
        );
    }
    for (a, p, rs) in [
        (0.0, 2.0, vec![1.0]),
        (f64::NAN, 2.0, vec![1.0]),
        (100.0, 1.0, vec![1.0]),
        (100.0, 2.0, vec![1.0, 1.0]),
        (100.0, 2.0, vec![1.0, 2.0]),
    ] {
        let labels = vec!["x"; rs.len()];
        assert!(PeriodicTuning::new(a, p, &rs, &labels).is_err());
    }
    let tiny = f64::from_bits(1);
    let collapsed = PeriodicTuning::new(tiny, 2.0, &[1.0, 1.5], &["one", "two"]).unwrap();
    let error = collapsed
        .compare(&HarmonicSeries::new(tiny, 1).unwrap())
        .unwrap_err();
    assert!(matches!(error, PeriodicError::Grid(_)));
    assert!(std::error::Error::source(&error).is_some());
    let mut caller_label = String::from("original label");
    let owned = PeriodicTuning::new(100.0, 2.0, &[1.0], &[caller_label.as_str()]).unwrap();
    caller_label.clear();
    assert_eq!(
        owned
            .compare(&HarmonicSeries::new(145.0, 1).unwrap())
            .unwrap()[0]
            .label,
        "original label"
    );
    // Pure fifths use selected octave shifts, independent of one-octave ratios.
    let c3 = 440.0 * 2.0_f64.powf(-21.0 / 12.0);
    let physical = HarmonicSeries::new(c3, 27).unwrap();
    let mut last = None;
    for (step, (n, shift, name, octave)) in [
        (1, 0, "C", 3),
        (3, 1, "G", 3),
        (9, 2, "D", 4),
        (27, 3, "A", 4),
    ]
    .into_iter()
    .enumerate()
    {
        let partial = physical.partials()[n - 1];
        let frequency = partial.frequency_hz() / 2.0_f64.powi(shift);
        close(frequency / c3, 1.5_f64.powi(step as i32), 1e-12, 0.0);
        if let Some(previous) = last {
            close(frequency / previous, 1.5, 1e-12, 0.0);
        }
        last = Some(frequency);
        let result = HarmonicAnalysis::from_frequency(
            frequency,
            HarmonicOptions {
                max_partial: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let row = &result.series[0];
        assert_eq!((row.note.name.as_str(), row.note.octave), (name, octave));
        close(
            row.deviation_cents,
            step as f64 * 1200.0 * (1.5_f64 / 2.0_f64.powf(7.0 / 12.0)).log2(),
            0.0,
            1e-8,
        );
        if step == 3 {
            assert_eq!((frequency * 1e6).round() as u64, 441493141);
            assert_eq!(partial.reduced_ratio(), (27, 16));
            close(frequency / c3, 27.0 / 8.0, 1e-12, 0.0);
        }
    }
    println!(
        "Sol03 M3 independent public client passed: labelled seams, physical invariance, explicit 12-EDO parity, signed ties, validation and pure fifths; M1-M2 continuity included"
    );
}
