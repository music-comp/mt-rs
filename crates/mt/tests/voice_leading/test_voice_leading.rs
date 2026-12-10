extern crate music_comp_mt as theory;
use std::error::Error;
use theory::note::{Note, NoteLetter, Pitch};
#[cfg(feature = "serde")]
use theory::voice_leading::VoiceMovement;
use theory::voice_leading::{self, VoiceLeading, VoiceLeadingError};

#[cfg(test)]
mod voice_leading_tests {
    use super::*;

    fn note(letter: NoteLetter, acc: i8, octave: u8) -> Note {
        Note::new(Pitch::new(letter, acc), octave)
    }

    #[test]
    fn test_zero_movement() {
        let chord = vec![
            note(NoteLetter::C, 0, 4),
            note(NoteLetter::E, 0, 4),
            note(NoteLetter::G, 0, 4),
        ];
        let vl = voice_leading::minimal_movement(&chord, &chord).unwrap();
        assert_eq!(vl.total_distance, 0);
        assert_eq!(vl.movements.len(), 3);
    }

    #[test]
    fn core_sound_contract_enharmonic_zero_movement_preserves_input_notes() {
        let pairs = [
            (note(NoteLetter::C, -1, 4), note(NoteLetter::B, 0, 3), 59),
            (note(NoteLetter::B, 1, 3), note(NoteLetter::C, 0, 4), 60),
            (note(NoteLetter::B, 1, 4), note(NoteLetter::C, 0, 5), 72),
        ];

        for (from, to, expected_sound) in pairs {
            assert_eq!(from.absolute_semitones(), expected_sound);
            assert_eq!(to.absolute_semitones(), expected_sound);

            let result = voice_leading::minimal_movement(
                std::slice::from_ref(&from),
                std::slice::from_ref(&to),
            )
            .unwrap();
            assert_eq!(result.total_distance, 0);
            assert_eq!(result.movements.len(), 1);
            assert_eq!(result.movements[0].semitones, 0);
            assert_eq!(result.movements[0].from, from);
            assert_eq!(result.movements[0].to, to);
        }
    }

    #[test]
    fn test_c_major_to_f_major() {
        // C4-E4-G4 to C4-F4-A4
        // Optimal: C→C(0), E→F(1), G→A(2) = 3 total
        let from = vec![
            note(NoteLetter::C, 0, 4),
            note(NoteLetter::E, 0, 4),
            note(NoteLetter::G, 0, 4),
        ];
        let to = vec![
            note(NoteLetter::C, 0, 4),
            note(NoteLetter::F, 0, 4),
            note(NoteLetter::A, 0, 4),
        ];
        let vl = voice_leading::minimal_movement(&from, &to).unwrap();
        assert_eq!(vl.total_distance, 3);
    }

    #[test]
    fn test_c_major_to_e_minor() {
        // C4-E4-G4 to B3-E4-G4
        // Optimal: C→B(-1), E→E(0), G→G(0) = 1 total
        let from = vec![
            note(NoteLetter::C, 0, 4),
            note(NoteLetter::E, 0, 4),
            note(NoteLetter::G, 0, 4),
        ];
        let to = vec![
            note(NoteLetter::B, 0, 3),
            note(NoteLetter::E, 0, 4),
            note(NoteLetter::G, 0, 4),
        ];
        let vl = voice_leading::minimal_movement(&from, &to).unwrap();
        assert_eq!(vl.total_distance, 1);
    }

    #[test]
    fn test_movement_direction() {
        let from = vec![note(NoteLetter::C, 0, 4)];
        let to = vec![note(NoteLetter::E, 0, 4)];
        let vl = voice_leading::minimal_movement(&from, &to).unwrap();
        assert_eq!(vl.movements[0].semitones, 4); // up
    }

    #[test]
    fn test_downward_movement() {
        let from = vec![note(NoteLetter::E, 0, 4)];
        let to = vec![note(NoteLetter::C, 0, 4)];
        let vl = voice_leading::minimal_movement(&from, &to).unwrap();
        assert_eq!(vl.movements[0].semitones, -4); // down
    }

    #[test]
    fn test_empty_returns_zero() {
        let vl = voice_leading::minimal_movement(&[], &[]).unwrap();
        assert_eq!(vl.total_distance, 0);
        assert!(vl.movements.is_empty());
    }

