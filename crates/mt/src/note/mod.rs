//! Individual notes.

mod errors;
mod key_signature;
mod pitch;
mod pitch_symbol;

pub use errors::NoteError;
pub use key_signature::KeySignature;
pub use pitch::{NoteLetter, Pitch};
pub use pitch_symbol::PitchSymbol;

use crate::note::pitch::natural_semitone;
use music_comp_discrete_maths::{
    cyclic::translate_with_carry,
    finite::CyclicSet,
    traversal::{differences, integrate, PeriodicScale},
};
use std::fmt;
use std::fmt::Formatter;
use std::io::{self, Write};
use std::sync::LazyLock;

// A natural pitch class or zero is a canonical start for this fixed period.
// Signed accidentals and spelling-adjusted coordinates may cross many periods.
fn translate_semitones(start: u32, displacement: i64) -> (i64, u32) {
    translate_with_carry(12, start, displacement)
        .expect("the twelve-class period and start are canonical")
}

// All callers supply a canonical pitch class for the fixed twelve-step period.
pub(crate) fn transpose_pitch_class(start: u8, displacement: i64) -> u8 {
    let (_, position) = translate_semitones(u32::from(start), displacement);
    u8::try_from(position).expect("a twelve-class position fits in u8")
}

pub(crate) fn pitch_class_distance(from: u8, to: u8) -> u8 {
    let distance =
        music_comp_discrete_maths::cyclic::forward_distance(12, u32::from(from), u32::from(to))
            .expect("pitch classes are canonical");
    u8::try_from(distance).expect("a twelve-class distance fits in u8")
}

// Scale and chord recipes have bounded numbers of byte-sized steps.
// Append a zero so the exclusive starts include the final tone's offset.
pub(crate) fn inclusive_interval_offsets(steps: impl Iterator<Item = u8>) -> Vec<u32> {
    let steps: Vec<u32> = steps.map(u32::from).chain(std::iter::once(0)).collect();
    music_comp_discrete_maths::sequence::exclusive_prefix_sums(&steps)
        .expect("validated musical recipes have bounded prefixes")
}

// A scale containing only C advances one octave per step. Start at C0
// (sound 12) so negative written octaves work without a separate case.
fn absolute_sound(pitch: Pitch, octave: i16) -> i32 {
    static OCTAVES: LazyLock<CyclicSet> =
        LazyLock::new(|| CyclicSet::new(12, [0]).expect("valid octave period"));
    static SCALE: LazyLock<PeriodicScale<'static>> =
        LazyLock::new(|| PeriodicScale::new(&OCTAVES, 12).expect("valid octave origin"));
    let c = SCALE
        .shift(12, i64::from(octave))
        .expect("bounded written octave")
        .coordinate;
    let sound = integrate(
        c,
        [
            i64::from(natural_semitone(pitch.letter)),
            i64::from(pitch.accidental),
        ],
    )
    .expect("written octave and accidental fit in i32")[1];
    i32::try_from(sound).expect("written octave and accidental fit in i32")
}

/// A spelled pitch in a written octave from 0 through 255.
///
/// Equality compares spelling and octave. Display prints only the pitch,
/// including its accidental, without the octave.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Note {
    /// The pitch of the note (A, B, C#, etc).
    pub pitch: Pitch,
    /// The octave of the note in standard notation.
    pub octave: u8,
}

impl Note {
    /// Combine a spelled pitch with a nonnegative written octave.
    pub fn new(pitch: Pitch, octave: u8) -> Self {
        Note { pitch, octave }
    }

    /// Return the signed absolute sound coordinate of this written note.
    ///
    /// This is a MIDI-style semitone coordinate without MIDI's 0..=127 limit.
    pub fn absolute_semitones(&self) -> i16 {
        i16::try_from(absolute_sound(self.pitch, i16::from(self.octave)))
            .expect("a u8 written octave and i8 accidental fit in i16")
    }

