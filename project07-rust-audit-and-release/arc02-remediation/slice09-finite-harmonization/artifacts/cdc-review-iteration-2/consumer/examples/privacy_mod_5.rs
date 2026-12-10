fn main(){
use music_comp_mt::harmonize::{Harmonization, HarmonizationError};
let error = Harmonization::new(vec![]).unwrap_err();
match error {
    HarmonizationError::EmptyProgression => {}
    HarmonizationError::Projection { .. } => {}
    HarmonizationError::NotOthChord { .. } => {}
    HarmonizationError::MovementOverflow { .. } => {}
}
}
