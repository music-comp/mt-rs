extern crate music_comp_mt as theory;
use theory::note::{parse_midi_pitch, Note, NoteError, NoteLetter, Pitch};

#[cfg(test)]
mod note_tests {
    use super::*;

    #[test]
    fn core_sound_contract_signed_midi_text_boundaries() {
        for (text, expected) in [
            ("C-1", 0),
            ("C0", 12),
            ("C4", 60),
            ("G9", 127),
            ("Cb4", 59),
            ("B#3", 60),
            ("B#4", 72),
        ] {
            assert_eq!(parse_midi_pitch(text), Ok(expected), "{text}");
        }

        for (text, absolute_semitones) in [
            ("C10", 132),
            ("Cb-1", -1),
            ("B#9", 132),
            ("C32767", 393_216),
            ("C-32768", -393_204),
        ] {
            assert_eq!(
                parse_midi_pitch(text),
                Err(NoteError::MidiPitchOutOfRange { absolute_semitones }),
                "{text}"
            );
        }

        for malformed in ["C32768", "C-32769", "C+4", "C", "H4"] {
            assert_eq!(
                parse_midi_pitch(malformed),
                Err(NoteError::InvalidPitch),
                "{malformed}"
            );
        }
    }

    #[cfg(feature = "midi")]
    #[test]
    fn core_sound_contract_written_note_midi_range_is_checked() {
        let middle_c = Note::new(Pitch::new(NoteLetter::C, 0), 4);
        assert_eq!(middle_c.midi_pitch(), Ok(60));
        let c_flat_zero = Note::new(Pitch::new(NoteLetter::C, -1), 0);
        assert_eq!(c_flat_zero.absolute_semitones(), 11);
        assert_eq!(c_flat_zero.midi_pitch(), Ok(11));
        let midi_zero = Note::new(Pitch::new(NoteLetter::C, -12), 0);
        assert_eq!(midi_zero.absolute_semitones(), 0);
        assert_eq!(midi_zero.midi_pitch(), Ok(0));
        let midi_127 = Note::new(Pitch::new(NoteLetter::G, 0), 9);
        assert_eq!(midi_127.absolute_semitones(), 127);
        assert_eq!(midi_127.midi_pitch(), Ok(127));
        let below_range = Note::new(Pitch::new(NoteLetter::C, i8::MIN), 0);
        assert_eq!(
            below_range.midi_pitch(),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: -116
            })
        );
        let above_range = Note::new(Pitch::new(NoteLetter::B, 1), 9);
        assert_eq!(
            above_range.midi_pitch(),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 132
            })
        );
    }

    #[test]
    fn test_note_new() {
        let note = Note::new(Pitch::new(NoteLetter::C, 0), 4);
        assert_eq!(note.pitch, Pitch::new(NoteLetter::C, 0));
        assert_eq!(note.octave, 4);

        let note_sharp = Note::new(Pitch::new(NoteLetter::F, 1), 5);
        assert_eq!(note_sharp.pitch, Pitch::new(NoteLetter::F, 1));
        assert_eq!(note_sharp.octave, 5);

        let note_flat = Note::new(Pitch::new(NoteLetter::B, -1), 3);
        assert_eq!(note_flat.pitch, Pitch::new(NoteLetter::B, -1));
        assert_eq!(note_flat.octave, 3);
    }

    #[test]
    fn test_note_display() {
        let note_c = Note::new(Pitch::new(NoteLetter::C, 0), 4);
        assert_eq!(format!("{}", note_c), "C");

        let note_fs = Note::new(Pitch::new(NoteLetter::F, 1), 5);
        assert_eq!(format!("{}", note_fs), "F#");

        let note_bb = Note::new(Pitch::new(NoteLetter::B, -1), 3);
        assert_eq!(format!("{}", note_bb), "Bb");

        let note_css = Note::new(Pitch::new(NoteLetter::C, 2), 6);
        assert_eq!(format!("{}", note_css), "C##");

        let note_ebb = Note::new(Pitch::new(NoteLetter::E, -2), 2);
        assert_eq!(format!("{}", note_ebb), "Ebb");
    }

    #[test]
    fn test_note_different_octaves() {
        let note_c0 = Note::new(Pitch::new(NoteLetter::C, 0), 0);
        let note_c4 = Note::new(Pitch::new(NoteLetter::C, 0), 4);
        let note_c8 = Note::new(Pitch::new(NoteLetter::C, 0), 8);

        assert_eq!(note_c0.pitch, note_c4.pitch);
        assert_eq!(note_c4.pitch, note_c8.pitch);
        assert_ne!(note_c0.octave, note_c4.octave);
        assert_ne!(note_c4.octave, note_c8.octave);
    }

    #[test]
    fn test_note_enharmonic_equivalents() {
        let note_cs = Note::new(Pitch::new(NoteLetter::C, 1), 4);
        let note_db = Note::new(Pitch::new(NoteLetter::D, -1), 4);

        // Both notes should have the same pitch class (same semitone value)
        assert_eq!(note_cs.pitch.as_u8(), note_db.pitch.as_u8());
        assert_eq!(note_cs.octave, note_db.octave);

        // But different pitch representations
        assert_ne!(format!("{}", note_cs), format!("{}", note_db));
        assert_eq!(format!("{}", note_cs), "C#");
        assert_eq!(format!("{}", note_db), "Db");
    }

    #[test]
    fn test_note_extreme_accidentals() {
        let note_c_triple_sharp = Note::new(Pitch::new(NoteLetter::C, 3), 4);
        assert_eq!(format!("{}", note_c_triple_sharp), "C###");

        let note_f_triple_flat = Note::new(Pitch::new(NoteLetter::F, -3), 5);
        assert_eq!(format!("{}", note_f_triple_flat), "Fbbb");
    }
}
