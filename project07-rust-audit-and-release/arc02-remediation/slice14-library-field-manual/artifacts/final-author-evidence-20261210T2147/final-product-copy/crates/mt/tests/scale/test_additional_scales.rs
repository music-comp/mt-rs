extern crate music_comp_mt as theory;
use theory::note::{Notes, Pitch, PitchSymbol::*};
use theory::scale::{Direction, Mode, Scale, ScaleType};

fn assert_scale_notes(expected: &[theory::note::PitchSymbol], scale: Scale) {
    let notes = scale.notes().unwrap();
    assert_eq!(notes.len(), expected.len(), "Scale length mismatch");
    for (i, expected_pitch) in expected.iter().enumerate() {
        assert_eq!(
            Pitch::from(*expected_pitch),
            notes[i].pitch,
            "Mismatch at position {} in scale: expected {:?}, got {:?}",
            i,
            expected_pitch,
            notes[i].pitch
        );
    }
}

#[cfg(test)]
mod additional_scale_tests {
    use super::*;

    #[test]
    fn test_pentatonic_major_scales() {
        // C Major Pentatonic: C D E G A
        let scale = Scale::new(
            ScaleType::PentatonicMajor,
            Pitch::from(C),
            4,
            Some(Mode::PentatonicMajor),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[C, D, E, G, A, C], scale);

        // G Major Pentatonic: G A B D E
        let scale = Scale::new(
            ScaleType::PentatonicMajor,
            Pitch::from(G),
            4,
            Some(Mode::PentatonicMajor),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[G, A, B, D, E, G], scale);

        // F Major Pentatonic: F G A C D
        let scale = Scale::new(
            ScaleType::PentatonicMajor,
            Pitch::from(F),
            4,
            Some(Mode::PentatonicMajor),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[F, G, A, C, D, F], scale);
    }

    #[test]
    fn test_pentatonic_minor_scales() {
        // A Minor Pentatonic: A C D E G
        let scale = Scale::new(
            ScaleType::PentatonicMinor,
            Pitch::from(A),
            4,
            Some(Mode::PentatonicMinor),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[A, C, D, E, G, A], scale);

        // E Minor Pentatonic: E G A B D
        let scale = Scale::new(
            ScaleType::PentatonicMinor,
            Pitch::from(E),
            4,
            Some(Mode::PentatonicMinor),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[E, G, A, B, D, E], scale);

        // D Minor Pentatonic: D F G A C
        let scale = Scale::new(
            ScaleType::PentatonicMinor,
            Pitch::from(D),
            4,
            Some(Mode::PentatonicMinor),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[D, F, G, A, C, D], scale);
    }

    #[test]
    fn test_blues_scales() {
        // C Blues: C Eb F Gb G Bb (flat spelling — blues convention)
        let scale = Scale::new(
            ScaleType::Blues,
            Pitch::from(C),
            4,
            Some(Mode::Blues),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[C, Eb, F, Gb, G, Bb, C], scale);

        // A Blues: A C D Eb E G (A minor context — C major rel. = sharp chromatic)
        let scale = Scale::new(
            ScaleType::Blues,
            Pitch::from(A),
            4,
            Some(Mode::Blues),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[A, C, D, Ds, E, G, A], scale);

        // E Blues: E G A A# B D (E minor context — G major rel., sharp preference)
        let scale = Scale::new(
            ScaleType::Blues,
            Pitch::from(E),
            4,
            Some(Mode::Blues),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[E, G, A, As, B, D, E], scale);
    }

    #[test]
    fn test_chromatic_scale() {
        // C Chromatic: C C# D D# E F F# G G# A A# B
        let scale = Scale::new(
            ScaleType::Chromatic,
            Pitch::from(C),
            4,
            Some(Mode::Chromatic),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[C, Cs, D, Ds, E, F, Fs, G, Gs, A, As, B, C], scale);

        // F Chromatic should also have 13 notes (including octave)
        let scale = Scale::new(
            ScaleType::Chromatic,
            Pitch::from(F),
            4,
            Some(Mode::Chromatic),
            Direction::Ascending,
        )
        .unwrap();
        let notes = scale.notes().unwrap();
        assert_eq!(
            notes.len(),
            13,
            "Chromatic scale should have 13 notes including octave"
        );
        assert_eq!(notes[0].pitch, Pitch::from(F));
        assert_eq!(notes[12].pitch, Pitch::from(F)); // Octave
    }

    #[test]
    fn test_whole_tone_scale() {
        // C Whole Tone: C D E F# G# A#
        let scale = Scale::new(
            ScaleType::WholeTone,
            Pitch::from(C),
            4,
            Some(Mode::WholeTone),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[C, D, E, Fs, Gs, As, C], scale);

        // D Whole Tone: D E F# G# A# C
        let scale = Scale::new(
            ScaleType::WholeTone,
            Pitch::from(D),
            4,
            Some(Mode::WholeTone),
            Direction::Ascending,
        )
        .unwrap();
        assert_scale_notes(&[D, E, Fs, Gs, As, C, D], scale);

        // Whole tone scales should have exactly 7 notes (including octave)
        let scale = Scale::new(
            ScaleType::WholeTone,
            Pitch::from(G),
            4,
            Some(Mode::WholeTone),
            Direction::Ascending,
        )
        .unwrap();
        let notes = scale.notes().unwrap();
        assert_eq!(
            notes.len(),
            7,
            "Whole tone scale should have 7 notes including octave"
        );
    }

