use music_comp_mt::quartal::{from_stacked_fourths, from_stacked_fourths_voiced, quartal_root};
use music_comp_mt::quintal::{quintal_root, PcChord, QuintalError, VoicedChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cgda = PcChord::new([0, 2, 7, 9])?;
    assert_eq!(quintal_root(&cgda, 4)?.pitches(), [60, 67, 74, 81]);
    assert_eq!(quartal_root(&cgda, 4)?.pitches(), [69, 74, 79, 84]);
    assert_eq!(quintal_root(&cgda, -1)?.pitches(), [0, 7, 14, 21]);
    assert_eq!(quintal_root(&cgda, 3)?.pitches(), [48, 55, 62, 69]);
    assert_eq!(from_stacked_fourths(0, &[5, 5, 5])?.pcs(), [0, 3, 5, 10]);
    assert_eq!(from_stacked_fourths_voiced(57, &[5, 5, 5])?.pitches(), [57, 62, 67, 72]);
    assert!(matches!(quintal_root(&cgda, 21),
        Err(QuintalError::MidiPitchOutOfRange { voice: 0, pitch: 264 })));
    let physical_only = VoicedChord::new([0, 12, 24, 36])?;
    assert_eq!(physical_only.to_pc_chord(), Err(QuintalError::DuplicatePitchClasses));
    let non_oth = PcChord::new([0, 1, 2, 3])?;
    assert!(!non_oth.is_legal());
    assert_eq!(quintal_root(&non_oth, 4), Err(QuintalError::NoLegalStacking));
    Ok(())
}
