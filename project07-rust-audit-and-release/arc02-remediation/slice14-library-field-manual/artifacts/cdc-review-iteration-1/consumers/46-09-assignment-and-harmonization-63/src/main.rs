use music_comp_mt::harmonize::{classify_trajectory, Harmonization, HarmonizationError, Trajectory};
use music_comp_mt::quintal::VoicedChord;
use music_comp_mt::voice_leading::min_voiced_chord_l1;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let a = VoicedChord::new([48, 55, 62, 69])?;
    let b = VoicedChord::new([50, 57, 64, 71])?;
    assert_eq!(min_voiced_chord_l1(&a, &b), 8);
    let progression = Harmonization::new(vec![a, b, a])?;
    assert_eq!(progression.chords(), &[a, b, a]);
    assert_eq!(progression.per_step_movements(), &[8, 8]);
    assert_eq!(progression.total_movement(), 16u64);
    assert_eq!(classify_trajectory(&progression), Trajectory::Traverse);
    assert!(matches!(Harmonization::new(vec![]), Err(HarmonizationError::EmptyProgression)));

    let wider = VoicedChord::new([48, 55, 74, 81])?;
    assert!(Harmonization::new(vec![wider]).is_ok());
    let non_oth = VoicedChord::new([60, 61, 62, 63])?;
    assert!(matches!(Harmonization::new(vec![a, non_oth]), Err(HarmonizationError::NotOthChord { position: 1 })));
    Ok(())
}
