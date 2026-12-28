use music_comp_mt::{
    quintal::{t1, t_minus1, VoicedChord},
    scale::{
        chromatic_shift, DegreeError, RegisteredScale, RegisteredScaleError as Error,
        VoiceMotionError as VoiceError,
    },
};

// An independent adjacent-semitone walk, used only with small test offsets.
fn walk(pcs: &[u8], mut pitch: i64, degrees: i64) -> i64 {
    let direction = degrees.signum();
    for _ in 0..degrees.unsigned_abs() {
        loop {
            pitch += direction;
            if pcs.contains(&(pitch.rem_euclid(12) as u8)) {
                break;
            }
        }
    }
    pitch
}

#[test]
fn motion_matches_adjacent_steps_in_both_directions() {
    for pcs in [
        vec![0],
        vec![0, 2, 7, 9],
        vec![1, 4, 6, 10, 11],
        vec![0, 3, 6, 9],
        (0..12).collect(),
    ] {
        let scale = RegisteredScale::new(pcs.iter().copied(), i64::from(pcs[0])).unwrap();
        for pitch in -24_i64..=140 {
            if !pcs.contains(&(pitch.rem_euclid(12) as u8)) {
                assert_eq!(
                    scale.shift(pitch, 0),
                    Err(Error::Degree(DegreeError::NonMember(pitch)))
                );
                continue;
            }
            for degrees in -15..=15 {
                let result = scale.shift(pitch, degrees).unwrap();
                let expected = walk(&pcs, pitch, degrees);
                assert_eq!(result.coordinate, expected);
                assert_eq!(
                    result.carry,
                    i128::from(expected.div_euclid(12) - pitch.div_euclid(12))
                );
                assert_eq!(scale.shift(expected, -degrees).unwrap().coordinate, pitch);
            }
        }
    }
}

#[test]
fn chromatic_scalar_and_legacy_chords() {
    let scale = RegisteredScale::new([9, 0, 7, 2], 48).unwrap();
    assert_eq!(scale.pitch_classes(), [0, 2, 7, 9]);
    let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
    assert_eq!(
        chord
            .pitches()
            .map(|p| chromatic_shift(i64::from(p), 1).unwrap().coordinate),
        [49, 56, 63, 70]
    );
    assert_eq!(
        scale.shift_chord(&chord, 1).unwrap().pitches(),
        [50, 57, 67, 72]
    );
    assert_eq!(scale.shift_chord(&chord, 1).unwrap(), t1(&chord).unwrap());
    assert_eq!(
        scale.shift_chord(&chord, -1).unwrap(),
        t_minus1(&chord).unwrap()
    );
    assert_eq!(
        scale.shift_chord(&chord, 4).unwrap().pitches(),
        [60, 67, 74, 81]
    );
    assert_eq!(chromatic_shift(-1, 1).unwrap().carry, 1);
    assert_eq!(
        chromatic_shift(i64::MAX, 1),
        Err(Error::Degree(DegreeError::Overflow))
    );
}

#[test]
fn anchored_mapping_composes_and_reverses() {
    let a = RegisteredScale::new([0, 2, 7, 9], 48).unwrap();
    let b = RegisteredScale::new([0, 3, 5, 8], 48).unwrap();
    let raised = RegisteredScale::new([0, 3, 5, 8], 60).unwrap();
    let c = RegisteredScale::new([1, 4, 6, 10], 46).unwrap();
    let voices = [69, 48, 48, 55, 62];
    let mapped = a.map_voices(&b, &voices, 1, None).unwrap();
    let coords: Vec<_> = mapped.iter().map(|m| m.coordinate).collect();
    assert_eq!(coords, [72, 51, 51, 56, 65]);
    for (&pitch, m) in voices.iter().zip(&mapped) {
        assert_eq!(b.map_to(&a, m.coordinate, -1).unwrap().coordinate, pitch);
        assert_eq!(
            a.map_to(&raised, pitch, 1).unwrap().coordinate,
            m.coordinate + 12
        );
        let direct = a.map_to(&c, pitch, 2).unwrap().coordinate;
        assert_eq!(b.map_to(&c, m.coordinate, 1).unwrap().coordinate, direct);
    }
}

