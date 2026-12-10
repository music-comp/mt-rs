extern crate music_comp_mt as theory;
#[cfg(feature = "serde")]
use theory::counterpoint::Violation;
use theory::counterpoint::{check_first_species, CounterpointError, CounterpointResult};
use theory::note::{Note, NoteLetter, Pitch};

#[cfg(test)]
mod counterpoint_tests {
    use super::*;

    fn n(letter: NoteLetter, acc: i8, oct: u8) -> Note {
        Note::new(Pitch::new(letter, acc), oct)
    }

    fn parse_note(token: &str) -> Note {
        let (spelling, octave) = if let Some((spelling, octave)) = token.split_once('@') {
            (spelling, octave.parse::<u8>().unwrap())
        } else {
            let split = token.find(|ch: char| ch.is_ascii_digit()).unwrap();
            let (spelling, octave) = token.split_at(split);
            (spelling, octave.parse::<u8>().unwrap())
        };
        let mut chars = spelling.chars();
        let letter = match chars.next().unwrap() {
            'C' => NoteLetter::C,
            'D' => NoteLetter::D,
            'E' => NoteLetter::E,
            'F' => NoteLetter::F,
            'G' => NoteLetter::G,
            'A' => NoteLetter::A,
            'B' => NoteLetter::B,
            value => panic!("unexpected fixture note letter {value}"),
        };
        let accidental: i8 = chars.as_str().parse().unwrap_or_else(|_| {
            chars
                .as_str()
                .chars()
                .map(|ch| match ch {
                    '#' => 1,
                    'b' => -1,
                    value => panic!("unexpected fixture accidental {value}"),
                })
                .sum()
        });
        Note::new(Pitch::new(letter, accidental), octave)
    }

    fn parse_line(line: &str) -> Vec<Note> {
        if line.is_empty() {
            Vec::new()
        } else {
            line.split(',').map(parse_note).collect()
        }
    }

    fn assert_report_case(label: &str, cf_text: &str, cp_text: &str, expected: &[(usize, &str)]) {
        let cf = parse_line(cf_text);
        let cp = parse_line(cp_text);
        let before_cf = cf.clone();
        let before_cp = cp.clone();
        let result =
            check_first_species(&cf, &cp).unwrap_or_else(|error| panic!("{label}: {error}"));
        let actual: Vec<_> = result
            .violations
            .iter()
            .map(|v| (v.position, v.rule.as_str()))
            .collect();
        assert_eq!(actual, expected, "{label}");
        assert_eq!(result.valid, expected.is_empty(), "{label}");
        assert!(
            result
                .violations
                .iter()
                .all(|v| !v.description.trim().is_empty()),
            "{label}"
        );
        assert_eq!(cf, before_cf, "checker changed cantus firmus in {label}");
        assert_eq!(cp, before_cp, "checker changed counterpoint in {label}");
    }

