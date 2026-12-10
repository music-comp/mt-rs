use music_comp_mt::quartal::{
    quartal_inversion_cycle, t_quartal, t_quartal_reverse, QuartalVoicedChord,
};
use music_comp_mt::quintal::{
    chord_scale, fiber_class, inversion_cycle, inversion_l1_distances, inversions_in_base,
    l1_distance, project, quintal_root, t1, t1_reversal_equivalence, t_minus1,
    FiberClass, PcChord, QuintalError, VoicedChord,
};
use music_comp_mt::voice_leading::min_voiced_chord_l1;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let set = PcChord::new([0, 2, 7, 9])?;
    // Signed scientific octave 3 retains the explicit MIDI-48 reference seed.
    let root = quintal_root(&set, 3)?;
    assert_eq!(root.pitches(), [48, 55, 62, 69]);
    assert_eq!(quintal_root(&set, 4)?.pitches(), [60, 67, 74, 81]);
    assert_eq!(quintal_root(&set, -1)?.pitches(), [0, 7, 14, 21]);
    let scale = chord_scale(&root)?;
    assert_eq!(scale.pcs(), [0, 2, 7, 9]);
    assert_eq!(scale.steps(), [2, 5, 2, 3]);

    let up = inversion_cycle(&root)?;
    assert_eq!(up.map(|v| v.pitches()), [
        [48, 55, 62, 69], [50, 57, 67, 72],
        [55, 60, 69, 74], [57, 62, 72, 79],
    ]);
    assert_eq!(up[1].adjacent_intervals_upward(), [7, 10, 5]);
    assert_eq!(inversion_l1_distances(&root)?, [12, 12, 12, 36]);
    let u4 = t1(&up[3])?;
    assert_eq!(u4.pitches(), [60, 67, 74, 81]);
    assert_eq!(l1_distance(&up[3], &u4), 12);
    assert_eq!(l1_distance(&up[3], &root), 36);
    assert_eq!(project(&u4)?, set);
    assert_ne!(u4, root);
    assert_eq!(min_voiced_chord_l1(&root, &up[1]), 12);

    let wrapped = QuartalVoicedChord::from_voiced(root);
    assert_eq!(wrapped.adjacent_intervals_upward(), [7, 7, 7]);
    let down = quartal_inversion_cycle(&wrapped)?;
    assert_eq!(down.map(|v| v.pitches()), [
        [48, 55, 62, 69], [45, 50, 60, 67],
        [43, 48, 57, 62], [38, 45, 55, 60],
    ]);
    assert_eq!(t_quartal(&wrapped)?.pitches(), t_minus1(&root)?.pitches());
    assert_eq!(t_quartal_reverse(&wrapped)?.pitches(), t1(&root)?.pitches());
    assert!(t1_reversal_equivalence(&root)?);

    assert_eq!(inversions_in_base(&root)?, vec![0]);
    assert_eq!(fiber_class(&set), Some(FiberClass::ClassA));
    let saddle_set = PcChord::new([0, 2, 6, 8])?;
    let saddle = VoicedChord::new([48, 54, 62, 68])?;
    assert_eq!(inversions_in_base(&saddle)?, vec![0, 2]);
    assert_eq!(fiber_class(&saddle_set), Some(FiberClass::ClassB));

    let low = VoicedChord::new([0, 7, 14, 21])?;
    assert_eq!(t_minus1(&low), Err(QuintalError::MidiPitchOutOfRange {
        voice: 0, pitch: -3,
    }));
    assert_eq!(low.pitches(), [0, 7, 14, 21]);
    let repeated_pcs = VoicedChord::new([0, 12, 24, 36])?;
    assert_eq!(chord_scale(&repeated_pcs), Err(QuintalError::DuplicatePitchClasses));
    Ok(())
}
