//! Follow the two halves of Four Returns in opposite directions.
//!
//! Musical reference: Duncan McGreggor and Sofie's OTH investigation,
//! Four Returns, in
//! music-comp/discrete-maths, examples/four_returns/walk.txt (first lap).

use music_comp_mt::{
    oth::{HarmonicConnection, HarmonicRule, VoicingSpace},
    quintal::{BaseSpace, PcChord, StackKind},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The reference's ordered sounding pitches determine the base route.
    let lap = [
        [48, 55, 62, 69],
        [48, 55, 62, 70],
        [48, 56, 62, 70],
        [48, 56, 63, 70],
        [48, 56, 63, 71],
        [48, 56, 64, 71],
        [48, 56, 65, 71],
        [48, 56, 66, 71],
        [49, 56, 66, 71],
        [49, 56, 66, 72],
        [49, 57, 66, 72],
        [49, 57, 67, 72],
        [50, 57, 67, 72],
    ];
    let chords = lap
        .map(|p: [u8; 4]| PcChord::new(p.map(|n| n % 12)))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let forward = chords[1..=6].to_vec();
    let backward = chords[6..12].iter().rev().copied().collect::<Vec<_>>();
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    let opening = [48, 55, 62, 69];
    let family = StackKind::Quintal;
    let f = *registered
        .trace(opening, family, &forward, Some(0..=127))?
        .pitches()
        .last()
        .ok_or("empty trace")?;
    let b = *registered
        .trace(opening, family, &backward, Some(0..=127))?
        .pitches()
        .last()
        .ok_or("empty trace")?;
    let comparison = registered.compare(chords[0], &forward, &backward)?;
    assert_eq!(f, [48, 56, 65, 71]);
    assert_eq!(b, [47, 53, 60, 68]);
    assert_eq!(comparison.apply(&space, b, family)?, f);
    assert_eq!(comparison.inverse()?.apply(&space, f, family)?, b);
    println!("Forward halfway {f:?}");
    println!("Backward halfway {b:?}");
    println!("Comparison carries backward to forward");

    let mut current = opening;
    for lap in 1..=4 {
        let trace = registered.trace(current, family, &chords[1..], Some(0..=127))?;
        current = *trace.pitches().last().ok_or("empty trace")?;
        println!("Lap {lap} returns at {current:?}");
    }
    assert_eq!(current, [60, 67, 74, 81]);
    Ok(())
}
