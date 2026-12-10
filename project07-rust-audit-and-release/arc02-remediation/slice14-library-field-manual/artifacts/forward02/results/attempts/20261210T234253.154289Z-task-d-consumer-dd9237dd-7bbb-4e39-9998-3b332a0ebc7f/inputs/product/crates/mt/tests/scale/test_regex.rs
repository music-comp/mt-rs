extern crate music_comp_mt as theory;
use theory::note::{NoteLetter::*, Pitch};
use theory::scale::{Direction, Mode, Scale, ScaleError, ScaleType};

#[cfg(test)]
mod chord_regex_tests {
    use super::*;

    #[test]
    fn test_all_scales() {
        let table = vec![
            (
                "C Major",
                Pitch::new(C, 0),
                ScaleType::Diatonic,
                Mode::Ionian,
            ),
            ("CM", Pitch::new(C, 0), ScaleType::Diatonic, Mode::Ionian),
            ("C Maj", Pitch::new(C, 0), ScaleType::Diatonic, Mode::Ionian),
            (
                "C MAJOR",
                Pitch::new(C, 0),
                ScaleType::Diatonic,
                Mode::Ionian,
            ),
            (
                "As locrian",
                Pitch::new(A, 1),
                ScaleType::Diatonic,
                Mode::Locrian,
            ),
            (
                "Bs phrygian",
                Pitch::new(B, 1),
                ScaleType::Diatonic,
                Mode::Phrygian,
            ),
            (
                "E lydian",
                Pitch::new(E, 0),
                ScaleType::Diatonic,
                Mode::Lydian,
            ),
            (
                "F dorian",
                Pitch::new(F, 0),
                ScaleType::Diatonic,
                Mode::Dorian,
            ),
            (
                "Gb mixolydian",
                Pitch::new(G, -1),
                ScaleType::Diatonic,
                Mode::Mixolydian,
            ),
            (
                "B MAJOR",
                Pitch::new(B, 0),
                ScaleType::Diatonic,
                Mode::Ionian,
            ),
            (
                "Bb MAJOR",
                Pitch::new(B, -1),
                ScaleType::Diatonic,
                Mode::Ionian,
            ),
            (
                "Bb Harmonic Minor",
                Pitch::new(B, -1),
                ScaleType::HarmonicMinor,
                Mode::HarmonicMinor,
            ),
            (
                "Ds Melodic Minor",
                Pitch::new(D, 1),
                ScaleType::MelodicMinor,
                Mode::MelodicMinor,
            ),
        ];

        for (string, pitch, scale_type, mode) in table {
            let scale = Scale::from_regex(string).unwrap();
            assert_eq!(scale.mode().unwrap(), mode);
            assert_eq!(scale.tonic(), pitch);
            assert_eq!(scale.scale_type(), scale_type);
        }
    }

    #[test]
    fn parser_contract_mode_matches_and_retained_search_rules() {
        let cases = [
            ("  IONIAN  ", Mode::Ionian, "IONIAN", 4, 10),
            (" minor tail", Mode::Aeolian, "min", 3, 6),
            (" dorian tail", Mode::Dorian, "dorian", 3, 9),
            ("junk blues", Mode::Blues, "blues", 5, 10),
            (
                " junk blues harmonic minor ",
                Mode::HarmonicMinor,
                "harmonic minor",
                14,
                28,
            ),
        ];
        for (input, expected, token, start, end) in cases {
            let (mode, matched) = Mode::from_regex(input).unwrap();
            assert_eq!(mode, expected, "{input}");
            assert_eq!(matched.as_str(), token, "{input}");
            assert_eq!((matched.start(), matched.end()), (start, end), "{input}");
            assert_eq!(&input[matched.start()..matched.end()], token, "{input}");
        }
        assert_eq!(
            Mode::from_regex("junk dorian").unwrap_err(),
            ScaleError::ModeFromRegex
        );

        let ascending =
            Scale::from_regex_in_direction(" C♯ dorian ", Direction::Ascending).unwrap();
        let descending =
            Scale::from_regex_in_direction(" C♯ dorian ", Direction::Descending).unwrap();
        let wrapped = Scale::from_regex("C dorian").unwrap();
        for scale in [&ascending, &descending] {
            assert_eq!(scale.tonic(), Pitch::new(C, 1));
            assert_eq!(scale.scale_type(), ScaleType::Diatonic);
            assert_eq!(scale.mode(), Some(Mode::Dorian));
        }
        assert_eq!(ascending.direction(), Direction::Ascending);
        assert_eq!(descending.direction(), Direction::Descending);
        assert_eq!(wrapped.direction(), Direction::Ascending);
        assert_eq!(
            ascending.pitch_classes_in_traversal_order(),
            [1, 3, 4, 6, 8, 10, 11, 1]
        );
        assert_eq!(
            descending.pitch_classes_in_traversal_order(),
            [1, 11, 10, 8, 6, 4, 3, 1]
        );

        let cases = [
            (
                "CS minor",
                Pitch::new(C, 1),
                ScaleType::Diatonic,
                Mode::Aeolian,
            ),
            (
                "C nonsense blues",
                Pitch::new(C, 0),
                ScaleType::Blues,
                Mode::Blues,
            ),
        ];
        for (input, tonic, kind, mode) in cases {
            let scale = Scale::from_regex(input).unwrap();
            assert_eq!(scale.tonic(), tonic, "{input}");
            assert_eq!(scale.scale_type(), kind, "{input}");
            assert_eq!(scale.mode(), Some(mode), "{input}");
        }
        assert_eq!(
            Scale::from_regex("C nonsense dorian").unwrap_err(),
            ScaleError::ModeFromRegex
        );
        for input in ["", " Q♯ major ", "C#b minor"] {
            assert_eq!(
                Scale::from_regex(input).unwrap_err(),
                ScaleError::InvalidRegex,
                "{input}"
            );
        }
    }
}
