extern crate music_comp_mt as theory;
use theory::chord::{Number::*, Quality::*, *};
use theory::note::{PitchSymbol::*, *};

fn assert_notes(symbols: &[PitchSymbol], notes: Vec<Note>) {
    for (i, symbol) in symbols.iter().enumerate() {
        assert_eq!(Pitch::from(*symbol), notes[i].pitch);
    }
}

#[cfg(feature = "serde")]
fn duplicate_json_member(json: &str, key: &str) -> String {
    let marker = format!("\"{key}\":");
    let member_start = json.find(&marker).expect("serialized member exists");
    let value_start = member_start + marker.len();
    let bytes = json.as_bytes();
    let mut end = value_start;
    match bytes[value_start] {
        b'"' => {
            end += 1;
            let mut escaped = false;
            while end < bytes.len() {
                let byte = bytes[end];
                end += 1;
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    break;
                }
            }
        }
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut in_string = false;
            let mut escaped = false;
            while end < bytes.len() {
                let byte = bytes[end];
                end += 1;
                if in_string {
                    if escaped {
                        escaped = false;
                    } else if byte == b'\\' {
                        escaped = true;
                    } else if byte == b'"' {
                        in_string = false;
                    }
                } else if byte == b'"' {
                    in_string = true;
                } else if byte == b'{' || byte == b'[' {
                    depth += 1;
                } else if byte == b'}' || byte == b']' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
        }
        _ => {
            while end < bytes.len() && bytes[end] != b',' && bytes[end] != b'}' {
                end += 1;
            }
        }
    }
    let member = &json[member_start..end];
    format!("{{{member},{} }}", &json[1..json.len() - 1])
}

#[cfg(test)]
mod chord_tests {
    use super::*;

    #[test]
    fn test_all_chords_in_c() {
        let chord_tuples = [
            ((C, Major, Triad), vec![C, E, G]),
            ((C, Minor, Triad), vec![C, Eb, G]),
            ((C, Augmented, Triad), vec![C, E, Gs]),
            ((C, Diminished, Triad), vec![C, Eb, Gb]),
            ((C, Suspended2, Triad), vec![C, D, G]),
            ((C, Suspended4, Triad), vec![C, F, G]),
            ((C, Major, Seventh), vec![C, E, G, B]),
            ((C, Minor, Seventh), vec![C, Eb, G, Bb]),
            ((C, Augmented, Seventh), vec![C, E, Gs, Bb]),
            ((C, Augmented, MajorSeventh), vec![C, E, Gs, B]),
            ((C, Diminished, Seventh), vec![C, Eb, Gb, A]),
            ((C, HalfDiminished, Seventh), vec![C, Eb, Gb, Bb]),
            ((C, Minor, MajorSeventh), vec![C, Eb, G, B]),
            ((C, Dominant, Seventh), vec![C, E, G, Bb]),
        ];

        for (chord, pitches) in chord_tuples.iter() {
            let symbols = &mut pitches.clone();
            for inversion in 0..pitches.len() {
                assert_notes(
                    symbols,
                    Chord::with_inversion(Pitch::from(chord.0), chord.1, chord.2, inversion as u8)
                        .notes()
                        .unwrap(),
                );
                symbols.rotate_left(1);
            }
        }
    }

    #[test]
    fn test_inversion_octaves() {
        let chord_desc = (G, Major, Ninth);
        let octaves = [
            [4u8, 4, 5, 5, 5],
            [4, 5, 5, 5, 6],
            [4, 4, 4, 5, 5],
            [4, 4, 5, 5, 6],
            [4, 5, 5, 6, 6],
        ];
        for (inversion, expected_octaves) in octaves.iter().enumerate() {
            let notes = Chord::with_inversion(
                Pitch::from(chord_desc.0),
                chord_desc.1,
                chord_desc.2,
                inversion as u8,
            )
            .notes()
            .unwrap();
            assert_eq!(
                notes
                    .into_iter()
                    .map(|note| note.octave)
                    .collect::<Vec<u8>>(),
                *expected_octaves
            );
        }
    }

    #[test]
    fn test_regex() {
        let chord = Chord::from_regex("F major");
        assert!(chord.is_ok());
        let chord = chord.unwrap();
        assert_notes(&[F, A, C], chord.notes().unwrap());
        assert_eq!(chord.inversion(), 0);
    }

