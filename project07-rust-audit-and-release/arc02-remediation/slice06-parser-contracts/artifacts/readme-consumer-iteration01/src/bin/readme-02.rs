use std::error::Error;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

fn main() -> Result<(), Box<dyn Error>> {
    let mut chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    let chord_notes = chord.notes()?;
    assert_eq!(chord_notes.len(), 3);
    assert_eq!(chord.pitch_classes_in_chord_order(), [0, 4, 7]);
    chord.set_octave(5);
    assert_eq!(chord.octave(), 5);
    assert_eq!(chord.root(), Pitch::from(C));

    let mut scale = Scale::new(
        ScaleType::Diatonic,
        Pitch::from(C),
        4,
        Some(Mode::Ionian),
        Direction::Ascending,
    )?;
    let scale_notes = scale.notes()?;
    assert_eq!(scale_notes.len(), 8);
    assert_eq!(scale.pitch_classes_in_traversal_order(), [0, 2, 4, 5, 7, 9, 11, 0]);
    scale.set_octave(5);
    assert_eq!(scale.octave(), 5);
    Ok(())
}
