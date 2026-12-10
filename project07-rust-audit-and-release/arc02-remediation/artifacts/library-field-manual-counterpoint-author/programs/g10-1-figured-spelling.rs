use music_comp_mt::figured_bass::{realize, Figure};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;

fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}
fn f(interval: u8, accidental: i8) -> Figure {
    Figure { interval, accidental }
}
fn sounds(notes: &[Note]) -> Vec<i16> {
    notes.iter().map(Note::absolute_semitones).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use NoteLetter::{A, C, E, F, G};
    let key_c = Pitch::new(C, 0);
    let bass = [n(G, 0, 3)];
    let plain = realize(&bass, &[vec![f(6, 0), f(4, 0)]], key_c, Mode::Ionian)?;
    assert_eq!(plain[0].bass, bass[0]);
    assert_eq!(plain[0].upper_voices, vec![n(C, 0, 4), n(E, 0, 4)]);
    assert_eq!(sounds(&plain[0].upper_voices), vec![60, 64]);

    let altered = realize(&bass, &[vec![f(6, 1), f(4, -1)]], key_c, Mode::Ionian)?;
    assert_eq!(altered[0].upper_voices, vec![n(C, -1, 4), n(E, 1, 4)]);
    assert_eq!(sounds(&altered[0].upper_voices), vec![59, 65]);
    // Numeric fourth then sixth; explicit deltas remain attached after reordering.
    assert!(altered[0].upper_voices.iter().all(|v| v.absolute_semitones() > 55));

    for (delta, accidental, sound) in [(0, 1, 66), (1, 2, 67), (-1, 0, 65)] {
        let result = realize(
            &[n(NoteLetter::D, 0, 4)], &[vec![f(3, delta)]],
            Pitch::new(NoteLetter::D, 0), Mode::Ionian,
        )?;
        assert_eq!(result[0].upper_voices, vec![n(F, accidental, 4), n(A, 0, 4)]);
        assert_eq!(sounds(&result[0].upper_voices), vec![sound, 69]);
    }

    let reverse = realize(&[n(C, 0, 4)], &[vec![f(5, 0), f(3, 12)]], key_c, Mode::Ionian)?;
    assert_eq!(reverse[0].upper_voices, vec![n(E, 12, 4), n(G, 0, 4)]);
    assert_eq!(sounds(&reverse[0].upper_voices), vec![76, 67]);
    let tied = realize(&[n(C, 0, 4)], &[vec![f(10, 0), f(3, 12)]], key_c, Mode::Ionian)?;
    assert_eq!(tied[0].upper_voices, vec![n(E, 12, 4), n(E, 0, 5)]);
    assert_eq!(sounds(&tied[0].upper_voices), vec![76, 76]);

    let compound = realize(&[n(C, 0, 0)], &[vec![f(255, 0)]], key_c, Mode::Ionian)?;
    assert_eq!(compound[0].upper_voices, vec![n(E, 0, 36)]);
    assert_eq!(sounds(&compound[0].upper_voices), vec![448]);
    Ok(())
}
