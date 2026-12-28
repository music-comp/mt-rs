//! Independent M2 public-client oracle; ordinary numerical references do not use D2.
use music_comp_mt::{
    acoustics::{HarmonicAnalysis, HarmonicOptions, HarmonicSeries, MAX_PARTIALS},
    note::{midi_name, parse_midi_pitch, parse_registered_note},
};

const NAMES: [&str; 12] = [
    "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B",
];
fn hz(coordinate: i32, reference: f64) -> f64 {
    reference * 2_f64.powf(f64::from(coordinate - 69) / 12.0)
}
fn frequency_close(actual: f64, expected: f64) {
    assert!(
        (actual / expected - 1.0).abs() <= 1e-12,
        "frequency {actual:e} vs {expected:e}"
    );
}
fn cents_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-8,
        "cents {actual:e} vs {expected:e}"
    );
}
fn expected_name(coordinate: i32) -> String {
    format!(
        "{}{}",
        NAMES[coordinate.rem_euclid(12) as usize],
        coordinate.div_euclid(12) - 1
    )
}
fn options(reference_pitch: f64, with_midi: bool, max_partial: u32) -> HarmonicOptions {
    HarmonicOptions {
        reference_pitch,
        with_midi,
        max_partial,
    }
}
fn verify(analysis: &HarmonicAnalysis, fundamental: f64, reference: f64, midi: bool) {
    assert_eq!(analysis.metadata.schema_version, 1);
    assert_eq!(analysis.metadata.midi_included, midi);
    assert_eq!(analysis.metadata.tuning.reference_note, "A4");
    assert_eq!(analysis.metadata.tuning.reference_frequency_hz, reference);
    assert_eq!(analysis.metadata.tuning.temperament, "12-edo");
    assert_eq!(
        analysis.series.len(),
        analysis.metadata.max_partial as usize
    );
    frequency_close(analysis.metadata.fundamental.frequency_hz, fundamental);
    let physical = HarmonicSeries::new(
        analysis.metadata.fundamental.frequency_hz,
        analysis.metadata.max_partial,
    )
    .unwrap();
    for (row, original) in analysis.series.iter().zip(physical.partials()) {
        assert_eq!(row.partial, original.number());
        frequency_close(row.frequency_hz, fundamental * f64::from(row.partial));
        assert_eq!(row.frequency_hz, original.frequency_hz());
        assert_eq!(
            (row.reduced_ratio.numerator, row.reduced_ratio.denominator),
            original.reduced_ratio()
        );
        let coordinate = (69.0 + 12.0 * (row.frequency_hz / reference).log2()).round() as i32;
        let expected_hz = hz(coordinate, reference);
        assert_eq!(row.note.name, NAMES[coordinate.rem_euclid(12) as usize]);
        assert_eq!(row.note.octave, coordinate.div_euclid(12) - 1);
        frequency_close(row.note.frequency_hz, expected_hz);
        cents_close(
            row.deviation_cents,
            1200.0 * (row.frequency_hz / expected_hz).log2(),
        );
        if !midi {
            assert!(row.midi.is_none());
        } else {
            let projection = row.midi.as_ref().expect("enabled MIDI field");
            let number = (69.0 + 12.0 * (row.frequency_hz / 440.0).log2()).round() as i32;
            if !(0..=127).contains(&number) {
                assert!(projection.is_none());
            } else {
                let projection = projection.as_ref().expect("available MIDI projection");
                assert_eq!(i32::from(projection.number), number);
                assert_eq!(projection.name, expected_name(number));
                cents_close(
                    projection.deviation_cents,
                    1200.0 * (row.frequency_hz / hz(number, 440.0)).log2(),
                );
            }
        }
    }
}
fn registration() {
    for number in 0..=127 {
        let name = midi_name(number).unwrap();
        assert_eq!(name, expected_name(number));
        assert_eq!(i32::from(parse_midi_pitch(&name).unwrap()), number);
        assert_eq!(
            parse_registered_note(&name).unwrap().absolute_semitones,
            number
        );
        let named = HarmonicAnalysis::from_note(&name, options(440.0, false, 1)).unwrap();
        verify(&named, hz(number, 440.0), 440.0, true);
        let off_grid = 440.0 * 2_f64.powf((f64::from(number) + 0.25 - 69.0) / 12.0);
        let raw = HarmonicAnalysis::from_frequency(off_grid, options(440.0, false, 1)).unwrap();
        verify(&raw, off_grid, 440.0, true);
        cents_close(raw.series[0].deviation_cents, 25.0);
    }
    assert!(midi_name(-1).is_err());
    assert!(midi_name(128).is_err());
    assert!(midi_name(i32::MIN).is_err());
    assert!(midi_name(i32::MAX).is_err());
    for (name, pitch, octave, coordinate) in [
        ("B#3", "B#", 3, 60),
        ("Cb4", "Cb", 4, 59),
        ("C♭4", "C♭", 4, 59),
        ("F#-1", "F#", -1, 6),
        ("F♯-1", "F♯", -1, 6),
        ("C-2", "C", -2, -12),
        ("G#9", "G#", 9, 128),
    ] {
        let parsed = parse_registered_note(name).unwrap();
        assert_eq!(parsed.name, pitch);
        assert_eq!(parsed.octave, octave);
        assert_eq!(parsed.absolute_semitones, coordinate);
        let analysis = HarmonicAnalysis::from_note(name, options(440.0, false, 1)).unwrap();
        assert_eq!(analysis.metadata.fundamental.name.as_deref(), Some(pitch));
        assert_eq!(analysis.metadata.fundamental.octave, Some(octave));
        verify(&analysis, hz(coordinate, 440.0), 440.0, true);
    }
    for malformed in [
        "",
        "A",
        "C4junk",
        "C4.0",
        "C--1",
        "C-",
        "C+4",
        "4",
        "H4",
        "C32768",
        "C-32769",
        "C999999999999999999999999999999999999999",
    ] {
        assert!(
            parse_registered_note(malformed).is_err(),
            "registered parser accepted {malformed:?}"
        );
        assert!(HarmonicAnalysis::from_note(malformed, HarmonicOptions::default()).is_err());
    }
    let long_accidental = format!("C{}4", "#".repeat(10000));
    assert!(parse_registered_note(&long_accidental).is_err());
    for extreme in ["C32767", "C-32768"] {
        assert!(HarmonicAnalysis::from_note(extreme, options(440.0, false, 1)).is_err());
    }
    println!("S1/S3 registration pass: 128 shared MIDI round trips, spellings, crossings and strict invalid syntax");
}
fn comparisons() {
    let defaults = HarmonicOptions::default();
    assert_eq!(defaults.max_partial, 16);
    assert_eq!(defaults.reference_pitch, 440.0);
    assert!(!defaults.with_midi);
    for (name, coordinate) in [("A2", 45), ("C2", 36)] {
        let analysis = HarmonicAnalysis::from_note(name, HarmonicOptions::default()).unwrap();
        verify(&analysis, hz(coordinate, 440.0), 440.0, true);
        assert_eq!(
            analysis,
            HarmonicAnalysis::from_note(name, options(440.0, false, 16)).unwrap()
        );
        assert_eq!(
            analysis,
            HarmonicAnalysis::from_note(name, options(440.0, true, 16)).unwrap()
        );
    }
    let a2 = HarmonicAnalysis::from_note("A2", options(440.0, false, 7)).unwrap();
    assert_eq!(a2.series[2].note.name, "E");
    assert_eq!(a2.series[2].note.octave, 4);
    cents_close(a2.series[2].deviation_cents, 1.955000865387433);
    assert_eq!(a2.series[6].note.name, "G");
    assert_eq!(a2.series[6].note.octave, 5);
    cents_close(a2.series[6].deviation_cents, -31.17409353087523);
    for (name, expected) in [("A2", 103.75), ("A3", 207.5)] {
        let analysis = HarmonicAnalysis::from_note(name, options(415.0, false, 16)).unwrap();
        assert_eq!(analysis.metadata.fundamental.frequency_hz, expected);
        verify(&analysis, expected, 415.0, false);
    }
    let forced = HarmonicAnalysis::from_note("A4", options(415.0, true, 1)).unwrap();
    verify(&forced, 415.0, 415.0, true);
    let midi = forced.series[0].midi.as_ref().unwrap().as_ref().unwrap();
    assert_eq!(midi.number, 68);
    assert_eq!(midi.name, "G♯4");
    cents_close(midi.deviation_cents, -1.270624748447);
    assert_eq!(forced.series[0].deviation_cents, 0.0);
    for (reference, enabled) in [(440.0, true), (415.0, false)] {
        for fundamental in [110.0, 256.0, 256.25] {
            let analysis =
                HarmonicAnalysis::from_frequency(fundamental, options(reference, false, 16))
                    .unwrap();
            assert_eq!(analysis.metadata.fundamental.frequency_hz, fundamental);
            assert_eq!(analysis.series[0].frequency_hz, fundamental);
            assert!(analysis.metadata.fundamental.name.is_none());
            assert!(analysis.metadata.fundamental.octave.is_none());
            verify(&analysis, fundamental, reference, enabled);
        }
    }
    let raw_forced = HarmonicAnalysis::from_frequency(110.0, options(415.0, true, 16)).unwrap();
    verify(&raw_forced, 110.0, 415.0, true);
    // MIDI is rounded in the unbounded grid before its range check.
    for (fractional, expected) in [
        (-0.49, Some(0)),
        (-0.51, None),
        (127.49, Some(127)),
        (127.51, None),
    ] {
        let fundamental = 440.0 * 2_f64.powf((fractional - 69.0) / 12.0);
        let analysis =
            HarmonicAnalysis::from_frequency(fundamental, options(440.0, false, 1)).unwrap();
        let midi = analysis.series[0]
            .midi
            .as_ref()
            .unwrap()
            .as_ref()
            .map(|projection| projection.number);
        assert_eq!(midi, expected);
        verify(&analysis, fundamental, 440.0, true);
    }
    let full =
        HarmonicAnalysis::from_frequency(110.0, options(440.0, false, MAX_PARTIALS)).unwrap();
    assert_eq!(full.series.len(), MAX_PARTIALS as usize);
    assert_eq!(full.series.last().unwrap().partial, MAX_PARTIALS);
    println!("S1/S2/S3 comparison pass: A2/C2 full fixtures, alternate tuning, raw invariance, independent MIDI and range rounding");
}
fn validation() {
    for bad in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(HarmonicAnalysis::from_frequency(bad, HarmonicOptions::default()).is_err());
        assert!(HarmonicAnalysis::from_frequency(110.0, options(bad, false, 1)).is_err());
        assert!(HarmonicAnalysis::from_note("A2", options(bad, false, 1)).is_err());
    }
    for count in [0, MAX_PARTIALS + 1, u32::MAX] {
        assert!(HarmonicAnalysis::from_frequency(110.0, options(440.0, false, count)).is_err());
    }
    assert!(HarmonicAnalysis::from_frequency(f64::MAX, options(440.0, false, 2)).is_err());
    println!("S4 typed validation pass; no partial result on invalid model input");
}
fn main() {
    registration();
    comparisons();
    validation();
    println!("Independent M2 public oracle passed");
}
