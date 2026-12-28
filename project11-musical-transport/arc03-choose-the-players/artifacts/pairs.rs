//! Relate the two degree patterns to existing DyadSpace edges.
use music_comp_mt::{
    oth::{DyadSpace, PcDyad, VoicingSpace},
    quintal::StackKind::{Quartal, Quintal},
};
fn pairs(row: [i64; 4]) -> [PcDyad; 2] {
    let [a, b, c, d] = row.map(|x| x.rem_euclid(12) as u8);
    [PcDyad::new([a, b]).unwrap(), PcDyad::new([c, d]).unwrap()]
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = DyadSpace::new();
    let space = VoicingSpace::new();
    let mut states = 0;
    let mut switches = 0;
    for &chord in space.chords() {
        let [a, b, c, d] = chord.pcs();
        let mut formal = [PcDyad::new([a, c])?, PcDyad::new([b, d])?];
        formal.sort();
        for kind in [Quintal, Quartal] {
            for state in space.states(chord, kind)? {
                let mut now = pairs(state.normalized());
                assert_eq!(graph.chord(now[0], now[1]), Some(chord));
                let next = space.apply(state, 1)?;
                assert_eq!(pairs(next.normalized()), [now[1], now[0]]);
                now.sort();
                assert_eq!(now, formal);
                states += 1;
            }
        }
        for state in space.states(chord, Quintal)? {
            let [w, x, y, z] = state.normalized();
            let other = space.project_registered([w, x, z - 12, y], Quartal)?;
            assert_eq!(pairs(state.normalized()), pairs(other.normalized()));
            assert_eq!(other.chord(), chord);
            let [w, x, u, v] = other.normalized();
            assert_eq!(space.project_registered([w, x, v, u + 12], Quintal)?, state);
            switches += 1;
        }
    }
    assert_eq!((states, switches), (1824, 912));
    println!(
        "{states} projections onto formal DyadSpace edges, {states} exchanges by one successor, {switches} reversible fixed-bass family switches"
    );
    Ok(())
}
