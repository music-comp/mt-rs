//! Compare series in two distinct tunings without altering their physical data.
use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions, HarmonicSeries, PeriodicTuning};
fn main() {
    let mut count = 0;
    let table = PeriodicTuning::new(100., 2., &[1., 1.5], &["one", "fifth"]).unwrap();
    assert!(PeriodicTuning::new(100., 2., &[1., 1.5], &["one"]).is_err());
    for hz in [1., 76., 100., 180., 256., 415.] {
        let source = HarmonicSeries::new(hz, 4096).unwrap();
        let rows = table.compare(&source).unwrap();
        assert_eq!(rows.len(), 4096);
        for (n, (p, r)) in source.partials().iter().zip(&rows).enumerate() {
            let x = hz * (n + 1) as f64;
            assert_eq!(*p, r.partial);
            assert_eq!(p.frequency_hz(), x);
            let rank = |y: f64| (x / y).log2().abs();
            let (k, i, y) = (-9..=16)
                .flat_map(|k| {
                    [100., 150.]
                        .into_iter()
                        .enumerate()
                        .map(move |(i, f)| (k, i, f * 2f64.powi(k)))
                })
                .min_by(|a, b| rank(a.2).total_cmp(&rank(b.2)))
                .unwrap();
            assert_eq!(
                (r.period_index, r.degree, r.index),
                (k, i, k * 2 + i as i32)
            );
            assert_eq!(r.frequency_hz, y);
            assert_eq!(r.label, ["one", "fifth"][i]);
            assert!((r.deviation_cents - 1200. * (x / y).log2()).abs() < 1e-8);
            count += 1;
        }
    }
    let notes = [
        "A", "A♯", "B", "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯",
    ];
    let ratios: Vec<_> = (0..12).map(|i| 2f64.powf(i as f64 / 12.)).collect();
    let eq = PeriodicTuning::new(440., 2., &ratios, &notes).unwrap();
    let standard = HarmonicAnalysis::from_note(
        "C3",
        HarmonicOptions {
            max_partial: 4096,
            ..Default::default()
        },
    )
    .unwrap();
    let series = HarmonicSeries::new(standard.metadata.fundamental.frequency_hz, 4096).unwrap();
    let compared = eq.compare(&series).unwrap();
    assert_eq!(compared.len(), 4096);
    for (r, a) in compared.iter().zip(&standard.series) {
        assert_eq!(r.partial.frequency_hz(), a.frequency_hz);
        assert_eq!(r.label, a.note.name);
        assert!((r.frequency_hz / a.note.frequency_hz - 1.).abs() < 1e-12);
        assert!((r.deviation_cents - a.deviation_cents).abs() < 1e-8);
    }
    let mut prev: Option<f64> = None;
    for (s, n) in [1, 3, 9, 27].into_iter().enumerate() {
        let f = compared[n - 1].partial.frequency_hz() / 2f64.powi(s as i32);
        let cents = 1200. * (f / (440. * 2f64.powf((7. * s as f64 - 21.) / 12.))).log2();
        if let Some(y) = prev {
            assert!((f / y - 1.5_f64).abs() < 1e-14);
        }
        assert!((cents - (1200. * 1.5_f64.log2() - 700.) * s as f64).abs() < 1e-8);
        assert!((cents - compared[n - 1].deviation_cents).abs() < 1e-8);
        println!("n={n}, shift=-{s}, {f:.9} Hz, {cents:+.6} cents");
        prev = Some(f);
    }
    assert!((prev.unwrap() - 441.493141).abs() < 0.000001);
    println!("{count} irregular rows, 4096 equal comparisons and pure fifths passed.");
}
