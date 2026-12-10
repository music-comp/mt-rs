use music_comp_mt::quintal::{chord_scale, inversion_cycle, l1_distance, project, t1, t_minus1,
    QuintalError, VoicedChord};
use music_comp_mt::voice_leading::min_voiced_chord_l1;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let u0 = VoicedChord::new([48, 55, 62, 69])?;
    let scale = chord_scale(&u0)?;
    assert_eq!(scale.pcs(), [0, 2, 7, 9]);
    assert_eq!(scale.steps(), [2, 5, 2, 3]);
    let cycle = inversion_cycle(&u0)?;
    assert_eq!(cycle.map(|v| v.pitches()), [
        [48, 55, 62, 69], [50, 57, 67, 72], [55, 60, 69, 74], [57, 62, 72, 79]]);
    assert_eq!(l1_distance(&cycle[0], &cycle[1]), 12);
    assert_eq!(l1_distance(&cycle[1], &cycle[2]), 12);
    assert_eq!(l1_distance(&cycle[2], &cycle[3]), 12);
    assert_eq!(l1_distance(&cycle[3], &cycle[0]), 36);
    let u4 = t1(&cycle[3])?;
    assert_eq!(u4.pitches(), [60, 67, 74, 81]);
    assert_eq!(project(&u4)?, project(&u0)?);
    assert_ne!(u4, u0);
    assert_eq!(l1_distance(&cycle[3], &u4), 12);
    assert_eq!(min_voiced_chord_l1(&u0, &cycle[1]), l1_distance(&u0, &cycle[1]));
    let low = VoicedChord::new([0, 7, 14, 21])?;
    assert_eq!(t_minus1(&low), Err(QuintalError::MidiPitchOutOfRange { voice: 0, pitch: -3 }));
    assert_eq!(low.pitches(), [0, 7, 14, 21]);
    Ok(())
}