    #[test]
    fn test_finds_optimal_permutation() {
        // If we naively pair by index, we'd get:
        // G4→C4(-7), C4→E4(+4), E4→G4(+3) = 14
        // But optimal is: G4→G4(0), C4→C4(0), E4→E4(0)... wait, those aren't the same notes.
        // Better example: from [C4, G4] to [G4, C5]
        // Naive: C→G(7), G→C(5) = 12
        // Optimal: C→C5(12)? No... let's do from [E4, C4] to [C4, E4]
        // Naive: E→C(-4), C→E(4) = 8
        // Optimal: E→E(0), C→C(0) = 0
        let from = vec![note(NoteLetter::E, 0, 4), note(NoteLetter::C, 0, 4)];
        let to = vec![note(NoteLetter::C, 0, 4), note(NoteLetter::E, 0, 4)];
        let vl = voice_leading::minimal_movement(&from, &to).unwrap();
        assert_eq!(vl.total_distance, 0); // optimal swaps the pairing
    }

    #[derive(Debug)]
    struct LiteralCase {
        label: &'static str,
        from: Vec<Note>,
        to: Vec<Note>,
        from_sounds: Vec<i16>,
        to_sounds: Vec<i16>,
        destinations: Vec<usize>,
        movements: Vec<i16>,
        total: u64,
    }

    fn letter(ch: char) -> NoteLetter {
        match ch {
            'C' => NoteLetter::C,
            'D' => NoteLetter::D,
            'E' => NoteLetter::E,
            'F' => NoteLetter::F,
            'G' => NoteLetter::G,
            'A' => NoteLetter::A,
            'B' => NoteLetter::B,
            _ => panic!("literal fixture has an unknown note letter"),
        }
    }

    fn literal(ch: char, accidental: i8, octave: u8) -> Note {
        note(letter(ch), accidental, octave)
    }

    fn literal_cases() -> Vec<LiteralCase> {
        vec![
            LiteralCase {
                label: "Cb4-B3",
                from: vec![literal('C', -1, 4)],
                to: vec![literal('B', 0, 3)],
                from_sounds: vec![59],
                to_sounds: vec![59],
                destinations: vec![0],
                movements: vec![0],
                total: 0,
            },
            LiteralCase {
                label: "B#3-C4",
                from: vec![literal('B', 1, 3)],
                to: vec![literal('C', 0, 4)],
                from_sounds: vec![60],
                to_sounds: vec![60],
                destinations: vec![0],
                movements: vec![0],
                total: 0,
            },
            LiteralCase {
                label: "B#4-C5",
                from: vec![literal('B', 1, 4)],
                to: vec![literal('C', 0, 5)],
                from_sounds: vec![72],
                to_sounds: vec![72],
                destinations: vec![0],
                movements: vec![0],
                total: 0,
            },
            LiteralCase {
                label: "Cb4-B4 same-PC different-octave",
                from: vec![literal('C', -1, 4)],
                to: vec![literal('B', 0, 4)],
                from_sounds: vec![59],
                to_sounds: vec![71],
                destinations: vec![0],
                movements: vec![12],
                total: 12,
            },
            LiteralCase {
                label: "B#4-C4 same-PC different-octave",
                from: vec![literal('B', 1, 4)],
                to: vec![literal('C', 0, 4)],
                from_sounds: vec![72],
                to_sounds: vec![60],
                destinations: vec![0],
                movements: vec![-12],
                total: 12,
            },
            LiteralCase {
                label: "symbolic_min_to_max",
                from: vec![literal('C', i8::MIN, 0)],
                to: vec![literal('B', i8::MAX, u8::MAX)],
                from_sounds: vec![-116],
                to_sounds: vec![3210],
                destinations: vec![0],
                movements: vec![3326],
                total: 3326,
            },
            LiteralCase {
                label: "symbolic_max_to_min",
                from: vec![literal('B', i8::MAX, u8::MAX)],
                to: vec![literal('C', i8::MIN, 0)],
                from_sounds: vec![3210],
                to_sounds: vec![-116],
                destinations: vec![0],
                movements: vec![-3326],
                total: 3326,
            },
            LiteralCase {
                label: "all-valid-MIDI four octave shifts total432",
                from: vec![
                    literal('C', 0, 0),
                    literal('C', 1, 0),
                    literal('D', 0, 0),
                    literal('D', 1, 0),
                ],
                to: vec![
                    literal('C', 0, 9),
                    literal('C', 1, 9),
                    literal('D', 0, 9),
                    literal('D', 1, 9),
                ],
                from_sounds: vec![12, 13, 14, 15],
                to_sounds: vec![120, 121, 122, 123],
                destinations: vec![0, 1, 2, 3],
                movements: vec![108; 4],
                total: 432,
            },
            LiteralCase {
                label: "C0-C11 wide signed movement132",
                from: vec![literal('C', 0, 0)],
                to: vec![literal('C', 0, 11)],
                from_sounds: vec![12],
                to_sounds: vec![144],
                destinations: vec![0],
                movements: vec![132],
                total: 132,
            },
            LiteralCase {
                label: "rank-stable nonunique optimum",
                from: vec![literal('C', 0, 4), literal('C', 1, 4)],
                to: vec![literal('D', 1, 4), literal('D', 0, 4)],
                from_sounds: vec![60, 61],
                to_sounds: vec![63, 62],
                destinations: vec![1, 0],
                movements: vec![2, 2],
                total: 4,
            },
            LiteralCase {
                label: "equal-sound distinct spelling original-index ties",
                from: vec![literal('C', 1, 4), literal('D', -1, 4)],
                to: vec![literal('D', -1, 4), literal('C', 1, 4)],
                from_sounds: vec![61, 61],
                to_sounds: vec![61, 61],
                destinations: vec![0, 1],
                movements: vec![0, 0],
                total: 0,
            },
            LiteralCase {
                label: "unsorted original-source output",
                from: vec![literal('E', 0, 4), literal('C', 0, 4)],
                to: vec![literal('C', 0, 4), literal('E', 0, 4)],
                from_sounds: vec![64, 60],
                to_sounds: vec![60, 64],
                destinations: vec![1, 0],
                movements: vec![0, 0],
                total: 0,
            },
            LiteralCase {
                label: "both empty",
                from: vec![],
                to: vec![],
                from_sounds: vec![],
                to_sounds: vec![],
                destinations: vec![],
                movements: vec![],
                total: 0,
            },
            LiteralCase {
                label: "twelve unsorted voices exact144",
                from: vec![
                    literal('B', 0, 4),
                    literal('C', 0, 4),
                    literal('A', 1, 4),
                    literal('C', 1, 4),
                    literal('A', 0, 4),
                    literal('D', 0, 4),
                    literal('G', 1, 4),
                    literal('D', 1, 4),
                    literal('G', 0, 4),
                    literal('E', 0, 4),
                    literal('F', 1, 4),
                    literal('F', 0, 4),
                ],
                to: vec![
                    literal('F', 0, 5),
                    literal('C', 0, 5),
                    literal('G', 1, 5),
                    literal('D', 0, 5),
                    literal('A', 1, 5),
                    literal('E', 0, 5),
                    literal('B', 0, 5),
                    literal('C', 1, 5),
                    literal('G', 0, 5),
                    literal('D', 1, 5),
                    literal('A', 0, 5),
                    literal('F', 1, 5),
                ],
                from_sounds: vec![71, 60, 70, 61, 69, 62, 68, 63, 67, 64, 66, 65],
                to_sounds: vec![77, 72, 80, 74, 82, 76, 83, 73, 79, 75, 81, 78],
                destinations: vec![6, 1, 4, 7, 10, 3, 2, 9, 8, 5, 11, 0],
                movements: vec![12; 12],
                total: 144,
            },
        ]
    }

