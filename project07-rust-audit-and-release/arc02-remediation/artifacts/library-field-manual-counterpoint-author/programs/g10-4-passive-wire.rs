use music_comp_mt::counterpoint::{CounterpointResult, Violation};
use music_comp_mt::figured_bass::{realize, Figure, FiguredBassError, Realization};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let figure = Figure { interval: 3, accidental: 1 };
    assert_eq!(serde_json::to_value(&figure)?, json!({"interval":3,"accidental":1}));
    let invalid: Figure = serde_json::from_value(json!({"interval":0,"accidental":0}))?;
    let bass = Note::new(Pitch::new(NoteLetter::C, 0), 3);
    assert!(matches!(
        realize(&[bass], &[vec![invalid]], Pitch::new(NoteLetter::C, 0), Mode::Ionian),
        Err(FiguredBassError::InvalidInterval { bass_index: 0, figure_index: 0, interval: 0 })
    ));
    let report_wire = json!({
        "bass":{"pitch":{"letter":"C","accidental":0},"octave":3},
        "upper_voices":[{"pitch":{"letter":"B","accidental":0},"octave":2}]
    });
    let realization: Realization = serde_json::from_value(report_wire.clone())?;
    assert_eq!(serde_json::to_value(&realization)?, report_wire);
    assert!(realization.upper_voices[0].absolute_semitones() < realization.bass.absolute_semitones());

    let violation = Violation { position: 2, rule: "closing".into(), description: "example".into() };
    assert_eq!(serde_json::to_value(&violation)?, json!({"position":2,"rule":"closing","description":"example"}));
    let unchecked = json!({"valid":true,"violations":[{"position":999,"rule":"custom","description":"external"}]});
    let mut report: CounterpointResult = serde_json::from_value(unchecked.clone())?;
    assert_eq!(serde_json::to_value(&report)?, unchecked);
    assert!(report.valid && !report.violations.is_empty());
    report.valid = false;
    assert!(!report.valid);
    Ok(())
}
