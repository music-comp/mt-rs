//! Four Returns, by Duncan McGreggor and Sofie.
//! The first lap is transcribed from discrete-maths examples/four_returns/walk.txt.

use music_comp_mt::{
    oth::{HarmonicConnection, HarmonicReturn, HarmonicRule, VoicingSpace},
    quintal::{BaseSpace, PcChord, StackKind},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lap: [[i64; 4]; 13] = [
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
        .map(|p| PcChord::new(p.map(|n| n.rem_euclid(12) as u8)))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    let returns = HarmonicReturn::new(&connection);
    let walk = returns.walk(chords[0], &chords[1..])?;
    let state = space.project_registered(lap[0], StackKind::Quintal)?;
    let mut pitches = lap[0];
    for number in 1..=4 {
        let next = walk.play(&registered, pitches, StackKind::Quintal, Some(0..=127))?;
        assert_eq!(
            walk.map()
                .apply(space.project_registered(pitches, StackKind::Quintal)?)?,
            space.project_registered(next, StackKind::Quintal)?
        );
        if number == 1 {
            assert_eq!(next, lap[12]);
            assert_eq!(walk.map().inverse().apply(walk.map().apply(state)?)?, state);
        }
        println!("Lap {number}: {next:?}");
        pitches = next;
    }
    assert_eq!(pitches, lap[0].map(|p| p + 12));
    let tree = returns.tree(chords[0], 100)?;
    assert_eq!(tree.elements().len(), 4);
    assert!(tree.tree_edges_are_identity()?);
    println!(
        "{} fundamental walks, {} finite returns",
        tree.cycle_count(),
        tree.elements().len()
    );
    Ok(())
}
