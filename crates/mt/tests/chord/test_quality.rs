extern crate music_comp_mt as theory;
use theory::chord::{Number, Quality};

#[cfg(test)]
mod chord_number_tests {
    use super::*;

    #[test]
    fn test_number_seventh() {
        let string = "seventh";
        let (number, _) = Number::from_regex(string).unwrap();
        assert_eq!(Number::Seventh, number);
    }

    #[test]
    fn test_number_triad() {
        let string = "triad";
        let (number, _) = Number::from_regex(string).unwrap();
        assert_eq!(Number::Triad, number);
    }

    #[test]
    fn parser_contract_quality_captures_preserve_original_bytes() {
        let cases = [
            (" minor tail", Quality::Minor, "min", 3, 6),
            ("  MAJOR tail ", Quality::Major, "MAJ", 4, 7),
            (" M \tseventh  ", Quality::Major, "M \t", 3, 6),
            ("  m \tseventh ", Quality::Minor, "m \t", 4, 7),
            (" M \t ", Quality::Major, "M", 3, 4),
            (" sus2 \tseventh ", Quality::Suspended2, "sus2 \t", 3, 9),
            (" sus2 \t ", Quality::Suspended2, "sus2", 3, 7),
        ];
        for (input, expected, token, start, end) in cases {
            let (quality, matched) = Quality::from_regex(input).unwrap();
            let matched = matched.expect(input);
            assert_eq!(quality, expected, "{input}");
            assert_eq!(matched.as_str(), token, "{input}");
            assert_eq!((matched.start(), matched.end()), (start, end), "{input}");
            assert_eq!(&input[matched.start()..matched.end()], token, "{input}");
        }

        let (quality, matched) = Quality::from_regex("junk minor").unwrap();
        assert_eq!(quality, Quality::Major);
        assert!(matched.is_none());
        let (quality, matched) = Quality::from_regex("major").unwrap();
        assert_eq!(quality, Quality::Major);
        assert_eq!(matched.unwrap().as_str(), "maj");
    }
}
