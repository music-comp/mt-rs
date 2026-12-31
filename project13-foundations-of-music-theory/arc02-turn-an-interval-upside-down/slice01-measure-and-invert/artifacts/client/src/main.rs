use music_comp_mt::chord::{Recipe, Voice};
use music_comp_mt::counterpoint::check_first_species;
use music_comp_mt::interval::{
    Interval, IntervalDirection, Number, Quality, Step, WrittenIntervalError,
};
use music_comp_mt::note::{parse_registered_note, Note};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for (from, to, letters, sound, direction, quality, number, inverse_quality, inverse_number) in [
        (
            "B3",
            "F4",
            4,
            6,
            IntervalDirection::Ascending,
            Quality::Diminished,
            Number::Fifth,
            Quality::Augmented,
            Number::Fourth,
        ),
        (
            "Cb4",
            "F4",
            3,
            6,
            IntervalDirection::Ascending,
            Quality::Augmented,
            Number::Fourth,
            Quality::Diminished,
            Number::Fifth,
        ),
        (
            "E4",
            "C4",
            -2,
            -4,
            IntervalDirection::Descending,
            Quality::Major,
            Number::Third,
            Quality::Minor,
            Number::Sixth,
        ),
        (
            "B#3",
            "C4",
            1,
            0,
            IntervalDirection::Ascending,
            Quality::Diminished,
            Number::Second,
            Quality::Augmented,
            Number::Seventh,
        ),
        (
            "C4",
            "B#3",
            -1,
            0,
            IntervalDirection::Descending,
            Quality::Diminished,
            Number::Second,
            Quality::Augmented,
            Number::Seventh,
        ),
    ] {
        let first = parse_registered_note(from)?;
        let last = parse_registered_note(to)?;
        let measured = Interval::between_registered(&first, &last)?;
        assert_eq!(
            (
                measured.letter_steps(),
                measured.semitones(),
                measured.direction()
            ),
            (letters, sound, direction)
        );
        let interval = measured.interval();
        assert_eq!((interval.quality, interval.number), (quality, number));
        let inverse = interval.invert_written()?;
        assert_eq!(
            (inverse.quality, inverse.number),
            (inverse_quality, inverse_number)
        );
        assert_eq!(inverse.invert_written()?, interval);
        let start = Note::new(first.name.parse()?, u8::try_from(first.octave)?);
        let end = Note::new(last.name.parse()?, u8::try_from(last.octave)?);
        let recipe = Recipe::new([
            Voice::Start(start.clone()),
            Voice::from_voice(0, measured.into()),
        ])?;
        assert_eq!(recipe.notes()?, [start, end]);
        println!("{from} to {to} verified");
    }
    let tenth =
        Interval::between_registered(&parse_registered_note("C4")?, &parse_registered_note("E5")?)?
            .interval();
    assert_eq!(
        tenth.simple_written()?,
        Interval::new(4, Quality::Major, Number::Third, None)
    );
    let augmented_octave = Interval::new(13, Quality::Augmented, Number::Octave, None);
    assert_eq!(
        augmented_octave.invert_written(),
        Err(WrittenIntervalError::UnsupportedInterval {
            letters: 0,
            semitones: -1
        })
    );
    let malformed = Interval::new(2, Quality::Major, Number::Second, Some(Step::Half));
    assert_eq!(
        malformed.simple_written(),
        Err(WrittenIntervalError::InvalidInterval)
    );
    let b_f =
        Interval::between_registered(&parse_registered_note("B3")?, &parse_registered_note("F4")?)?
            .interval();
    let cb_f = Interval::between_registered(
        &parse_registered_note("Cb4")?,
        &parse_registered_note("F4")?,
    )?
    .interval();
    assert_eq!(b_f.invert()?.quality, Quality::Diminished);
    assert_eq!(cb_f.invert()?.quality, Quality::Diminished);
    assert_eq!(
        Interval::between(&"E".parse()?, &"C".parse()?)?,
        Interval::new(8, Quality::Minor, Number::Sixth, None)
    );
    let octave = Interval::new(12, Quality::Perfect, Number::Octave, None);
    assert_eq!(octave.simple_written()?, octave);
    assert_eq!(octave.invert_written()?, Interval::default());
    let bass = Note::new("C".parse()?, 4);
    let fourth = Note::new("F".parse()?, 4);
    let check = check_first_species(&[bass], &[fourth])?;
    assert!(check.violations.iter().any(|v| v.rule == "dissonance"));
    println!("Compound reduction, unsupported inverse and metadata rejection verified");
    Ok(())
}
