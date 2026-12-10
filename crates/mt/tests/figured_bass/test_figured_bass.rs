extern crate music_comp_mt as theory;

use theory::figured_bass::{realize, Figure, FiguredBassError, Realization};
use theory::note::{Note, NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod figured_bass_tests {
    use super::*;

    fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
        Note::new(Pitch::new(letter, accidental), octave)
    }

    fn f(interval: u8, accidental: i8) -> Figure {
        Figure {
            interval,
            accidental,
        }
    }

    fn sounds(notes: &[Note]) -> Vec<i16> {
        notes.iter().map(Note::absolute_semitones).collect()
    }

    fn assert_case(
        bass: Note,
        figures: Vec<Figure>,
        key: Pitch,
        mode: Mode,
        expected_upper: Vec<Note>,
        expected_bass_sound: i16,
        expected_upper_sounds: &[i16],
    ) {
        let bass_notes = [bass.clone()];
        let figure_lists = [figures.clone()];
        let result = realize(&bass_notes, &figure_lists, key, mode).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].bass, bass);
        assert_eq!(result[0].bass.absolute_semitones(), expected_bass_sound);
        assert_eq!(result[0].upper_voices, expected_upper);
        assert_eq!(sounds(&result[0].upper_voices), expected_upper_sounds);
        assert_eq!(bass_notes, [bass]);
        assert_eq!(figure_lists, [figures]);
    }

    fn permutations(figures: &[Figure]) -> Vec<Vec<Figure>> {
        fn visit(start: usize, items: &mut [Figure], results: &mut Vec<Vec<Figure>>) {
            if start == items.len() {
                results.push(items.to_vec());
                return;
            }
            for index in start..items.len() {
                items.swap(start, index);
                visit(start + 1, items, results);
                items.swap(start, index);
            }
        }

        let mut results = Vec::new();
        visit(0, &mut figures.to_vec(), &mut results);
        results
    }

    fn one_result(
        bass: Note,
        figures: Vec<Figure>,
        key: Pitch,
        mode: Mode,
    ) -> Result<Vec<Realization>, FiguredBassError> {
        realize(&[bass], &[figures], key, mode)
    }

    #[test]
    fn test_root_position_triad() {
        assert_case(
            n(NoteLetter::C, 0, 3),
            vec![],
            Pitch::from(C),
            Mode::Ionian,
            vec![n(NoteLetter::E, 0, 3), n(NoteLetter::G, 0, 3)],
            48,
            &[52, 55],
        );
    }

    #[test]
    fn test_first_inversion_with_6() {
        assert_case(
            n(NoteLetter::E, 0, 3),
            vec![f(6, 0)],
            Pitch::from(C),
            Mode::Ionian,
            vec![n(NoteLetter::G, 0, 3), n(NoteLetter::C, 0, 4)],
            52,
            &[55, 60],
        );
    }

    #[test]
    fn test_seventh_chord() {
        assert_case(
            n(NoteLetter::G, 0, 3),
            vec![f(7, 0)],
            Pitch::from(C),
            Mode::Ionian,
            vec![
                n(NoteLetter::B, 0, 3),
                n(NoteLetter::D, 0, 4),
                n(NoteLetter::F, 0, 4),
            ],
            55,
            &[59, 62, 65],
        );
    }

    #[test]
    fn test_sharp_accidental() {
        assert_case(
            n(NoteLetter::C, 0, 3),
            vec![f(3, 1)],
            Pitch::from(C),
            Mode::Ionian,
            vec![n(NoteLetter::E, 1, 3), n(NoteLetter::G, 0, 3)],
            48,
            &[53, 55],
        );
    }

    #[test]
    fn test_multiple_bass_notes() {
        let bass = [n(NoteLetter::C, 0, 3), n(NoteLetter::F, 0, 3)];
        let figures = [vec![], vec![]];
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian).unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(
            result[0].upper_voices,
            [n(NoteLetter::E, 0, 3), n(NoteLetter::G, 0, 3)]
        );
        assert_eq!(
            result[1].upper_voices,
            [n(NoteLetter::A, 0, 3), n(NoteLetter::C, 0, 4)]
        );
        assert_eq!(
            result.iter().map(|r| r.bass.clone()).collect::<Vec<_>>(),
            bass
        );
        assert_eq!(bass, [n(NoteLetter::C, 0, 3), n(NoteLetter::F, 0, 3)]);
        assert_eq!(figures, [vec![], vec![]]);
    }

    #[test]
    fn test_empty_input() {
        for mode in supported_modes() {
            assert!(realize(&[], &[], Pitch::from(C), mode).unwrap().is_empty());
        }
    }

    #[test]
    fn test_upper_voices_above_bass() {
        let result =
            one_result(n(NoteLetter::C, 0, 3), vec![], Pitch::from(C), Mode::Ionian).unwrap();
        let bass_sound = result[0].bass.absolute_semitones();
        assert!(result[0]
            .upper_voices
            .iter()
            .all(|voice| voice.absolute_semitones() > bass_sound));
    }

    #[test]
    fn test_f_major_context() {
        assert_case(
            n(NoteLetter::F, 0, 3),
            vec![],
            Pitch::from(F),
            Mode::Ionian,
            vec![n(NoteLetter::A, 0, 3), n(NoteLetter::C, 0, 4)],
            53,
            &[57, 60],
        );
    }

    fn supported_modes() -> [Mode; 9] {
        [
            Mode::Ionian,
            Mode::Dorian,
            Mode::Phrygian,
            Mode::Lydian,
            Mode::Mixolydian,
            Mode::Aeolian,
            Mode::Locrian,
            Mode::HarmonicMinor,
            Mode::MelodicMinor,
        ]
    }

    #[test]
    fn figured_bass_contract_all_18_literal_records() {
        let key_c = Pitch::new(NoteLetter::C, 0);
        let key_d = Pitch::new(NoteLetter::D, 0);
        let key_g_flat = Pitch::new(NoteLetter::G, -1);
        let key_c_sharp = Pitch::new(NoteLetter::C, 1);

        assert_case(
            n(NoteLetter::C, 0, 3),
            vec![],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::E, 0, 3), n(NoteLetter::G, 0, 3)],
            48,
            &[52, 55],
        );
        assert_case(
            n(NoteLetter::E, 0, 3),
            vec![f(6, 0)],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::G, 0, 3), n(NoteLetter::C, 0, 4)],
            52,
            &[55, 60],
        );
        assert_case(
            n(NoteLetter::G, 0, 3),
            vec![f(6, 0), f(4, 0)],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::C, 0, 4), n(NoteLetter::E, 0, 4)],
            55,
            &[60, 64],
        );
        assert_case(
            n(NoteLetter::C, 0, 3),
            vec![f(7, 0)],
            key_c,
            Mode::Ionian,
            vec![
                n(NoteLetter::E, 0, 3),
                n(NoteLetter::G, 0, 3),
                n(NoteLetter::B, 0, 3),
            ],
            48,
            &[52, 55, 59],
        );
        assert_case(
            n(NoteLetter::E, 0, 3),
            vec![f(6, 0), f(5, 0)],
            key_c,
            Mode::Ionian,
            vec![
                n(NoteLetter::G, 0, 3),
                n(NoteLetter::B, 0, 3),
                n(NoteLetter::C, 0, 4),
            ],
            52,
            &[55, 59, 60],
        );
        assert_case(
            n(NoteLetter::G, 0, 3),
            vec![f(4, 0), f(3, 0)],
            key_c,
            Mode::Ionian,
            vec![
                n(NoteLetter::B, 0, 3),
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::E, 0, 4),
            ],
            55,
            &[59, 60, 64],
        );
        assert_case(
            n(NoteLetter::B, 0, 3),
            vec![f(4, 0), f(2, 0)],
            key_c,
            Mode::Ionian,
            vec![
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::E, 0, 4),
                n(NoteLetter::G, 0, 4),
            ],
            59,
            &[60, 64, 67],
        );
        assert_case(
            n(NoteLetter::B, 0, 3),
            vec![f(2, 0)],
            key_c,
            Mode::Ionian,
            vec![
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::E, 0, 4),
                n(NoteLetter::G, 0, 4),
            ],
            59,
            &[60, 64, 67],
        );
        assert_case(
            n(NoteLetter::G, 0, 3),
            vec![f(10, 0)],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::B, 0, 4)],
            55,
            &[71],
        );
        assert_case(
            n(NoteLetter::F, 1, 3),
            vec![f(3, 0)],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::A, 0, 3), n(NoteLetter::C, 0, 4)],
            54,
            &[57, 60],
        );
        assert_case(
            n(NoteLetter::C, 0, 3),
            vec![f(3, 1)],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::E, 1, 3), n(NoteLetter::G, 0, 3)],
            48,
            &[53, 55],
        );
        assert_case(
            n(NoteLetter::C, 0, 10),
            vec![],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::E, 0, 10), n(NoteLetter::G, 0, 10)],
            132,
            &[136, 139],
        );
        assert_case(
            n(NoteLetter::C, 0, 0),
            vec![f(255, 0)],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::E, 0, 36)],
            12,
            &[448],
        );
        assert_case(
            n(NoteLetter::C, 0, 4),
            vec![f(3, 12), f(5, 0)],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::E, 12, 4), n(NoteLetter::G, 0, 4)],
            60,
            &[76, 67],
        );
        assert_case(
            n(NoteLetter::C, 0, 4),
            vec![f(3, 12), f(10, 0)],
            key_c,
            Mode::Ionian,
            vec![n(NoteLetter::E, 12, 4), n(NoteLetter::E, 0, 5)],
            60,
            &[76, 76],
        );
        assert_case(
            n(NoteLetter::D, 0, 4),
            vec![f(3, 1)],
            key_d,
            Mode::Ionian,
            vec![n(NoteLetter::F, 2, 4), n(NoteLetter::A, 0, 4)],
            62,
            &[67, 69],
        );
        assert_case(
            n(NoteLetter::C, -1, 4),
            vec![],
            key_g_flat,
            Mode::Ionian,
            vec![n(NoteLetter::E, -1, 4), n(NoteLetter::G, -1, 4)],
            59,
            &[63, 66],
        );
        assert_case(
            n(NoteLetter::B, 1, 3),
            vec![],
            key_c_sharp,
            Mode::Ionian,
            vec![n(NoteLetter::D, 1, 4), n(NoteLetter::F, 1, 4)],
            60,
            &[63, 66],
        );
    }

    #[test]
    fn figured_bass_contract_all_shorthands_and_permutations() {
        let key = Pitch::new(NoteLetter::C, 0);
        let c4 = n(NoteLetter::C, 0, 4);
        let cases: Vec<(Vec<Figure>, Vec<Note>)> = vec![
            (vec![], vec![n(NoteLetter::E, 0, 4), n(NoteLetter::G, 0, 4)]),
            (
                vec![f(3, 0)],
                vec![n(NoteLetter::E, 0, 4), n(NoteLetter::G, 0, 4)],
            ),
            (
                vec![f(5, 0)],
                vec![n(NoteLetter::E, 0, 4), n(NoteLetter::G, 0, 4)],
            ),
            (
                vec![f(3, 0), f(5, 0)],
                vec![n(NoteLetter::E, 0, 4), n(NoteLetter::G, 0, 4)],
            ),
            (
                vec![f(6, 0)],
                vec![n(NoteLetter::E, 0, 4), n(NoteLetter::A, 0, 4)],
            ),
            (
                vec![f(3, 0), f(6, 0)],
                vec![n(NoteLetter::E, 0, 4), n(NoteLetter::A, 0, 4)],
            ),
            (
                vec![f(4, 0), f(6, 0)],
                vec![n(NoteLetter::F, 0, 4), n(NoteLetter::A, 0, 4)],
            ),
            (
                vec![f(7, 0)],
                vec![
                    n(NoteLetter::E, 0, 4),
                    n(NoteLetter::G, 0, 4),
                    n(NoteLetter::B, 0, 4),
                ],
            ),
            (
                vec![f(3, 0), f(5, 0), f(7, 0)],
                vec![
                    n(NoteLetter::E, 0, 4),
                    n(NoteLetter::G, 0, 4),
                    n(NoteLetter::B, 0, 4),
                ],
            ),
            (
                vec![f(5, 0), f(6, 0)],
                vec![
                    n(NoteLetter::E, 0, 4),
                    n(NoteLetter::G, 0, 4),
                    n(NoteLetter::A, 0, 4),
                ],
            ),
            (
                vec![f(3, 0), f(5, 0), f(6, 0)],
                vec![
                    n(NoteLetter::E, 0, 4),
                    n(NoteLetter::G, 0, 4),
                    n(NoteLetter::A, 0, 4),
                ],
            ),
            (
                vec![f(3, 0), f(4, 0)],
                vec![
                    n(NoteLetter::E, 0, 4),
                    n(NoteLetter::F, 0, 4),
                    n(NoteLetter::A, 0, 4),
                ],
            ),
            (
                vec![f(3, 0), f(4, 0), f(6, 0)],
                vec![
                    n(NoteLetter::E, 0, 4),
                    n(NoteLetter::F, 0, 4),
                    n(NoteLetter::A, 0, 4),
                ],
            ),
            (
                vec![f(2, 0)],
                vec![
                    n(NoteLetter::D, 0, 4),
                    n(NoteLetter::F, 0, 4),
                    n(NoteLetter::A, 0, 4),
                ],
            ),
            (
                vec![f(2, 0), f(4, 0)],
                vec![
                    n(NoteLetter::D, 0, 4),
                    n(NoteLetter::F, 0, 4),
                    n(NoteLetter::A, 0, 4),
                ],
            ),
            (
                vec![f(2, 0), f(4, 0), f(6, 0)],
                vec![
                    n(NoteLetter::D, 0, 4),
                    n(NoteLetter::F, 0, 4),
                    n(NoteLetter::A, 0, 4),
                ],
            ),
        ];

        for (figures, expected) in cases {
            for permutation in permutations(&figures) {
                let result = one_result(c4.clone(), permutation, key, Mode::Ionian).unwrap();
                assert_eq!(result[0].upper_voices, expected);
            }
        }
    }

    #[test]
    fn figured_bass_contract_custom_and_compound_lists_stay_exact() {
        let key = Pitch::new(NoteLetter::C, 0);
        assert_case(
            n(NoteLetter::C, 0, 4),
            vec![f(4, 0)],
            key,
            Mode::Ionian,
            vec![n(NoteLetter::F, 0, 4)],
            60,
            &[65],
        );
        assert_case(
            n(NoteLetter::C, 0, 4),
            vec![f(10, 0)],
            key,
            Mode::Ionian,
            vec![n(NoteLetter::E, 0, 5)],
            60,
            &[76],
        );
        assert_case(
            n(NoteLetter::C, 0, 4),
            vec![f(3, 0), f(10, 0)],
            key,
            Mode::Ionian,
            vec![n(NoteLetter::E, 0, 4), n(NoteLetter::E, 0, 5)],
            60,
            &[64, 76],
        );
        assert_case(
            n(NoteLetter::C, 0, 4),
            vec![f(3, 0), f(4, 0), f(10, 0)],
            key,
            Mode::Ionian,
            vec![
                n(NoteLetter::E, 0, 4),
                n(NoteLetter::F, 0, 4),
                n(NoteLetter::E, 0, 5),
            ],
            60,
            &[64, 65, 76],
        );
        assert_case(
            n(NoteLetter::C, 0, 0),
            vec![f(53, 0)],
            key,
            Mode::Ionian,
            vec![n(NoteLetter::F, 0, 7)],
            12,
            &[101],
        );
        assert_case(
            n(NoteLetter::C, 0, 0),
            vec![f(255, 0)],
            key,
            Mode::Ionian,
            vec![n(NoteLetter::E, 0, 36)],
            12,
            &[448],
        );
        assert_case(
            n(NoteLetter::G, 0, 3),
            vec![f(6, 1), f(4, -1)],
            key,
            Mode::Ionian,
            vec![n(NoteLetter::C, -1, 4), n(NoteLetter::E, 1, 4)],
            55,
            &[59, 65],
        );
        assert_case(
            n(NoteLetter::G, 0, 3),
            vec![f(4, -1), f(6, 1)],
            key,
            Mode::Ionian,
            vec![n(NoteLetter::C, -1, 4), n(NoteLetter::E, 1, 4)],
            55,
            &[59, 65],
        );
    }

    #[test]
    fn figured_bass_contract_nine_modes_have_literal_seven_letter_prefixes() {
        let mode_prefixes: [(Mode, [i16; 7]); 9] = [
            (Mode::Ionian, [0, 2, 4, 5, 7, 9, 11]),
            (Mode::Dorian, [0, 2, 3, 5, 7, 9, 10]),
            (Mode::Phrygian, [0, 1, 3, 5, 7, 8, 10]),
            (Mode::Lydian, [0, 2, 4, 6, 7, 9, 11]),
            (Mode::Mixolydian, [0, 2, 4, 5, 7, 9, 10]),
            (Mode::Aeolian, [0, 2, 3, 5, 7, 8, 10]),
            (Mode::Locrian, [0, 1, 3, 5, 6, 8, 10]),
            (Mode::HarmonicMinor, [0, 2, 3, 5, 7, 8, 11]),
            (Mode::MelodicMinor, [0, 2, 3, 5, 7, 9, 11]),
        ];
        let natural_prefix = [0i16, 2, 4, 5, 7, 9, 11];
        let figures: Vec<Figure> = (2..=8).map(|interval| f(interval, 0)).collect();
        let bass = n(NoteLetter::B, 0, 0);

        for (mode, prefix) in mode_prefixes {
            let result = one_result(bass.clone(), figures.clone(), Pitch::from(C), mode).unwrap();
            let expected: Vec<Note> = [
                NoteLetter::C,
                NoteLetter::D,
                NoteLetter::E,
                NoteLetter::F,
                NoteLetter::G,
                NoteLetter::A,
                NoteLetter::B,
            ]
            .into_iter()
            .enumerate()
            .map(|(i, letter)| n(letter, (prefix[i] - natural_prefix[i]) as i8, 1))
            .collect();
            let expected_sounds: Vec<i16> = prefix.iter().map(|step| 24 + step).collect();
            assert_eq!(result[0].bass, bass);
            assert_eq!(result[0].upper_voices, expected);
            assert_eq!(sounds(&result[0].upper_voices), expected_sounds);
        }
    }

    #[test]
    fn figured_bass_contract_relative_deltas_and_only_requested_defaults_are_checked() {
        assert_case(
            n(NoteLetter::D, 0, 4),
            vec![f(3, 0), f(5, 0)],
            Pitch::from(D),
            Mode::Ionian,
            vec![n(NoteLetter::F, 1, 4), n(NoteLetter::A, 0, 4)],
            62,
            &[66, 69],
        );
        assert_case(
            n(NoteLetter::D, 0, 4),
            vec![f(3, 1), f(5, 0)],
            Pitch::from(D),
            Mode::Ionian,
            vec![n(NoteLetter::F, 2, 4), n(NoteLetter::A, 0, 4)],
            62,
            &[67, 69],
        );
        assert_case(
            n(NoteLetter::D, 0, 4),
            vec![f(3, -1), f(5, 0)],
            Pitch::from(D),
            Mode::Ionian,
            vec![n(NoteLetter::F, 0, 4), n(NoteLetter::A, 0, 4)],
            62,
            &[65, 69],
        );

        let extreme_key = Pitch::new(NoteLetter::C, 127);
        assert_case(
            n(NoteLetter::C, 0, 0),
            vec![f(8, 0)],
            extreme_key,
            Mode::Lydian,
            vec![n(NoteLetter::C, 127, 1)],
            12,
            &[151],
        );
        assert_case(
            n(NoteLetter::C, 0, 0),
            vec![f(4, -1)],
            extreme_key,
            Mode::Lydian,
            vec![n(NoteLetter::F, 127, 0)],
            12,
            &[144],
        );
    }

    #[test]
    fn figured_bass_contract_length_mode_empty_and_wide_length_precedence() {
        let tonic = Pitch::from(C);
        let bass = [n(NoteLetter::C, 0, 4)];
        assert_eq!(
            realize(&bass, &[], tonic, Mode::Blues),
            Err(FiguredBassError::LengthMismatch {
                bass_notes: 1,
                figures: 0
            })
        );
        assert_eq!(
            realize(&[], &[vec![f(0, 0)]], tonic, Mode::Ionian),
            Err(FiguredBassError::LengthMismatch {
                bass_notes: 0,
                figures: 1
            })
        );
        let many_bass = vec![n(NoteLetter::C, 0, 4); 300];
        let fewer_figures = vec![vec![]; 299];
        assert_eq!(
            realize(&many_bass, &fewer_figures, tonic, Mode::Ionian),
            Err(FiguredBassError::LengthMismatch {
                bass_notes: 300,
                figures: 299
            })
        );

        for mode in [
            Mode::PentatonicMajor,
            Mode::PentatonicMinor,
            Mode::Blues,
            Mode::Chromatic,
            Mode::WholeTone,
        ] {
            assert_eq!(
                realize(&[], &[], tonic, mode),
                Err(FiguredBassError::UnsupportedKeyMode(mode))
            );
            assert_eq!(
                one_result(n(NoteLetter::C, 0, 4), vec![f(0, 0)], tonic, mode),
                Err(FiguredBassError::UnsupportedKeyMode(mode))
            );
            assert_eq!(
                one_result(n(NoteLetter::C, 0, 4), vec![f(3, 0)], tonic, mode),
                Err(FiguredBassError::UnsupportedKeyMode(mode))
            );
        }
        for mode in supported_modes() {
            assert_eq!(
                realize(&[], &[], tonic, mode).unwrap(),
                Vec::<Realization>::new()
            );
        }
    }

    #[test]
    fn figured_bass_contract_all_lists_preflight_before_physical_work() {
        let tonic = Pitch::from(C);
        let bass = [n(NoteLetter::C, 0, 4)];
        assert_eq!(
            one_result(
                bass[0].clone(),
                vec![f(3, 0), f(3, 1), f(0, 0)],
                tonic,
                Mode::Ionian
            ),
            Err(FiguredBassError::InvalidInterval {
                bass_index: 0,
                figure_index: 2,
                interval: 0
            })
        );
        let basses = [n(NoteLetter::C, 0, 4), n(NoteLetter::C, 0, 4)];
        let lists = [vec![f(3, 0), f(3, 1)], vec![f(0, 0)]];
        assert_eq!(
            realize(&basses, &lists, tonic, Mode::Ionian),
            Err(FiguredBassError::DuplicateInterval {
                bass_index: 0,
                figure_index: 1,
                interval: 3
            })
        );
        let lists = [vec![f(1, 0)], vec![f(0, 0)]];
        assert_eq!(
            realize(&basses, &lists, tonic, Mode::Ionian),
            Err(FiguredBassError::InvalidInterval {
                bass_index: 1,
                figure_index: 0,
                interval: 0
            })
        );
        let invalid_basses = [n(NoteLetter::C, 0, 4)];
        let invalid_lists = [vec![f(0, 0)]];
        let basses_before = invalid_basses.clone();
        let lists_before = invalid_lists.clone();
        assert!(matches!(
            realize(&invalid_basses, &invalid_lists, tonic, Mode::Ionian),
            Err(FiguredBassError::InvalidInterval { .. })
        ));
        assert_eq!(invalid_basses, basses_before);
        assert_eq!(invalid_lists, lists_before);

        let later_raw_zero_basses = [n(NoteLetter::C, 0, 4), n(NoteLetter::C, 0, 4)];
        let later_raw_zero_lists = [vec![f(1, 0)], vec![f(2, 0), f(4, 0), f(0, 0)]];
        let later_raw_zero_basses_before = later_raw_zero_basses.clone();
        let later_raw_zero_lists_before = later_raw_zero_lists.clone();
        assert_eq!(
            realize(
                &later_raw_zero_basses,
                &later_raw_zero_lists,
                tonic,
                Mode::Ionian
            ),
            Err(FiguredBassError::InvalidInterval {
                bass_index: 1,
                figure_index: 2,
                interval: 0
            })
        );
        assert_eq!(later_raw_zero_basses, later_raw_zero_basses_before);
        assert_eq!(later_raw_zero_lists, later_raw_zero_lists_before);

        let later_duplicate_basses = [n(NoteLetter::C, 0, 4), n(NoteLetter::C, 0, 4)];
        let later_duplicate_lists = [vec![f(1, 0)], vec![f(3, 0), f(3, 1)]];
        let later_duplicate_basses_before = later_duplicate_basses.clone();
        let later_duplicate_lists_before = later_duplicate_lists.clone();
        assert_eq!(
            realize(
                &later_duplicate_basses,
                &later_duplicate_lists,
                tonic,
                Mode::Ionian
            ),
            Err(FiguredBassError::DuplicateInterval {
                bass_index: 1,
                figure_index: 1,
                interval: 3
            })
        );
        assert_eq!(later_duplicate_basses, later_duplicate_basses_before);
        assert_eq!(later_duplicate_lists, later_duplicate_lists_before);
    }

    #[test]
    fn figured_bass_contract_reports_first_resolved_physical_error() {
        let key = Pitch::from(C);
        let bass = n(NoteLetter::C, 0, 4);
        assert_eq!(
            one_result(
                bass.clone(),
                vec![f(5, -128), f(3, -128)],
                key,
                Mode::Ionian
            ),
            Err(FiguredBassError::NotAboveBass {
                bass_index: 0,
                interval: 3,
                bass_semitones: 60,
                upper_semitones: -64,
            })
        );
        let basses = [bass.clone(), bass.clone()];
        let lists = [vec![f(1, 0)], vec![f(1, 0)]];
        assert_eq!(
            realize(&basses, &lists, key, Mode::Ionian),
            Err(FiguredBassError::NotAboveBass {
                bass_index: 0,
                interval: 1,
                bass_semitones: 60,
                upper_semitones: 60
            })
        );
    }

    #[test]
    fn figured_bass_contract_strict_sound_no_lift_and_equal_enharmonic_bass() {
        let key = Pitch::from(C);
        assert_eq!(
            one_result(n(NoteLetter::C, 0, 4), vec![f(1, 0)], key, Mode::Ionian),
            Err(FiguredBassError::NotAboveBass {
                bass_index: 0,
                interval: 1,
                bass_semitones: 60,
                upper_semitones: 60
            })
        );
        assert_case(
            n(NoteLetter::C, 0, 4),
            vec![f(1, 1)],
            key,
            Mode::Ionian,
            vec![n(NoteLetter::C, 1, 4)],
            60,
            &[61],
        );
        assert_eq!(
            one_result(n(NoteLetter::B, 1, 3), vec![f(2, 0)], key, Mode::Ionian),
            Err(FiguredBassError::NotAboveBass {
                bass_index: 0,
                interval: 2,
                bass_semitones: 60,
                upper_semitones: 60
            })
        );
        assert_eq!(
            one_result(n(NoteLetter::C, 0, 4), vec![f(2, -2)], key, Mode::Ionian),
            Err(FiguredBassError::NotAboveBass {
                bass_index: 0,
                interval: 2,
                bass_semitones: 60,
                upper_semitones: 60
            })
        );
        assert_eq!(
            one_result(n(NoteLetter::C, 0, 4), vec![f(2, -3)], key, Mode::Ionian),
            Err(FiguredBassError::NotAboveBass {
                bass_index: 0,
                interval: 2,
                bass_semitones: 60,
                upper_semitones: 59
            })
        );
    }

    #[test]
    fn figured_bass_contract_range_payloads_and_accidental_before_octave() {
        assert_eq!(
            one_result(
                n(NoteLetter::D, 0, 4),
                vec![f(3, 127)],
                Pitch::from(D),
                Mode::Ionian
            ),
            Err(FiguredBassError::AccidentalOutOfRange {
                bass_index: 0,
                interval: 3,
                accidental: 128
            })
        );
        assert_eq!(
            one_result(
                n(NoteLetter::G, 0, 4),
                vec![f(3, -128)],
                Pitch::from(F),
                Mode::Ionian
            ),
            Err(FiguredBassError::AccidentalOutOfRange {
                bass_index: 0,
                interval: 3,
                accidental: -129
            })
        );
        assert_eq!(
            one_result(
                n(NoteLetter::E, 0, 255),
                vec![f(2, 127)],
                Pitch::from(D),
                Mode::Ionian
            ),
            Err(FiguredBassError::AccidentalOutOfRange {
                bass_index: 0,
                interval: 2,
                accidental: 128
            })
        );
        assert_eq!(
            one_result(
                n(NoteLetter::B, 0, 255),
                vec![f(2, 127)],
                Pitch::from(D),
                Mode::Ionian
            ),
            Err(FiguredBassError::AccidentalOutOfRange {
                bass_index: 0,
                interval: 2,
                accidental: 128
            })
        );
        assert_eq!(
            one_result(
                n(NoteLetter::B, 0, 255),
                vec![f(2, 0)],
                Pitch::from(C),
                Mode::Ionian
            ),
            Err(FiguredBassError::OctaveOutOfRange {
                bass_index: 0,
                interval: 2,
                octave: 256
            })
        );
        assert_eq!(
            one_result(
                n(NoteLetter::B, 0, 255),
                vec![f(255, 0)],
                Pitch::from(C),
                Mode::Ionian
            ),
            Err(FiguredBassError::OctaveOutOfRange {
                bass_index: 0,
                interval: 255,
                octave: 292
            })
        );
    }

    #[test]
    fn figured_bass_contract_error_trait_display_and_boxed_conversion() {
        fn assert_error_bounds<E: std::error::Error + Send + Sync + 'static>() {}
        assert_error_bounds::<FiguredBassError>();

        let errors = [
            (
                FiguredBassError::LengthMismatch {
                    bass_notes: 1,
                    figures: 2,
                },
                "bass note count 1 does not match figure count 2",
            ),
            (
                FiguredBassError::UnsupportedKeyMode(Mode::Blues),
                "unsupported figured-bass key mode Blues",
            ),
            (
                FiguredBassError::InvalidInterval {
                    bass_index: 0,
                    figure_index: 0,
                    interval: 0,
                },
                "figure 0 at bass index 0 has invalid interval 0",
            ),
            (
                FiguredBassError::DuplicateInterval {
                    bass_index: 0,
                    figure_index: 1,
                    interval: 3,
                },
                "figure 1 at bass index 0 repeats interval 3",
            ),
            (
                FiguredBassError::AccidentalOutOfRange {
                    bass_index: 0,
                    interval: 3,
                    accidental: 128,
                },
                "interval 3 at bass index 0 resolves to accidental 128, outside -128..=127",
            ),
            (
                FiguredBassError::OctaveOutOfRange {
                    bass_index: 0,
                    interval: 2,
                    octave: 256,
                },
                "interval 2 at bass index 0 resolves to written octave 256, outside 0..=255",
            ),
            (
                FiguredBassError::NotAboveBass {
                    bass_index: 0,
                    interval: 1,
                    bass_semitones: 60,
                    upper_semitones: 60,
                },
                "interval 1 at bass index 0 sounds at 60, not above bass sound 60",
            ),
        ];
        for (error, expected_display) in errors {
            let display = error.to_string();
            assert_eq!(display, expected_display);
            assert!(display.chars().next().unwrap().is_lowercase());
            assert!(!display.ends_with('.'));
            assert!(std::error::Error::source(&error).is_none());
            let _boxed: Box<dyn std::error::Error + Send + Sync> = Box::new(error);
        }

        fn use_question_mark() -> Result<Vec<Realization>, Box<dyn std::error::Error + Send + Sync>>
        {
            Ok(realize(
                &[n(NoteLetter::C, 0, 4)],
                &[vec![f(3, 0)]],
                Pitch::from(C),
                Mode::Ionian,
            )?)
        }
        fn use_question_mark_error() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            realize(&[], &[], Pitch::from(C), Mode::Blues)?;
            Ok(())
        }
        assert_eq!(
            use_question_mark().unwrap()[0].upper_voices,
            [n(NoteLetter::E, 0, 4), n(NoteLetter::G, 0, 4)]
        );
        let boxed = use_question_mark_error().unwrap_err();
        assert!(boxed.downcast_ref::<FiguredBassError>().is_some());

        let error = FiguredBassError::UnsupportedKeyMode(Mode::Blues);
        let label = match error {
            FiguredBassError::UnsupportedKeyMode(_) => "mode",
            FiguredBassError::LengthMismatch { .. } => "length",
            _ => "other",
        };
        assert_eq!(label, "mode");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn figured_bass_contract_passive_dto_wire_and_semantic_boundary() {
        let figure: Figure =
            serde_json::from_value(serde_json::json!({"interval": 3, "accidental": 1})).unwrap();
        assert_eq!(figure.interval, 3);
        assert_eq!(figure.accidental, 1);
        let figure_wire = serde_json::json!({"interval": 3, "accidental": 1});
        assert_eq!(serde_json::to_value(&figure).unwrap(), figure_wire);
        assert_eq!(
            serde_json::from_value::<Figure>(figure_wire).unwrap(),
            figure
        );
        let zero: Figure =
            serde_json::from_value(serde_json::json!({"interval": 0, "accidental": 0})).unwrap();
        assert_eq!(
            one_result(
                n(NoteLetter::C, 0, 3),
                vec![zero],
                Pitch::from(C),
                Mode::Ionian
            ),
            Err(FiguredBassError::InvalidInterval {
                bass_index: 0,
                figure_index: 0,
                interval: 0
            })
        );
        let duplicate: Vec<Figure> = serde_json::from_value(serde_json::json!([
            {"interval": 3, "accidental": 0},
            {"interval": 3, "accidental": 1}
        ]))
        .unwrap();
        assert_eq!(
            one_result(
                n(NoteLetter::C, 0, 3),
                duplicate,
                Pitch::from(C),
                Mode::Ionian
            ),
            Err(FiguredBassError::DuplicateInterval {
                bass_index: 0,
                figure_index: 1,
                interval: 3
            })
        );
        assert!(serde_json::from_value::<Figure>(
            serde_json::json!({"interval": 256, "accidental": 0})
        )
        .is_err());
        assert!(serde_json::from_value::<Figure>(
            serde_json::json!({"interval": 3, "accidental": 128})
        )
        .is_err());

        let value = serde_json::json!({
            "bass": {"pitch": {"letter": "C", "accidental": 0}, "octave": 3},
            "upper_voices": [{"pitch": {"letter": "D", "accidental": 0}, "octave": 3}]
        });
        let mut report: Realization = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&report).unwrap(), value);
        report.upper_voices[0].pitch.accidental = 1;
        report.upper_voices.push(n(NoteLetter::G, 0, 3));
        assert_eq!(report.upper_voices.len(), 2);

        let below_bass = serde_json::json!({
            "bass": {"pitch": {"letter": "C", "accidental": 0}, "octave": 4},
            "upper_voices": [{"pitch": {"letter": "B", "accidental": 0}, "octave": 3}]
        });
        let decoded: Realization = serde_json::from_value(below_bass).unwrap();
        assert!(decoded.upper_voices[0].absolute_semitones() < decoded.bass.absolute_semitones());
    }
}
