use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::voice_leading::{minimal_movement, VoiceLeadingError};

fn note(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let from = [note(NoteLetter::G, 0, 4), note(NoteLetter::C, 0, 4), note(NoteLetter::E, 0, 4)];
    let to = [note(NoteLetter::F, 0, 4), note(NoteLetter::A, 0, 4), note(NoteLetter::C, 0, 4)];
    let result = minimal_movement(&from, &to)?;
    assert_eq!(result.total_distance, 3);
    assert_eq!(result.movements.iter().map(|m| m.semitones).collect::<Vec<_>>(), [2, 0, 1]);
    assert_eq!(result.movements[0].from, from[0]);
    assert_eq!(result.movements[0].to, to[1]);
    assert_eq!(result.movements[1].to, to[2]);
    assert_eq!(result.movements[2].to, to[0]);

    let equal_from = [note(NoteLetter::C, 1, 4), note(NoteLetter::D, -1, 4)];
    let equal_to = [note(NoteLetter::D, -1, 4), note(NoteLetter::C, 1, 4)];
    let tied = minimal_movement(&equal_from, &equal_to)?;
    assert_eq!(tied.total_distance, 0);
    assert_eq!(tied.movements[0].to, equal_to[0]);
    assert_eq!(tied.movements[1].to, equal_to[1]);
    assert_eq!(minimal_movement(&[], &[])?.total_distance, 0);
    assert_eq!(minimal_movement(&from, &to[..2]), Err(VoiceLeadingError::LengthMismatch { from: 3, to: 2 }));
    Ok(())
}
