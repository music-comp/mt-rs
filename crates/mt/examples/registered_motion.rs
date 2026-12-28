//! Compare semitone motion, scalar motion and an explicitly anchored mapping.
use music_comp_mt::{
    quintal::VoicedChord,
    scale::{chromatic_shift, RegisteredScale},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scale = RegisteredScale::new([0, 2, 7, 9], 48)?;
    let chord = VoicedChord::new([48, 55, 62, 69])?;
    let chromatic = chord
        .pitches()
        .map(|p| chromatic_shift(i64::from(p), 1).map(|m| m.coordinate));
    let chromatic = chromatic.into_iter().collect::<Result<Vec<_>, _>>()?;
    let next = scale.shift_chord(&chord, 1)?;
    let octave = scale.shift_chord(&chord, 4)?;
    assert_eq!(chromatic, [49, 56, 63, 70]);
    assert_eq!(next.pitches(), [50, 57, 67, 72]);
    assert_eq!(octave.pitches(), [60, 67, 74, 81]);
    assert_eq!(scale.shift_chord(&next, -1)?, chord);
    let target = RegisteredScale::new([0, 3, 5, 8], 60)?;
    let mapped = scale.map_voices(&target, &chord.pitches().map(i64::from), 0, Some(0..=127))?;
    let pitches: Vec<_> = mapped.iter().map(|m| m.coordinate).collect();
    assert_eq!(pitches, [60, 65, 75, 80]);
    println!("Opening {:?}", chord.pitches());
    println!("One semitone {chromatic:?}");
    println!("One degree {:?}", next.pitches());
    println!("Four degrees {:?}", octave.pitches());
    println!("Aligned target {pitches:?}");
    Ok(())
}
