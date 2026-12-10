use music_comp_mt::note::{Note, NoteLetter, Notes, Pitch};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleError, ScaleType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut scale = Scale::new(ScaleType::Diatonic, Pitch::new(NoteLetter::C, 1), 4,
        Some(Mode::Ionian), Direction::Ascending)?;
    let before = scale.clone();
    assert!(matches!(scale.set_pattern(ScaleType::Diatonic,
        Some(Mode::PentatonicMajor), Direction::Descending),
        Err(ScaleError::IncompatibleMode { .. })));
    assert_eq!(scale, before);
    let notes = scale.notes()?;
    assert_eq!(notes[6], Note::new(Pitch::new(NoteLetter::B, 1), 4));
    assert_eq!(notes[6].absolute_semitones(), 72);
    assert_eq!(scale.pitch_classes_in_traversal_order(), [1, 3, 5, 6, 8, 10, 0, 1]);
    scale.set_octave(u8::MAX);
    assert!(scale.notes().is_err());
    assert_eq!(scale.pitch_classes_in_traversal_order().len(), 8);
    Ok(())
}
