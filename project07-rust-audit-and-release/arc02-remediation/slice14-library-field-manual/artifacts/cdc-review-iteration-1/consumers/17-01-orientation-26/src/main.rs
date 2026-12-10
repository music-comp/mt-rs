use music_comp_mt::note::{parse_midi_pitch, Note, NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let written_c_flat = Note::new(Pitch::new(NoteLetter::C, -1), 4);
    let written_b = Note::new(Pitch::new(NoteLetter::B, 0), 3);
    assert_ne!(written_c_flat, written_b);
    assert_eq!(written_c_flat.absolute_semitones(), 59);
    assert_eq!(written_c_flat.absolute_semitones(), written_b.absolute_semitones());
    assert_eq!(parse_midi_pitch("C-1")?, 0);
    assert_eq!(parse_midi_pitch("C4")?, 60);
    Ok(())
}
