extern crate music_comp_mt as theory;
use theory::interval::{Interval, Number, Quality, Step};
use theory::note::{Note, NoteLetter, Pitch};
use theory::scale::Direction;
use NoteLetter::*;

#[cfg(test)]
mod test_note {
    use super::*;

    #[test]
    fn test_pitch_from_str() {
        let table = vec![
            ("Cb", Pitch::new(C, -1)),
            ("C#", Pitch::new(C, 1)),
            ("C##", Pitch::new(C, 2)),
            ("D", Pitch::new(D, 0)),
            ("Db", Pitch::new(D, -1)),
            ("Dbb", Pitch::new(D, -2)),
            ("Ds", Pitch::new(D, 1)),
            ("E", Pitch::new(E, 0)),
            ("Es", Pitch::new(E, 1)),
            ("Eb", Pitch::new(E, -1)),
            ("F", Pitch::new(F, 0)),
            ("f", Pitch::new(F, 0)),
            ("Fb", Pitch::new(F, -1)),
            ("G", Pitch::new(G, 0)),
            ("Gb", Pitch::new(G, -1)),
            ("Gbb", Pitch::new(G, -2)),
            ("Gs", Pitch::new(G, 1)),
            ("Gs##s𝄪", Pitch::new(G, 6)),
            ("Gs#♯", Pitch::new(G, 3)),
            ("A", Pitch::new(A, 0)),
            ("As", Pitch::new(A, 1)),
            ("Ab", Pitch::new(A, -1)),
            ("B", Pitch::new(B, 0)),
            ("B♯", Pitch::new(B, 1)),
            ("Bb", Pitch::new(B, -1)),
        ];

        for (string, pitch) in table {
            let p = Pitch::try_parse(string).unwrap();
            assert_eq!(p, pitch);
            assert_eq!(string.parse::<Pitch>().unwrap(), pitch);
        }
    }

    #[test]
    fn test_pitch_from_str_err() {
        for string in ["Ca", "Q", "Cb#", "B♯b#"] {
            assert!(Pitch::try_parse(string).is_none());
        }
    }

    #[test]
    fn test_pitch_into_u8() {
        let table = vec![
            (Pitch::new(C, 0), 0),
            (Pitch::new(C, 1), 1),
            (Pitch::new(D, 0), 2),
            (Pitch::new(D, 1), 3),
            (Pitch::new(E, 0), 4),
            (Pitch::new(F, 0), 5),
            (Pitch::new(F, 1), 6),
            (Pitch::new(G, 0), 7),
            (Pitch::new(G, 1), 8),
            (Pitch::new(A, 0), 9),
            (Pitch::new(A, 1), 10),
            (Pitch::new(B, 0), 11),
        ];

        for (pitch, number) in table {
            let n = pitch.as_u8();
            assert_eq!(n, number);
        }
    }

    #[test]
    fn test_pitch_format() {
        assert_eq!(format!("{}", Pitch::new(C, 2)), "C##");
        assert_eq!(format!("{}", Pitch::new(C, -2)), "Cbb");
        assert_eq!(format!("{}", Pitch::new(C, 0)), "C");
    }

    #[test]
    fn test_enharmonic_ascending() {
        let table = vec![
            (0, NoteLetter::C),  // C
            (1, NoteLetter::C),  // C♯
            (2, NoteLetter::D),  // D
            (3, NoteLetter::D),  // D♯
            (4, NoteLetter::E),  // E
            (5, NoteLetter::F),  // F
            (6, NoteLetter::F),  // F♯
            (7, NoteLetter::G),  // G
            (8, NoteLetter::G),  // G♯
            (9, NoteLetter::A),  // A
            (10, NoteLetter::A), // A♯
            (11, NoteLetter::B), // B
        ];

        for (val, expected) in table {
            let pitch = Pitch::from_u8_with_direction(val, Direction::Ascending);
            let expected_pitch = match val % 12 {
                1 => Pitch::new(expected, 1),  // Sharp
                3 => Pitch::new(expected, 1),  // Sharp
                6 => Pitch::new(expected, 1),  // Sharp
                8 => Pitch::new(expected, 1),  // Sharp
                10 => Pitch::new(expected, 1), // Sharp
                _ => Pitch::new(expected, 0),  // Natural
            };
            assert_eq!(
                pitch, expected_pitch,
                "Expected {} but got {} for value {}",
                expected_pitch, pitch, val
            );
        }
    }

