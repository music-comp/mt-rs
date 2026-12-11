use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut scale = Scale::new(
    ScaleType::Diatonic,
    Pitch::from(C),
    4,
    Some(Mode::Ionian),
    Direction::Ascending,
)?;
assert_eq!(scale.intervals()[0].semitone_count, 2);
Ok(())
}