#[test]
fn errors_and_played_bounds_are_atomic() {
    assert_eq!(
        RegisteredScale::new([], 0),
        Err(Error::Degree(DegreeError::Empty))
    );
    assert_eq!(RegisteredScale::new([12], 0), Err(Error::PitchClass(12)));
    assert_eq!(RegisteredScale::new([0, 0], 0), Err(Error::Duplicate(0)));
    assert_eq!(
        RegisteredScale::new([0, 2], 1),
        Err(Error::Degree(DegreeError::InvalidOrigin(1)))
    );
    let a = RegisteredScale::new([0, 2, 7, 9], 0).unwrap();
    let b = RegisteredScale::new([0], 0).unwrap();
    assert_eq!(
        a.map_voices(&b, &[], 0, None),
        Err(Error::Voices(VoiceError::Map(DegreeError::SizeMismatch)))
    );
    assert_eq!(
        a.shift_voices(&[0, 1, 3], 1, None),
        Err(Error::Voices(VoiceError::Voice {
            index: 1,
            error: DegreeError::NonMember(1)
        }))
    );
    assert_eq!(
        a.shift_voices(&[], 0, Some(std::ops::RangeInclusive::new(5, 4))),
        Err(Error::Voices(VoiceError::InvalidBounds))
    );
    assert_eq!(
        a.shift_voices(&[0, 9], 1, Some(0..=11)),
        Err(Error::Voices(VoiceError::OutOfBounds {
            index: 1,
            coordinate: 12,
            output: true
        }))
    );
    assert_eq!(
        a.shift_voices(&[-3], 1, Some(0..=11)),
        Err(Error::Voices(VoiceError::OutOfBounds {
            index: 0,
            coordinate: -3,
            output: false
        }))
    );
    assert_eq!(
        a.shift_voices(&[0], 0, Some(0..=11)).unwrap()[0].coordinate,
        0
    );
    assert!(a.played_steps(&[0], &[-1, 1], Some(0..=11)).is_err());
    assert!(a.played_steps(&[1], &[], None).is_err());
    let stops = a.played_steps(&[0, 7], &[1, 1, -2], Some(0..=24)).unwrap();
    assert_eq!(
        stops
            .iter()
            .map(|v| v.iter().map(|m| m.coordinate).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [vec![2, 9], vec![7, 12], vec![0, 7]]
    );
    let one = RegisteredScale::new([0], 0).unwrap();
    assert_eq!(
        one.shift(0, i64::MAX),
        Err(Error::Degree(DegreeError::Overflow))
    );
    assert_eq!(
        one.shift(0, i64::MIN),
        Err(Error::Degree(DegreeError::Overflow))
    );
    let high = VoicedChord::new([108, 115, 122, 127]).unwrap();
    assert!(RegisteredScale::new([0, 2, 7], 0)
        .unwrap()
        .shift_chord(&high, 1)
        .is_err());
}

#[test]
fn played_stops_validate_start_then_each_stop() {
    let scale = RegisteredScale::new([0, 2, 7, 9], 0).unwrap();
    assert_eq!(
        scale.played_steps(&[9, 1], &[1], Some(0..=11)),
        Err(Error::Voices(VoiceError::Voice {
            index: 1,
            error: DegreeError::NonMember(1)
        }))
    );
    assert_eq!(
        scale.played_steps(&[9, 0], &[1, -1], Some(0..=11)),
        Err(Error::Voices(VoiceError::OutOfBounds {
            index: 0,
            coordinate: 12,
            output: true
        }))
    );
    assert!(scale
        .played_steps(&[0], &[], Some(0..=11))
        .unwrap()
        .is_empty());
}
