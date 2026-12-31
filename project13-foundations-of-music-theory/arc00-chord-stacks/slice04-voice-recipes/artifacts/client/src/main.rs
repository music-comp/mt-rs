//! Use the extracted crate from an independent application.
use music_comp_mt::{
    chord::{Chord, Number::*, PitchContent, Quality::*, Recipe, StackStep, ToRecipe, Voice},
    note::{Note, Notes, Pitch},
    oth::OthSymbol,
    set_class::PitchClassSet,
};
use serde_json::{from_value, to_value};

// A musician might give three players intervals from the same starting
// player. The application owns this reading and needs no name for it.
struct Fan(Pitch);
impl PitchContent for Fan {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.to_recipe(4).pitch_class_set()
    }
}
impl ToRecipe for Fan {
    type Register = u8;
    fn to_recipe(&self, octave: u8) -> Recipe {
        Recipe::new([
            Voice::Start(Note::new(self.0, octave)),
            Voice::from_voice(0, StackStep::third(4)),
            Voice::from_voice(0, StackStep::fifth(7)),
            Voice::from_voice(0, StackStep::new(6, 11)),
        ])
        .unwrap()
    }
}

fn move_start(source: &dyn ToRecipe<Register = u8>) -> Recipe {
    source
        .to_recipe(4)
        .with_start(0, Note::new("C#".parse().unwrap(), 4))
        .unwrap()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c: Pitch = "C".parse()?;
    let chord = Chord::new(c, Major, MajorSeventh);
    let fan = Fan(c);
    let fifths: OthSymbol = "C<5>".parse()?;
    let stored: &Recipe = chord.as_ref();
    assert!(fan.same_content(&chord));
    assert_ne!(&fan.to_recipe(4), stored);
    assert_eq!(fan.to_recipe(4).notes()?, Notes::notes(stored)?);
    assert_eq!(move_start(&fan).notes()?, move_start(&chord).notes()?);
    assert_ne!(move_start(&fan).notes()?, move_start(&fifths).notes()?);
    println!("Fan and chain agree before and after the edit. Their instructions differ.");

    let mut count = 0;
    for q in [
        Major,
        Minor,
        Augmented,
        Diminished,
        HalfDiminished,
        Dominant,
        Suspended2,
        Suspended4,
    ] {
        for n in [Triad, Seventh, MajorSeventh, Ninth, Eleventh, Thirteenth] {
            for root in ["Cb", "D", "F#", "B#"] {
                for bass in [0, 1, 3, 6, 255] {
                    let mut original = Chord::with_inversion(root.parse()?, q, n, bass);
                    original.set_octave(3);
                    let wire = to_value(&original)?;
                    let old: released::chord::Chord = from_value(wire.clone())?;
                    assert_eq!(to_value(&old)?, wire);
                    let new: Chord = from_value(to_value(old)?)?;
                    assert_eq!(new, original);
                    count += 1;
                }
            }
        }
    }
    println!("{count} named chord JSON exchanges with published 0.9.0 passed.");
    Ok(())
}
