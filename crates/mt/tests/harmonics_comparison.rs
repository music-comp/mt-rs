use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions, MAX_PARTIALS};
use music_comp_mt::note::{midi_name, parse_midi_pitch, parse_registered_note};

fn options(reference_pitch: f64, max_partial: u32, with_midi: bool) -> HarmonicOptions {
    HarmonicOptions {
        reference_pitch,
        max_partial,
        with_midi,
    }
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

#[test]
fn written_and_raw_inputs_preserve_their_meaning() {
    for (name, hz) in [("A2", 103.75), ("A3", 207.5)] {
        let a = HarmonicAnalysis::from_note(name, options(415.0, 1, false)).unwrap();
        assert_eq!(a.metadata.fundamental.frequency_hz, hz);
        assert_eq!(a.series[0].frequency_hz, hz);
        assert_eq!(a.series[0].midi, None);
    }
    for (name, spelling, absolute) in [
        ("B#3", "B#", 60),
        ("Cb4", "Cb", 59),
        ("C♭4", "C♭", 59),
        ("C-1", "C", 0),
    ] {
        let parsed = parse_registered_note(name).unwrap();
        assert_eq!(
            (parsed.name.as_str(), parsed.absolute_semitones),
            (spelling, absolute)
        );
        let a = HarmonicAnalysis::from_note(name, options(440.0, 1, false)).unwrap();
        assert_eq!(a.metadata.fundamental.name.as_deref(), Some(spelling));
        assert_eq!(
            a.series[0].midi.as_ref().unwrap().as_ref().unwrap().number,
            absolute as u8
        );
    }
    let raw = HarmonicAnalysis::from_frequency(110.0, options(415.0, 3, true)).unwrap();
    assert_eq!(raw.metadata.fundamental.name, None);
    assert_eq!(raw.series[2].frequency_hz, 330.0);
    let raw = HarmonicAnalysis::from_frequency(256.0, options(440.0, 1, false)).unwrap();
    assert_eq!(
        (raw.series[0].note.name.as_str(), raw.series[0].note.octave),
        ("C", 4)
    );
    close(
        raw.series[0].deviation_cents,
        1200.0 * (256.0_f64 / (440.0 * 2.0_f64.powf(-9.0 / 12.0))).log2(),
        1e-8,
    );
}

#[test]
fn physical_ratios_and_independent_comparison_values() {
    for (name, partial, ratio) in [
        ("A2", 3, (3, 2)),
        ("A2", 7, (7, 4)),
        ("C2", 11, (11, 8)),
        ("C2", 13, (13, 8)),
    ] {
        let a = HarmonicAnalysis::from_note(name, HarmonicOptions::default()).unwrap();
        let row = &a.series[partial - 1];
        assert_eq!(
            (row.reduced_ratio.numerator, row.reduced_ratio.denominator),
            ratio
        );
        let fundamental = if name == "A2" {
            110.0
        } else {
            440.0 * 2.0_f64.powf(-33.0 / 12.0)
        };
        close(
            row.frequency_hz / (fundamental * partial as f64),
            1.0,
            1e-12,
        );
        let expected_coordinate = 69.0 + 12.0 * (row.frequency_hz / 440.0).log2();
        let nearest = expected_coordinate.round();
        let expected_hz = 440.0 * 2.0_f64.powf((nearest - 69.0) / 12.0);
        close(row.note.frequency_hz / expected_hz, 1.0, 1e-12);
        close(
            row.deviation_cents,
            100.0 * (expected_coordinate - nearest),
            1e-8,
        );
    }
}

#[test]
fn midi_names_and_alternate_reference_are_independent() {
    for number in 0..=127 {
        assert_eq!(
            parse_midi_pitch(&midi_name(number).unwrap()),
            Ok(number as u8)
        );
    }
    assert!(midi_name(-1).is_err());
    assert!(midi_name(128).is_err());
    let a = HarmonicAnalysis::from_note("A4", options(415.0, 1, true)).unwrap();
    let midi = a.series[0].midi.as_ref().unwrap().as_ref().unwrap();
    assert_eq!((midi.number, midi.name.as_str()), (68, "G♯4"));
    close(midi.deviation_cents, -1.270624748447, 1e-8);
    close(a.series[0].deviation_cents, 0.0, 1e-8);
    let outside = HarmonicAnalysis::from_note("C-2", options(440.0, 1, false)).unwrap();
    assert_eq!(outside.series[0].midi, Some(None));
}

#[test]
fn invalid_requests_fail_without_partial_results() {
    for name in ["C", "H4", "C--1", "C4x", "C32768", "C32767", "C-32768"] {
        assert!(
            HarmonicAnalysis::from_note(name, HarmonicOptions::default()).is_err(),
            "{name}"
        );
    }
    for invalid in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(HarmonicAnalysis::from_frequency(invalid, HarmonicOptions::default()).is_err());
        assert!(HarmonicAnalysis::from_frequency(110.0, options(invalid, 1, false)).is_err());
    }
    for count in [0, MAX_PARTIALS + 1] {
        assert!(HarmonicAnalysis::from_frequency(110.0, options(440.0, count, false)).is_err());
    }
    assert!(HarmonicAnalysis::from_frequency(f64::MAX, options(440.0, 2, false)).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn schema_distinguishes_disabled_and_unavailable_midi() {
    let a = HarmonicAnalysis::from_note("A2", options(440.0, 1, false)).unwrap();
    let json = serde_json::to_value(a).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "metadata": {"schema_version": 1, "fundamental": {"name":"A", "octave":2, "frequency_hz":110.0},
            "tuning": {"reference_note":"A4", "reference_frequency_hz":440.0, "temperament":"12-edo"},
            "max_partial":1, "midi_included":true},
            "series":[{"partial":1, "frequency_hz":110.0, "reduced_ratio":{"numerator":1,"denominator":1},
            "note":{"name":"A","octave":2,"frequency_hz":110.0},
            "midi":{"number":45,"name":"A2","deviation_cents":0.0},"deviation_cents":0.0}]
        })
    );
    let disabled = serde_json::to_value(
        HarmonicAnalysis::from_frequency(110.0, options(415.0, 1, false)).unwrap(),
    )
    .unwrap();
    assert!(disabled["metadata"]["fundamental"].get("name").is_none());
    assert!(disabled["series"][0].get("midi").is_none());
    let unavailable =
        serde_json::to_value(HarmonicAnalysis::from_note("C-2", options(440.0, 1, false)).unwrap())
            .unwrap();
    assert!(unavailable["series"][0].get("midi").unwrap().is_null());
}
