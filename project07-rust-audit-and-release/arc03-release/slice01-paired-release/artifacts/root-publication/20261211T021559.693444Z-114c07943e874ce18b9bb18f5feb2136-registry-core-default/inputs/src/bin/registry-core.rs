// Registry-only release proof. Execution status lives in its actual command receipts.
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{parse_midi_pitch, Note, NoteError, NoteLetter, Notes, Pitch};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleError, ScaleType};
use music_comp_mt::voice_leading::{minimal_movement, VoiceLeadingError};
use std::error::Error;
use std::io::Write;

fn main() -> Result<(), Box<dyn Error>> {
    let mut chord = Chord::from_regex(" C♯ minor major seventh ")?;
    chord.set_octave(4);
    assert_eq!(chord.quality(), Quality::Minor);
    assert_eq!(chord.number(), Number::MajorSeventh);
    let expected = [
        Note::new(Pitch::new(NoteLetter::C, 1), 4),
        Note::new(Pitch::new(NoteLetter::E, 0), 4),
        Note::new(Pitch::new(NoteLetter::G, 1), 4),
        Note::new(Pitch::new(NoteLetter::B, 1), 4),
    ];
    let notes = chord.notes()?;
    assert_eq!(notes, expected);
    assert_eq!(
        notes
            .iter()
            .map(Note::absolute_semitones)
            .collect::<Vec<_>>(),
        [61, 64, 68, 72]
    );
    assert_eq!(notes[3].octave, 4); // B#4 is not respelled as C5.
    assert_eq!(
        chord.format_notes()?,
        "Notes:\n  1: C#\n  2: E\n  3: G#\n  4: B#\n"
    );

    let mut higher = chord.clone();
    higher.set_octave(5);
    let up = higher.notes()?;
    let expected_up: Vec<_> = expected.iter().map(|n| Note::new(n.pitch, 5)).collect();
    assert_eq!(up, expected_up);
    let moved = minimal_movement(&notes, &up)?;
    assert_eq!(moved.total_distance, 48_u64);
    for (i, movement) in moved.movements.iter().enumerate() {
        assert_eq!(movement.from, expected[i]);
        assert_eq!(movement.to, expected_up[i]);
        assert_eq!(movement.semitones, 12_i16);
    }

    let tonic = Pitch::new(NoteLetter::C, 0);
    let mut descending = Scale::new(
        ScaleType::Diatonic,
        tonic,
        4,
        Some(Mode::Ionian),
        Direction::Descending,
    )?;
    let snapshot = descending.clone();
    assert!(matches!(
        descending.set_pattern(
            ScaleType::WholeTone,
            Some(Mode::Ionian),
            Direction::Ascending
        ),
        Err(ScaleError::IncompatibleMode {
            scale_type: ScaleType::WholeTone,
            mode: Mode::Ionian
        })
    ));
    assert_eq!(descending, snapshot);
    let desc = descending.notes()?;
    let ascending = Scale::new(
        ScaleType::Diatonic,
        tonic,
        3,
        Some(Mode::Ionian),
        Direction::Ascending,
    )?;
    let asc = ascending.notes()?;
    assert_eq!(
        desc.iter()
            .map(Note::absolute_semitones)
            .collect::<Vec<_>>(),
        [60, 59, 57, 55, 53, 52, 50, 48]
    );
    assert_eq!(
        asc.iter().map(Note::absolute_semitones).collect::<Vec<_>>(),
        [48, 50, 52, 53, 55, 57, 59, 60]
    );
    let same_sounds = minimal_movement(&desc, &asc)?;
    assert_eq!(same_sounds.total_distance, 0_u64);
    assert_eq!(same_sounds.movements.len(), 8);
    for (i, movement) in same_sounds.movements.iter().enumerate() {
        assert_eq!(movement.from, desc[i]);
        assert_eq!(movement.to, asc[7 - i]);
        assert_eq!(movement.semitones, 0_i16);
    }
    assert_eq!(
        minimal_movement(&desc, &asc[..7]),
        Err(VoiceLeadingError::LengthMismatch { from: 8, to: 7 })
    );
    assert_eq!(minimal_movement(&[], &[])?.total_distance, 0_u64);

    let low_scale = Scale::new(
        ScaleType::Diatonic,
        tonic,
        0,
        Some(Mode::Ionian),
        Direction::Descending,
    )?;
    let failure = low_scale
        .notes()
        .expect_err("B-natural below C0 has no raw u8 written octave");
    let expected_error = NoteError::UnrepresentableNote {
        pitch: Pitch::new(NoteLetter::B, 0),
        absolute_semitones: 11,
    };
    assert_eq!(failure, ScaleError::Note(expected_error.clone()));
    assert_eq!(
        failure.source().and_then(|s| s.downcast_ref::<NoteError>()),
        Some(&expected_error)
    );
    assert_eq!(parse_midi_pitch("C-1")?, 0); // Available even without midi feature.

    let low = Note::new(Pitch::new(NoteLetter::C, i8::MIN), 0);
    let high = Note::new(Pitch::new(NoteLetter::B, i8::MAX), u8::MAX);
    assert_eq!(low.absolute_semitones(), -116);
    assert_eq!(high.absolute_semitones(), 3210);
    let wide = minimal_movement(&[low.clone()], &[high.clone()])?;
    assert_eq!(wide.movements[0].semitones, 3326_i16);
    assert_eq!(wide.total_distance, 3326_u64);

    #[cfg(feature = "midi")]
    {
        assert_eq!(
            notes
                .iter()
                .map(Note::midi_pitch)
                .collect::<Result<Vec<_>, _>>()?,
            [61, 64, 68, 72]
        );
        assert_eq!(
            low.midi_pitch(),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: -116
            })
        );
        assert_eq!(
            high.midi_pitch(),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 3210
            })
        );
    }
    #[cfg(feature = "serde")]
    {
        let value = serde_json::to_value(&chord)?;
        let decoded: Chord = serde_json::from_value(value.clone())?;
        assert_eq!(decoded, chord);
        assert_eq!(decoded.notes()?, expected);
        let mut bad_cache = value;
        assert!(bad_cache["intervals"]
            .as_array()
            .is_some_and(|a| !a.is_empty()));
        bad_cache["intervals"] = serde_json::json!([]);
        assert!(serde_json::from_value::<Chord>(bad_cache).is_err());
        let decoded_scale: Scale = serde_json::from_value(serde_json::to_value(&descending)?)?;
        assert_eq!(decoded_scale.notes()?, desc);
        let decoded_wide: music_comp_mt::voice_leading::VoiceLeading =
            serde_json::from_value(serde_json::to_value(&wide)?)?;
        assert_eq!(decoded_wide, wide);
    }
    // Explicit set/stack/scientific contracts from the published library.
    let pc = music_comp_mt::quintal::PcChord::new([9, 0, 7, 2])?;
    let fifths = pc.quintal_stack().ok_or("missing fifth traversal")?;
    assert_eq!(pc.pcs(), [0, 2, 7, 9]);
    assert_eq!(fifths.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
    assert_eq!(fifths.dual().pitch_classes_in_stack_order(), [9, 2, 7, 0]);
    assert_eq!(
        music_comp_mt::quintal::quintal_root(&pc, 4)?.pitches(),
        [60, 67, 74, 81]
    );
    assert_eq!(
        music_comp_mt::quintal::quintal_root(&pc, -1)?.pitches(),
        [0, 7, 14, 21]
    );
    assert_eq!(
        music_comp_mt::quintal::quintal_root(&pc, 3)?.pitches(),
        [48, 55, 62, 69]
    );
    assert_eq!(
        music_comp_mt::quartal::quartal_root(&pc, 4)?.pitches(),
        [69, 74, 79, 84]
    );
    assert_eq!(
        music_comp_mt::set_class::PitchClassSet::new(&pc.pcs()).prime_form(),
        [0, 2, 5, 7]
    );

    let quartal_set = music_comp_mt::quintal::PcChord::new([0, 3, 5, 10])?;
    assert_eq!(quartal_set.pcs(), [0, 3, 5, 10]);
    assert_eq!(
        quartal_set
            .quartal_stack()
            .ok_or("missing quartal stack")?
            .pitch_classes_in_stack_order(),
        [0, 5, 10, 3]
    );
    assert_eq!(
        music_comp_mt::quartal::quartal_root(&quartal_set, 4)?.pitches(),
        [60, 65, 70, 75]
    );
    assert!(music_comp_mt::quintal::quintal_root(&pc, 21).is_err());

    let mut output = std::io::stdout().lock();
    writeln!(
        output,
        "core composition: midi={} serde={}",
        cfg!(feature = "midi"),
        cfg!(feature = "serde")
    )?;
    output.flush()?;
    Ok(())
}
