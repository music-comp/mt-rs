use music_comp_mt::figured_bass::{realize, Figure, FiguredBassError};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;

fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}
fn f(interval: u8, accidental: i8) -> Figure {
    Figure { interval, accidental }
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use NoteLetter::{B, C, D};
    let key = Pitch::new(C, 0);
    assert!(matches!(
        realize(&[n(C, 0, 4)], &[], key, Mode::Chromatic),
        Err(FiguredBassError::LengthMismatch { bass_notes: 1, figures: 0 })
    ));
    assert!(matches!(
        realize(&[], &[], key, Mode::Chromatic),
        Err(FiguredBassError::UnsupportedKeyMode(Mode::Chromatic))
    ));
    assert!(realize(&[], &[], key, Mode::Ionian)?.is_empty());
    // Within one list, its zero pass precedes its duplicate pass.
    assert!(matches!(
        realize(&[n(C, 0, 4)], &[vec![f(3, 0), f(3, 1), f(0, 0)]], key, Mode::Ionian),
        Err(FiguredBassError::InvalidInterval { bass_index: 0, figure_index: 2, interval: 0 })
    ));
    // Lists are visited in order: an earlier duplicate precedes a later zero.
    assert!(matches!(
        realize(&[n(C, 0, 4), n(C, 0, 4)], &[vec![f(3, 0), f(3, 1)], vec![f(0, 0)]], key, Mode::Ionian),
        Err(FiguredBassError::DuplicateInterval { bass_index: 0, figure_index: 1, interval: 3 })
    ));
    // All lists are preflighted before the earlier unison's physical failure.
    assert!(matches!(
        realize(&[n(C, 0, 4), n(C, 0, 4)], &[vec![f(1, 0)], vec![f(0, 0)]], key, Mode::Ionian),
        Err(FiguredBassError::InvalidInterval { bass_index: 1, figure_index: 0, interval: 0 })
    ));
    // F's D-major default is +1: +127 would require accidental +128.
    assert!(matches!(
        realize(&[n(D, 0, 4)], &[vec![f(3, 127)]], Pitch::new(D, 0), Mode::Ionian),
        Err(FiguredBassError::AccidentalOutOfRange { bass_index: 0, interval: 3, accidental: 128 })
    ));
    // Here accidental fails before the also-invalid written octave 256.
    assert!(matches!(
        realize(&[n(B, 0, 255)], &[vec![f(2, 127)]], Pitch::new(D, 0), Mode::Ionian),
        Err(FiguredBassError::AccidentalOutOfRange { bass_index: 0, interval: 2, accidental: 128 })
    ));
    assert!(matches!(
        realize(&[n(B, 0, 255)], &[vec![f(2, 0)]], key, Mode::Ionian),
        Err(FiguredBassError::OctaveOutOfRange { bass_index: 0, interval: 2, octave: 256 })
    ));
    // Written C4 above B#3 is the same sound, so no octave is silently added.
    match realize(&[n(B, 1, 3)], &[vec![f(2, 0)]], key, Mode::Ionian) {
        Err(FiguredBassError::NotAboveBass {
            bass_index: 0, interval: 2, bass_semitones: 60, upper_semitones: 60,
        }) => {}
        Err(other) => return Err(other.into()), // Includes future non_exhaustive variants.
        Ok(_) => return Err("expected an equal-sound NotAboveBass error".into()),
    }
    // The first physical error follows resolved numeric order, not request order.
    assert!(matches!(
        realize(&[n(C, 0, 4)], &[vec![f(5, -128), f(3, -128)]], key, Mode::Ionian),
        Err(FiguredBassError::NotAboveBass {
            bass_index: 0, interval: 3, bass_semitones: 60, upper_semitones: -64,
        })
    ));
    Ok(())
}
