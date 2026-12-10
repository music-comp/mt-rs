use music_comp_mt::note::{Note, NoteError, NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c4 = Note::new(Pitch::new(NoteLetter::C, 0), 4);
    assert_eq!(c4.midi_pitch()?, 60);
    let high = Note::new(Pitch::new(NoteLetter::C, 0), 10);
    assert_eq!(high.absolute_semitones(), 132);
    assert!(matches!(high.midi_pitch(),
        Err(NoteError::MidiPitchOutOfRange { absolute_semitones: 132 })));
    assert_eq!(high.octave, 10);
    Ok(())
}
