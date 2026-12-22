use super::*;

// Independent integer oracle: letter positions in a natural major octave.
const LETTERS: [(NoteLetter, i32); 7] = [
    (NoteLetter::C, 0),
    (NoteLetter::D, 2),
    (NoteLetter::E, 4),
    (NoteLetter::F, 5),
    (NoteLetter::G, 7),
    (NoteLetter::A, 9),
    (NoteLetter::B, 11),
];

#[test]
fn exhaustive_written_register_and_spelling() {
    for (letter, natural) in LETTERS {
        for accidental in i8::MIN..=i8::MAX {
            let pitch = Pitch::new(letter, accidental);
            let offset = natural + i32::from(accidental);
            assert_eq!(i32::from(pitch.as_u8()), offset.rem_euclid(12));
            for octave in u8::MIN..=u8::MAX {
                let expected = 12 * (i32::from(octave) + 1) + offset;
                let note = Note::new(pitch, octave);
                assert_eq!(i32::from(note.absolute_semitones()), expected);
                assert_eq!(note_from_spelling_and_absolute(pitch, expected), Ok(note));
                let mismatch = expected + 1;
                assert_eq!(
                    note_from_spelling_and_absolute(pitch, mismatch),
                    Err(NoteError::UnrepresentableNote {
                        pitch,
                        absolute_semitones: mismatch
                    })
                );
                #[cfg(feature = "midi")]
                assert_eq!(
                    Note::new(pitch, octave).midi_pitch(),
                    if (0..=127).contains(&expected) {
                        Ok(expected as u8)
                    } else {
                        Err(NoteError::MidiPitchOutOfRange {
                            absolute_semitones: expected,
                        })
                    }
                );
            }
            for target in [offset, 12 * 257 + offset, i32::MIN, i32::MAX] {
                assert_eq!(
                    note_from_spelling_and_absolute(pitch, target),
                    Err(NoteError::UnrepresentableNote {
                        pitch,
                        absolute_semitones: target
                    })
                );
            }
        }
    }
}

#[test]
fn register_seams_parser_and_rhythm() {
    let b_sharp = Pitch::new(NoteLetter::B, 1);
    let c_flat = Pitch::new(NoteLetter::C, -1);
    assert_eq!(Note::new(b_sharp, 3).absolute_semitones(), 60);
    assert_eq!(Note::new(c_flat, 4).absolute_semitones(), 59);
    assert_eq!(
        note_from_spelling_and_absolute(b_sharp, 60),
        Ok(Note::new(b_sharp, 3))
    );
    assert_eq!(
        note_from_spelling_and_absolute(c_flat, 59),
        Ok(Note::new(c_flat, 4))
    );
    for (text, expected) in [
        (
            "B-2",
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: -1,
            }),
        ),
        ("C-1", Ok(0)),
        ("G9", Ok(127)),
        (
            "G#9",
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 128,
            }),
        ),
        ("B#3", Ok(60)),
        ("Cb4", Ok(59)),
        (
            "C32767",
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 393216,
            }),
        ),
        (
            "C-32768",
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: -393204,
            }),
        ),
    ] {
        assert_eq!(parse_midi_pitch(text), expected, "{text}");
    }
    for text in ["", "C", "H4", "4C", "C32768", "C-32769", "C--1", "C4x"] {
        assert_eq!(
            parse_midi_pitch(text),
            Err(NoteError::InvalidPitch),
            "{text}"
        );
    }
    // The same public operation moves a rhythm pulse across a 16-pulse boundary.
    assert_eq!(translate_with_carry(16, 1, -3), Ok((-1, 14)));
}