    #[test]
    fn test_valid_counterpoint() {
        // A clean five-beat line with a single-octave close and no parallels.
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
            n(NoteLetter::E, 0, 4),
            n(NoteLetter::D, 0, 4),
            n(NoteLetter::C, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::C, 0, 5),
            n(NoteLetter::B, 0, 4),
            n(NoteLetter::C, 0, 5),
            n(NoteLetter::B, 0, 4),
            n(NoteLetter::C, 0, 5),
        ];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(result.valid, "Expected valid, got: {:?}", result.violations);
    }

    #[test]
    fn test_parallel_fifths() {
        // C→D in bass, G→A in upper = parallel 5ths
        let cf = vec![n(NoteLetter::C, 0, 4), n(NoteLetter::D, 0, 4)];
        let cp = vec![n(NoteLetter::G, 0, 4), n(NoteLetter::A, 0, 4)];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(!result.valid);
        assert!(result
            .violations
            .iter()
            .any(|v| v.rule == "parallel_perfect"));
    }

    #[test]
    fn test_parallel_octaves() {
        let cf = vec![n(NoteLetter::C, 0, 4), n(NoteLetter::D, 0, 4)];
        let cp = vec![n(NoteLetter::C, 0, 5), n(NoteLetter::D, 0, 5)];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(!result.valid);
        assert!(result
            .violations
            .iter()
            .any(|v| v.rule == "parallel_perfect"));
    }

    #[test]
    fn test_dissonant_interval() {
        // C and Db = minor 2nd
        let cf = vec![n(NoteLetter::C, 0, 4)];
        let cp = vec![n(NoteLetter::D, -1, 4)];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(!result.valid);
        assert!(result.violations.iter().any(|v| v.rule == "dissonance"));
    }

    #[test]
    fn test_must_start_on_perfect_consonance() {
        // Starting on 3rd (C-E)
        let cf = vec![n(NoteLetter::C, 0, 4), n(NoteLetter::D, 0, 4)];
        let cp = vec![n(NoteLetter::E, 0, 4), n(NoteLetter::D, 0, 5)];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(result.violations.iter().any(|v| v.rule == "opening"));
    }

    #[test]
    fn test_must_end_on_perfect_consonance() {
        let cf = vec![n(NoteLetter::C, 0, 4), n(NoteLetter::D, 0, 4)];
        let cp = vec![n(NoteLetter::C, 0, 5), n(NoteLetter::F, 0, 4)];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(result.violations.iter().any(|v| v.rule == "closing"));
    }

    #[test]
    fn test_voice_crossing() {
        let cf = vec![n(NoteLetter::E, 0, 4), n(NoteLetter::E, 0, 4)];
        let cp = vec![n(NoteLetter::G, 0, 4), n(NoteLetter::D, 0, 4)];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(result.violations.iter().any(|v| v.rule == "voice_crossing"));
    }

    #[test]
    fn core_sound_contract_enharmonic_voices_do_not_cross() {
        let cantus_firmus = [n(NoteLetter::C, -1, 4), n(NoteLetter::C, 0, 4)];
        let counterpoint = [n(NoteLetter::B, 0, 3), n(NoteLetter::G, 0, 4)];

        assert_eq!(cantus_firmus[0].absolute_semitones(), 59);
        assert_eq!(counterpoint[0].absolute_semitones(), 59);
        assert_eq!(cantus_firmus[1].absolute_semitones(), 60);
        assert_eq!(counterpoint[1].absolute_semitones(), 67);

        let result = check_first_species(&cantus_firmus, &counterpoint).unwrap();
        assert!(!result
            .violations
            .iter()
            .any(|violation| violation.rule == "voice_crossing"));

        let octave_boundary = check_first_species(
            &[n(NoteLetter::B, 1, 3), n(NoteLetter::C, 0, 4)],
            &[n(NoteLetter::C, 0, 4), n(NoteLetter::D, 0, 5)],
        )
        .unwrap();
        assert_eq!(n(NoteLetter::B, 1, 3).absolute_semitones(), 60);
        assert_eq!(n(NoteLetter::C, 0, 4).absolute_semitones(), 60);
        assert!(!octave_boundary
            .violations
            .iter()
            .any(|violation| violation.rule == "voice_crossing"));

        let higher_boundary = check_first_species(
            &[n(NoteLetter::B, 1, 4), n(NoteLetter::C, 0, 5)],
            &[n(NoteLetter::C, 0, 5), n(NoteLetter::D, 0, 6)],
        )
        .unwrap();
        assert_eq!(n(NoteLetter::B, 1, 4).absolute_semitones(), 72);
        assert_eq!(n(NoteLetter::C, 0, 5).absolute_semitones(), 72);
        assert!(!higher_boundary
            .violations
            .iter()
            .any(|violation| violation.rule == "voice_crossing"));

        let genuine_crossing = check_first_species(
            &[n(NoteLetter::E, 0, 4), n(NoteLetter::E, 0, 4)],
            &[n(NoteLetter::G, 0, 4), n(NoteLetter::D, 0, 4)],
        )
        .unwrap();
        assert!(genuine_crossing
            .violations
            .iter()
            .any(|violation| violation.rule == "voice_crossing"));
    }

    #[test]
    fn test_empty_is_valid() {
        let result = check_first_species(&[], &[]).unwrap();
        assert!(result.valid);
    }

    #[test]
    fn test_tritone_is_dissonant() {
        // C and F# = tritone (ic 6) = dissonant
        let cf = vec![n(NoteLetter::C, 0, 4)];
        let cp = vec![n(NoteLetter::F, 1, 4)];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(!result.valid);
        assert!(result.violations.iter().any(|v| v.rule == "dissonance"));
    }

    #[test]
    fn test_multiple_violations_all_reported() {
        // Dissonant AND wrong opening
        let cf = vec![n(NoteLetter::C, 0, 4)];
        let cp = vec![n(NoteLetter::D, -1, 4)]; // m2: dissonant + not perfect opening
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(result.violations.len() >= 2);
    }

    #[test]
    fn counterpoint_contract_all_literal_reports() {
        assert_report_case("clean", "C4,D4,E4,D4,C4", "C5,B4,C5,B4,C5", &[]);
        assert_report_case("clean swap", "C5,B4,C5,B4,C5", "C4,D4,E4,D4,C4", &[]);
        assert_report_case(
            "original final fifth",
            "C4,D4,E4,F4",
            "C5,B4,G4,C5",
            &[(3, "closing")],
        );
        assert_report_case("frame M3", "C4,C4,D4", "C5,E4,D5", &[]);
        assert_report_case("frame dim4", "C4,C4,D4", "C5,Fb4,D5", &[(1, "dissonance")]);
        assert_report_case("frame P4", "C4,C4,D4", "C5,F4,D5", &[(1, "dissonance")]);
        assert_report_case(
            "frame multiply altered",
            "C4,C4,D4",
            "C5,E+12@4,D5",
            &[(1, "dissonance")],
        );
        assert_report_case(
            "frame signed reverse",
            "C4,C4,D4",
            "C5,E-8@4,D5",
            &[(1, "dissonance"), (1, "voice_crossing")],
        );
        assert_report_case("wide clean", "C0,C0,C0", "C1,E255,C1", &[]);
        assert_report_case("empty", "", "", &[]);
        assert_report_case("single P1", "C4", "C4", &[]);
        assert_report_case("single upper P8", "C4", "C5", &[]);
        assert_report_case("single lower P8", "C5", "C4", &[]);
        assert_report_case(
            "reversed-written-octave singleton",
            "C4",
            "C-24@5",
            &[(0, "dissonance"), (0, "opening"), (0, "closing")],
        );
        assert_report_case(
            "reversed-written-octave singleton roles swapped",
            "C-24@5",
            "C4",
            &[(0, "dissonance"), (0, "opening"), (0, "closing")],
        );
        assert_report_case(
            "reversed-written-octave opening-only",
            "C4,C4",
            "C-24@5,C3",
            &[(0, "dissonance"), (0, "opening")],
        );
        assert_report_case(
            "reversed-written-octave opening-only roles swapped",
            "C-24@5,C3",
            "C4,C4",
            &[(0, "dissonance"), (0, "opening")],
        );
        assert_report_case(
            "reversed-written-octave closing-only",
            "C4,C4",
            "C3,C-24@5",
            &[(1, "dissonance"), (1, "closing")],
        );
        assert_report_case(
            "reversed-written-octave closing-only roles swapped",
            "C3,C-24@5",
            "C4,C4",
            &[(1, "dissonance"), (1, "closing")],
        );
        assert_report_case("ordinary lower octave stationary", "C4,C4", "C3,C3", &[]);
        assert_report_case(
            "ordinary lower octave stationary roles swapped",
            "C3,C3",
            "C4,C4",
            &[],
        );
        assert_report_case("single upper P5", "C4", "G4", &[(0, "closing")]);
        assert_report_case(
            "single lower P5",
            "C5",
            "F4",
            &[(0, "opening"), (0, "closing")],
        );
        assert_report_case("single M3", "C4", "E4", &[(0, "opening"), (0, "closing")]);
        assert_report_case(
            "single m2",
            "C4",
            "Db4",
            &[(0, "dissonance"), (0, "opening"), (0, "closing")],
        );
        assert_report_case("single P12", "C4", "G5", &[(0, "opening"), (0, "closing")]);
        assert_report_case("single P15", "C4", "C6", &[(0, "opening"), (0, "closing")]);
        assert_report_case("upper P5 opening", "C4,D4", "G4,D5", &[]);
        assert_report_case("lower P5 opening", "C5,D5", "F4,D4", &[(0, "opening")]);
        assert_report_case("existing opening", "C4,D4", "E4,D5", &[(0, "opening")]);
        assert_report_case("existing closing", "C4,D4", "C5,F4", &[(1, "closing")]);
        assert_report_case(
            "fifths",
            "C4,D4",
            "G4,A4",
            &[(1, "closing"), (1, "parallel_perfect")],
        );
        assert_report_case("octaves", "C4,D4", "C5,D5", &[(1, "parallel_perfect")]);
        assert_report_case(
            "displaced fifth",
            "C4,D4",
            "G4,A5",
            &[(1, "closing"), (1, "parallel_perfect")],
        );
        assert_report_case("oblique", "C4,C4", "G4,G5", &[(1, "closing")]);
        assert_report_case("stationary", "C4,C4", "C5,C5", &[]);
        assert_report_case("contrary displaced", "C4,D3", "G4,A4", &[(1, "closing")]);
        assert_report_case("contrary different", "C4,D4", "C5,A4", &[(1, "closing")]);
        assert_report_case("similar different", "C4,C5", "C5,G5", &[(1, "closing")]);
        assert_report_case(
            "direct imperfect",
            "C4,D4",
            "E4,A4",
            &[(0, "opening"), (1, "closing")],
        );
        assert_report_case(
            "altered perfect",
            "C4,D4",
            "G+12@4,A5",
            &[(0, "dissonance"), (0, "opening"), (1, "closing")],
        );
        assert_report_case(
            "crossing independent",
            "C4,G5",
            "G4,C5",
            &[
                (1, "voice_crossing"),
                (1, "closing"),
                (1, "parallel_perfect"),
            ],
        );
        assert_report_case(
            "late P8 P15",
            "C4,D4",
            "C5,D6",
            &[(1, "closing"), (1, "parallel_perfect")],
        );
        assert_report_case(
            "upper touches",
            "C4,C4,C4,C4",
            "C4,E4,C4,A3",
            &[(3, "voice_crossing"), (3, "closing")],
        );
        assert_report_case(
            "lower touches",
            "C4,C4,C4,C4",
            "C4,A3,C4,E4",
            &[(3, "voice_crossing"), (3, "closing")],
        );
        assert_report_case("leading unison lower", "C4,D4", "C4,B3", &[(1, "closing")]);
        assert_report_case("all unisons", "C4,C4,C4", "C4,C4,C4", &[]);
        assert_report_case(
            "enharmonic touch",
            "Cb4,C4",
            "B3,G4",
            &[(0, "dissonance"), (0, "opening"), (1, "closing")],
        );
        assert_report_case(
            "category order",
            "C4,D4,E4",
            "G4,A4,D4",
            &[
                (2, "dissonance"),
                (2, "voice_crossing"),
                (2, "closing"),
                (1, "parallel_perfect"),
            ],
        );
        assert_report_case(
            "late fixed side",
            "C4,C4,C4,C4,C4",
            "E4,A3,A3,E4,A3",
            &[
                (1, "voice_crossing"),
                (2, "voice_crossing"),
                (4, "voice_crossing"),
                (0, "opening"),
                (4, "closing"),
            ],
        );
        assert_report_case(
            "existing genuine crossing",
            "E4,E4",
            "G4,D4",
            &[
                (1, "dissonance"),
                (1, "voice_crossing"),
                (0, "opening"),
                (1, "closing"),
            ],
        );
        assert_report_case(
            "existing tritone",
            "C4",
            "F#4",
            &[(0, "dissonance"), (0, "opening"), (0, "closing")],
        );
    }

    #[test]
    fn counterpoint_contract_shape_errors_precede_prefix_analysis() {
        for (cf_len, cp_len) in [(0, 1), (1, 0), (300, 299), (299, 300)] {
            let cf = vec![n(NoteLetter::C, 0, 4); cf_len];
            let cp = vec![n(NoteLetter::C, 0, 4); cp_len];
            let before_cf = cf.clone();
            let before_cp = cp.clone();
            let error = check_first_species(&cf, &cp).unwrap_err();
            assert_eq!(
                error,
                CounterpointError::LengthMismatch {
                    cantus_firmus: cf_len,
                    counterpoint: cp_len
                }
            );
            assert_eq!(error.to_string(), format!("counterpoint length mismatch: cantus firmus has {cf_len} notes, counterpoint has {cp_len} notes"));
            assert_eq!(cf, before_cf);
            assert_eq!(cp, before_cp);
        }
    }

    #[test]
    fn counterpoint_contract_error_propagates_through_boxed_question_mark() {
        fn composed(
            cf: &[Note],
            cp: &[Note],
        ) -> Result<CounterpointResult, Box<dyn std::error::Error + Send + Sync>> {
            let report = check_first_species(cf, cp)?;
            Ok(report)
        }
        assert!(
            composed(&[n(NoteLetter::C, 0, 4)], &[n(NoteLetter::C, 0, 4)])
                .unwrap()
                .valid
        );
        let error = composed(&[n(NoteLetter::C, 0, 4)], &[]).unwrap_err();
        let typed = error
            .downcast_ref::<CounterpointError>()
            .expect("boxed `?` must preserve the concrete shape error");
        match typed {
            CounterpointError::LengthMismatch {
                cantus_firmus: 1,
                counterpoint: 0,
            } => {}
            _ => panic!("unexpected future counterpoint error: {typed:?}"),
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn counterpoint_contract_serde_is_passive_and_keeps_exact_fields() {
        let violation = Violation {
            position: 2,
            rule: "closing".into(),
            description: "example".into(),
        };
        let value = serde_json::to_value(&violation).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"position": 2, "rule": "closing", "description": "example"})
        );
        let report = CounterpointResult {
            valid: false,
            violations: vec![violation.clone()],
        };
        assert_eq!(
            serde_json::to_value(&report).unwrap(),
            serde_json::json!({"valid": false, "violations": [{"position": 2, "rule": "closing", "description": "example"}]})
        );
        let inconsistent: CounterpointResult = serde_json::from_value(serde_json::json!({"valid": true, "violations": [{"position": 999, "rule": "future-rule", "description": "external passive data"}]})).unwrap();
        assert!(inconsistent.valid);
        assert_eq!(inconsistent.violations[0].position, 999);
        assert_eq!(inconsistent.violations[0].rule, "future-rule");
        let empty_invalid: CounterpointResult =
            serde_json::from_value(serde_json::json!({"valid": false, "violations": []})).unwrap();
        assert!(!empty_invalid.valid && empty_invalid.violations.is_empty());
        let generated =
            check_first_species(&parse_line("C4,D4,E4,D4,C4"), &parse_line("C5,B4,C5,B4,C5"))
                .unwrap();
        assert_eq!(
            serde_json::from_str::<CounterpointResult>(&serde_json::to_string(&generated).unwrap())
                .unwrap(),
            generated
        );
        let generated_with_violation =
            check_first_species(&parse_line("C4"), &parse_line("Db4")).unwrap();
        assert!(!generated_with_violation.valid);
        assert_eq!(
            serde_json::from_str::<CounterpointResult>(
                &serde_json::to_string(&generated_with_violation).unwrap()
            )
            .unwrap(),
            generated_with_violation
        );
        let mut editable = report;
        editable.valid = true;
        editable.violations[0].position = 777;
        assert!(editable.valid && editable.violations[0].position == 777);
    }
}
