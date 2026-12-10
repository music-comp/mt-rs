use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch};
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = Chord::from_regex(" C♯ minor major seventh ")?;
    assert_eq!(chord.root(), Pitch::from_str("C#")?);
    assert_eq!(chord.quality(), Quality::Minor);
    assert_eq!(chord.number(), Number::MajorSeventh);
    let notes = chord.notes()?;
    assert_eq!(notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(), ["C#", "E", "G#", "B#"]);

    let major_seventh = Chord::from_regex("C Major Seventh")?;
    assert_eq!(major_seventh.quality(), Quality::Major);
    assert_eq!(major_seventh.number(), Number::Seventh);
    Ok(())
}
