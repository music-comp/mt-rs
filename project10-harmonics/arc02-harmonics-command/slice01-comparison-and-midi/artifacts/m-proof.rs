//! Exercise a composer’s view of registered harmonics through public mt-rs.
use music_comp_mt::{
    acoustics::{HarmonicAnalysis, HarmonicOptions},
    note::{midi_name, parse_midi_pitch},
};
fn close(x: f64, y: f64, t: f64) {
    assert!((x - y).abs() <= t, "{x} vs {y}");
}
fn main() {
    for n in 0..128 {
        let name = midi_name(n).unwrap();
        assert_eq!(i32::from(parse_midi_pitch(&name).unwrap()), n);
        let analysis = HarmonicAnalysis::from_note(
            &name,
            HarmonicOptions {
                max_partial: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let p = &analysis.series[0];
        let projection = p.midi.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(projection.name, name);
        assert_eq!(i32::from(projection.number), n);
        assert_eq!(p.deviation_cents, 0.);
    }
    for (name, expected) in [
        ("B#3", "C4"),
        ("C♭4", "B3"),
        ("C-1", "C-1"),
        ("B♯-2", "C-1"),
        ("A4", "A4"),
    ] {
        let s = HarmonicAnalysis::from_note(name, HarmonicOptions::default()).unwrap();
        assert_eq!(
            s.series[0].midi.as_ref().unwrap().as_ref().unwrap().name,
            expected
        );
    }
    for name in ["B-2", "G#9", "C10"] {
        let s = HarmonicAnalysis::from_note(name, HarmonicOptions::default()).unwrap();
        assert!(matches!(s.series[0].midi, Some(None)));
    }
    for name in [
        "",
        "Q2",
        "C",
        "Cb",
        "A2junk",
        "C4#",
        "A--1",
        "A4.0",
        "A-9999999999",
    ] {
        assert!(
            HarmonicAnalysis::from_note(name, HarmonicOptions::default()).is_err(),
            "{name}"
        );
    }
    let options = || HarmonicOptions {
        reference_pitch: 415.,
        ..Default::default()
    };
    let raw = HarmonicAnalysis::from_frequency(110., options()).unwrap();
    let a = HarmonicAnalysis::from_note("A2", options()).unwrap();
    assert_eq!(a.series[0].frequency_hz, 103.75);
    assert_eq!(raw.series[0].frequency_hz, 110.);
    assert!(raw.series.iter().all(|p| p.midi.is_none()));
    let full = HarmonicAnalysis::from_note(
        "A4",
        HarmonicOptions {
            max_partial: 65536,
            with_midi: true,
            ..options()
        },
    )
    .unwrap();
    assert_eq!(full.series.len(), 65536);
    for (i, row) in full.series.iter().enumerate() {
        let n = i + 1;
        let x = 415. * n as f64;
        assert_eq!(row.frequency_hz, x);
        let j = (12. * (n as f64).log2()).round();
        let y = 415. * 2f64.powf(j / 12.);
        close(row.note.frequency_hz, y, y * 1e-12);
        close(row.deviation_cents, 1200. * (x / y).log2(), 1e-8);
        let midi = (69. + 12. * (x / 440.).log2()).round() as i32;
        if midi <= 127 {
            let proj = row.midi.as_ref().unwrap().as_ref().unwrap();
            assert_eq!(i32::from(proj.number), midi);
            let z = 440. * 2f64.powf((midi - 69) as f64 / 12.);
            close(proj.deviation_cents, 1200. * (x / z).log2(), 1e-8);
        } else {
            assert!(matches!(row.midi, Some(None)));
        }
    }
    println!("128 registered round trips, enharmonics and bounds, independent references and 65,536 rows passed.");
}
