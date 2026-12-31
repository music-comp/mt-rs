use music_comp_mt::note::{
    midi_name, parse_midi_pitch, parse_registered_note, Note, NoteError, NoteLetter, Pitch,
};
use music_comp_mt::scale::Direction;

#[test]
fn entered_names_spelling_and_sound() -> Result<(), Box<dyn std::error::Error>> {
    for (text, name, letter, accidental, octave, class, sound, midi) in [
        ("B3", "B", NoteLetter::B, 0, 3, 11, 59, 59),
        ("Cb4", "Cb", NoteLetter::C, -1, 4, 11, 59, 59),
        ("C♭4", "C♭", NoteLetter::C, -1, 4, 11, 59, 59),
        ("F4", "F", NoteLetter::F, 0, 4, 5, 65, 65),
        ("B#3", "B#", NoteLetter::B, 1, 3, 0, 60, 60),
        ("B♯3", "B♯", NoteLetter::B, 1, 3, 0, 60, 60),
        ("C4", "C", NoteLetter::C, 0, 4, 0, 60, 60),
    ] {
        let registered = parse_registered_note(text)?;
        let pitch: Pitch = registered.name.parse()?;
        assert_eq!(registered.name, name);
        assert_eq!(pitch, Pitch::new(letter, accidental));
        assert_eq!(registered.octave, octave);
        assert_eq!(pitch.as_u8(), class);
        assert_eq!(registered.absolute_semitones, sound);
        assert_eq!(parse_midi_pitch(text)?, midi);
        let note = Note::new(pitch, u8::try_from(octave)?);
        assert_eq!(i32::from(note.absolute_semitones()), sound);
        #[cfg(feature = "midi")]
        assert_eq!(note.midi_pitch()?, midi);
    }
    Ok(())
}

#[test]
fn lexical_structural_and_sound_equality() -> Result<(), Box<dyn std::error::Error>> {
    let ascii = parse_registered_note(" Cb4 ")?;
    let unicode = parse_registered_note("C♭4")?;
    let b = parse_registered_note("B3")?;
    assert_eq!(ascii.name, "Cb");
    assert_ne!(ascii, unicode);
    let ascii_pitch: Pitch = ascii.name.parse()?;
    let unicode_pitch: Pitch = unicode.name.parse()?;
    let b_pitch: Pitch = b.name.parse()?;
    assert_eq!(ascii_pitch, unicode_pitch);
    assert_ne!(b_pitch, unicode_pitch);
    assert!(b_pitch.is_enharmonic_to(&unicode_pitch));
    assert_eq!(b.absolute_semitones, unicode.absolute_semitones);
    assert_eq!(midi_name(59)?, "B3");
    assert_eq!(midi_name(61)?, "C♯4");
    let sharp = parse_registered_note(&midi_name(61)?)?;
    let flat = Pitch::from_u8_with_direction(61, Direction::Descending);
    assert_eq!(flat, Pitch::new(NoteLetter::D, -1));
    let flat_note = Note::new(flat, 4);
    assert_eq!(flat_note.to_string(), "Db");
    assert_eq!(
        i32::from(flat_note.absolute_semitones()),
        sharp.absolute_semitones
    );
    Ok(())
}

#[test]
fn pitch_aliases_and_accidental_limits() {
    for token in ["C#", "Cs", "CS", "C♯"] {
        assert_eq!(Pitch::try_parse(token), Some(Pitch::new(NoteLetter::C, 1)));
    }
    for token in ["Cx", "C𝄪", "C##"] {
        assert_eq!(Pitch::try_parse(token), Some(Pitch::new(NoteLetter::C, 2)));
    }
    assert_eq!(
        Pitch::try_parse(&format!("C{}", "b".repeat(128))),
        Some(Pitch::new(NoteLetter::C, i8::MIN))
    );
    assert!(Pitch::try_parse(&format!("C{}", "#".repeat(128))).is_none());
    assert!(Pitch::try_parse(&format!("C{}", "b".repeat(129))).is_none());
    assert!(Pitch::try_parse("C#b").is_none());
}

#[test]
fn pitch_only_and_malformed_inputs() -> Result<(), Box<dyn std::error::Error>> {
    let c = Pitch::try_parse("C").ok_or(NoteError::InvalidPitch)?;
    assert_eq!(c, Pitch::new(NoteLetter::C, 0));
    assert!(Pitch::try_parse(" C ").is_none());
    assert_eq!(parse_registered_note("C"), Err(NoteError::InvalidPitch));
    assert_eq!(parse_midi_pitch("C"), Err(NoteError::InvalidPitch));
    assert_eq!(parse_registered_note("H4"), Err(NoteError::InvalidPitch));
    assert_eq!(parse_midi_pitch("H4"), Err(NoteError::InvalidPitch));
    assert_eq!(parse_midi_pitch("C4")?, 60);
    assert_eq!(Note::new(c, 4).to_string(), "C");
    Ok(())
}

#[test]
fn register_midi_and_written_note_boundaries() -> Result<(), Box<dyn std::error::Error>> {
    for (text, name, octave, class, sound, midi, note_octave) in [
        ("B♯2", "B♯", 2, 0, 48, Ok(48), Some(2)),
        ("B♯3", "B♯", 3, 0, 60, Ok(60), Some(3)),
        ("C4", "C", 4, 0, 60, Ok(60), Some(4)),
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
        assert_eq!(registered.name, name, "{text}");
        assert_eq!(registered.octave, octave, "{text}");
        assert_eq!(pitch.as_u8(), class, "{text}");
        assert_eq!(registered.absolute_semitones, sound, "{text}");
        assert_eq!(parse_midi_pitch(text), midi, "{text}");
        let note = u8::try_from(registered.octave).map(|octave| Note::new(pitch, octave));
        assert_eq!(
            note.as_ref().ok().map(|note| note.octave),
            note_octave,
            "{text}"
        );
        if let Ok(note) = note {
            assert_eq!(i32::from(note.absolute_semitones()), sound, "{text}");
            #[cfg(feature = "midi")]
            assert_eq!(note.midi_pitch(), midi, "{text}");
        }
    }
    Ok(())
}

#[test]
fn signed_parser_limits_are_invalid_pitch() -> Result<(), Box<dyn std::error::Error>> {
    for text in ["C32768", "C-32769", "H4"] {
        assert_eq!(
            parse_registered_note(text),
            Err(NoteError::InvalidPitch),
            "{text}"
        );
        assert_eq!(
            parse_midi_pitch(text),
            Err(NoteError::InvalidPitch),
            "{text}"
        );
    }
    for (text, sound) in [("C32767", 393216), ("C-32768", -393204)] {
        let registered = parse_registered_note(text)?;
        assert_eq!(registered.absolute_semitones, sound, "{text}");
        assert_eq!(
            parse_midi_pitch(text),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: sound
            })
        );
    }
    Ok(())
}