    /// Convert to MIDI pitch number (0-127).
    ///
    /// Middle C (C4) = 60, A4 (440Hz) = 69.
    /// Uses standard MIDI octave convention where octave -1 starts at 0.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::MidiPitchOutOfRange`] when this note's signed sound coordinate is outside 0..=127.
    #[cfg(feature = "midi")]
    pub fn midi_pitch(&self) -> Result<u8, NoteError> {
        let absolute_semitones = i32::from(self.absolute_semitones());
        checked_midi_pitch(absolute_semitones)
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}", self.pitch)
    }
}

/// Parse a pitch string like "C4", "F#3", "Bb-1" into a MIDI pitch number (0–127).
///
/// Accepts ASCII accidentals (`#`, `b`) and Unicode (`♯`, `♭`).
/// Octave convention: C-1 = 0, C0 = 12, C4 = 60 (Middle C).
///
/// # Examples
///
/// ```
/// use music_comp_mt::note::parse_midi_pitch;
///
/// assert_eq!(parse_midi_pitch("C4").unwrap(), 60);
/// assert_eq!(parse_midi_pitch("A4").unwrap(), 69);
/// assert_eq!(parse_midi_pitch("F#3").unwrap(), 54);
/// assert_eq!(parse_midi_pitch("Bb3").unwrap(), 58);
/// ```
///
/// # Errors
///
/// Returns [`NoteError::InvalidPitch`] for malformed syntax or an octave outside `i16`,
/// and [`NoteError::MidiPitchOutOfRange`] when a valid coordinate is outside MIDI range 0–127.
///
pub fn parse_midi_pitch(s: &str) -> Result<u8, NoteError> {
    checked_midi_pitch(parse_registered_parts(s)?.2)
}

pub(crate) fn checked_midi_pitch(absolute_semitones: i32) -> Result<u8, NoteError> {
    u8::try_from(absolute_semitones)
        .ok()
        .filter(|&number| number <= 127)
        .ok_or(NoteError::MidiPitchOutOfRange { absolute_semitones })
}

/// A parsed written note with a signed octave and a sound coordinate that
/// can extend beyond MIDI.
///
/// Equality compares all fields, including the entered name. Compare
/// `absolute_semitones` explicitly for equal sound in twelve-tone equal temperament.
///
/// [parse_registered_note] accepts written octaves from −32768 through 32767.
/// To construct a [Note] with that spelling, check the octave with
/// `u8::try_from`. This check is independent of [parse_midi_pitch], which
/// checks whether the sound is in 0 through 127.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredNote {
    /// Entered pitch token, excluding the octave and surrounding whitespace.
    pub name: String,
    /// Written octave, which can be negative.
    pub octave: i32,
    /// MIDI-style sound coordinate before any MIDI range check.
    pub absolute_semitones: i32,
}

/// Parse a complete registered note without imposing the MIDI range.
/// Surrounding whitespace is trimmed. The pitch token is preserved in
/// [`RegisteredNote::name`], including its case and accidental characters.
/// The octave follows the written letter, with C4 at sound coordinate 60.
///
/// # Errors
/// Returns [`NoteError::InvalidPitch`] for an invalid pitch or an octave
/// outside the signed 16-bit range.
///
/// # Examples
/// ```
/// use music_comp_mt::note::parse_registered_note;
/// let note = parse_registered_note("B#3").unwrap();
/// assert_eq!((note.name.as_str(), note.octave, note.absolute_semitones), ("B#", 3, 60));
/// ```
pub fn parse_registered_note(s: &str) -> Result<RegisteredNote, NoteError> {
    let (name, octave, absolute_semitones) = parse_registered_parts(s)?;
    Ok(RegisteredNote {
        name: name.to_owned(),
        octave,
        absolute_semitones,
    })
}

fn parse_registered_parts(s: &str) -> Result<(&str, i32, i32), NoteError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(NoteError::InvalidPitch);
    }

    // Find where the octave number starts: scan from the end for digits and optional leading '-'
    let mut octave_start = s.len();
    for (i, ch) in s.char_indices().rev() {
        if ch.is_ascii_digit() || (ch == '-' && i > 0) {
            octave_start = i;
        } else {
            break;
        }
    }

    if octave_start == 0 || octave_start == s.len() {
        return Err(NoteError::InvalidPitch);
    }

    let pitch_part = &s[..octave_start];
    let octave_part = &s[octave_start..];

    let pitch = Pitch::try_parse(pitch_part).ok_or(NoteError::InvalidPitch)?;
    let octave: i16 = octave_part.parse().map_err(|_| NoteError::InvalidPitch)?;

    Ok((pitch_part, i32::from(octave), absolute_sound(pitch, octave)))
}

