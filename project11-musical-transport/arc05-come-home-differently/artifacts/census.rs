//! Breadth-first tree choices for every root of the OTH catalogue.
//! Only public mt-rs types are needed. The prediction uses the changed pitch class.
use music_comp_mt::{
    oth::{FixedIndexRegister, HarmonicConnection, HarmonicReturn, HarmonicRule, VoicingSpace},
    quintal::{
        BaseSpace, PcChord,
        StackKind::{Quartal, Quintal},
    },
};
use std::collections::BTreeMap;
fn edge(a: PcChord, b: PcChord) -> i32 {
    let left = a.pcs().into_iter().find(|p| !b.pcs().contains(p)).unwrap();
    let right = b.pcs().into_iter().find(|p| !a.pcs().contains(p)).unwrap();
    match (right + 12 - left) % 12 {
        1 => 1,
        11 => -1,
        _ => panic!("nonedge"),
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let v = VoicingSpace::new();
    let common = HarmonicConnection::new(&base, &v, HarmonicRule::CommonTone)?;
    let fixed = HarmonicConnection::new(&base, &v, HarmonicRule::FixedIndex)?;
    let physical = common.registered()?;
    let indexed = fixed.registered_with(FixedIndexRegister::NormalizedBass)?;
    let moving = HarmonicReturn::new(&common);
    let still = HarmonicReturn::new(&fixed);
    let mut dist = BTreeMap::new();
    let mut lengths = BTreeMap::new();
    let mut checked = 0;
    let mut nonzero = 0;
    let mut unique = BTreeMap::new();
    for &root in base.chords() {
        let tree = moving.tree(root, 64)?;
        let other = still.tree(root, 64)?;
        let mut edges = tree
            .edges()
            .into_iter()
            .map(|(x, y)| (x.min(y), x.max(y)))
            .collect::<Vec<_>>();
        edges.sort();
        assert_eq!(edges.len(), 227);
        if let Some(other) = unique.insert(edges, root) {
            println!(
                "Same undirected tree at {:?} and {:?}",
                other.pcs(),
                root.pcs()
            );
        }
        assert_eq!((tree.cycle_count(), other.cycle_count()), (373, 373));
        assert_eq!((tree.elements().len(), other.elements().len()), (4, 1));
        for (group, size) in [(tree.elements(), 4), (other.elements(), 1)] {
            let mut seen = [false; 4];
            for element in group {
                let source = v.states(root, Quintal)?[0];
                let shift = element.apply(source)?.successor_rank();
                assert!(!seen[usize::from(shift)]);
                seen[usize::from(shift)] = true;
                for family in [Quintal, Quartal] {
                    for state in v.states(root, family)? {
                        assert_eq!(element.apply(state)?, v.apply(state, shift.into())?);
                    }
                }
            }
            assert!(seen[..size].iter().all(|&x| x));
        }
        let mut numbers = [0usize; 3];

        for i in 0..tree.cycle_count() {
            let w = tree.walk(i)?;
            let f = other.walk(i)?;
            let route = w.destinations();
            assert_eq!(route, f.destinations());
            let mut prev = root;
            let mut sum = 0;
            for &next in route {
                sum += edge(prev, next);
                prev = next;
            }
            assert_eq!(prev, root);
            assert_eq!(sum % 12, 0);
            let step = sum / 12;
            assert!((-1..=1).contains(&step));
            numbers[(step + 1) as usize] += 1;
            *lengths.entry((route.len(), step)).or_insert(0usize) += 1;
            for family in [Quintal, Quartal] {
                for state in v.states(root, family)? {
                    assert_eq!(w.map().apply(state)?, v.apply(state, i64::from(step))?);
                    assert_eq!(f.map().apply(state)?, state);
                    let pitches = state.normalized().map(|p| p + 48);
                    let result = w.play(&physical, pitches, family, None)?;
                    assert_eq!(v.project_registered(result, family)?, w.map().apply(state)?);
                    assert_eq!(
                        result.iter().sum::<i64>() - pitches.iter().sum::<i64>(),
                        i64::from(sum)
                    );
                    assert_eq!(f.play(&indexed, pitches, family, None)?, pitches);
                    checked += 1;
                }
            }
        }
        let changing = numbers[0] + numbers[2];
        nonzero += changing;
        *dist.entry(changing).or_insert(0usize) += 1;
        if root.pcs() == [0, 2, 7, 9] {
            println!("C D G A basis [down, still, up] = {numbers:?}");
        }
    }
    println!(
        "{} roots, {} distinct undirected trees, {} fundamental walks",
        base.len(),
        unique.len(),
        checked / 8
    );
    println!(
        "{checked} state checks per rule. Common-tone order 4 and fixed-index order 1 at every root."
    );
    println!("{nonzero} nonzero steps, {} zero.", checked / 8 - nonzero);
    println!("Number of moving walks -> number of root choices: {dist:?}");
    println!("(edges, signed steps) -> walk count: {lengths:?}");
    Ok(())
}
