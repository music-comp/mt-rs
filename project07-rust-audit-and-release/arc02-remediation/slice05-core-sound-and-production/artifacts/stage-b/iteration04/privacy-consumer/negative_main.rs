use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
fn main() {
    let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    let _root = chord.root;
    let mut scale = Scale::new(ScaleType::Diatonic, Pitch::from(C), 4, Some(Mode::Ionian), Direction::Ascending).unwrap();
    scale.intervals[0] = scale.intervals[1];
}
