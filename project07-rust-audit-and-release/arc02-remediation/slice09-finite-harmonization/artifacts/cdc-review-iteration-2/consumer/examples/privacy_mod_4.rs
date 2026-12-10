fn main(){
use music_comp_mt::harmonize::{harmonize_melody, HarmonizeError, HarmonizeOptions, MelodyInput};
let error = harmonize_melody(MelodyInput::PitchClasses(vec![]), HarmonizeOptions::default()).unwrap_err();
match error {
    HarmonizeError::EmptyMelody => {}
    HarmonizeError::InvalidPitchClass(_) => {}
    HarmonizeError::InvalidMidiPitch { .. } => {}
    HarmonizeError::TargetMidiOutOfRange { .. } => {}
    HarmonizeError::CandidatePitchClassMismatch { .. } => {}
    HarmonizeError::QuintalOperation { .. } => {}
    HarmonizeError::QuartalOperation { .. } => {}
    HarmonizeError::InvalidHarmonization { .. } => {}
    HarmonizeError::NoCandidatesForPosition { .. } => {}
}
}