    #[test]
    fn test_scale_from_regex_new_types() {
        // Test pentatonic major parsing
        let scale = Scale::from_regex("C pentatonic major").unwrap();
        assert_eq!(scale.scale_type(), ScaleType::PentatonicMajor);
        assert_eq!(scale.mode(), Some(Mode::PentatonicMajor));
        assert_scale_notes(&[C, D, E, G, A, C], scale);

        // Test pentatonic minor parsing
        let scale = Scale::from_regex("A pentatonic minor").unwrap();
        assert_eq!(scale.scale_type(), ScaleType::PentatonicMinor);
        assert_eq!(scale.mode(), Some(Mode::PentatonicMinor));
        assert_scale_notes(&[A, C, D, E, G, A], scale);

        // Test blues parsing
        let scale = Scale::from_regex("E blues").unwrap();
        assert_eq!(scale.scale_type(), ScaleType::Blues);
        assert_eq!(scale.mode(), Some(Mode::Blues));
        assert_scale_notes(&[E, G, A, As, B, D, E], scale);

        // Test chromatic parsing
        let scale = Scale::from_regex("F chromatic").unwrap();
        assert_eq!(scale.scale_type(), ScaleType::Chromatic);
        assert_eq!(scale.mode(), Some(Mode::Chromatic));

        // Test whole tone parsing
        let scale = Scale::from_regex("G whole tone").unwrap();
        assert_eq!(scale.scale_type(), ScaleType::WholeTone);
        assert_eq!(scale.mode(), Some(Mode::WholeTone));
    }

    #[test]
    fn test_scale_abbreviations() {
        // Test abbreviated forms
        let scale1 = Scale::from_regex("C pent maj").unwrap();
        let scale2 = Scale::from_regex("C pentatonic major").unwrap();
        assert_eq!(scale1.scale_type(), scale2.scale_type());
        assert_eq!(scale1.mode(), scale2.mode());

        let scale1 = Scale::from_regex("A pent min").unwrap();
        let scale2 = Scale::from_regex("A pentatonic minor").unwrap();
        assert_eq!(scale1.scale_type(), scale2.scale_type());
        assert_eq!(scale1.mode(), scale2.mode());

        let scale1 = Scale::from_regex("D wholetone").unwrap();
        let scale2 = Scale::from_regex("D whole tone").unwrap();
        assert_eq!(scale1.scale_type(), scale2.scale_type());
        assert_eq!(scale1.mode(), scale2.mode());
    }

    #[test]
    fn test_descending_new_scales() {
        // Test that descending scales work correctly
        let scale = Scale::new(
            ScaleType::PentatonicMajor,
            Pitch::from(C),
            4,
            Some(Mode::PentatonicMajor),
            Direction::Descending,
        )
        .unwrap();

        let notes = scale.notes().unwrap();
        assert_eq!(notes.len(), 6); // Should include the octave

        // First and last notes should be the same pitch (C)
        assert_eq!(notes[0].pitch, Pitch::from(C));
        assert_eq!(notes[5].pitch, Pitch::from(C));
    }

    #[test]
    fn test_sharp_key_enharmonics() {
        // Test that scales in sharp keys use proper enharmonic spelling
        let scale = Scale::new(
            ScaleType::PentatonicMajor,
            Pitch::from(Fs),
            4,
            Some(Mode::PentatonicMajor),
            Direction::Ascending,
        )
        .unwrap();

        let notes = scale.notes().unwrap();
        // F# Major Pentatonic should use sharps, not flats
        // F# G# A# C# D#
        assert_eq!(notes[0].pitch, Pitch::from(Fs));
        assert_eq!(notes[1].pitch, Pitch::from(Gs));
        assert_eq!(notes[2].pitch, Pitch::from(As));
        assert_eq!(notes[3].pitch, Pitch::from(Cs));
        assert_eq!(notes[4].pitch, Pitch::from(Ds));
    }

    #[test]
    fn core_sound_contract_key_signature_spelling_preserves_written_sound() {
        let c_sharp_major = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(theory::note::NoteLetter::C, 1),
            4,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap();
        let c_sharp_notes = c_sharp_major.notes().unwrap();
        assert_eq!(
            c_sharp_notes
                .iter()
                .map(|note| note.pitch.to_string())
                .collect::<Vec<_>>(),
            ["C#", "D#", "E#", "F#", "G#", "A#", "B#", "C#"]
        );
        assert_eq!(
            c_sharp_notes
                .iter()
                .map(|note| note.octave)
                .collect::<Vec<_>>(),
            [4, 4, 4, 4, 4, 4, 4, 5]
        );
        assert_eq!(c_sharp_notes[6].absolute_semitones(), 72);
        assert_eq!(
            c_sharp_major.pitch_classes_in_traversal_order(),
            [1, 3, 5, 6, 8, 10, 0, 1]
        );

        let g_flat_major = Scale::new(
            ScaleType::Diatonic,
            Pitch::new(theory::note::NoteLetter::G, -1),
            4,
            Some(Mode::Ionian),
            Direction::Ascending,
        )
        .unwrap();
        let g_flat_notes = g_flat_major.notes().unwrap();
        assert_eq!(
            g_flat_notes
                .iter()
                .map(|note| note.pitch.to_string())
                .collect::<Vec<_>>(),
            ["Gb", "Ab", "Bb", "Cb", "Db", "Eb", "F", "Gb"]
        );
        assert_eq!(g_flat_notes[3].octave, 5);
        assert_eq!(g_flat_notes[3].absolute_semitones(), 71);
        assert_eq!(
            g_flat_notes
                .iter()
                .map(|note| note.absolute_semitones())
                .collect::<Vec<_>>(),
            [66, 68, 70, 71, 73, 75, 77, 78]
        );
        assert_eq!(
            g_flat_major.pitch_classes_in_traversal_order(),
            [6, 8, 10, 11, 1, 3, 5, 6]
        );
    }
}
