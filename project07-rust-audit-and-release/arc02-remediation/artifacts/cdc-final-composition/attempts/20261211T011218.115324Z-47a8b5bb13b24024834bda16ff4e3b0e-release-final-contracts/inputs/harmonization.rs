//! Independent A10 whole finite placement population through the public result boundary.
use music_comp_mt::harmonize::{
    harmonize_melody, DualityScope, HarmonizeError, HarmonizeOptions, MelodyInput,
};
use serde_json::json;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rows = Vec::new();
    for (name, scope) in [
        ("Both", DualityScope::Both),
        ("QuintalOnly", DualityScope::QuintalOnly),
        ("QuartalOnly", DualityScope::QuartalOnly),
    ] {
        for top in 0..128u8 {
            let value = harmonize_melody(
                MelodyInput::Pitches(vec![top]),
                HarmonizeOptions {
                    k: 152,
                    duality: scope,
                    top_voice_offset: 0,
                    ..Default::default()
                },
            );
            match value {
                Ok(result) => {
                    assert!(result
                        .iter()
                        .all(|h| h.total_movement() == 0 && h.chords().len() == 1));
                    rows.push(json!({"scope":name,"top":top,"placements":result.iter().map(|h|h.chords()[0].pitches()).collect::<Vec<_>>()}));
                }
                Err(HarmonizeError::NoCandidatesForPosition {
                    position: 0,
                    top_midi,
                }) if top_midi == top => rows.push(json!({"scope":name,"top":top,"placements":[]})),
                Err(e) => return Err(Box::new(e)),
            }
        }
    }
    let zero = HarmonizeOptions {
        k: 0,
        top_voice_offset: 0,
        ..Default::default()
    };
    assert!(harmonize_melody(MelodyInput::Pitches(vec![14]), zero.clone())?.is_empty());
    assert!(matches!(
        harmonize_melody(
            MelodyInput::Pitches(vec![0, 128]),
            HarmonizeOptions {
                k: 0,
                ..Default::default()
            }
        ),
        Err(HarmonizeError::InvalidMidiPitch {
            position: 1,
            pitch: 128
        })
    ));
    assert!(matches!(
        harmonize_melody(MelodyInput::PitchClasses(vec![12]), zero.clone()),
        Err(HarmonizeError::InvalidPitchClass(12))
    ));
    assert!(matches!(
        harmonize_melody(
            MelodyInput::Pitches(vec![127]),
            HarmonizeOptions {
                top_voice_offset: 1,
                ..zero.clone()
            }
        ),
        Err(HarmonizeError::TargetMidiOutOfRange {
            position: 0,
            target_midi: 128
        })
    ));
    assert!(matches!(
        harmonize_melody(MelodyInput::Pitches(vec![]), zero),
        Err(HarmonizeError::EmptyMelody)
    ));
    println!(
        "{}",
        json!({"whole384_ordered_placements":rows,"raw_before_target_before_k0":true})
    );
    Ok(())
}
