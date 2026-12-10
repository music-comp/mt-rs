use music_comp_mt::chord::{Chord, ChordError, Number, Quality};
use music_comp_mt::note::{NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = Pitch::new(NoteLetter::C, 0);
    let e = Pitch::new(NoteLetter::E, 0);
    let g = Pitch::new(NoteLetter::G, 0);
    let found = Chord::identify(&[e, g, c]);
    let c_major = found.iter().find(|chord|
        chord.root() == c && chord.quality() == Quality::Major && chord.number() == Number::Triad)
        .ok_or("C-major candidate missing")?;
    assert_eq!(c_major.inversion(), 1);
    let from_names = Chord::from_string("C, E, G")?;
    assert_eq!((from_names.root(), from_names.quality()), (c, Quality::Major));
    assert!(matches!(Chord::from_string("E G C"),
        Err(ChordError::UnknownIntervalPattern(steps)) if steps == [3, 5]));
    assert!(matches!(Chord::from_string("C,E,G"), Err(ChordError::InvalidNote(_))));
    Ok(())
}
