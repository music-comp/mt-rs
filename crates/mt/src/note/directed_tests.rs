use super::*;
use crate::interval::{Interval, Number, Quality};
use crate::scale::{Direction, Mode, Scale, ScaleType};

#[test]
fn letter_and_pitch_distances_and_transpositions() {
    let letters = [
        NoteLetter::C,
        NoteLetter::D,
        NoteLetter::E,
        NoteLetter::F,
        NoteLetter::G,
        NoteLetter::A,
        NoteLetter::B,
    ];
    for (a, from) in letters.into_iter().enumerate() {
        for (b, to) in letters.into_iter().enumerate() {
            assert_eq!(from.distance_to(to), ((b + 7 - a) % 7) as u8);
        }
    }
    for from in 0..12_u8 {
        for to in 0..12_u8 {
            assert_eq!(pitch_class_distance(from, to), (to + 12 - from) % 12);
        }
        for count in 0..=u8::MAX {
            let interval = Interval::new(count, Quality::Perfect, Number::Unison, None);
            let pitch = Pitch::from_u8(from);
            let up = (u16::from(from) + u16::from(count)) % 12;
            let down = (i32::from(from) - i32::from(count)).rem_euclid(12) as u8;
            assert_eq!(pitch.transpose_up(&interval), Pitch::from_u8(up as u8));
            assert_eq!(pitch.transpose_down(&interval), Pitch::from_u8(down));
            for direction in [Direction::Ascending, Direction::Descending] {
                for mode in [
                    None,
                    Some(Mode::Dorian),
                    Some(Mode::Phrygian),
                    Some(Mode::Lydian),
                    Some(Mode::Mixolydian),
                    Some(Mode::Aeolian),
                    Some(Mode::Locrian),
                ] {
                    assert_eq!(
                        Pitch::from_interval_with_context(pitch, interval, mode, direction),
                        Pitch::from_u8_with_scale_context(up as u8, mode, direction)
                    );
                    assert_eq!(
                        Pitch::from_interval_down_with_context(pitch, interval, mode, direction),
                        Pitch::from_u8_with_scale_context(down, mode, direction)
                    );
                }
            }
        }
    }
}

#[test]
fn inversion_raw_counts_and_note_targets() {
    for count in 0..=u8::MAX {
        let interval = Interval::new(count, Quality::Perfect, Number::Unison, None);
        let expected = if count == 12 {
            12
        } else {
            (12 - count % 12) % 12
        };
        assert_eq!(
            interval.invert().unwrap(),
            Interval::from_semitone(expected).unwrap()
        );
        let note = Note::new(Pitch::new(NoteLetter::B, 1), 3);
        if count == 0 {
            assert_eq!(interval.second_note_from(note.clone()), Ok(note.clone()));
            assert_eq!(interval.second_note_down_from(note.clone()), Ok(note));
        } else {
            for (result, target) in [
                (
                    interval.second_note_from(note.clone()),
                    60 + i32::from(count),
                ),
                (
                    interval.second_note_down_from(note.clone()),
                    60 - i32::from(count),
                ),
            ] {
                let pitch = Pitch::from_u8(target.rem_euclid(12) as u8);
                assert_eq!(result, note_from_spelling_and_absolute(pitch, target));
            }
        }
    }
}

#[test]
fn scale_direction_and_relative_modes() {
    for letter in [
        NoteLetter::C,
        NoteLetter::D,
        NoteLetter::E,
        NoteLetter::F,
        NoteLetter::G,
        NoteLetter::A,
        NoteLetter::B,
    ] {
        for accidental in -1..=1 {
            let tonic = Pitch::new(letter, accidental);
            for mode in [
                Mode::Ionian,
                Mode::Dorian,
                Mode::Phrygian,
                Mode::Lydian,
                Mode::Mixolydian,
                Mode::Aeolian,
                Mode::Locrian,
            ] {
                for direction in [Direction::Ascending, Direction::Descending] {
                    let scale =
                        Scale::new(ScaleType::Diatonic, tonic, 4, Some(mode), direction).unwrap();
                    let pcs = scale.pitch_classes_in_traversal_order();
                    let mut expected = i32::from(tonic.as_u8());
                    assert_eq!(pcs[0], expected as u8);
                    let mut steps: Vec<_> =
                        scale.intervals().iter().map(|i| i.semitone_count).collect();
                    if direction == Direction::Descending {
                        steps.reverse();
                    }
                    for (index, step) in steps.into_iter().enumerate() {
                        let sign = if direction == Direction::Ascending {
                            1
                        } else {
                            -1
                        };
                        expected = (expected + sign * i32::from(step)).rem_euclid(12);
                        assert_eq!(pcs[index + 1], expected as u8);
                    }
                }
            }
        }
    }
}