    #[test]
    fn test_enharmonic_descending() {
        let table = vec![
            (0, NoteLetter::C),  // C
            (1, NoteLetter::D),  // D♭
            (2, NoteLetter::D),  // D
            (3, NoteLetter::E),  // E♭
            (4, NoteLetter::E),  // E
            (5, NoteLetter::F),  // F
            (6, NoteLetter::G),  // G♭
            (7, NoteLetter::G),  // G
            (8, NoteLetter::A),  // A♭
            (9, NoteLetter::A),  // A
            (10, NoteLetter::B), // B♭
            (11, NoteLetter::B), // B
        ];

        for (val, expected) in table {
            let pitch = Pitch::from_u8_with_direction(val, Direction::Descending);
            let expected_pitch = match val % 12 {
                1 => Pitch::new(expected, -1),  // Flat
                3 => Pitch::new(expected, -1),  // Flat
                6 => Pitch::new(expected, -1),  // Flat
                8 => Pitch::new(expected, -1),  // Flat
                10 => Pitch::new(expected, -1), // Flat
                _ => Pitch::new(expected, 0),   // Natural
            };
            assert_eq!(
                pitch, expected_pitch,
                "Expected {} but got {} for value {}",
                expected_pitch, pitch, val
            );
        }
    }

    #[test]
    fn test_enharmonic_edge_cases() {
        // Test that B♯ and C are enharmonic
        assert_eq!(
            Pitch::new(NoteLetter::B, 1).as_u8() % 12,
            Pitch::new(NoteLetter::C, 0).as_u8()
        );

        // Test that C♭ and B are enharmonic
        assert_eq!(
            Pitch::new(NoteLetter::C, -1).as_u8() % 12,
            Pitch::new(NoteLetter::B, 0).as_u8()
        );

        // Test that E♯ and F are enharmonic
        assert_eq!(
            Pitch::new(NoteLetter::E, 1).as_u8() % 12,
            Pitch::new(NoteLetter::F, 0).as_u8()
        );

        // Test that F♭ and E are enharmonic
        assert_eq!(
            Pitch::new(NoteLetter::F, -1).as_u8() % 12,
            Pitch::new(NoteLetter::E, 0).as_u8()
        );
    }

    #[test]
    fn test_pitch_double_accidentals() {
        // Test that double sharps and double flats work correctly
        let c_double_sharp = Pitch::new(NoteLetter::C, 2);
        assert_eq!(c_double_sharp.as_u8(), 2); // C## = D

        let d_double_flat = Pitch::new(NoteLetter::D, -2);
        assert_eq!(d_double_flat.as_u8(), 0); // Dbb = C

        // Display formatting
        assert_eq!(format!("{}", c_double_sharp), "C##");
        assert_eq!(format!("{}", d_double_flat), "Dbb");
    }

    #[test]
    fn test_extreme_octaves() {
        // Test notes at octave boundaries
        let very_low = Note::new(Pitch::new(NoteLetter::C, 0), 0);
        assert_eq!(very_low.octave, 0);

        let very_high = Note::new(Pitch::new(NoteLetter::C, 0), 127);
        assert_eq!(very_high.octave, 127);

        // Test that intervals work across extreme octaves
        let major_third = Interval::from_semitone(4).unwrap();
        let high_e = major_third.second_note_from(very_high.clone()).unwrap();
        assert_eq!(high_e.pitch, Pitch::new(NoteLetter::E, 0));
        assert_eq!(high_e.octave, 127);
    }

