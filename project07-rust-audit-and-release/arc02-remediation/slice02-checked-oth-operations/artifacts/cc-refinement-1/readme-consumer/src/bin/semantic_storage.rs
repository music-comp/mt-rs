use music_comp_mt::quartal::QuartalVoicedChord;
use music_comp_mt::quintal::{ChordScale, PcChord, PcStack, StackKind, VoicedChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let set = PcChord::new([9, 0, 7, 2])?;
    assert_eq!(set.pcs(), [0, 2, 7, 9]);

    let scale = ChordScale::new(set.pcs())?;
    assert_eq!(scale.steps(), [2, 5, 2, 3]);

    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    assert_eq!(stack.to_pc_chord(), set);

    let physical = VoicedChord::new([0, 12, 24, 36])?;
    assert_eq!(physical.to_pc_chord(), Err(music_comp_mt::quintal::QuintalError::DuplicatePitchClasses));
    let quartal = QuartalVoicedChord::from_voiced(physical);
    assert_eq!(quartal.pitches(), [0, 12, 24, 36]);

    let encoded = serde_json::to_string(&quartal)?;
    let decoded: QuartalVoicedChord = serde_json::from_str(&encoded)?;
    assert_eq!(decoded, quartal);
    assert!(serde_json::from_str::<PcChord>(r#"{"pcs":[0,0,7,9]}"#).is_err());
    assert!(serde_json::from_str::<VoicedChord>(r#"{"pitches":[0,1,2,128]}"#).is_err());
    Ok(())
}
