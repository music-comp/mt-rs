//! Which diatonic sevenths of C major also admit a stack of OTH fifths?
//! Run `cargo run --locked -p music-comp-mt --example chord_stacks`. No features needed.

use music_comp_mt::{
    chord::{HarmonicSystem, Stack, StackStep},
    harmony::diatonic_sevenths,
    note::Pitch,
    oth::OthSymbol,
    quintal::PcChord,
    scale::Mode,
};

fn spelling(stack: &Stack) -> Result<String, Box<dyn std::error::Error>> {
    Ok(stack
        .pitches()?
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" "))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let d: Pitch = "D".parse()?;
    let thirds = Stack::tetrad(d, [3, 4, 3].map(StackStep::third))?;
    let fifths = Stack::tetrad(d, [7, 8, 7].map(StackStep::fifth))?
        .with_system(HarmonicSystem::OpenToneHarmony);
    assert_eq!(thirds.pitch_class_set(), fifths.pitch_class_set());
    assert!(OthSymbol::try_from(&thirds).is_err());
    println!(
        "{} and {} share a pitch-class set.",
        spelling(&thirds)?,
        spelling(&fifths)?
    );
    println!("The fifths give {}.", OthSymbol::try_from(&fifths)?);

    // Keep the original third stack. Ask the projected set for a second reading.
    for degree in diatonic_sevenths("C".parse()?, Mode::Ionian) {
        let recipe = degree.chord.stack();
        let alternative = match PcChord::try_from(&recipe)?.quintal_stack() {
            Some(order) => {
                let oth = OthSymbol::from(order);
                let other = oth.recipe();
                assert_eq!(recipe.pitch_class_set(), other.pitch_class_set());
                format!("{oth} ({})", spelling(&other)?)
            }
            None => "no OTH stack".to_owned(),
        };
        println!(
            "{}  {:12}  {alternative}",
            degree.degree,
            spelling(&recipe)?
        );
    }
    Ok(())
}
