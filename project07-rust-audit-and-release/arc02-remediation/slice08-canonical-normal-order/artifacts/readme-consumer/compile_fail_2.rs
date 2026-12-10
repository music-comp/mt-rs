#![allow(unused)]
fn main() {
    use music_comp_mt::note::{Pitch, PitchSymbol::*};
    use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
    
    let mut scale = Scale::new(
        ScaleType::Diatonic,
        Pitch::from(C),
        4,
        Some(Mode::Ionian),
        Direction::Ascending,
    ).unwrap();
    scale.intervals[0] = scale.intervals[1];
}
