extern crate music_comp_mt as theory;
use theory::interval::Interval;
use theory::note::{PitchSymbol::*, *};
use theory::scale::Mode::*;
use theory::scale::ScaleType::*;
use theory::scale::*;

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
mod scale_tests {
    use super::*;

    #[test]
    fn test_all_scales_in_c() {
        let scale_tuples = [
            ((Diatonic, Some(Ionian)), vec![C, D, E, F, G, A, B, C]),
            ((Diatonic, Some(Dorian)), vec![C, D, Eb, F, G, A, Bb, C]), // Uses Bb major key signature (2 flats)
            ((Diatonic, Some(Phrygian)), vec![C, Db, Eb, F, G, Ab, Bb, C]), // Uses Ab major key signature (4 flats)
            ((Diatonic, Some(Lydian)), vec![C, D, E, Fs, G, A, B, C]), // Uses G major key signature (1 sharp)
            ((Diatonic, Some(Mixolydian)), vec![C, D, E, F, G, A, Bb, C]), // Uses F major key signature (1 flat)
            ((Diatonic, Some(Aeolian)), vec![C, D, Eb, F, G, Ab, Bb, C]), // Uses Eb major key signature (3 flats)
            ((Diatonic, Some(Locrian)), vec![C, Db, Eb, F, Gb, Ab, Bb, C]), // Uses Db major key signature (5 flats)
            (
                (ScaleType::HarmonicMinor, None),
                vec![C, D, Eb, F, G, Ab, B, C], // Uses C minor key sig (Eb major = 3 flats)
            ),
            (
                (ScaleType::MelodicMinor, None),
                vec![C, D, Eb, F, G, A, B, C], // Uses C minor key sig (Eb major = 3 flats)
            ),
        ];

        for (scale_tuple, pitches) in scale_tuples.iter() {
            let (scale_type, mode) = scale_tuple;
            let scale_ascending =
                Scale::new(*scale_type, Pitch::from(C), 4, *mode, Direction::Ascending).unwrap();
            assert_notes(pitches, scale_ascending.notes().unwrap());

            // Melodic minor descending uses natural minor — don't test as reversed ascending
            if *scale_type != ScaleType::MelodicMinor {
                let scale_descending =
                    Scale::new(*scale_type, Pitch::from(C), 4, *mode, Direction::Descending)
                        .unwrap();
                let mut pitches_descending = pitches.clone();
                pitches_descending.reverse();
                assert_notes(&pitches_descending, scale_descending.notes().unwrap());
            }

            if scale_ascending.scale_type() == Diatonic {
                if let Some(mode) = scale_ascending.mode() {
                    assert!(mode.is_diatonic());
                }
            }
        }

        // Melodic minor descending uses natural minor (Aeolian) intervals
        let mel_minor_desc = Scale::new(
            ScaleType::MelodicMinor,
            Pitch::from(C),
            4,
            None,
            Direction::Descending,
        )
        .unwrap();
        // C descending melodic minor: C Bb Ab G F Eb D C
        assert_notes(
            &[C, Bb, Ab, G, F, Eb, D, C],
            mel_minor_desc.notes().unwrap(),
        );
    }