// Canonical sharp spelling for an unrestricted sound coordinate.
pub(crate) fn sound_name(absolute: i32) -> (String, i32) {
    let (carry, position) = translate_semitones(0, i64::from(absolute));
    let pitch = Pitch::from_u8(u8::try_from(position).expect("pitch class fits in u8"));
    let name = pitch.to_string().replace('#', "♯").replace('b', "♭");
    let octave = integrate(carry, [-1]).expect("i32 sound has a bounded octave")[0];
    (
        name,
        i32::try_from(octave).expect("i32 sound has a bounded octave"),
    )
}

/// Format a MIDI number using the library's sharp spelling and signed octave.
///
/// # Errors
/// Returns [`NoteError::MidiPitchOutOfRange`] outside 0 through 127.
///
/// # Examples
/// ```
/// use music_comp_mt::note::midi_name;
/// assert_eq!(midi_name(0).unwrap(), "C-1");
/// assert_eq!(midi_name(68).unwrap(), "G♯4");
/// ```
pub fn midi_name(number: i32) -> Result<String, NoteError> {
    checked_midi_pitch(number)?;
    let (name, octave) = sound_name(number);
    Ok(format!("{name}{octave}"))
}

/// A type that can produce a sequence of notes.
pub trait Notes {
    /// The concrete error returned while producing notes.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Get the sequence of notes.
    ///
    /// # Errors
    ///
    /// Implementations define their own generation failures through `Self::Error`.
    /// For [`Chord`](crate::chord::Chord) and [`Scale`](crate::scale::Scale),
    /// the error wraps [`NoteError::UnrepresentableNote`] when a selected spelling
    /// cannot represent its target sound with a written octave in `0..=255`.
    /// This differs from checked MIDI conversion: successfully produced symbolic
    /// notes may still lie outside MIDI's `0..=127` range.
    fn notes(&self) -> Result<Vec<Note>, Self::Error>;

    /// Format the notes as a numbered list string.
    ///
    /// Returns a string like:
    /// ```text
    /// Notes:
    ///   1: C
    ///   2: E
    ///   3: G
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the note-production error from [`Notes::notes`].
    fn format_notes(&self) -> Result<String, Self::Error> {
        let notes = self.notes()?;
        let mut output = String::from("Notes:\n");
        for (i, note) in notes.iter().enumerate() {
            output.push_str(&format!("  {}: {}\n", i + 1, note.pitch));
        }
        Ok(output)
    }

    /// Print the sequence of notes to stdout.
    ///
    /// # Errors
    ///
    /// Returns a note-production or standard-output error.
    fn print_notes(&self) -> Result<(), NotesOutputError<Self::Error>> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();
        write_notes_to(self, &mut writer)
    }
}

/// An error while producing or writing formatted notes.
#[derive(Debug)]
pub enum NotesOutputError<E> {
    /// Note production or formatting failed.
    Production(E),
    /// Writing formatted notes failed.
    Io(io::Error),
}

impl<E: fmt::Display> fmt::Display for NotesOutputError<E> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Production(error) => write!(f, "{}", error),
            Self::Io(error) => write!(f, "{}", error),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for NotesOutputError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Production(error) => Some(error),
            Self::Io(error) => Some(error),
        }
    }
}

fn write_notes_to<W: Write, N: Notes + ?Sized>(
    notes: &N,
    writer: &mut W,
) -> Result<(), NotesOutputError<N::Error>> {
    let output = notes.format_notes().map_err(NotesOutputError::Production)?;
    writer
        .write_all(output.as_bytes())
        .map_err(NotesOutputError::Io)
}

