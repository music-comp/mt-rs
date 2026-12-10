use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::Pitch;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "C♯minor";
    let (prefix, matched) = Pitch::from_regex(input)?;
    assert_eq!(prefix, Pitch::from_str("C#")?);
    assert_eq!((matched.start(), matched.end()), (0, 4));
    assert_eq!(&input[matched.end()..], "minor");
    assert!(Pitch::try_parse(input).is_none());
    assert!(Pitch::from_regex("C#b").is_err());
    let chord = Chord::from_regex(" C♯ minor major seventh ")?;
    assert_eq!((chord.quality(), chord.number()), (Quality::Minor, Number::MajorSeventh));
    let separated = Chord::from_regex("C sus2")?;
    let joined = Chord::from_regex("Csus2")?;
    assert_eq!(separated.quality(), Quality::Suspended2);
    assert_eq!((joined.root(), joined.quality()), (Pitch::from_str("C#")?, Quality::Major));
    Ok(())
}
