use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
fn main() {
    let mut chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    let root = chord.root();
    chord.set_root(root);
    let inversion = chord.inversion();
    chord.set_inversion(inversion);
    let mut scale = Scale::new(ScaleType::Diatonic, Pitch::from(C), 4, Some(Mode::Ionian), Direction::Ascending).unwrap();
    let tonic = scale.tonic();
    scale.set_tonic(tonic);
    let intervals = scale.intervals();
    let _first_interval = intervals.first();
    scale.set_pattern(ScaleType::Diatonic, Some(Mode::Ionian), Direction::Ascending).unwrap();
}
