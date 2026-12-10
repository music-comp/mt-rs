use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

fn main() {
    let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    let root: Pitch = chord.root();
    assert_eq!(root, Pitch::from(C));
    let scale = Scale::new(ScaleType::Diatonic, Pitch::from(C), 4,
        Some(Mode::Ionian), Direction::Ascending).unwrap();
    let intervals: &[music_comp_mt::interval::Interval] = scale.intervals();
    assert_eq!(intervals.len(), 7);
}
