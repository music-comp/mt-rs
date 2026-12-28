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

use music_comp_mt::acoustics::PeriodicTuning;
use music_comp_mt::{
    acoustics::{HarmonicAnalysis, HarmonicOptions, HarmonicSeries},
    note::midi_name,
};

fn periodic_expected(a: f64, p: f64, rs: &[f64], x: f64) -> (i32, usize, i32, f64) {
    let mut levels = Vec::new();
    for k in -20..=20 {
        for (i, r) in rs.iter().enumerate() {
            levels.push((k * rs.len() as i32 + i as i32, i, k, (a * r) * p.powi(k)));
        }
    }
    assert!(levels[0].3 < x && levels.last().unwrap().3 > x);
    for w in levels.windows(2) {
        let (l, u) = (w[0], w[1]);
        if l.3 <= x && x <= u.3 {
            return if positive_product_cmp(x, x, l.3, u.3) == Ordering::Greater {
                u
            } else {
                l
            };
        }
    }
    panic!("unbracketed periodic target")
}
fn checkpoint_periodic() {
    let mut cases = 0;
    for (anchor, period, rs, labels) in [
        (100.0, 2.0, vec![1.0, 1.5], vec!["root", "unequal"]),
        (7.0, 3.0, vec![1.0, 1.25, 2.0], vec!["a", "b", "c"]),
        (0.5, 4.0, vec![1.0], vec!["solo"]),
    ] {
        let tuning = PeriodicTuning::new(anchor, period, &rs, &labels).unwrap();
        for base in [76.0, 180.0, 0.125, 256.0, 110.0] {
            let physical = HarmonicSeries::new(base, 32).unwrap();
            let saved = physical.clone();
            let rows = tuning.compare(&physical).unwrap();
            assert_eq!(physical, saved);
            assert_eq!(rows.len(), 32);
            for (row, original) in rows.iter().zip(physical.partials()) {
                let (j, d, k, y) = periodic_expected(anchor, period, &rs, original.frequency_hz());
                assert_eq!(row.partial, *original);
                assert_eq!(
                    row.partial.frequency_hz(),
                    base * row.partial.number() as f64
                );
                assert_eq!((row.index, row.degree, row.period_index), (j, d, k));
                assert_eq!(row.label, labels[d]);
                close(row.frequency_hz, y, 1e-12, 0.0);
                close(
                    row.deviation_cents,
                    signed_distance(original.frequency_hz(), y) * 1200.0,
                    0.0,
                    1e-8,
                );
                cases += 1;
            }
        }
    }
    let owned = {
        let label = String::from("caller-owned");
        PeriodicTuning::new(1.0, 4.0, &[1.0], &[label.as_str()]).unwrap()
    };
    let tiny = f64::from_bits(1);
    let collapsed = PeriodicTuning::new(tiny,2.0,&[1.0,1.5],&["one","two"]).unwrap();
    let physical = HarmonicSeries::new(tiny,2).unwrap();
    let original = physical.clone();
    assert!(collapsed.compare(&physical).is_err());
    assert_eq!(physical,original);
    assert_eq!(
        owned
            .compare(&HarmonicSeries::new(2.0, 1).unwrap())
            .unwrap()[0]
            .label,
        "caller-owned"
    );
    for (x, j) in [(next_down(2.0), 0), (2.0, 0), (next_up(2.0), 1)] {
        let n = owned.compare(&HarmonicSeries::new(x, 1).unwrap()).unwrap();
        assert_eq!(n[0].index, j);
    }
    for labels in [vec![], vec!["single"], vec!["a", "b", "c"]] {
        assert!(PeriodicTuning::new(100.0, 2.0, &[1.0, 1.5], &labels).is_err());
    }
    for rs in [vec![], vec![1.0, 1.0], vec![1.0, 2.0], vec![1.0, f64::NAN]] {
        assert!(PeriodicTuning::new(100.0, 2.0, &rs, &["x", "y"]).is_err());
    }
    for divisions in [12, 31] {
        let rs: Vec<_> = (0..divisions)
            .map(|i| 2_f64.powf(i as f64 / divisions as f64))
            .collect();
        let labels: Vec<_> = (0..divisions).map(|i| format!("degree-{i}")).collect();
        let borrowed: Vec<_> = labels.iter().map(String::as_str).collect();
        let tuning = PeriodicTuning::new(440.0, 2.0, &rs, &borrowed).unwrap();
        let physical = HarmonicSeries::new(110.0, 128).unwrap();
        for row in tuning.compare(&physical).unwrap() {
            let (j, y, e) =
                nearest_bounded(440.0, 2.0, divisions, row.partial.frequency_hz(), -250, 250);
            assert_eq!(row.index as i64, j);
            close(row.frequency_hz, y, 1e-12, 0.0);
            close(row.deviation_cents, e * 1200.0, 0.0, 1e-8);
            cases += 1;
        }
    }
    // Pure-fifths register selection remains separate from reduction to [1,2).
    let c3 = 440.0 * 2_f64.powf(-21.0 / 12.0);
    let physical = HarmonicSeries::new(c3, 27).unwrap();
    let mut realised = Vec::new();
    for (n, shift, midi) in [(1_u32, 0, 48), (3, 1, 55), (9, 2, 62), (27, 3, 69)] {
        let partial = physical.partials()[(n - 1) as usize];
        let hz = partial.frequency_hz() / 2_f64.powi(shift);
        let expected = c3 * n as f64 / 2_f64.powi(shift);
        assert_eq!(hz, expected);
        let equal = 440.0 * 2_f64.powf((midi - 69) as f64 / 12.0);
        let cents = signed_distance(hz, equal) * 1200.0;
        close(
            cents,
            shift as f64 * 1200.0 * (1.5_f64.log2() - 7.0 / 12.0),
            0.0,
            1e-8,
        );
        if let Some(previous) = realised.last() {
            close(hz / previous, 1.5, 1e-12, 0.0);
        }
        realised.push(hz);
        if n == 9 {
            assert_eq!(partial.reduced_ratio(), (9, 8));
            assert!(hz / c3 > 2.0);
        }
    }
    close(realised[3], 441.4931414447601, 1e-12, 0.0);
    println!(
        "checkpoint M3 public comparison passed {cases} independent rows, caller-label ownership, physical preservation, ties, malformed labels/grids, explicit equal and pure fifths"
    );
}
fn main() {
    checkpoint_periodic();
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