    #[test]
    fn assignment_contract_all_literal_cases_preserve_exact_notes_and_order() {
        for case in literal_cases() {
            assert_eq!(
                case.from
                    .iter()
                    .map(Note::absolute_semitones)
                    .collect::<Vec<_>>(),
                case.from_sounds,
                "{} source sounds",
                case.label
            );
            assert_eq!(
                case.to
                    .iter()
                    .map(Note::absolute_semitones)
                    .collect::<Vec<_>>(),
                case.to_sounds,
                "{} target sounds",
                case.label
            );
            let from_before = case.from.clone();
            let to_before = case.to.clone();
            let result = voice_leading::minimal_movement(&case.from, &case.to)
                .unwrap_or_else(|error| panic!("{}: {error}", case.label));
            assert_eq!(
                result.movements.len(),
                case.destinations.len(),
                "{}",
                case.label
            );
            assert_eq!(result.total_distance, case.total, "{}", case.label);
            for (source_index, movement) in result.movements.iter().enumerate() {
                let target_index = case.destinations[source_index];
                assert_eq!(
                    movement.from, case.from[source_index],
                    "{} source {source_index}",
                    case.label
                );
                assert_eq!(
                    movement.to, case.to[target_index],
                    "{} target {source_index}",
                    case.label
                );
                assert_eq!(
                    movement.semitones, case.movements[source_index],
                    "{} movement {source_index}",
                    case.label
                );
            }
            assert_eq!(
                case.from, from_before,
                "{} source input changed",
                case.label
            );
            assert_eq!(case.to, to_before, "{} target input changed", case.label);
        }
    }

