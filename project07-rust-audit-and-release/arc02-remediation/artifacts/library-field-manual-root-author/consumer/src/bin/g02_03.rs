use music_comp_mt::interval::{Interval, Number, Quality};
use music_comp_mt::note::{NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = Pitch::new(NoteLetter::F, 0);
    let b = Pitch::new(NoteLetter::B, 0);
    let cb = Pitch::new(NoteLetter::C, -1);
    let fourth = Interval::between(&f, &b)?;
    let fifth = Interval::between(&f, &cb)?;
    assert_eq!(fourth.semitone_count, 6);
    assert_eq!(fifth.semitone_count, 6);
    assert_eq!((fourth.number, fourth.quality), (Number::Fourth, Quality::Augmented));
    assert_eq!((fifth.number, fifth.quality), (Number::Fifth, Quality::Diminished));
    Ok(())
}
