fn main() -> Result<(), Box<dyn std::error::Error>> {
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};

let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
let _root = chord.root();

Ok(())
}
