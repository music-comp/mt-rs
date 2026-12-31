//! Which voices follow C when its starting note changes?
//! Run `cargo run --locked -p music-comp-mt --example which_notes_follow_c`.
//! No extra features required.
use music_comp_mt::{
    chord::{Chord, Number, Quality, Recipe, StackStep, Voice},
    note::{Note, Pitch},
};

fn written(notes: &[Note]) -> String {
    notes
        .iter()
        .map(|n| format!("{}{}", n.pitch, n.octave))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c: Pitch = "C".parse()?;
    let start = Voice::Start(Note::new(c, 4));
    let thirds = Chord::new(c, Quality::Major, Number::MajorSeventh).recipe(4);
    let fifths = Recipe::new([
        start.clone(),
        Voice::Start(Note::new("E".parse()?, 4)),
        Voice::from_voice(0, StackStep::fifth(7)),
        Voice::from_voice(1, StackStep::fifth(7)),
    ])?;
    let pairs = Recipe::new([
        start,
        Voice::from_voice(0, StackStep::third(4)),
        Voice::Start(Note::new("G".parse()?, 4)),
        Voice::from_voice(2, StackStep::third(4)),
    ])?;

    // All three account for this observation. The notes alone cannot tell
    // us which instructions the four players were given.
    let played = ["C", "E", "G", "B"].map(|p| Note::new(p.parse().unwrap(), 4));
    let readings = [
        ("chain of thirds", thirds),
        ("two fifths", fifths),
        ("two major thirds", pairs),
    ];
    for (name, recipe) in readings {
        let before = recipe.notes()?;
        assert_eq!(before, played);
        let moved = recipe.with_start(0, Note::new("C#".parse()?, 4))?;
        println!(
            "{name:18} {} -> {}",
            written(&before),
            written(&moved.notes()?)
        );
    }
    Ok(())
}
