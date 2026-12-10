use std::error::Error;
use music_comp_mt::figured_bass::{realize, Figure};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;

fn main() -> Result<(), Box<dyn Error>> {
    let bass = [Note::new(Pitch::new(NoteLetter::G, 0), 3)];
    let figures = vec![vec![
        Figure { interval: 6, accidental: 0 },
        Figure { interval: 4, accidental: 0 },
    ]];
    let result = realize(&bass, &figures, Pitch::new(NoteLetter::C, 0), Mode::Ionian)?;
    assert_eq!(result[0].bass, bass[0]);
    assert_eq!(result[0].upper_voices, [
        Note::new(Pitch::new(NoteLetter::C, 0), 4),
        Note::new(Pitch::new(NoteLetter::E, 0), 4),
    ]);
    assert_eq!(result[0].upper_voices.iter().map(Note::absolute_semitones).collect::<Vec<_>>(), [60, 64]);
    Ok(())
}