    #[test]
    fn test_inversion_regex() {
        let chord = Chord::from_regex("F/C");
        let chord_num = Chord::from_regex("F/2");
        assert!(chord.is_ok());
        assert!(chord_num.is_ok());
        let chord = chord.unwrap();
        let chord_num = chord_num.unwrap();
        assert_notes(&[C, F, A], chord.notes().unwrap());
        assert_notes(&[C, F, A], chord_num.notes().unwrap());
        assert_eq!(chord.inversion(), 2);
        assert_eq!(chord_num.inversion(), 2);
    }

    #[test]
    fn test_chord_from_string() {
        let c = Pitch::try_parse("C").unwrap();
        let chord_tuples = [
            ((c, Major, Triad), "C E G"),
            ((c, Minor, Triad), "C Ds G"),
            ((c, Augmented, Triad), "C E Gs"),
            ((c, Diminished, Triad), "C Ds Fs"),
            ((c, Suspended2, Triad), "C D G"),
            ((c, Suspended4, Triad), "C F G"),
            ((c, Major, Seventh), "C E G B"),
            ((c, Minor, Seventh), "C Ds G As"),
            ((c, Augmented, Seventh), "C E Gs As"),
            ((c, Augmented, MajorSeventh), "C, E, Gs, B"),
            ((c, Diminished, Seventh), "C, Ds, Fs, A"),
            ((c, HalfDiminished, Seventh), "C, Ds, Fs, As"),
            ((c, Minor, MajorSeventh), "C, Ds, G, B"),
            ((c, Dominant, Seventh), "C, E, G, As"),
        ];

        for chord_pair in chord_tuples.iter() {
            let chord = Chord::from_string(chord_pair.1).unwrap();
            let (root, quality, number) = (chord.root(), chord.quality(), chord.number());
            assert_eq!((root, quality, number), (chord_pair.0));
        }
    }

    #[test]
    fn test_invalid_chord_regex() {
        // Test definitely invalid chord strings
        let invalid_chords = vec!["", "123", "!@#$%"];

        for invalid_chord in invalid_chords {
            assert!(
                Chord::from_regex(invalid_chord).is_err(),
                "Expected error for: {}",
                invalid_chord
            );
        }
    }

    #[test]
    fn test_chord_from_interval_errors() {
        // Test unknown interval patterns
        let root = Pitch::new(NoteLetter::C, 0);

        // Test with invalid interval patterns
        let invalid_patterns = vec![
            vec![1, 2],          // Too few intervals for any chord
            vec![5, 5, 5, 5, 5], // Nonsensical pattern
            vec![13, 14, 15],    // Intervals too large
        ];

        for pattern in invalid_patterns {
            let result = Chord::from_interval(root, &pattern);
            assert!(
                result.is_err(),
                "Expected error for interval pattern: {:?}",
                pattern
            );
        }
    }

