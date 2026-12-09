extern crate music_comp_mt as theory;
use theory::chord::Number;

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
    fn parser_contract_number_priority_and_original_ranges() {
        let cases = [
            (
                "major seventh",
                Number::MajorSeventh,
                "major seventh",
                0,
                13,
            ),
            (
                "x MAJORSEVENTH tail",
                Number::MajorSeventh,
                "MAJORSEVENTH",
                2,
                14,
            ),
            ("ninth seventh", Number::Seventh, "seventh", 6, 13),
            ("ninth triad", Number::Triad, "triad", 6, 11),
            ("triad major seventh", Number::Triad, "triad", 0, 5),
        ];
        for (input, expected, token, start, end) in cases {
            let (number, matched) = Number::from_regex(input).unwrap();
            let matched = matched.expect(input);
            assert_eq!(number, expected, "{input}");
            assert_eq!(matched.as_str(), token, "{input}");
            assert_eq!((matched.start(), matched.end()), (start, end), "{input}");
            assert_eq!(&input[matched.start()..matched.end()], token, "{input}");
        }
        assert!(Number::from_regex("7").is_err());
    }
}
