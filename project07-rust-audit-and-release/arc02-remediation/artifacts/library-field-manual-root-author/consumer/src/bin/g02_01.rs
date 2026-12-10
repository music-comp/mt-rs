use music_comp_mt::note::{parse_midi_pitch, Note, NoteError, NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cb4 = Note::new(Pitch::new(NoteLetter::C, -1), 4);
    let b3 = Note::new(Pitch::new(NoteLetter::B, 0), 3);
    let b4 = Note::new(Pitch::new(NoteLetter::B, 0), 4);
    let bs4 = Note::new(Pitch::new(NoteLetter::B, 1), 4);
    let c5 = Note::new(Pitch::new(NoteLetter::C, 0), 5);
    assert_ne!(cb4, b3);
    assert!(cb4.pitch.is_enharmonic_to(&b3.pitch));
    assert_eq!((cb4.absolute_semitones(), b3.absolute_semitones()), (59, 59));
    assert_eq!(b4.absolute_semitones() - cb4.absolute_semitones(), 12);
    assert_eq!((bs4.absolute_semitones(), c5.absolute_semitones()), (72, 72));
    assert_eq!(cb4.to_string(), "Cb"); // Display deliberately omits octave.
    assert_eq!(parse_midi_pitch("C-1")?, 0);
    assert_eq!(parse_midi_pitch("B#3")?, 60);
    assert!(matches!(parse_midi_pitch("Cb-1"),
        Err(NoteError::MidiPitchOutOfRange { absolute_semitones: -1 })));
    assert!(matches!(parse_midi_pitch("H4"), Err(NoteError::InvalidPitch)));
    Ok(())
}