    #[test]
    fn test_chord_default() {
        let default_chord = Chord::default();

        // Verify default chord properties
        assert_eq!(default_chord.root(), Pitch::new(NoteLetter::C, 0));
        assert_eq!(default_chord.octave(), 4);
        assert_eq!(default_chord.quality(), Quality::Major);
        assert_eq!(default_chord.number(), Number::Triad);
        assert_eq!(default_chord.inversion(), 0);

        // Default chord has empty intervals, so we need to create one properly
        let c_major = Chord::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad);
        let notes = c_major.notes().unwrap();
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::E, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::G, 0));
    }

    #[test]
    fn test_chord_from_interval() {
        let root = Pitch::new(NoteLetter::C, 0);

        // Major triad intervals: [4, 3]
        let major_triad = Chord::from_interval(root, &[4, 3]).unwrap();
        let notes = major_triad.notes().unwrap();
        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].pitch, root);
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::E, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::G, 0));

        // Minor triad intervals: [3, 4]
        let minor_triad = Chord::from_interval(root, &[3, 4]).unwrap();
        let notes = minor_triad.notes().unwrap();
        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].pitch, root);
        assert_eq!(notes[1].pitch.as_u8(), 3); // Eb
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::G, 0));

        // Dominant seventh: [4, 3, 3]
        let dom7 = Chord::from_interval(root, &[4, 3, 3]).unwrap();
        let notes = dom7.notes().unwrap();
        assert_eq!(notes.len(), 4);
        assert_eq!(notes[3].pitch.as_u8(), 10); // Bb
    }

    #[test]
    fn test_chord_intervals() {
        // Test that chord_intervals returns correct intervals for various chord types
        let major_triad_intervals = Chord::chord_intervals(Quality::Major, Number::Triad);
        assert_eq!(major_triad_intervals.len(), 2);
        assert_eq!(major_triad_intervals[0].semitone_count, 4);
        assert_eq!(major_triad_intervals[1].semitone_count, 3);

        let minor_seventh_intervals = Chord::chord_intervals(Quality::Minor, Number::Seventh);
        assert_eq!(minor_seventh_intervals.len(), 3);
        assert_eq!(minor_seventh_intervals[0].semitone_count, 3);
        assert_eq!(minor_seventh_intervals[1].semitone_count, 4);
        assert_eq!(minor_seventh_intervals[2].semitone_count, 3);

        let dim_triad_intervals = Chord::chord_intervals(Quality::Diminished, Number::Triad);
        assert_eq!(dim_triad_intervals.len(), 2);
        assert_eq!(dim_triad_intervals[0].semitone_count, 3);
        assert_eq!(dim_triad_intervals[1].semitone_count, 3);
    }

    #[test]
    fn core_sound_contract_complete_chord_kind_recipe_table() {
        let numbers = [Triad, Seventh, MajorSeventh, Ninth, Eleventh, Thirteenth];
        let recipes = [
            (
                Major,
                vec![
                    vec![4, 3],
                    vec![4, 3, 4],
                    vec![4, 3, 4],
                    vec![4, 3, 4, 3],
                    vec![4, 3, 4, 3, 3],
                    vec![4, 3, 4, 3, 3, 4],
                ],
            ),
            (
                Minor,
                vec![
                    vec![3, 4],
                    vec![3, 4, 3],
                    vec![3, 4, 4],
                    vec![3, 4, 3, 4],
                    vec![3, 4, 3, 4, 3],
                    vec![3, 4, 3, 4, 3, 4],
                ],
            ),
            (
                Diminished,
                vec![
                    vec![3, 3],
                    vec![3, 3, 3],
                    vec![3, 3, 5],
                    vec![3, 3, 3, 5],
                    vec![3, 3, 3, 5, 3],
                    vec![3, 3, 3, 5, 3, 4],
                ],
            ),
            (
                Augmented,
                vec![
                    vec![4, 4],
                    vec![4, 4, 2],
                    vec![4, 4, 3],
                    vec![4, 4, 2, 4],
                    vec![4, 4, 2, 4, 3],
                    vec![4, 4, 2, 4, 3, 4],
                ],
            ),
            (
                HalfDiminished,
                vec![
                    vec![3, 3],
                    vec![3, 3, 4],
                    vec![3, 3, 5],
                    vec![3, 3, 4, 4],
                    vec![3, 3, 4, 4, 3],
                    vec![3, 3, 4, 4, 3, 4],
                ],
            ),
            (
                Dominant,
                vec![
                    vec![4, 3],
                    vec![4, 3, 3],
                    vec![4, 3, 4],
                    vec![4, 3, 3, 4],
                    vec![4, 3, 3, 4, 3],
                    vec![4, 3, 3, 4, 3, 4],
                ],
            ),
            (
                Suspended2,
                vec![
                    vec![2, 5],
                    vec![2, 5, 3],
                    vec![2, 5],
                    vec![2, 5],
                    vec![2, 5],
                    vec![2, 5],
                ],
            ),
            (
                Suspended4,
                vec![
                    vec![5, 2],
                    vec![5, 2, 3],
                    vec![5, 2],
                    vec![5, 2],
                    vec![5, 2],
                    vec![5, 2],
                ],
            ),
        ];

        for (quality, expected_by_number) in recipes {
            for (number, expected) in numbers.into_iter().zip(expected_by_number) {
                let chord = Chord::new(Pitch::from(C), quality, number);
                let actual = chord
                    .intervals()
                    .iter()
                    .map(|interval| interval.semitone_count)
                    .collect::<Vec<_>>();
                assert_eq!(actual, expected, "{quality:?} {number:?}");
            }
        }
    }

    #[test]
    fn core_sound_contract_chord_spelling_written_octaves_and_sound() {
        let cb_major = Chord::new(Pitch::new(NoteLetter::C, -1), Major, Triad);
        let cb_notes = cb_major.notes().unwrap();
        assert_eq!(
            cb_notes
                .iter()
                .map(|note| (note.pitch.to_string(), note.octave))
                .collect::<Vec<_>>(),
            [
                ("Cb".to_string(), 4),
                ("Eb".to_string(), 4),
                ("Gb".to_string(), 4)
            ]
        );
        assert_eq!(
            cb_notes
                .iter()
                .map(|note| note.absolute_semitones())
                .collect::<Vec<_>>(),
            [59, 63, 66]
        );

        let c_sharp_major_seventh = Chord::new(Pitch::new(NoteLetter::C, 1), Major, MajorSeventh);
        let c_sharp_notes = c_sharp_major_seventh.notes().unwrap();
        assert_eq!(c_sharp_notes[3].pitch, Pitch::new(NoteLetter::B, 1));
        assert_eq!(c_sharp_notes[3].octave, 4);
        assert_eq!(c_sharp_notes[3].absolute_semitones(), 72);

        let expected_pitches = [
            [G, B, D, Fs, A],
            [B, D, Fs, A, G],
            [D, Fs, A, G, B],
            [Fs, A, G, B, D],
            [A, G, B, D, Fs],
        ];
        let expected_octaves = [
            [4u8, 4, 5, 5, 5],
            [4, 5, 5, 5, 6],
            [4, 4, 4, 5, 5],
            [4, 4, 5, 5, 6],
            [4, 5, 5, 6, 6],
        ];
        let expected_sounds = [
            [67i16, 71, 74, 78, 81],
            [71, 74, 78, 81, 91],
            [62, 66, 69, 79, 83],
            [66, 69, 79, 83, 86],
            [69, 79, 83, 86, 90],
        ];
        for inversion in 0..5 {
            let notes = Chord::with_inversion(Pitch::from(G), Major, Ninth, inversion as u8)
                .notes()
                .unwrap();
            assert_eq!(
                notes.iter().map(|note| note.pitch).collect::<Vec<_>>(),
                expected_pitches[inversion]
                    .iter()
                    .copied()
                    .map(Pitch::from)
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                notes.iter().map(|note| note.octave).collect::<Vec<_>>(),
                expected_octaves[inversion]
            );
            assert_eq!(
                notes
                    .iter()
                    .map(|note| note.absolute_semitones())
                    .collect::<Vec<_>>(),
                expected_sounds[inversion]
            );
        }

        let mut ab_minor_first_inversion =
            Chord::with_inversion(Pitch::new(NoteLetter::A, -1), Minor, Triad, 1);
        ab_minor_first_inversion.set_octave(0);
        let low_notes = ab_minor_first_inversion.notes().unwrap();
        assert_eq!(
            low_notes
                .iter()
                .map(|note| (note.pitch.to_string(), note.octave))
                .collect::<Vec<_>>(),
            [
                ("Cb".to_string(), 0),
                ("Eb".to_string(), 0),
                ("Ab".to_string(), 0)
            ]
        );
        assert_eq!(
            low_notes
                .iter()
                .map(|note| note.absolute_semitones())
                .collect::<Vec<_>>(),
            [11, 15, 20]
        );
        assert_eq!(
            ab_minor_first_inversion.pitch_classes_in_chord_order(),
            [11, 3, 8]
        );

        let high = Chord::with_inversion(Pitch::from(B), Major, Triad, 0);
        let mut high = high;
        high.set_octave(u8::MAX);
        assert_eq!(
            high.notes(),
            Err(ChordError::Note(
                theory::note::NoteError::UnrepresentableNote {
                    pitch: Pitch::new(NoteLetter::D, 1),
                    absolute_semitones: 3_087,
                }
            ))
        );
    }

    #[test]
    fn core_sound_contract_chord_setters_normalize_kind_and_ordered_extensions() {
        let mut chord = Chord::new(Pitch::from(C), Major, Triad);
        chord.set_root(Pitch::new(NoteLetter::B, 1));
        chord.set_octave(3);
        chord.set_inversion(255);
        assert_eq!(chord.root(), Pitch::new(NoteLetter::B, 1));
        assert_eq!(chord.octave(), 3);
        assert_eq!(chord.inversion(), 0);

        chord.set_kind(Diminished, Thirteenth);
        assert_eq!(chord.quality(), Diminished);
        assert_eq!(chord.number(), Thirteenth);
        assert_eq!(
            chord
                .intervals()
                .iter()
                .map(|interval| interval.semitone_count)
                .collect::<Vec<_>>(),
            [3, 3, 3, 5, 3, 4]
        );

        chord.set_root(Pitch::from(C));
        chord.set_octave(u8::MAX);
        chord.set_inversion(1);
        assert_eq!(chord.pitch_classes_in_chord_order(), [3, 6, 9, 2, 5, 9, 0]);
        chord.set_inversion(0);
        assert_eq!(chord.pitch_classes_in_chord_order(), [0, 3, 6, 9, 2, 5, 9]);
        assert!(chord.notes().is_err());

        chord.set_inversion(255);
        assert_eq!(chord.inversion(), 3);
        chord.set_kind(Suspended4, Triad);
        assert_eq!(chord.inversion(), 0);
        assert_eq!(chord.quality(), Suspended4);
        assert_eq!(chord.number(), Triad);
        assert_eq!(
            chord
                .intervals()
                .iter()
                .map(|interval| interval.semitone_count)
                .collect::<Vec<_>>(),
            [5, 2]
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn core_sound_contract_chord_triad_inversion_wire_boundary() {
        let chord = Chord::with_inversion(Pitch::from(C), Major, Triad, 2);
        let wire = serde_json::to_value(&chord).unwrap();
        assert_eq!(wire.as_object().unwrap().len(), 6);

        let decoded = serde_json::from_value::<Chord>(wire.clone()).unwrap();
        assert_eq!(decoded, chord);
        assert_eq!(decoded.inversion(), 2);
        assert_eq!(
            decoded
                .intervals()
                .iter()
                .map(|interval| interval.semitone_count)
                .collect::<Vec<_>>(),
            [4, 3]
        );

        let mut invalid = wire;
        invalid["inversion"] = serde_json::json!(3);
        assert!(serde_json::from_value::<Chord>(invalid).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn core_sound_contract_chord_dependent_wire_validation() {
        let value = serde_json::to_value(Chord::default()).unwrap();
        let decoded = serde_json::from_value::<Chord>(value.clone()).unwrap();
        assert_eq!(decoded, Chord::default());
        assert_eq!(value.as_object().unwrap().len(), 6);
        let json = serde_json::to_string(&value).unwrap();
        for key in [
            "root",
            "octave",
            "intervals",
            "quality",
            "number",
            "inversion",
        ] {
            let mut missing = value.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert!(
                serde_json::from_value::<Chord>(missing).is_err(),
                "missing {key}"
            );
            let duplicate = duplicate_json_member(&json, key);
            assert!(
                serde_json::from_str::<Chord>(&duplicate).is_err(),
                "duplicate {key}"
            );
        }

        let mut unknown = value.clone();
        unknown["extra"] = serde_json::json!(true);
        assert!(serde_json::from_value::<Chord>(unknown).is_err());

        let mut stale_kind = value.clone();
        stale_kind["quality"] = serde_json::json!("Minor");
        assert!(serde_json::from_value::<Chord>(stale_kind).is_err());

        let mut stale_interval_metadata = value.clone();
        stale_interval_metadata["intervals"][0]["quality"] = serde_json::json!("Minor");
        assert!(serde_json::from_value::<Chord>(stale_interval_metadata).is_err());

        let mut inversion = value.clone();
        inversion["inversion"] = serde_json::json!(255);
        assert!(serde_json::from_value::<Chord>(inversion).is_err());

        let mut equivalent = value.clone();
        equivalent["quality"] = serde_json::json!("Dominant");
        let equivalent = serde_json::from_value::<Chord>(equivalent).unwrap();
        assert_eq!(equivalent.quality(), Dominant);
        assert_eq!(
            equivalent
                .intervals()
                .iter()
                .map(|interval| interval.semitone_count)
                .collect::<Vec<_>>(),
            [4, 3]
        );

        let mut high = Chord::new(Pitch::from(B), Major, Triad);
        high.set_octave(u8::MAX);
        let high_wire = serde_json::to_value(&high).unwrap();
        let high_decoded = serde_json::from_value::<Chord>(high_wire).unwrap();
        assert_eq!(high_decoded, high);
        assert!(high_decoded.notes().is_err());
    }
}
