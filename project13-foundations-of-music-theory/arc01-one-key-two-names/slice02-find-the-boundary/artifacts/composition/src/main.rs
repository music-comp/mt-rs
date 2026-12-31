use music_comp_mt::{
    note::{
        midi_name, parse_midi_pitch, parse_registered_note, Note, NoteError, NoteLetter, Pitch,
    },
    scale::Direction,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        ("B3", "B", NoteLetter::B, 0, 3, 11, 59, Some(59), Some(3)),
        ("Cb4", "Cb", NoteLetter::C, -1, 4, 11, 59, Some(59), Some(4)),
        ("C♭4", "C♭", NoteLetter::C, -1, 4, 11, 59, Some(59), Some(4)),
        ("F4", "F", NoteLetter::F, 0, 4, 5, 65, Some(65), Some(4)),
        ("B#3", "B#", NoteLetter::B, 1, 3, 0, 60, Some(60), Some(3)),
        ("B♯3", "B♯", NoteLetter::B, 1, 3, 0, 60, Some(60), Some(3)),
        ("B#2", "B#", NoteLetter::B, 1, 2, 0, 48, Some(48), Some(2)),
        ("C4", "C", NoteLetter::C, 0, 4, 0, 60, Some(60), Some(4)),
        ("C-1", "C", NoteLetter::C, 0, -1, 0, 0, Some(0), None),
        ("G9", "G", NoteLetter::G, 0, 9, 7, 127, Some(127), Some(9)),
        ("Cb-1", "Cb", NoteLetter::C, -1, -1, 11, -1, None, None),
        ("G#9", "G#", NoteLetter::G, 1, 9, 8, 128, None, Some(9)),
        ("C256", "C", NoteLetter::C, 0, 256, 0, 3084, None, None),
        (
            "C32767",
            "C",
            NoteLetter::C,
            0,
            32767,
            0,
            393216,
            None,
            None,
        ),
        (
            "C-32768",
            "C",
            NoteLetter::C,
            0,
            -32768,
            0,
            -393204,
            None,
            None,
        ),
    ];
    for (text, token, letter, alteration, octave, class, sound, midi, note_octave) in cases {
        let registered = parse_registered_note(text)?;
        let pitch: Pitch = registered.name.parse()?;
        assert_eq!(registered.name, token, "{text}");
        assert_eq!(pitch, Pitch::new(letter, alteration), "{text}");
        assert_eq!(registered.octave, octave, "{text}");
        assert_eq!(registered.absolute_semitones, sound, "{text}");
        assert_eq!(pitch.as_u8(), class, "{text}");

        let written = u8::try_from(registered.octave).map(|octave| Note::new(pitch, octave));
        assert_eq!(
            written.as_ref().ok().map(|note| note.octave),
            note_octave,
            "{text}"
        );
        let expected_midi = midi.ok_or(NoteError::MidiPitchOutOfRange {
            absolute_semitones: sound,
        });
        assert_eq!(parse_midi_pitch(text), expected_midi, "{text}");
        if let Ok(note) = &written {
            assert_eq!(i32::from(note.absolute_semitones()), sound, "{text}");
            assert_eq!(note.pitch, pitch, "{text}");
            #[cfg(feature = "midi")]
            assert_eq!(note.midi_pitch(), expected_midi, "{text}");
        }
        println!("{text} token={token} octave={octave} class={class} sound={sound} Note={note_octave:?} MIDI={midi:?}");
    }

    let b = parse_registered_note("B3")?;
    let cb = parse_registered_note("Cb4")?;
    let unicode_cb = parse_registered_note("C♭4")?;
    assert_ne!(cb, unicode_cb);
    assert_eq!(cb.name.parse::<Pitch>()?, unicode_cb.name.parse::<Pitch>()?);
    assert_eq!(b.absolute_semitones, cb.absolute_semitones);
    assert!(b.name.parse::<Pitch>()?.is_enharmonic_to(&cb.name.parse()?));
    let low_b_sharp = parse_registered_note("B#2")?;
    let c = parse_registered_note("C4")?;
    assert!(low_b_sharp
        .name
        .parse::<Pitch>()?
        .is_enharmonic_to(&c.name.parse()?));
    assert_ne!(low_b_sharp.absolute_semitones, c.absolute_semitones);

    for text in ["C", "H4", "C32768", "C-32769"] {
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
    assert!(Pitch::try_parse("C").is_some());
    assert_eq!(parse_registered_note(" C♭4 ")?.name, "C♭");
    assert_eq!(midi_name(59)?, "B3");
    assert_eq!(midi_name(61)?, "C♯4");
    let sharp = parse_registered_note(&midi_name(61)?)?;
    let flat = Pitch::from_u8_with_direction(61, Direction::Descending);
    assert_eq!(flat.to_string(), "Db");
    let flat_note = Note::new(flat, u8::try_from(sharp.octave)?);
    assert_eq!(flat_note.absolute_semitones(), 61);
    assert_eq!(format!("{}{}", flat_note.pitch, flat_note.octave), "Db4");
    println!(
        "All composition checks passed. midi feature enabled = {}",
        cfg!(feature = "midi")
    );
    Ok(())
}
