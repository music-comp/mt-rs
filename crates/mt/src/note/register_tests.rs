use super::*;

// Musical letter positions in a natural octave. The exhaustive checks consume
// the provider, so they share its arithmetic with the implementation.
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
    let octaves = CyclicSet::new(12, [0]).unwrap();
    let scale = PeriodicScale::new(&octaves, 12).unwrap();
    for (letter, natural) in LETTERS {
        for accidental in i8::MIN..=i8::MAX {
            let pitch = Pitch::new(letter, accidental);
            let offset = integrate(i64::from(natural), [i64::from(accidental)]).unwrap()[0];
            assert_eq!(u32::from(pitch.as_u8()), translate_semitones(0, offset).1);
            for octave in u8::MIN..=u8::MAX {
                let c = scale.shift(12, i64::from(octave)).unwrap().coordinate;
                let expected = i32::try_from(integrate(c, [offset]).unwrap()[0]).unwrap();
                let note = Note::new(pitch, octave);
                assert_eq!(i32::from(note.absolute_semitones()), expected);
                assert_eq!(note_from_spelling_and_absolute(pitch, expected), Ok(note));
                let mismatch =
                    i32::try_from(integrate(i64::from(expected), [1]).unwrap()[0]).unwrap();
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
            let offset = i32::try_from(offset).unwrap();
            let outside_c = scale.shift(12, 256).unwrap().coordinate;
            let outside =
                i32::try_from(integrate(outside_c, [i64::from(offset)]).unwrap()[0]).unwrap();
            for target in [offset, outside, i32::MIN, i32::MAX] {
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