    #[test]
    fn assignment_contract_length_errors_precede_empty_handling() {
        let one = [literal('C', 0, 4)];
        let two = [literal('C', 0, 4), literal('D', 0, 4)];
        for (from, to, expected) in [
            (
                &[][..],
                &one[..],
                VoiceLeadingError::LengthMismatch { from: 0, to: 1 },
            ),
            (
                &one[..],
                &[][..],
                VoiceLeadingError::LengthMismatch { from: 1, to: 0 },
            ),
            (
                &two[..],
                &one[..],
                VoiceLeadingError::LengthMismatch { from: 2, to: 1 },
            ),
        ] {
            assert_eq!(voice_leading::minimal_movement(from, to), Err(expected));
        }
        assert_eq!(
            voice_leading::minimal_movement(&[], &[]).unwrap(),
            VoiceLeading {
                movements: Vec::new(),
                total_distance: 0,
            }
        );
    }

    fn public_assignment(
        from: &[Note],
        to: &[Note],
    ) -> Result<VoiceLeading, Box<dyn Error + Send + Sync>> {
        Ok(voice_leading::minimal_movement(from, to)?)
    }

    #[test]
    fn assignment_contract_standard_error_downcast_display_and_source() {
        fn assert_error_traits<T: Error + Send + Sync + 'static>() {}
        assert_error_traits::<VoiceLeadingError>();

        let from = [literal('C', 0, 4)];
        let to = [literal('D', 0, 4)];
        assert_eq!(public_assignment(&from, &to).unwrap().total_distance, 2);

        let err = public_assignment(&from, &[]).unwrap_err();
        assert_eq!(
            err.downcast_ref::<VoiceLeadingError>(),
            Some(&VoiceLeadingError::LengthMismatch { from: 1, to: 0 })
        );
        assert_eq!(err.to_string(), "voice counts differ: from 1, to 0");
        assert!(Error::source(err.as_ref()).is_none());
        assert_eq!(
            VoiceLeadingError::DistanceOverflow.to_string(),
            "voice-leading total distance exceeds u64"
        );
    }

    fn independent_sound(note: &Note) -> i32 {
        let natural = match note.pitch.letter {
            NoteLetter::C => 0,
            NoteLetter::D => 2,
            NoteLetter::E => 4,
            NoteLetter::F => 5,
            NoteLetter::G => 7,
            NoteLetter::A => 9,
            NoteLetter::B => 11,
        };
        12 * (i32::from(note.octave) + 1) + natural + i32::from(note.pitch.accidental)
    }

    fn brute_cost_visit(
        source: &[i32],
        target: &[i32],
        source_index: usize,
        used: &mut [bool],
        current: u64,
        best: &mut u64,
    ) {
        if source_index == source.len() {
            *best = (*best).min(current);
            return;
        }
        for target_index in 0..target.len() {
            if !used[target_index] {
                used[target_index] = true;
                brute_cost_visit(
                    source,
                    target,
                    source_index + 1,
                    used,
                    current + u64::from(source[source_index].abs_diff(target[target_index])),
                    best,
                );
                used[target_index] = false;
            }
        }
    }

    fn brute_cost(from: &[Note], to: &[Note]) -> u64 {
        assert_eq!(from.len(), to.len());
        assert!(
            from.len() <= 6,
            "bounded oracle rejects more than six voices"
        );
        let source: Vec<_> = from.iter().map(independent_sound).collect();
        let target: Vec<_> = to.iter().map(independent_sound).collect();
        let mut best = u64::MAX;
        brute_cost_visit(
            &source,
            &target,
            0,
            &mut vec![false; target.len()],
            0,
            &mut best,
        );
        best
    }

    fn ternary_vector(mut code: usize, length: usize, alphabet: &[Note]) -> Vec<Note> {
        let mut result = Vec::with_capacity(length);
        for _ in 0..length {
            result.push(alphabet[code % alphabet.len()].clone());
            code /= alphabet.len();
        }
        result
    }

