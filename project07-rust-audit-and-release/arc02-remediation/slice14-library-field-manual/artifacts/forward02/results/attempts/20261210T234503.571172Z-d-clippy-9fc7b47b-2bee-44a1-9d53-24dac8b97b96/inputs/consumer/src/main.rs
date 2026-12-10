use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Note, NoteLetter::*, Notes, Pitch};
use music_comp_mt::quintal::{PcStack, StackKind};
type Error = Box<dyn std::error::Error + Send + Sync>;
fn main() -> Result<(), Error> {
    let gm = Chord::new(Pitch::new(G, 0), Quality::Minor, Number::Triad);
    let notes = gm.notes()?;
    println!(
        "G minor={:?}",
        notes
            .iter()
            .map(|n| (
                n.pitch.to_string(),
                n.octave,
                n.absolute_semitones(),
                n.midi_pitch()
            ))
            .collect::<Vec<_>>()
    );
    let cb = Note::new(Pitch::new(C, -1), 4);
    println!("Cb4 MIDI={}", cb.midi_pitch()?);
    let high = Note::new(Pitch::new(C, 0), 10);
    println!("C10 MIDI error={:?}", high.midi_pitch().unwrap_err());
    let wire = serde_json::to_value(&gm)?;
    println!("chord JSON={wire}");
    assert_eq!(serde_json::from_value::<Chord>(wire.clone())?, gm);
    let mut forged = wire;
    forged["inversion"] = serde_json::json!(255);
    println!(
        "forged inversion error={}",
        serde_json::from_value::<Chord>(forged).unwrap_err()
    );
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    let json = serde_json::to_string(&stack)?;
    println!("stack JSON={json}");
    assert_eq!(serde_json::from_str::<PcStack>(&json)?, stack);
    println!(
        "bad stack wire={}",
        serde_json::from_str::<PcStack>(
            r#"{"kind":"quintal","pitch_classes_in_stack_order":[0,1,2,3]}"#
        )
        .unwrap_err()
    );
    Ok(())
}
