//! Independent composition expectations prepared from the issued public design.
//! All expected movements and sounds are literal musical fixtures.
//! No candidate implementation or implementation client was consulted.

use music_comp_mt::{
    chord::{Recipe, StackStep, Voice},
    interval::{
        DirectedInterval, Interval, IntervalDirection, Number, Quality, Step, WrittenIntervalError,
    },
    note::{parse_midi_pitch, parse_registered_note, Note, Pitch, RegisteredNote},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Meaning = (Quality, Number, u8, Option<Step>);

fn meaning(interval: Interval) -> Meaning {
    (
        interval.quality,
        interval.number,
        interval.semitone_count,
        interval.step,
    )
}

fn written_note(registered: &RegisteredNote) -> Result<Note> {
    let pitch: Pitch = registered.name.parse()?;
    Ok(Note::new(pitch, u8::try_from(registered.octave)?))
}

// The Arc01 parser supplies spelling, written register and signed sound.
// The measured Arc02 movement must drive Arc00's real recipe evaluator.
fn replay(
    from: &str,
    to: &str,
    expected: Meaning,
    letters: i16,
    semitones: i16,
    direction: IntervalDirection,
) -> Result<DirectedInterval> {
    let source = parse_registered_note(from)?;
    let target = parse_registered_note(to)?;
    let directed = Interval::between_registered(&source, &target)?;
    assert_eq!(meaning(directed.interval()), expected, "{from} -> {to}");
    assert_eq!(directed.letter_steps(), letters, "{from} -> {to}");
    assert_eq!(directed.semitones(), semitones, "{from} -> {to}");
    assert_eq!(directed.direction(), direction, "{from} -> {to}");

    let source_note = written_note(&source)?;
    let target_note = written_note(&target)?;
    let step: StackStep = directed.into();
    let recipe = Recipe::new([
        Voice::Start(source_note.clone()),
        Voice::from_voice(0, step),
    ])?;
    let played = recipe.notes()?;
    assert_eq!(played, [source_note, target_note], "{from} -> {to}");
    assert_eq!(
        i32::from(played[0].absolute_semitones()),
        source.absolute_semitones
    );
    assert_eq!(
        i32::from(played[1].absolute_semitones()),
        target.absolute_semitones
    );
    #[cfg(feature = "midi")]
    for (note, text) in played.iter().zip([from, to]) {
        assert_eq!(note.midi_pitch(), parse_midi_pitch(text));
    }
    println!(
        "{from} -> {to}, {:?} {:?}, letters {letters}, sound {semitones}, {direction:?}",
        directed.interval().quality,
        directed.interval().number,
    );
    Ok(directed)
}

fn main() -> Result<()> {
    use IntervalDirection::{Ascending, Descending, Stationary};
    use Number::{Fifth, Fourth, Octave, Second, Seventh, Sixth, Tenth, Third, Unison};
    use Quality::{Augmented, Diminished, Major, Minor, Perfect};
    use Step::{Half, Tritone};

    // Retain Arc01's distinct tokens and its equal-sound observation.
    for (input, token, octave, sound, midi) in [
        ("B3", "B", 3, 59, 59),
        ("Cb4", "Cb", 4, 59, 59),
        ("C♭4", "C♭", 4, 59, 59),
        ("F4", "F", 4, 65, 65),
        ("B#3", "B#", 3, 60, 60),
        ("C4", "C", 4, 60, 60),
    ] {
        let registered = parse_registered_note(input)?;
        assert_eq!(registered.name, token);
        assert_eq!(registered.octave, octave);
        assert_eq!(registered.absolute_semitones, sound);
        assert_eq!(parse_midi_pitch(input)?, midi);
        assert_eq!(
            i32::from(written_note(&registered)?.absolute_semitones()),
            sound
        );
    }

    // The identical sounding tritones have different written inversions.
    let d5 = replay(
        "B3",
        "F4",
        (Diminished, Fifth, 6, Some(Tritone)),
        4,
        6,
        Ascending,
    )?;
    let a4 = replay(
        "C♭4",
        "F4",
        (Augmented, Fourth, 6, Some(Tritone)),
        3,
        6,
        Ascending,
    )?;
    let ascii_a4 = Interval::between_registered(
        &parse_registered_note("Cb4")?,
        &parse_registered_note("F4")?,
    )?;
    assert_eq!(ascii_a4, a4);
    assert_eq!(
        meaning(d5.interval().invert_written()?),
        (Augmented, Fourth, 6, Some(Tritone))
    );
    assert_eq!(
        meaning(a4.interval().invert_written()?),
        (Diminished, Fifth, 6, Some(Tritone))
    );
    assert_eq!(
        d5.interval().invert_written()?.invert_written()?,
        d5.interval()
    );
    assert_eq!(
        a4.interval().invert_written()?.invert_written()?,
        a4.interval()
    );
    assert_eq!(
        meaning(d5.interval().invert()?),
        (Diminished, Fifth, 6, Some(Tritone))
    );
    assert_eq!(
        meaning(a4.interval().invert()?),
        (Diminished, Fifth, 6, Some(Tritone))
    );

    // Supply the inverted endpoint choices explicitly. The unsigned inverse
    // does not itself impose a register-placement operation.
    let first_inverse = replay(
        "F4",
        "B4",
        (Augmented, Fourth, 6, Some(Tritone)),
        3,
        6,
        Ascending,
    )?;
    let second_inverse = replay(
        "F4",
        "C♭5",
        (Diminished, Fifth, 6, Some(Tritone)),
        4,
        6,
        Ascending,
    )?;
    assert_eq!(first_inverse.interval(), d5.interval().invert_written()?);
    assert_eq!(second_inverse.interval(), a4.interval().invert_written()?);

    // Direction survives descending sound and zero-sounding written motion.
    replay(
        "F4",
        "B3",
        (Diminished, Fifth, 6, Some(Tritone)),
        -4,
        -6,
        Descending,
    )?;
    replay("E4", "C4", (Major, Third, 4, None), -2, -4, Descending)?;
    let up_tie = replay("B#3", "C4", (Diminished, Second, 0, None), 1, 0, Ascending)?;
    let down_tie = replay(
        "C4",
        "B#3",
        (Diminished, Second, 0, None),
        -1,
        0,
        Descending,
    )?;
    assert_ne!(up_tie, down_tie);
    assert_eq!(
        meaning(up_tie.interval().invert_written()?),
        (Augmented, Seventh, 12, None)
    );
    let same_staff = replay(
        "C4",
        "Cb4",
        (Augmented, Unison, 1, Some(Half)),
        0,
        -1,
        Descending,
    )?;
    assert_eq!(
        meaning(same_staff.interval().invert_written()?),
        (Diminished, Octave, 11, None)
    );
    let stationary = replay("C4", "C4", (Perfect, Unison, 0, None), 0, 0, Stationary)?;
    assert_eq!(
        meaning(stationary.interval().invert_written()?),
        (Perfect, Octave, 12, None)
    );

    // One three-semitone sound change supports two written interpretations.
    let augmented_second = replay("C4", "D#4", (Augmented, Second, 3, None), 1, 3, Ascending)?;
    let minor_third = replay("C4", "Eb4", (Minor, Third, 3, None), 2, 3, Ascending)?;
    assert_eq!(
        meaning(augmented_second.interval().invert_written()?),
        (Diminished, Seventh, 9, None)
    );
    assert_eq!(
        meaning(minor_third.interval().invert_written()?),
        (Major, Sixth, 9, None)
    );

    let compound = replay("C4", "E5", (Major, Tenth, 16, None), 9, 16, Ascending)?;
    assert_eq!(
        meaning(compound.interval().simple_written()?),
        (Major, Third, 4, None)
    );
    assert_eq!(
        meaning(compound.interval().invert_written()?),
        (Minor, Sixth, 8, None)
    );
    assert_eq!(
        compound.interval().invert_written()?.invert_written()?,
        compound.interval().simple_written()?
    );
    assert_ne!(
        compound.interval().invert_written()?.invert_written()?,
        compound.interval()
    );

    // Registered negative octaves remain measurable without pretending they
    // can be constructed as Arc00 Note values with unsigned written octaves.
    let negative = Interval::between_registered(
        &parse_registered_note("C-1")?,
        &parse_registered_note("E-1")?,
    )?;
    assert_eq!(meaning(negative.interval()), (Major, Third, 4, None));
    assert_eq!((negative.letter_steps(), negative.semitones()), (2, 4));
    assert!(written_note(&parse_registered_note("C-1")?).is_err());

    // Rejections retain the literal requested written and sounding movement.
    for (from, to, letters, semitones) in [
        ("C4", "F##4", 3, 7),
        ("C4", "D6", 15, 26),
        ("B#3", "Cb4", 1, -1),
    ] {
        assert_eq!(
            Interval::between_registered(
                &parse_registered_note(from)?,
                &parse_registered_note(to)?
            ),
            Err(WrittenIntervalError::UnsupportedInterval { letters, semitones }),
            "{from} -> {to}",
        );
    }
    let augmented_octave = Interval::between_registered(
        &parse_registered_note("C4")?,
        &parse_registered_note("C#5")?,
    )?;
    assert_eq!(
        meaning(augmented_octave.interval()),
        (Augmented, Octave, 13, None)
    );
    assert_eq!(
        augmented_octave.interval().invert_written(),
        Err(WrittenIntervalError::UnsupportedInterval {
            letters: 0,
            semitones: -1
        }),
    );
    let mut forged = parse_registered_note("B3")?;
    forged.absolute_semitones = 58;
    assert_eq!(
        Interval::between_registered(&forged, &parse_registered_note("F4")?),
        Err(WrittenIntervalError::InvalidEndpoint { index: 0 }),
    );
    let mut missing_step = d5.interval();
    missing_step.step = None;
    assert_eq!(
        missing_step.invert_written(),
        Err(WrittenIntervalError::InvalidInterval)
    );
    println!("All Arc01 -> Arc02 -> Arc00 composition checks passed.");
    Ok(())
}