    #[test]
    fn test_multiple_accidentals() {
        // Test triple and quadruple accidentals
        let c_triple_sharp = Pitch::new(NoteLetter::C, 3);
        assert_eq!(c_triple_sharp.as_u8(), 3); // C### = Eb

        let g_triple_flat = Pitch::new(NoteLetter::G, -3);
        assert_eq!(g_triple_flat.as_u8(), 4); // Gbbb = E

        // Test extreme accidentals
        let f_quintuple_sharp = Pitch::new(NoteLetter::F, 5);
        assert_eq!(f_quintuple_sharp.as_u8(), 10); // F##### = Bb
    }

    #[test]
    fn core_sound_contract_all_symbolic_pitch_classes_and_raw_interval_modular_operations() {
        let letters = [C, D, E, F, G, A, B];
        let naturals = [0i16, 2, 4, 5, 7, 9, 11];
        for (letter_index, letter) in letters.into_iter().enumerate() {
            for accidental in i8::MIN..=i8::MAX {
                let pitch = Pitch::new(letter, accidental);
                let expected =
                    (naturals[letter_index] + i16::from(accidental)).rem_euclid(12) as u8;
                assert_eq!(
                    pitch.as_u8(),
                    expected,
                    "{}{} should reduce to pitch class {}",
                    letter,
                    accidental,
                    expected
                );
            }
        }

        for input_pc in 0u8..12 {
            let pitch = Pitch::from_u8(input_pc);
            for raw in 0u8..=u8::MAX {
                let interval = Interval::new(raw, Quality::Major, Number::Third, Some(Step::Half));
                let reduced = raw % 12;
                let expected_up = (input_pc + reduced) % 12;
                let expected_down = (input_pc + 12 - reduced) % 12;
                assert_eq!(pitch.transpose_up(&interval).as_u8(), expected_up);
                assert_eq!(pitch.transpose_down(&interval).as_u8(), expected_down);
                assert_eq!(Pitch::from_interval(pitch, interval).as_u8(), expected_up);
                assert_eq!(
                    Pitch::from_interval_down(pitch, interval).as_u8(),
                    expected_down
                );
                assert_eq!(
                    Pitch::from_interval_with_context(
                        pitch,
                        interval,
                        Some(theory::scale::Mode::Dorian),
                        Direction::Ascending,
                    )
                    .as_u8(),
                    expected_up
                );
                assert_eq!(
                    Pitch::from_interval_down_with_context(
                        pitch,
                        interval,
                        Some(theory::scale::Mode::Dorian),
                        Direction::Descending,
                    )
                    .as_u8(),
                    expected_down
                );

                let expected_simple = if raw <= 12 {
                    raw
                } else if reduced == 0 {
                    12
                } else {
                    reduced
                };
                assert_eq!(interval.simple().semitone_count, expected_simple);
                let expected_inverted = if raw == 12 { 12 } else { (12 - reduced) % 12 };
                assert_eq!(interval.invert().unwrap().semitone_count, expected_inverted);
            }
        }
    }

    #[test]
    fn core_sound_contract_enharmonic_register_and_extreme_accidental_boundaries() {
        let cb4 = Note::new(Pitch::new(NoteLetter::C, -1), 4);
        let b3 = Note::new(Pitch::new(NoteLetter::B, 0), 3);
        let b4 = Note::new(Pitch::new(NoteLetter::B, 0), 4);
        let b_sharp3 = Note::new(Pitch::new(NoteLetter::B, 1), 3);
        let c4 = Note::new(Pitch::new(NoteLetter::C, 0), 4);
        let b_sharp4 = Note::new(Pitch::new(NoteLetter::B, 1), 4);
        let c5 = Note::new(Pitch::new(NoteLetter::C, 0), 5);
        assert_eq!(cb4.absolute_semitones(), 59);
        assert_eq!(b3.absolute_semitones(), 59);
        assert_eq!(b_sharp3.absolute_semitones(), 60);
        assert_eq!(c4.absolute_semitones(), 60);
        assert_eq!(b_sharp4.absolute_semitones(), 72);
        assert_eq!(c5.absolute_semitones(), 72);
        assert_eq!(cb4.pitch.as_u8(), b3.pitch.as_u8());
        assert_ne!(cb4.pitch, b3.pitch);
        assert_eq!(
            i32::from(b4.absolute_semitones()) - i32::from(cb4.absolute_semitones()),
            12
        );
        assert_eq!(
            i32::from(b_sharp4.absolute_semitones()) - i32::from(c4.absolute_semitones()),
            12
        );

        let flat_text = format!("C{}", "b".repeat(128));
        let flat_128 = Pitch::try_parse(&flat_text).unwrap();
        assert_eq!(flat_128.accidental, i8::MIN);
        assert_eq!(flat_128.to_string(), flat_text);
        assert!(Pitch::try_parse(&format!("C{}", "b".repeat(129))).is_none());
        assert!(Pitch::try_parse(&format!("C{}", "#".repeat(128))).is_none());
        assert!(Pitch::try_parse(&format!("C{}", "x".repeat(64))).is_none());
        assert!(Pitch::try_parse("C#b").is_none());
        assert!(Pitch::try_parse("Cb#").is_none());
    }

