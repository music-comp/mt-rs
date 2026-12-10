fn main(){
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

let scale = Scale::new(
    ScaleType::Diatonic,
    Pitch::from(C),
    4,
    Some(Mode::Ionian),
    Direction::Ascending,
).unwrap();
let _intervals = scale.intervals();

}
