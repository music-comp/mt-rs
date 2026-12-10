use music_comp_mt::harmonize::{Harmonization, HarmonizationError, HarmonizeError};
use music_comp_mt::quintal::QuintalError;
use std::error::Error;

fn main() {
    let valid = r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]},{"pitches":[48,55,62,69]}],"per_step_movements":[8,8],"total_movement":16}"#;
    let value: Harmonization = serde_json::from_str(valid).unwrap();
    assert_eq!(value.per_step_movements(), &[8, 8]);
    assert_eq!(serde_json::to_string(&value).unwrap(), valid);
    let forged = valid.replace("[8,8]", "[7,9]");
    assert!(serde_json::from_str::<Harmonization>(&forged).is_err());

    let diagnostic = HarmonizeError::InvalidHarmonization {
        source: HarmonizationError::Projection { position: 4, source: QuintalError::DuplicatePitchClasses }
    };
    let json = serde_json::to_string(&diagnostic).unwrap();
    let decoded: HarmonizeError = serde_json::from_str(&json).unwrap();
    let result_error = decoded.source().unwrap().downcast_ref::<HarmonizationError>().unwrap();
    assert!(matches!(result_error, HarmonizationError::Projection { position: 4, source: QuintalError::DuplicatePitchClasses }));
    assert!(result_error.source().unwrap().is::<QuintalError>());
}