pub(crate) fn note_from_spelling_and_absolute(
    pitch: Pitch,
    target: i32,
) -> Result<Note, NoteError> {
    let [pitch_offset] = integrate(
        i64::from(natural_semitone(pitch.letter)),
        [i64::from(pitch.accidental)],
    )
    .expect("natural pitch and accidental are bounded");
    let displacement = differences(pitch_offset, [i64::from(target)])
        .expect("i32 target and bounded pitch offset fit in i64")[0];
    let (periods, residual) = translate_semitones(0, displacement);
    let error = NoteError::UnrepresentableNote {
        pitch,
        absolute_semitones: target,
    };
    if residual != 0 {
        return Err(error);
    }
    let written_octave = integrate(periods, [-1]).expect("i32 target has a bounded octave")[0];
    let octave = u8::try_from(written_octave).map_err(|_| error)?;
    Ok(Note::new(pitch, octave))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::PitchSymbol::*;

    #[test]
    fn test_parse_midi_pitch_basic() {
        assert_eq!(parse_midi_pitch("C4").unwrap(), 60);
        assert_eq!(parse_midi_pitch("A4").unwrap(), 69);
        assert_eq!(parse_midi_pitch("C0").unwrap(), 12);
        assert_eq!(parse_midi_pitch("C-1").unwrap(), 0);
        assert_eq!(parse_midi_pitch("C9").unwrap(), 120);
        assert_eq!(parse_midi_pitch("G9").unwrap(), 127);
    }

    #[test]
    fn test_parse_midi_pitch_sharps() {
        assert_eq!(parse_midi_pitch("C#3").unwrap(), 49);
        assert_eq!(parse_midi_pitch("F#4").unwrap(), 66);
        assert_eq!(parse_midi_pitch("F#3").unwrap(), 54);
    }

    #[test]
    fn test_parse_midi_pitch_flats_ascii() {
        assert_eq!(parse_midi_pitch("Db3").unwrap(), 49);
        assert_eq!(parse_midi_pitch("Bb3").unwrap(), 58);
    }

    #[test]
    fn test_parse_midi_pitch_flats_unicode() {
        assert_eq!(parse_midi_pitch("B\u{266d}3").unwrap(), 58);
        assert_eq!(parse_midi_pitch("D\u{266d}3").unwrap(), 49);
    }

    #[test]
    fn test_parse_midi_pitch_sharps_unicode() {
        assert_eq!(parse_midi_pitch("C\u{266f}4").unwrap(), 61);
    }

    #[test]
    fn test_parse_midi_pitch_out_of_range() {
        assert!(parse_midi_pitch("C10").is_err());
        assert!(parse_midi_pitch("G#9").is_err());
    }

    #[test]
    fn test_parse_midi_pitch_malformed() {
        assert!(parse_midi_pitch("").is_err());
        assert!(parse_midi_pitch("X3").is_err());
        assert!(parse_midi_pitch("C").is_err());
        assert!(parse_midi_pitch("3C").is_err());
    }

    #[test]
    #[cfg(feature = "midi")]
    fn midi_pitch_middle_c() {
        let note = Note::new(Pitch::from(C), 4);
        assert_eq!(note.midi_pitch().unwrap(), 60);
    }

    #[test]
    #[cfg(feature = "midi")]
    fn midi_pitch_a440() {
        let note = Note::new(Pitch::from(A), 4);
        assert_eq!(note.midi_pitch().unwrap(), 69);
    }

    #[test]
    #[cfg(feature = "midi")]
    fn midi_pitch_octaves() {
        assert_eq!(Note::new(Pitch::from(C), 0).midi_pitch().unwrap(), 12);
        assert_eq!(Note::new(Pitch::from(C), 1).midi_pitch().unwrap(), 24);
        assert_eq!(Note::new(Pitch::from(C), 2).midi_pitch().unwrap(), 36);
        assert_eq!(Note::new(Pitch::from(C), 3).midi_pitch().unwrap(), 48);
        assert_eq!(Note::new(Pitch::from(C), 5).midi_pitch().unwrap(), 72);
    }

    #[test]
    #[cfg(feature = "midi")]
    fn midi_pitch_accidentals() {
        assert_eq!(Note::new(Pitch::from(Cs), 4).midi_pitch().unwrap(), 61);
        assert_eq!(Note::new(Pitch::from(Db), 4).midi_pitch().unwrap(), 61);
        assert_eq!(Note::new(Pitch::from(Fs), 4).midi_pitch().unwrap(), 66);
    }

    #[test]
    #[cfg(feature = "midi")]
    fn midi_pitch_rejects_out_of_range() {
        let note = Note::new(Pitch::from(G), 10);
        assert_eq!(
            note.midi_pitch(),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 139
            })
        );
    }

    #[test]
    fn core_sound_contract_absolute_domain_and_spelling_solver_extremes() {
        let low_pitch = Pitch::new(NoteLetter::C, i8::MIN);
        let high_pitch = Pitch::new(NoteLetter::B, i8::MAX);
        assert_eq!(Note::new(low_pitch, 0).absolute_semitones(), -116);
        assert_eq!(Note::new(high_pitch, u8::MAX).absolute_semitones(), 3210);
        assert_eq!(
            note_from_spelling_and_absolute(Pitch::from(C), 12).unwrap(),
            Note::new(Pitch::from(C), 0)
        );
        assert_eq!(
            note_from_spelling_and_absolute(Pitch::from(C), 3072).unwrap(),
            Note::new(Pitch::from(C), 255)
        );
        assert_eq!(
            note_from_spelling_and_absolute(Pitch::from(C), i32::MIN),
            Err(NoteError::UnrepresentableNote {
                pitch: Pitch::from(C),
                absolute_semitones: i32::MIN
            })
        );
        assert_eq!(
            note_from_spelling_and_absolute(Pitch::from(C), i32::MAX),
            Err(NoteError::UnrepresentableNote {
                pitch: Pitch::from(C),
                absolute_semitones: i32::MAX
            })
        );
        let c_minus_five = Pitch::new(NoteLetter::C, -5);
        assert_eq!(
            note_from_spelling_and_absolute(c_minus_five, i32::MAX),
            Err(NoteError::UnrepresentableNote {
                pitch: c_minus_five,
                absolute_semitones: i32::MAX,
            })
        );
        let c_plus_four = Pitch::new(NoteLetter::C, 4);
        assert_eq!(
            note_from_spelling_and_absolute(c_plus_four, i32::MIN),
            Err(NoteError::UnrepresentableNote {
                pitch: c_plus_four,
                absolute_semitones: i32::MIN,
            })
        );
        let c_minus_128 = Pitch::new(NoteLetter::C, i8::MIN);
        assert_eq!(
            note_from_spelling_and_absolute(c_minus_128, -116),
            Ok(Note::new(c_minus_128, 0))
        );
        let b_plus_127 = Pitch::new(NoteLetter::B, i8::MAX);
        assert_eq!(
            note_from_spelling_and_absolute(b_plus_127, 3210),
            Ok(Note::new(b_plus_127, 255))
        );
        let c = Pitch::new(NoteLetter::C, 0);
        assert_eq!(
            note_from_spelling_and_absolute(c, 0),
            Err(NoteError::UnrepresentableNote {
                pitch: c,
                absolute_semitones: 0,
            })
        );
        assert_eq!(
            note_from_spelling_and_absolute(c, 3073),
            Err(NoteError::UnrepresentableNote {
                pitch: c,
                absolute_semitones: 3073,
            })
        );
        assert_eq!(Pitch::new(NoteLetter::C, i8::MIN).as_u8(), 4);
        assert_eq!(Pitch::new(NoteLetter::B, i8::MAX).as_u8(), 6);
    }

    #[test]
    fn core_sound_contract_extreme_text_coordinates_and_accidentals() {
        assert_eq!(parse_midi_pitch("Cb4"), Ok(59));
        assert_eq!(parse_midi_pitch("B#3"), Ok(60));
        assert_eq!(parse_midi_pitch("B#4"), Ok(72));
        assert_eq!(
            parse_midi_pitch("C10"),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 132
            })
        );
        assert_eq!(
            parse_midi_pitch("Cb-1"),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: -1
            })
        );
        assert_eq!(
            parse_midi_pitch("B#9"),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 132
            })
        );
        assert_eq!(
            parse_midi_pitch("C32767"),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: 393216
            })
        );
        assert_eq!(
            parse_midi_pitch("C-32768"),
            Err(NoteError::MidiPitchOutOfRange {
                absolute_semitones: -393204
            })
        );
        assert_eq!(parse_midi_pitch("C32768"), Err(NoteError::InvalidPitch));
        assert_eq!(
            Pitch::try_parse(&format!("C{}", "b".repeat(128)))
                .unwrap()
                .accidental,
            i8::MIN
        );
        assert!(Pitch::try_parse(&format!("C{}", "b".repeat(129))).is_none());
        assert!(Pitch::try_parse(&format!("C{}", "#".repeat(128))).is_none());
        assert_eq!(
            format!("C{}", "b".repeat(128))
                .parse::<Pitch>()
                .unwrap()
                .to_string(),
            format!("C{}", "b".repeat(128))
        );
        assert!(Pitch::try_parse("C#b").is_none());
    }

    #[derive(Debug)]
    struct TestNoteFailure;

    impl fmt::Display for TestNoteFailure {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.write_str("production failed")
        }
    }
    impl std::error::Error for TestNoteFailure {}

    struct FailingNotes;
    impl Notes for FailingNotes {
        type Error = TestNoteFailure;
        fn notes(&self) -> Result<Vec<Note>, Self::Error> {
            Err(TestNoteFailure)
        }
    }

    struct IoNotes;
    impl Notes for IoNotes {
        type Error = io::Error;
        fn notes(&self) -> Result<Vec<Note>, Self::Error> {
            Ok(vec![Note::new(Pitch::from(C), 4)])
        }
    }

    struct IoProducingFailure;
    impl Notes for IoProducingFailure {
        type Error = io::Error;
        fn notes(&self) -> Result<Vec<Note>, Self::Error> {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "note production io failure",
            ))
        }
    }

    #[derive(Default)]
    struct CountingWriter {
        writes: usize,
        bytes: Vec<u8>,
    }
    impl Write for CountingWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.writes += 1;
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct BrokenWriter;
    impl Write for BrokenWriter {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn core_sound_contract_writer_production_before_io_and_truthful_sources() {
        let mut writer = CountingWriter::default();
        let error = write_notes_to(&IoProducingFailure, &mut writer).unwrap_err();
        let contained_error = match &error {
            NotesOutputError::Production(error) => error,
            NotesOutputError::Io(_) => panic!("note production error was classified as I/O"),
        };
        assert_eq!(contained_error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(contained_error.to_string(), "note production io failure");
        assert_eq!(writer.writes, 0);
        assert!(writer.bytes.is_empty());
        let source = std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap();
        assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(source.to_string(), "note production io failure");
        assert!(std::ptr::eq(contained_error, source));

        let mut writer = CountingWriter::default();
        let error = write_notes_to(&FailingNotes, &mut writer).unwrap_err();
        assert!(matches!(
            error,
            NotesOutputError::Production(TestNoteFailure)
        ));
        assert_eq!(writer.writes, 0);
        assert!(std::error::Error::source(&error)
            .unwrap()
            .is::<TestNoteFailure>());

        let mut writer = CountingWriter::default();
        write_notes_to(&IoNotes, &mut writer).unwrap();
        assert_eq!(writer.bytes, b"Notes:\n  1: C\n");
        assert_eq!(writer.writes, 1);

        let error = write_notes_to(&IoNotes, &mut BrokenWriter).unwrap_err();
        assert!(matches!(error, NotesOutputError::Io(_)));
        assert_eq!(
            std::error::Error::source(&error)
                .unwrap()
                .downcast_ref::<io::Error>()
                .unwrap()
                .kind(),
            io::ErrorKind::BrokenPipe
        );
    }
}

#[cfg(test)]
mod register_tests;

#[cfg(test)]
mod directed_tests;
