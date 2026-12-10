use super::{HarmonizeError, HarmonizeOptions, MelodyInput};

pub(crate) fn canonicalize_melody(
    melody: &MelodyInput,
    options: &HarmonizeOptions,
) -> Result<Vec<u8>, HarmonizeError> {
    match melody {
        MelodyInput::PitchClasses(pcs) => {
            if pcs.is_empty() {
                return Err(HarmonizeError::EmptyMelody);
            }
            for &pc in pcs {
                if pc > 11 {
                    return Err(HarmonizeError::InvalidPitchClass(pc));
                }
            }

            pcs.iter()
                .enumerate()
                .map(|(position, &pc)| {
                    let target = 12i16 * (i16::from(options.melody_octave) + 1)
                        + i16::from(pc)
                        + i16::from(options.top_voice_offset);
                    if !(0..=127).contains(&target) {
                        return Err(HarmonizeError::TargetMidiOutOfRange {
                            position,
                            target_midi: target,
                        });
                    }
                    Ok(target as u8)
                })
                .collect()
        }
        MelodyInput::Pitches(pitches) => {
            if pitches.is_empty() {
                return Err(HarmonizeError::EmptyMelody);
            }
            for (position, &pitch) in pitches.iter().enumerate() {
                if pitch > 127 {
                    return Err(HarmonizeError::InvalidMidiPitch { position, pitch });
                }
            }

            pitches
                .iter()
                .enumerate()
                .map(|(position, &pitch)| {
                    let target = i16::from(pitch) + i16::from(options.top_voice_offset);
                    if !(0..=127).contains(&target) {
                        return Err(HarmonizeError::TargetMidiOutOfRange {
                            position,
                            target_midi: target,
                        });
                    }
                    Ok(target as u8)
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harmonization_contract_test_pitches_with_default_offset() {
        let opts = HarmonizeOptions::default();
        let result = canonicalize_melody(&MelodyInput::Pitches(vec![72, 76, 79]), &opts).unwrap();
        assert_eq!(result, vec![60, 64, 67]);
    }

    #[test]
    fn harmonization_contract_test_pcs_with_default_offset() {
        let opts = HarmonizeOptions::default();
        let result = canonicalize_melody(&MelodyInput::PitchClasses(vec![0, 4, 7]), &opts).unwrap();
        assert_eq!(result, vec![60, 64, 67]);
    }

    #[test]
    fn harmonization_contract_test_invalid_pitch_class() {
        let opts = HarmonizeOptions::default();
        let result = canonicalize_melody(&MelodyInput::PitchClasses(vec![13]), &opts);
        assert!(matches!(result, Err(HarmonizeError::InvalidPitchClass(13))));
    }

    #[test]
    fn harmonization_contract_test_empty_melody() {
        let opts = HarmonizeOptions::default();
        let result = canonicalize_melody(&MelodyInput::PitchClasses(vec![]), &opts);
        assert!(matches!(result, Err(HarmonizeError::EmptyMelody)));
    }

    #[test]
    fn harmonization_contract_test_underflow_target() {
        let opts = HarmonizeOptions {
            top_voice_offset: -12,
            ..Default::default()
        };
        let result = canonicalize_melody(&MelodyInput::Pitches(vec![5]), &opts);
        assert!(matches!(
            result,
            Err(HarmonizeError::TargetMidiOutOfRange { position: 0, .. })
        ));
    }

    #[test]
    fn harmonization_contract_test_overflow_target() {
        let opts = HarmonizeOptions {
            top_voice_offset: 12,
            ..Default::default()
        };
        let result = canonicalize_melody(&MelodyInput::Pitches(vec![127]), &opts);
        assert!(matches!(
            result,
            Err(HarmonizeError::TargetMidiOutOfRange { position: 0, .. })
        ));
    }

    #[test]
    fn harmonization_contract_test_position_field_carries_correct_index() {
        let opts = HarmonizeOptions {
            top_voice_offset: -12,
            ..Default::default()
        };
        let result = canonicalize_melody(&MelodyInput::Pitches(vec![60, 5, 60]), &opts);
        assert!(matches!(
            result,
            Err(HarmonizeError::TargetMidiOutOfRange { position: 1, .. })
        ));
    }

    #[test]
    fn harmonization_contract_raw_domains_are_fully_validated_before_target_arithmetic() {
        let options = HarmonizeOptions {
            top_voice_offset: -12,
            ..Default::default()
        };
        assert!(matches!(
            canonicalize_melody(&MelodyInput::Pitches(vec![0, 128]), &options),
            Err(HarmonizeError::InvalidMidiPitch {
                position: 1,
                pitch: 128
            })
        ));
        assert!(matches!(
            canonicalize_melody(
                &MelodyInput::PitchClasses(vec![0, 12]),
                &HarmonizeOptions {
                    melody_octave: 0,
                    top_voice_offset: -128,
                    ..Default::default()
                }
            ),
            Err(HarmonizeError::InvalidPitchClass(12))
        ));
        assert!(matches!(
            canonicalize_melody(
                &MelodyInput::Pitches(vec![128]),
                &HarmonizeOptions {
                    top_voice_offset: -12,
                    ..Default::default()
                }
            ),
            Err(HarmonizeError::InvalidMidiPitch {
                position: 0,
                pitch: 128
            })
        ));
        assert!(matches!(
            canonicalize_melody(
                &MelodyInput::Pitches(vec![255]),
                &HarmonizeOptions {
                    top_voice_offset: -128,
                    ..Default::default()
                }
            ),
            Err(HarmonizeError::InvalidMidiPitch {
                position: 0,
                pitch: 255
            })
        ));
        assert!(matches!(
            canonicalize_melody(&MelodyInput::PitchClasses(vec![255]), &options),
            Err(HarmonizeError::InvalidPitchClass(255))
        ));
    }

    #[test]
    fn harmonization_contract_target_arithmetic_retains_exact_signed_values() {
        assert!(matches!(
            canonicalize_melody(
                &MelodyInput::Pitches(vec![0]),
                &HarmonizeOptions {
                    top_voice_offset: -1,
                    ..Default::default()
                }
            ),
            Err(HarmonizeError::TargetMidiOutOfRange {
                position: 0,
                target_midi: -1
            })
        ));
        assert!(matches!(
            canonicalize_melody(
                &MelodyInput::Pitches(vec![127]),
                &HarmonizeOptions {
                    top_voice_offset: 1,
                    ..Default::default()
                }
            ),
            Err(HarmonizeError::TargetMidiOutOfRange {
                position: 0,
                target_midi: 128
            })
        ));
        assert_eq!(
            canonicalize_melody(
                &MelodyInput::PitchClasses(vec![0]),
                &HarmonizeOptions {
                    melody_octave: 10,
                    top_voice_offset: -12,
                    ..Default::default()
                }
            )
            .unwrap(),
            vec![120]
        );
        assert!(matches!(
            canonicalize_melody(
                &MelodyInput::Pitches(vec![132]),
                &HarmonizeOptions {
                    top_voice_offset: -12,
                    ..Default::default()
                }
            ),
            Err(HarmonizeError::InvalidMidiPitch {
                position: 0,
                pitch: 132
            })
        ));
        assert!(matches!(
            canonicalize_melody(
                &MelodyInput::PitchClasses(vec![0]),
                &HarmonizeOptions {
                    melody_octave: -128,
                    top_voice_offset: -128,
                    ..Default::default()
                }
            ),
            Err(HarmonizeError::TargetMidiOutOfRange {
                position: 0,
                target_midi: -1652
            })
        ));
        assert!(matches!(
            canonicalize_melody(
                &MelodyInput::PitchClasses(vec![11]),
                &HarmonizeOptions {
                    melody_octave: 127,
                    top_voice_offset: 127,
                    ..Default::default()
                }
            ),
            Err(HarmonizeError::TargetMidiOutOfRange {
                position: 0,
                target_midi: 1674
            })
        ));
    }
}
