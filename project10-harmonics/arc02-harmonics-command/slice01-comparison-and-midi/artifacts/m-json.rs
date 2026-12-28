//! Independent JSON v1 checks against the public Serialize implementation.
use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions};
use serde_json::{json, Value};
fn options(reference_pitch: f64, with_midi: bool) -> HarmonicOptions {
    HarmonicOptions {
        max_partial: 1,
        reference_pitch,
        with_midi,
    }
}
fn value(analysis: &HarmonicAnalysis) -> Value {
    let text = serde_json::to_string(analysis).unwrap();
    serde_json::from_str(&text).unwrap()
}
fn main() {
    let sample = HarmonicAnalysis::from_note("A2", options(440.0, false)).unwrap();
    assert_eq!(
        value(&sample),
        json!({
            "metadata": {
                "schema_version": 1,
                "fundamental": {"name": "A", "octave": 2, "frequency_hz": 110.0},
                "tuning": {"reference_note": "A4", "reference_frequency_hz": 440.0, "temperament": "12-edo"},
                "max_partial": 1,
                "midi_included": true
            },
            "series": [{
                "partial": 1, "frequency_hz": 110.0,
                "reduced_ratio": {"numerator": 1, "denominator": 1},
                "note": {"name": "A", "octave": 2, "frequency_hz": 110.0},
                "midi": {"number": 45, "name": "A2", "deviation_cents": 0.0},
                "deviation_cents": 0.0
            }]
        })
    );
    let disabled = value(&HarmonicAnalysis::from_frequency(110.0, options(415.0, false)).unwrap());
    assert_eq!(
        disabled["metadata"]["fundamental"],
        json!({"frequency_hz": 110.0})
    );
    assert_eq!(disabled["metadata"]["midi_included"], false);
    assert!(disabled["series"][0].get("midi").is_none());
    let unavailable = value(&HarmonicAnalysis::from_note("C-2", options(440.0, false)).unwrap());
    assert_eq!(unavailable["metadata"]["midi_included"], true);
    assert_eq!(unavailable["series"][0].get("midi"), Some(&Value::Null));
    assert_eq!(unavailable["series"][0]["note"]["octave"], -2);
    let forced = value(&HarmonicAnalysis::from_note("A4", options(415.0, true)).unwrap());
    assert_eq!(forced["series"][0]["midi"]["number"], 68);
    assert_eq!(forced["series"][0]["midi"]["name"], "G♯4");
    assert_eq!(forced["series"][0]["deviation_cents"], 0.0);
    assert!(
        (forced["series"][0]["midi"]["deviation_cents"]
            .as_f64()
            .unwrap()
            + 1.270624748447)
            .abs()
            < 1e-8
    );
    for (name, spelling, octave) in [("Bb-1", "Bb", -1), ("B♭-1", "B♭", -1), ("B#3", "B#", 3)] {
        let parsed = value(&HarmonicAnalysis::from_note(name, options(440.0, false)).unwrap());
        assert_eq!(parsed["metadata"]["fundamental"]["name"], spelling);
        assert_eq!(parsed["metadata"]["fundamental"]["octave"], octave);
    }
    let precise_hz = 110.00000000000003;
    let analysis = HarmonicAnalysis::from_frequency(precise_hz, options(440.0, false)).unwrap();
    let text = serde_json::to_string(&analysis).unwrap();
    // Rust's correctly rounded parser checks the emitted numeric tokens.
    // serde_json's default parser can differ by one ULP without float_roundtrip.
    for tail in text.split("\"frequency_hz\":").skip(1).take(2) {
        let number = tail
            .split([',', '}'])
            .next()
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert_eq!(number, precise_hz, "serialized physical frequency: {text}");
    }
    println!("Independent JSON v1 oracle passed: exact schema, omissions, null, Unicode, signed octave, distinct residuals and round-trip precision");
}