    #[test]
    fn assignment_contract_independent_bounded_cost_oracle() {
        let alphabet = [
            literal('C', i8::MIN, 0),
            literal('C', 0, 4),
            literal('B', i8::MAX, u8::MAX),
        ];
        let mut pair_count = 0usize;
        for length in 0..=3 {
            let vector_count = alphabet.len().pow(length as u32);
            for from_code in 0..vector_count {
                let from = ternary_vector(from_code, length, &alphabet);
                for to_code in 0..vector_count {
                    let to = ternary_vector(to_code, length, &alphabet);
                    assert_eq!(
                        voice_leading::minimal_movement(&from, &to)
                            .unwrap()
                            .total_distance,
                        brute_cost(&from, &to),
                        "bounded oracle mismatch at n={length}, from={from_code}, to={to_code}"
                    );
                    pair_count += 1;
                }
            }
        }
        assert_eq!(pair_count, 820);

        for case in literal_cases()
            .into_iter()
            .filter(|case| case.from.len() <= 6)
        {
            assert_eq!(
                voice_leading::minimal_movement(&case.from, &case.to)
                    .unwrap()
                    .total_distance,
                brute_cost(&case.from, &case.to),
                "literal bounded oracle mismatch: {}",
                case.label
            );
        }

        let mut five_from = vec![
            literal('C', 0, 0),
            literal('C', 1, 0),
            literal('D', 0, 0),
            literal('D', 1, 0),
        ];
        let mut five_to = vec![
            literal('C', 0, 9),
            literal('C', 1, 9),
            literal('D', 0, 9),
            literal('D', 1, 9),
        ];
        five_from.push(literal('C', i8::MIN, 0));
        five_to.push(literal('B', i8::MAX, u8::MAX));
        assert_eq!(
            voice_leading::minimal_movement(&five_from, &five_to)
                .unwrap()
                .total_distance,
            brute_cost(&five_from, &five_to)
        );

        let mut six_from = five_from;
        let mut six_to = five_to;
        six_from.push(literal('E', 0, 4));
        six_to.push(literal('F', 0, 4));
        assert_eq!(
            voice_leading::minimal_movement(&six_from, &six_to)
                .unwrap()
                .total_distance,
            brute_cost(&six_from, &six_to)
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn assignment_contract_passive_serde_widths_and_unknown_fields() {
        let small = voice_leading::minimal_movement(
            &[literal('C', 0, 4), literal('C', 1, 4)],
            &[literal('D', 1, 4), literal('D', 0, 4)],
        )
        .unwrap();
        let total_432 = voice_leading::minimal_movement(
            &[
                literal('C', 0, 0),
                literal('C', 1, 0),
                literal('D', 0, 0),
                literal('D', 1, 0),
            ],
            &[
                literal('C', 0, 9),
                literal('C', 1, 9),
                literal('D', 0, 9),
                literal('D', 1, 9),
            ],
        )
        .unwrap();
        let positive_extreme = voice_leading::minimal_movement(
            &[literal('C', i8::MIN, 0)],
            &[literal('B', i8::MAX, u8::MAX)],
        )
        .unwrap();
        let negative_extreme = voice_leading::minimal_movement(
            &[literal('B', i8::MAX, u8::MAX)],
            &[literal('C', i8::MIN, 0)],
        )
        .unwrap();

        for result in [&small, &total_432, &positive_extreme, &negative_extreme] {
            let value = serde_json::to_value(result).unwrap();
            assert!(value.get("movements").is_some());
            assert!(value.get("total_distance").is_some());
            assert_eq!(
                value["total_distance"].as_u64(),
                Some(result.total_distance)
            );
            if let Some(movement) = value["movements"].as_array().unwrap().first() {
                assert!(movement.get("from").is_some());
                assert!(movement.get("to").is_some());
                assert!(movement.get("semitones").is_some());
                assert_eq!(
                    movement["semitones"].as_i64(),
                    Some(i64::from(result.movements[0].semitones))
                );
            }
            let decoded: VoiceLeading = serde_json::from_value(value.clone()).unwrap();
            assert_eq!(decoded, *result);
            let mut with_unknown = value;
            with_unknown
                .as_object_mut()
                .unwrap()
                .insert("future".into(), serde_json::json!(true));
            with_unknown["movements"][0]
                .as_object_mut()
                .unwrap()
                .insert("future_movement".into(), serde_json::json!(1));
            let with_unknown = serde_json::from_value::<VoiceLeading>(with_unknown).unwrap();
            assert_eq!(with_unknown, *result);
        }
        assert_eq!(total_432.total_distance, 432);
        assert_eq!(positive_extreme.movements[0].semitones, 3326);
        assert_eq!(negative_extreme.movements[0].semitones, -3326);

        let wrong_positive: Result<VoiceMovement, _> = serde_json::from_value(serde_json::json!({
            "from": literal('C',0,4), "to": literal('D',0,4), "semitones": 32768
        }));
        let wrong_negative: Result<VoiceMovement, _> = serde_json::from_value(serde_json::json!({
            "from": literal('C',0,4), "to": literal('D',0,4), "semitones": -32769
        }));
        let negative_total: Result<VoiceLeading, _> = serde_json::from_value(serde_json::json!({
            "movements": [], "total_distance": -1
        }));
        assert!(wrong_positive.is_err());
        assert!(wrong_negative.is_err());
        assert!(negative_total.is_err());
    }
}