    #[test]
    fn test_octave_increment() {
        let scale = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::G, 0),
            5,
            Some(Mode::Mixolydian),
            Direction::Ascending,
        )
        .unwrap();

        for (i, note) in scale.notes().unwrap().iter().enumerate() {
            assert_eq!(note.octave, if i <= 2 { 5 } else { 6 });
        }
    }

    #[test]
    fn test_absolute_intervals() {
        let scale = Scale::new(
            Diatonic,
            Pitch::new(NoteLetter::C, 0),
            4,
            Some(Ionian),
            Direction::Ascending,
        )
        .unwrap();
        let intervals = scale.absolute_intervals();
        assert_eq!(
            intervals,
            vec![
                Interval::from_semitone(0).unwrap(),
                Interval::from_semitone(2).unwrap(),
                Interval::from_semitone(4).unwrap(),
                Interval::from_semitone(5).unwrap(),
                Interval::from_semitone(7).unwrap(),
                Interval::from_semitone(9).unwrap(),
                Interval::from_semitone(11).unwrap(),
            ]
        );
    }

    #[test]
    fn test_enharmonic_scales() {
        // Structure: (note1_letter, note1_acc, note2_letter, note2_acc, mode, scale_type, description)
        let test_cases = vec![
            // Major scale (Ionian) enharmonic pairs
            (
                NoteLetter::C,
                1,
                NoteLetter::D,
                -1,
                Some(Ionian),
                Diatonic,
                "C♯ major and D♭ major",
            ),
            (
                NoteLetter::F,
                1,
                NoteLetter::G,
                -1,
                Some(Ionian),
                Diatonic,
                "F♯ major and G♭ major",
            ),
            (
                NoteLetter::B,
                1,
                NoteLetter::C,
                0,
                Some(Ionian),
                Diatonic,
                "B♯ major and C major",
            ),
            (
                NoteLetter::E,
                1,
                NoteLetter::F,
                0,
                Some(Ionian),
                Diatonic,
                "E♯ major and F major",
            ),
            // Minor scale (Aeolian) enharmonic pairs
            (
                NoteLetter::A,
                1,
                NoteLetter::B,
                -1,
                Some(Aeolian),
                Diatonic,
                "A♯ minor and B♭ minor",
            ),
            (
                NoteLetter::D,
                1,
                NoteLetter::E,
                -1,
                Some(Aeolian),
                Diatonic,
                "D♯ minor and E♭ minor",
            ),
            (
                NoteLetter::G,
                1,
                NoteLetter::A,
                -1,
                Some(Aeolian),
                Diatonic,
                "G♯ minor and A♭ minor",
            ),
            // Double accidentals
            (
                NoteLetter::C,
                2,
                NoteLetter::D,
                0,
                Some(Ionian),
                Diatonic,
                "C𝄪 major and D major",
            ),
            (
                NoteLetter::F,
                -2,
                NoteLetter::E,
                -1,
                Some(Ionian),
                Diatonic,
                "F𝄫 major and E♭ major",
            ),
            // Other modes
            (
                NoteLetter::D,
                1,
                NoteLetter::E,
                -1,
                Some(Dorian),
                Diatonic,
                "D♯ dorian and E♭ dorian",
            ),
            (
                NoteLetter::E,
                1,
                NoteLetter::F,
                0,
                Some(Phrygian),
                Diatonic,
                "E♯ phrygian and F phrygian",
            ),
            (
                NoteLetter::F,
                1,
                NoteLetter::G,
                -1,
                Some(Lydian),
                Diatonic,
                "F♯ lydian and G♭ lydian",
            ),
            (
                NoteLetter::G,
                1,
                NoteLetter::A,
                -1,
                Some(Mixolydian),
                Diatonic,
                "G♯ mixolydian and A♭ mixolydian",
            ),
            (
                NoteLetter::B,
                1,
                NoteLetter::C,
                0,
                Some(Locrian),
                Diatonic,
                "B♯ locrian and C locrian",
            ),
            // Melodic minor enharmonic pairs
            (
                NoteLetter::C,
                1,
                NoteLetter::D,
                -1,
                None,
                ScaleType::MelodicMinor,
                "C♯ melodic minor and D♭ melodic minor",
            ),
            (
                NoteLetter::F,
                1,
                NoteLetter::G,
                -1,
                None,
                ScaleType::MelodicMinor,
                "F♯ melodic minor and G♭ melodic minor",
            ),
        ];

        for (note1_letter, note1_acc, note2_letter, note2_acc, mode, scale_type, description) in
            test_cases
        {
            let scale1 = Scale::new(
                scale_type,
                Pitch::new(note1_letter, note1_acc),
                4,
                mode,
                Direction::Ascending,
            )
            .unwrap();

            let scale2 = Scale::new(
                scale_type,
                Pitch::new(note2_letter, note2_acc),
                4,
                mode,
                Direction::Ascending,
            )
            .unwrap();

            // Verify that the semitone values are the same
            let notes1: Vec<u8> = scale1
                .notes()
                .unwrap()
                .iter()
                .map(|n| n.pitch.as_u8())
                .collect();
            let notes2: Vec<u8> = scale2
                .notes()
                .unwrap()
                .iter()
                .map(|n| n.pitch.as_u8())
                .collect();
            assert_eq!(
                notes1, notes2,
                "{} should be enharmonically equivalent",
                description
            );

            // Verify intervals are consistent
            assert_eq!(
                scale1.absolute_intervals(),
                scale2.absolute_intervals(),
                "Intervals should be the same for {}",
                description
            );
        }
    }

    #[test]
    fn test_invalid_scale_regex() {
        // Test invalid scale strings
        let invalid_scales = vec![
            "",
            "invalid scale",
            "XYZ major",
            "C invalid mode",
            "123 scale",
            "!@#$%",
        ];

        for invalid_scale in invalid_scales {
            assert!(
                Scale::from_regex(invalid_scale).is_err(),
                "Expected error for: {}",
                invalid_scale
            );
        }
    }

    #[test]
    fn test_scale_default() {
        let default_scale = Scale::default();
        assert_eq!(default_scale.tonic(), Pitch::new(NoteLetter::C, 0));
        assert_eq!(default_scale.octave(), 4);
        assert_eq!(default_scale.scale_type(), ScaleType::Diatonic);
        assert_eq!(default_scale.mode(), Some(Mode::Ionian));
        assert_eq!(default_scale.direction(), Direction::Ascending);
    }

    #[test]
    fn test_scale_descending() {
        let c_major_desc =
            Scale::from_regex_in_direction("C major", Direction::Descending).unwrap();
        let notes = c_major_desc.notes().unwrap();

        // In descending order, starting from C going down
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(notes[0].octave, 4);

        // Should go down to B in the lower octave
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::B, 0));
        assert_eq!(notes[1].octave, 3);
    }

    #[test]
    fn test_scale_new_with_modes() {
        // Test creating scales with different modes
        let root = Pitch::new(NoteLetter::D, 0);

        let dorian = Scale::new(
            ScaleType::Diatonic,
            root,
            4,
            Some(Mode::Dorian),
            Direction::Ascending,
        )
        .unwrap();

        let notes = dorian.notes().unwrap();
        assert_eq!(notes[0].pitch, root);

        // D Dorian has the same notes as C major
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::F, 0)); // Natural F, not F#
    }

    #[test]
    fn core_sound_contract_scale_compatibility_matrix_and_ordered_views() {
        let scale_types = [
            ScaleType::Diatonic,
            ScaleType::MelodicMinor,
            ScaleType::HarmonicMinor,
            ScaleType::PentatonicMajor,
            ScaleType::PentatonicMinor,
            ScaleType::Blues,
            ScaleType::Chromatic,
            ScaleType::WholeTone,
            ScaleType::Octatonic,
        ];
        let modes = [
            None,
            Some(Mode::Ionian),
            Some(Mode::Dorian),
            Some(Mode::Phrygian),
            Some(Mode::Lydian),
            Some(Mode::Mixolydian),
            Some(Mode::Aeolian),
            Some(Mode::Locrian),
            Some(Mode::HarmonicMinor),
            Some(Mode::MelodicMinor),
            Some(Mode::PentatonicMajor),
            Some(Mode::PentatonicMinor),
            Some(Mode::Blues),
            Some(Mode::Chromatic),
            Some(Mode::WholeTone),
        ];
        let directions = [Direction::Ascending, Direction::Descending];
        let compatible = |scale_type, mode| {
            matches!(
                (scale_type, mode),
                (ScaleType::Diatonic, None)
                    | (
                        ScaleType::Diatonic,
                        Some(
                            Mode::Ionian
                                | Mode::Dorian
                                | Mode::Phrygian
                                | Mode::Lydian
                                | Mode::Mixolydian
                                | Mode::Aeolian
                                | Mode::Locrian,
                        ),
                    )
                    | (ScaleType::HarmonicMinor, None | Some(Mode::HarmonicMinor))
                    | (ScaleType::MelodicMinor, None | Some(Mode::MelodicMinor))
                    | (
                        ScaleType::PentatonicMajor,
                        None | Some(Mode::PentatonicMajor)
                    )
                    | (
                        ScaleType::PentatonicMinor,
                        None | Some(Mode::PentatonicMinor)
                    )
                    | (ScaleType::Blues, None | Some(Mode::Blues))
                    | (ScaleType::Chromatic, None | Some(Mode::Chromatic))
                    | (ScaleType::WholeTone, None | Some(Mode::WholeTone))
                    | (ScaleType::Octatonic, None)
            )
        };

        let mut requests = 0;
        let mut accepted = 0;
        let mut rejected = 0;
        for scale_type in scale_types {
            for mode in modes {
                for direction in directions {
                    requests += 1;
                    let allowed = compatible(scale_type, mode);
                    let result =
                        Scale::new(scale_type, Pitch::new(NoteLetter::C, 0), 4, mode, direction);
                    if allowed {
                        accepted += 1;
                        let scale = result.unwrap();
                        let notes = scale.notes().unwrap();
                        let physical_pcs = notes
                            .iter()
                            .map(|note| note.pitch.as_u8())
                            .collect::<Vec<_>>();
                        assert_eq!(scale.pitch_classes_in_traversal_order(), physical_pcs);
                    } else {
                        rejected += 1;
                        assert_eq!(
                            result,
                            Err(ScaleError::IncompatibleMode {
                                scale_type,
                                mode: mode.unwrap(),
                            })
                        );
                    }
                }
            }
        }
        assert_eq!((requests, accepted, rejected), (270, 46, 224));

        let mut scale = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::C, 0),
            4,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap();
        let before = scale.clone();
        assert_eq!(
            scale.set_pattern(
                ScaleType::PentatonicMajor,
                Some(Mode::Dorian),
                Direction::Descending,
            ),
            Err(ScaleError::IncompatibleMode {
                scale_type: ScaleType::PentatonicMajor,
                mode: Mode::Dorian,
            })
        );
        assert_eq!(scale, before, "rejected set_pattern must be atomic");

        let descending = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::C, 0),
            4,
            Some(Mode::Ionian),
            Direction::Descending,
        )
        .unwrap();
        assert_eq!(
            descending.absolute_intervals(),
            [0, 2, 4, 5, 7, 9, 11]
                .into_iter()
                .map(|value| Interval::from_semitone(value).unwrap())
                .collect::<Vec<_>>()
        );

        let high = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::C, 0),
            u8::MAX,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap();
        assert!(!high.pitch_classes_in_traversal_order().is_empty());
        assert!(matches!(
            high.notes(),
            Err(ScaleError::Note(
                theory::note::NoteError::UnrepresentableNote { .. }
            ))
        ));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn core_sound_contract_scale_dependent_wire_validation() {
        let scale = Scale::new(
            ScaleType::MelodicMinor,
            Pitch::new(NoteLetter::C, 0),
            4,
            None,
            Direction::Ascending,
        )
        .unwrap();
        let value = serde_json::to_value(&scale).unwrap();
        assert_eq!(value.as_object().unwrap().len(), 6);
        assert!(value["mode"].is_null());
        assert_eq!(
            serde_json::from_value::<Scale>(value.clone()).unwrap(),
            scale
        );

        let json = serde_json::to_string(&value).unwrap();
        for key in [
            "tonic",
            "octave",
            "scale_type",
            "mode",
            "intervals",
            "direction",
        ] {
            let mut missing = value.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert!(
                serde_json::from_value::<Scale>(missing).is_err(),
                "missing {key}"
            );
            let duplicate = duplicate_json_member(&json, key);
            assert!(
                serde_json::from_str::<Scale>(&duplicate).is_err(),
                "duplicate {key}"
            );
        }

        let mut unknown = value.clone();
        unknown["extra"] = serde_json::json!(true);
        assert!(serde_json::from_value::<Scale>(unknown).is_err());

        let mut incompatible = serde_json::to_value(Scale::default()).unwrap();
        incompatible["mode"] = serde_json::json!("HarmonicMinor");
        assert!(serde_json::from_value::<Scale>(incompatible).is_err());

        let mut stale_melodic_direction = value.clone();
        stale_melodic_direction["direction"] = serde_json::json!("Descending");
        assert!(serde_json::from_value::<Scale>(stale_melodic_direction).is_err());

        let mut stale_recipe = serde_json::to_value(Scale::default()).unwrap();
        stale_recipe["intervals"][0]["semitone_count"] = serde_json::json!(3);
        assert!(serde_json::from_value::<Scale>(stale_recipe).is_err());

        let mut equivalent_direction = serde_json::to_value(Scale::default()).unwrap();
        equivalent_direction["direction"] = serde_json::json!("Descending");
        let decoded = serde_json::from_value::<Scale>(equivalent_direction).unwrap();
        assert_eq!(decoded.direction(), Direction::Descending);
        assert_eq!(decoded.intervals(), Scale::default().intervals());

        let high = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(NoteLetter::C, 0),
            u8::MAX,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap();
        let high_wire = serde_json::to_value(&high).unwrap();
        assert_eq!(serde_json::from_value::<Scale>(high_wire).unwrap(), high);
        assert!(high.notes().is_err());
    }
    #[test]
    fn extracted_prefixes_preserve_all_scale_requests() {
        let scale_types = [
            ScaleType::Diatonic,
            ScaleType::MelodicMinor,
            ScaleType::HarmonicMinor,
            ScaleType::PentatonicMajor,
            ScaleType::PentatonicMinor,
            ScaleType::Blues,
            ScaleType::Chromatic,
            ScaleType::WholeTone,
            ScaleType::Octatonic,
        ];
        let modes = [
            None,
            Some(Mode::Ionian),
            Some(Mode::Dorian),
            Some(Mode::Phrygian),
            Some(Mode::Lydian),
            Some(Mode::Mixolydian),
            Some(Mode::Aeolian),
            Some(Mode::Locrian),
            Some(Mode::HarmonicMinor),
            Some(Mode::MelodicMinor),
            Some(Mode::PentatonicMajor),
            Some(Mode::PentatonicMinor),
            Some(Mode::Blues),
            Some(Mode::Chromatic),
            Some(Mode::WholeTone),
        ];
        let directions = [Direction::Ascending, Direction::Descending];
        let mut requests = 0;
        let mut accepted = 0;
        let mut rejected = 0;
        for scale_type in scale_types {
            for mode in modes {
                for direction in directions {
                    for tonic in 0..12 {
                        requests += 1;
                        let result =
                            Scale::new(scale_type, Pitch::from_u8(tonic), 4, mode, direction);
                        match result {
                            Ok(scale) => {
                                accepted += 1;
                                let steps = scale.intervals();
                                let expected: Vec<_> = (0..steps.len())
                                    .map(|i| {
                                        let sum: u16 = steps[..i]
                                            .iter()
                                            .map(|step| u16::from(step.semitone_count))
                                            .sum();
                                        Interval::from_semitone(u8::try_from(sum).unwrap()).unwrap()
                                    })
                                    .collect();
                                assert_eq!(scale.absolute_intervals(), expected);
                            }
                            Err(ScaleError::IncompatibleMode {
                                scale_type: actual,
                                mode: actual_mode,
                            }) => {
                                rejected += 1;
                                assert_eq!(actual, scale_type);
                                assert_eq!(Some(actual_mode), mode);
                            }
                            Err(error) => panic!("unexpected scale error: {error:?}"),
                        }
                    }
                }
            }
        }
        assert_eq!((requests, accepted, rejected), (3240, 552, 2688));
    }

    #[test]
    fn extracted_prefixes_follow_stored_recipe_in_both_directions() {
        for (kind, mode, direction, expected) in [
            (
                ScaleType::Diatonic,
                Some(Mode::Ionian),
                Direction::Ascending,
                [0, 2, 4, 5, 7, 9, 11],
            ),
            (
                ScaleType::Diatonic,
                Some(Mode::Ionian),
                Direction::Descending,
                [0, 2, 4, 5, 7, 9, 11],
            ),
            (
                ScaleType::MelodicMinor,
                None,
                Direction::Descending,
                [0, 2, 3, 5, 7, 8, 10],
            ),
        ] {
            let scale = Scale::new(kind, Pitch::new(NoteLetter::C, 0), 4, mode, direction).unwrap();
            let expected: Vec<_> = expected
                .into_iter()
                .map(|n| Interval::from_semitone(n).unwrap())
                .collect();
            assert_eq!(scale.absolute_intervals(), expected);
        }
    }
}
