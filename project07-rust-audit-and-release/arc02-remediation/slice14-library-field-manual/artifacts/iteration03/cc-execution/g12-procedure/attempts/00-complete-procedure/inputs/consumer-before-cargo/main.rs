use std::error::Error;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};

fn main() -> Result<(), Box<dyn Error>> {
    let chord = Chord::new(Pitch::from(G), Quality::Minor, Number::Triad);
    let notes = chord.notes()?;
    assert_eq!(notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(),
        ["G", "Bb", "D"]);
    Ok(())
}
