use music_comp_mt::harmonize::{harmonize_melody, DualityScope, HarmonizeError, HarmonizeOptions, MelodyInput};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let quartal = harmonize_melody(MelodyInput::Pitches(vec![14]), HarmonizeOptions {
        top_voice_offset: 0, duality: DualityScope::QuartalOnly, k: 200, ..Default::default()
    })?;
    assert_eq!(quartal.len(), 31);
    assert_eq!(quartal[0].chords()[0].pitches(), [0, 4, 6, 14]);
    assert!(matches!(harmonize_melody(MelodyInput::Pitches(vec![14]), HarmonizeOptions {
        top_voice_offset: 0, duality: DualityScope::QuintalOnly, k: 200, ..Default::default()
    }), Err(HarmonizeError::NoCandidatesForPosition { position: 0, top_midi: 14 })));
    assert!(matches!(harmonize_melody(MelodyInput::Pitches(vec![0, 128]), HarmonizeOptions {
        top_voice_offset: -1, k: 0, ..Default::default()
    }), Err(HarmonizeError::InvalidMidiPitch { position: 1, pitch: 128 })));
    assert!(harmonize_melody(MelodyInput::PitchClasses(vec![0]), HarmonizeOptions {
        melody_octave: 10, top_voice_offset: -12, k: 0, ..Default::default()
    })?.is_empty());
    assert!(matches!(harmonize_melody(MelodyInput::Pitches(vec![0]), HarmonizeOptions {
        top_voice_offset: 0, k: 1, ..Default::default()
    }), Err(HarmonizeError::NoCandidatesForPosition { position: 0, top_midi: 0 })));
    Ok(())
}
