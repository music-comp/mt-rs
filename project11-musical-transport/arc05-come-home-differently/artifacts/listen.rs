//! Home on D. mt-only Rust 2024 client. Concert pitch. Pass a score output path.
use music_comp_mt::{
    oth::{
        ChordAction, DyadSequence, DyadSpace, HarmonicConnection, HarmonicReturn, HarmonicRule,
        PcDyad, VoicingSpace,
    },
    quintal::{BaseSpace, PcChord, StackKind::Quintal},
    scale::RegisteredScale,
};
use std::{env, fs};
type Row = [i64; 4];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn main() -> Result<()> {
    let events = DyadSequence::new([PcDyad::new([0, 7])?, PcDyad::new([4, 11])?]);
    let space = DyadSpace::new();
    let links = space.connectors(&events, [0, 1])?;
    let [bridge] = links
        .iter()
        .filter(|x| x.lineage.pure_count() == 2)
        .collect::<Vec<_>>()[..]
    else {
        return Err("expected one pure bridge".into());
    };
    let symbol = bridge.lineage.parents[0];
    let chord = symbol.stack().to_pc_chord();
    assert!(
        ChordAction::stabilizer(chord)
            .into_iter()
            .any(|g| g.apply_stack(symbol.stack()) == symbol.stack().dual())
    );
    let first = symbol.voicing(3)?;
    let opening = first.pitches().map(i64::from);
    let target = RegisteredScale::new(chord.pcs(), opening[0])?
        .shift_chord(&first, 1)?
        .pitches()
        .map(i64::from);
    let base = BaseSpace::new();
    let v = VoicingSpace::new();
    let zero = v.project(&first, Quintal)?;
    let connection = HarmonicConnection::new(&base, &v, HarmonicRule::CommonTone)?;
    let sound = connection.registered()?;
    let returns = HarmonicReturn::new(&connection);
    let tree = returns.tree(chord, 64)?;
    // Select by chord itinerary, not by a catalogue row number.
    let up = [
        [0, 3, 7, 9],
        [0, 4, 7, 9],
        [1, 4, 7, 9],
        [2, 4, 7, 9],
        [2, 4, 7, 10],
        [2, 4, 7, 11],
        [0, 2, 4, 7],
        [0, 2, 4, 8],
        [0, 2, 4, 9],
        [0, 2, 5, 9],
        [0, 2, 6, 9],
        [0, 2, 7, 9],
    ];
    let down = [
        [0, 1, 7, 9],
        [0, 1, 6, 9],
        [0, 1, 5, 9],
        [0, 1, 4, 9],
        [0, 1, 4, 8],
        [0, 1, 4, 7],
        [1, 4, 7, 11],
        [1, 3, 7, 11],
        [0, 3, 7, 11],
        [0, 3, 7, 10],
        [0, 2, 7, 10],
        [0, 2, 7, 9],
    ];
    assert!(up[..11].iter().all(|p| !down[..11].contains(p)));
    let mut played = opening;
    let mut score = Vec::<Row>::new();
    for (line, expected) in [(up, target), (down, opening)] {
        let route = line
            .map(PcChord::new)
            .into_iter()
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let path = returns.walk(chord, &route)?;
        let ix = (0..tree.cycle_count())
            .find(|&i| tree.walk(i).unwrap().destinations() == route)
            .unwrap();
        assert_eq!(tree.walk(ix)?.map(), path.map());
        let state = v.project_registered(played, Quintal)?;
        let expected_state = v.project_registered(expected, Quintal)?;
        assert_eq!(path.map().apply(state)?, expected_state);
        let trace = sound.trace(played, Quintal, path.destinations(), Some(0..=127))?;
        assert_eq!(path.play(&sound, played, Quintal, Some(0..=127))?, expected);
        let notes = trace.pitches();
        assert_eq!(notes.len(), 13);
        assert_eq!(notes[12], expected);
        let mut entries = String::new();
        for pair in notes.windows(2) {
            let changes: Vec<_> = (0..4).filter(|&i| pair[0][i] != pair[1][i]).collect();
            assert_eq!(changes.len(), 1);
            let i = changes[0];
            assert_eq!(
                pair[1][i] - pair[0][i],
                if expected == target { 1 } else { -1 }
            );
            entries.push((b'1' + i as u8) as char);
        }
        println!(
            "Basis walk {ix}, moving players from bass=1 to flute=4: {entries}. Arrival {expected:?}"
        );
        // A bar to present the starting sound, six of motion, one of repose.
        score.extend([played; 2]);
        score.extend_from_slice(&notes[1..]);
        score.extend([expected; 2]);
        played = expected;
    }
    assert_eq!(v.project_registered(played, Quintal)?, zero);
    assert_eq!(played, opening);
    let mut bytes = vec![];
    let (bars, tail) = score.as_chunks::<2>();
    assert!(tail.is_empty());
    for (i, stops) in bars.iter().enumerate() {
        println!("bar {:02}  {:?}  {:?}", i + 1, stops[0], stops[1]);
        for &p in stops.as_slice().as_flattened() {
            let k = u8::try_from(p)?;
            assert!(k <= 127);
            bytes.push(k);
        }
    }
    fs::write(env::args_os().nth(1).ok_or("score path")?, bytes)?;
    Ok(())
}