    #[test]
    fn parser_contract_pitch_matches_are_original_prefixes() {
        use theory::note::NoteError;

        let cases = [
            ("C♯minor", Pitch::new(C, 1), "C♯", 0, 4),
            ("CSminor", Pitch::new(C, 1), "CS", 0, 2),
            ("C𝄪minor", Pitch::new(C, 2), "C𝄪", 0, 5),
            ("C♭major", Pitch::new(C, -1), "C♭", 0, 4),
            ("C#minor", Pitch::new(C, 1), "C#", 0, 2),
            ("Csus2", Pitch::new(C, 1), "Cs", 0, 2),
        ];
        for (input, expected, token, start, end) in cases {
            let (pitch, matched) = Pitch::from_regex(input).unwrap();
            assert_eq!(pitch, expected, "{input}");
            assert_eq!(matched.as_str(), token, "{input}");
            assert_eq!((matched.start(), matched.end()), (start, end), "{input}");
            assert_eq!(&input[matched.start()..matched.end()], token, "{input}");
        }

        for input in ["C#minor", "C♯minor"] {
            assert_eq!(Pitch::try_parse(input), None, "{input}");
            assert_eq!(
                input.parse::<Pitch>(),
                Err(NoteError::InvalidPitch),
                "{input}"
            );
        }
        assert_eq!(
            Pitch::from_regex("C#b").unwrap_err(),
            NoteError::InvalidPitch
        );
        assert_eq!(
            Pitch::from_regex("C♯b").unwrap_err(),
            NoteError::InvalidPitch
        );
        assert_eq!(
            Pitch::from_regex(" C#").unwrap_err(),
            NoteError::InvalidPitch
        );

        let flat_text = format!("C{}", "b".repeat(128));
        let flat_input = format!("{flat_text}tail");
        let (flat, matched) = Pitch::from_regex(&flat_input).unwrap();
        assert_eq!(flat.accidental, i8::MIN);
        assert_eq!(matched.end(), flat_text.len());
        assert_eq!(
            Pitch::from_regex(&format!("{flat_text}#tail")).unwrap_err(),
            NoteError::InvalidPitch
        );
        assert_eq!(
            Pitch::from_regex(&format!("C{}", "b".repeat(129))).unwrap_err(),
            NoteError::InvalidPitch
        );
        assert_eq!(
            Pitch::from_regex(&format!("C{}", "#".repeat(128))).unwrap_err(),
            NoteError::InvalidPitch
        );
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_pitch_serde_round_trip() {
        let pitch = Pitch::new(NoteLetter::C, 1);
        let json = serde_json::to_string(&pitch).unwrap();
        let deserialized: Pitch = serde_json::from_str(&json).unwrap();
        assert_eq!(pitch, deserialized);

        let chord = theory::chord::Chord::new(
            Pitch::from(theory::note::PitchSymbol::G),
            theory::chord::Quality::Dominant,
            theory::chord::Number::Seventh,
        );
        let json = serde_json::to_string(&chord).unwrap();
        let deserialized: theory::chord::Chord = serde_json::from_str(&json).unwrap();
        assert_eq!(chord.root(), deserialized.root());
        assert_eq!(chord.quality(), deserialized.quality());
    }
}
