use music_comp_mt::note::{parse_midi_pitch, parse_registered_note, Note, NoteError, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for (text, name, octave, class, sound, midi, written) in [
        ("B3", "B", 3, 11, 59, Ok(59), Some(3)),
        ("Cb4", "Cb", 4, 11, 59, Ok(59), Some(4)),
        ("C♭4", "C♭", 4, 11, 59, Ok(59), Some(4)),
        ("F4", "F", 4, 5, 65, Ok(65), Some(4)),
        ("B#3", "B#", 3, 0, 60, Ok(60), Some(3)),
        ("B♯3", "B♯", 3, 0, 60, Ok(60), Some(3)),
        ("C4", "C", 4, 0, 60, Ok(60), Some(4)),
        ("B♯2", "B♯", 2, 0, 48, Ok(48), Some(2)),
        ("C-1", "C", -1, 0, 0, Ok(0), None),
        ("G9", "G", 9, 7, 127, Ok(127), Some(9)),
        (
            "Cb-1",
            "Cb",
            -1,
            11,
            -1,
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: -1,
            }),
            None,
        ),
        (
            "G#9",
            "G#",
            9,
            8,
            128,
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 128,
            }),
            Some(9),
        ),
        (
            "C256",
            "C",
            256,
            0,
            3084,
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 3084,
            }),
            None,
        ),
    ] {
        let registered = parse_registered_note(text)?;
        let pitch: Pitch = registered.name.parse()?;
        assert_eq!(registered.name, name);
        assert_eq!(registered.octave, octave);
        assert_eq!(registered.absolute_semitones, sound);
        assert_eq!(pitch.as_u8(), class);
        assert_eq!(parse_midi_pitch(text), midi);
        let note = u8::try_from(registered.octave).map(|octave| Note::new(pitch, octave));
        assert_eq!(note.as_ref().ok().map(|note| note.octave), written);
        if let Ok(note) = note {
            assert_eq!(i32::from(note.absolute_semitones()), sound);
        }
        println!("{text} {octave} {sound}");
    }
    for text in ["C32768", "C-32769", "H4"] {
        assert_eq!(parse_registered_note(text), Err(NoteError::InvalidPitch));
        assert_eq!(parse_midi_pitch(text), Err(NoteError::InvalidPitch));
    }
    Ok(())
}
