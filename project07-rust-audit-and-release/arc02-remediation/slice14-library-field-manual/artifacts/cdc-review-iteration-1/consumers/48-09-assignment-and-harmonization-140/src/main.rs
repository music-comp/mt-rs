use music_comp_mt::harmonize::{Harmonization, HarmonizationError, HarmonizeError};
use music_comp_mt::quintal::QuintalError;
use std::error::Error;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let valid = r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]},{"pitches":[48,55,62,69]}],"per_step_movements":[8,8],"total_movement":16}"#;
    let value: Harmonization = serde_json::from_str(valid)?;
    assert_eq!(value.per_step_movements(), &[8, 8]);
    assert_eq!(serde_json::to_string(&value)?, valid);
    let forged = valid.replace("[8,8]", "[7,9]");
    assert!(serde_json::from_str::<Harmonization>(&forged).is_err());

    let diagnostic = HarmonizeError::InvalidHarmonization {
        source: HarmonizationError::Projection { position: 4, source: QuintalError::DuplicatePitchClasses }
    };
    let json = serde_json::to_string(&diagnostic)?;
    let decoded: HarmonizeError = serde_json::from_str(&json)?;
    let result_error = decoded.source().ok_or("missing outer source")?.downcast_ref::<HarmonizationError>().ok_or("wrong result-error source type")?;
    assert!(matches!(result_error, HarmonizationError::Projection { position: 4, source: QuintalError::DuplicatePitchClasses }));
    assert!(result_error.source().ok_or("missing projection source")?.is::<QuintalError>());
    Ok(())
}
