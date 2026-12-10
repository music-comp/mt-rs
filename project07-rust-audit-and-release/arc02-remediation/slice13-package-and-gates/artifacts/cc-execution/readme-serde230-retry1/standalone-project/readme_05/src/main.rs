fn main() -> Result<(), Box<dyn std::error::Error>> {
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
assert_eq!(chord.root(), Pitch::from(C));
assert_eq!(chord.intervals().len(), 2);

let scale = Scale::new(
    ScaleType::Diatonic,
    Pitch::from(C),
    4,
    Some(Mode::Ionian),
    Direction::Ascending,
).unwrap();
assert_eq!(scale.tonic(), Pitch::from(C));
assert_eq!(scale.intervals().len(), 7);

Ok(())
}
