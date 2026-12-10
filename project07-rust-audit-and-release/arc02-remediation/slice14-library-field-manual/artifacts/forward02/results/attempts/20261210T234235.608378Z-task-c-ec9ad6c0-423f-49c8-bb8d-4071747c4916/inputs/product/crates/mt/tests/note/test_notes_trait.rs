extern crate music_comp_mt as theory;
use theory::chord::{Chord, ChordError, Number, Quality};
use theory::note::{Note, NoteError, NoteLetter, Notes, Pitch};
use theory::scale::Scale;

fn generic_chord_notes<T: Notes<Error = ChordError>>(notes: &T) -> Result<Vec<Note>, ChordError> {
    notes.notes()
}

fn dyn_chord_notes(notes: &dyn Notes<Error = ChordError>) -> Result<Vec<Note>, ChordError> {
    notes.notes()
}

#[cfg(test)]
mod notes_trait_tests {
    use super::*;

    #[test]
    fn core_sound_contract_external_generic_and_dyn_notes_error() {
        let c_major = Chord::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad);
        let generic = generic_chord_notes(&c_major).unwrap();
        let dynamic: &dyn Notes<Error = ChordError> = &c_major;
        let dynamic_notes = dyn_chord_notes(dynamic).unwrap();
        assert_eq!(generic, c_major.notes().unwrap());
        assert_eq!(dynamic_notes, generic);
        assert_eq!(
            generic
                .iter()
                .map(|note| note.pitch.to_string())
                .collect::<Vec<_>>(),
            ["C", "E", "G"]
        );

        let mut high = Chord::new(Pitch::new(NoteLetter::B, 0), Quality::Major, Number::Triad);
        high.set_octave(u8::MAX);
        let expected = ChordError::Note(NoteError::UnrepresentableNote {
            pitch: Pitch::new(NoteLetter::D, 1),
            absolute_semitones: 3_087,
        });
        let generic_error = generic_chord_notes(&high).unwrap_err();
        assert_eq!(generic_error, expected);
        assert!(std::error::Error::source(&generic_error)
            .unwrap()
            .is::<NoteError>());

        let dynamic: &dyn Notes<Error = ChordError> = &high;
        let dynamic_error = dyn_chord_notes(dynamic).unwrap_err();
        assert_eq!(dynamic_error, expected);
        assert!(std::error::Error::source(&dynamic_error)
            .unwrap()
            .is::<NoteError>());
    }

    #[test]
    fn test_chord_notes_trait() {
        // Test that Chord implements Notes trait
        let c_major = Chord::from_regex("C major").unwrap();
        let notes = c_major.notes().unwrap();

        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::E, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::G, 0));
    }

    #[test]
    fn test_scale_notes_trait() {
        // Test that Scale implements Notes trait
        let c_major_scale = Scale::from_regex("C major").unwrap();
        let notes = c_major_scale.notes().unwrap();

        assert_eq!(notes.len(), 8); // Including the octave
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::D, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::E, 0));
        assert_eq!(notes[3].pitch, Pitch::new(NoteLetter::F, 0));
        assert_eq!(notes[4].pitch, Pitch::new(NoteLetter::G, 0));
        assert_eq!(notes[5].pitch, Pitch::new(NoteLetter::A, 0));
        assert_eq!(notes[6].pitch, Pitch::new(NoteLetter::B, 0));
        assert_eq!(notes[7].pitch, Pitch::new(NoteLetter::C, 0));
    }

    #[test]
    fn test_notes_trait_with_different_roots() {
        // Test with G major scale
        let g_major_scale = Scale::from_regex("G major").unwrap();
        let notes = g_major_scale.notes().unwrap();

        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::G, 0));
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::A, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::B, 0));
        assert_eq!(notes[3].pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(notes[4].pitch, Pitch::new(NoteLetter::D, 0));
        assert_eq!(notes[5].pitch, Pitch::new(NoteLetter::E, 0));
        assert_eq!(notes[6].pitch, Pitch::new(NoteLetter::F, 1)); // F#
        assert_eq!(notes[7].pitch, Pitch::new(NoteLetter::G, 0));
    }

    #[test]
    fn test_notes_trait_with_flats() {
        // Test with F major scale (has Bb)
        let f_major_scale = Scale::from_regex("F major").unwrap();
        let notes = f_major_scale.notes().unwrap();

        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::F, 0));
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::G, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::A, 0));
        assert_eq!(notes[3].pitch, Pitch::new(NoteLetter::B, -1)); // Bb
        assert_eq!(notes[4].pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(notes[5].pitch, Pitch::new(NoteLetter::D, 0));
        assert_eq!(notes[6].pitch, Pitch::new(NoteLetter::E, 0));
        assert_eq!(notes[7].pitch, Pitch::new(NoteLetter::F, 0));
    }

    #[test]
    fn test_chord_notes_with_sharps_and_flats() {
        // Test D minor chord
        let d_minor = Chord::from_regex("D minor").unwrap();
        let notes = d_minor.notes().unwrap();

        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::D, 0));
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::F, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::A, 0));

        // Test F# major chord
        let fs_major = Chord::from_regex("F# major").unwrap();
        let notes = fs_major.notes().unwrap();

        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::F, 1)); // F#
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::A, 1)); // A#
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::C, 1)); // C#
    }

    #[test]
    fn test_notes_octave_progression() {
        // Create a C major scale (default octave is 4)
        let c_major = Scale::from_regex("C major").unwrap();
        let notes = c_major.notes().unwrap();

        // First note should be at octave 4 (default)
        assert_eq!(notes[0].octave, 4);

        // Notes should stay in the same octave until the tonic repeats
        for note in &notes[1..7] {
            assert_eq!(note.octave, 4);
        }

        // The octave should increment for notes that wrap around
        assert_eq!(notes[7].octave, 5);
    }

    #[test]
    fn test_seventh_chord_notes() {
        // Test a seventh chord
        let c_maj7 = Chord::from_regex("C major seventh").unwrap();
        let notes = c_maj7.notes().unwrap();

        assert_eq!(notes.len(), 4);
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::E, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::G, 0));
        assert_eq!(notes[3].pitch, Pitch::new(NoteLetter::B, 0));
    }

    #[test]
    fn test_diminished_chord_notes() {
        // Test a diminished chord
        let b_dim = Chord::from_regex("B diminished").unwrap();
        let notes = b_dim.notes().unwrap();

        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::B, 0));
        assert_eq!(notes[1].pitch, Pitch::new(NoteLetter::D, 0));
        assert_eq!(notes[2].pitch, Pitch::new(NoteLetter::F, 0));
    }

    #[test]
    fn test_chromatic_scale_notes() {
        // Test chromatic scale
        let c_chromatic = Scale::from_regex("C chromatic").unwrap();
        let notes = c_chromatic.notes().unwrap();

        // Chromatic scale has 13 notes (12 semitones + octave)
        assert_eq!(notes.len(), 13);

        // First and last notes should be C
        assert_eq!(notes[0].pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(notes[12].pitch, Pitch::new(NoteLetter::C, 0));

        // Last note should be an octave higher
        assert_eq!(notes[12].octave, notes[0].octave + 1);
    }
}
