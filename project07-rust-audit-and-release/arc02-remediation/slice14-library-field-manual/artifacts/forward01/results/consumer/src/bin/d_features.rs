use music_comp_mt::chord::Chord;
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::quintal::{PcChord, PcStack, StackKind};
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let c4 = Note::new(Pitch::new(NoteLetter::C, 0), 4);
    let high = Note::new(Pitch::new(NoteLetter::C, 0), 10);
    println!("midi C4={:?}; C10={:?}", c4.midi_pitch(), high.midi_pitch());
    let set = PcChord::new([9, 0, 7, 2])?;
    let wire = serde_json::to_string(&set)?;
    println!(
        "set JSON={wire}; decoded={:?}",
        serde_json::from_str::<PcChord>(&wire)?
    );
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    let stack_wire = serde_json::to_string(&stack)?;
    println!(
        "ordered stack JSON={stack_wire}; decoded={:?}",
        serde_json::from_str::<PcStack>(&stack_wire)?
    );
    println!(
        "bad set wire {:?}",
        serde_json::from_str::<PcChord>(r#"{"pcs":[0,2,7,12]}"#)
    );
    let chord = Chord::default();
    let mut value = serde_json::to_value(&chord)?;
    println!(
        "chord wire={value}; round trip={:?}",
        serde_json::from_value::<Chord>(value.clone())?
    );
    value["inversion"] = serde_json::json!(255);
    println!(
        "invalid chord inversion {:?}",
        serde_json::from_value::<Chord>(value)
    );
    Ok(())
}
