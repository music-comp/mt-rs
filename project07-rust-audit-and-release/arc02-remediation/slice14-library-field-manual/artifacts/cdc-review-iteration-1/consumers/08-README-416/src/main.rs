use std::error::Error;
use music_comp_mt::note::{Note, NoteLetter::{C, D}, Pitch};
use music_comp_mt::voice_leading::{minimal_movement, VoiceLeadingError};

fn main() -> Result<(), Box<dyn Error>> {
    let from = [Note::new(Pitch::new(C, 0), 4), Note::new(Pitch::new(C, 1), 4)];
    let to = [Note::new(Pitch::new(D, 1), 4), Note::new(Pitch::new(D, 0), 4)];
    let result = minimal_movement(&from, &to)?;
    let total: u64 = result.total_distance;
    let first_movement: i16 = result.movements[0].semitones;
    assert_eq!(total, 4);
    assert_eq!(first_movement, 2);
    assert_eq!(result.movements[0].to, to[1]);
    assert_eq!(result.movements[1].to, to[0]);
    assert!(matches!(minimal_movement(&from, &to[..1]),
        Err(VoiceLeadingError::LengthMismatch { from: 2, to: 1 })));
    Ok(())
}
