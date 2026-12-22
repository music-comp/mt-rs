//! Check the 24 x 24 composition table on every twelve-class subset.
//! Count orbit representatives by size, first for all quartets, then for OTH.
use music_comp_discrete_maths::finite::CyclicSet;
use music_comp_mt::quintal::{classify_orbit, PcChord};
use std::collections::BTreeMap;

fn act(set: &CyclicSet, sign: i64, k: i64) -> CyclicSet {
    if sign == 1 {
        set.translated(k)
    } else {
        set.reflected(k)
    }
}
fn main() {
    let mut classes = BTreeMap::new();
    let mut legal = BTreeMap::new();
    let mut total = 0;
    for mask in 0..4096_u16 {
        let set = CyclicSet::new(12, (0..12).filter(|i| mask & (1 << i) != 0)).unwrap();
        let mut stabilizer = 0;
        for s in [-1, 1] {
            for k in 0..12 {
                let image = act(&set, s, k);
                if image == set {
                    stabilizer += 1;
                }
                for t in [-1, 1] {
                    for j in 0..12 {
                        assert_eq!(act(&image, t, j), act(&set, t * s, j + t * k));
                        total += 1;
                    }
                }
            }
        }
        let orbit = set.orbit();
        assert_eq!(stabilizer * orbit.len(), 24);
        if set.points().len() == 4 && orbit[0] == set {
            *classes.entry(orbit.len()).or_insert(0usize) += 1;
            let mut identities = vec![];
            for image in &orbit {
                let pcs: Vec<u8> = image
                    .points()
                    .iter()
                    .map(|&x| u8::try_from(x).unwrap())
                    .collect();
                let chord = PcChord::new(pcs.try_into().unwrap()).unwrap();
                let label = classify_orbit(&chord);
                assert_eq!(chord.is_legal(), label.is_some());
                if let Some(o) = label {
                    assert_eq!(o.size(), orbit.len());
                }
                identities.push(label);
            }
            assert!(identities.iter().all(|id| *id == identities[0]));
            if identities[0].is_some() {
                *legal.entry(orbit.len()).or_insert(0usize) += 1;
            }
        }
    }
    let size = |counts: &BTreeMap<usize, usize>| counts.iter().map(|(k, v)| k * v).sum::<usize>();
    assert_eq!(size(&classes), 495);
    assert_eq!(size(&legal), 228);
    assert_eq!(total, 2359296);
    println!("{total} compositions. All quartets {classes:?}. OTH {legal:?}.");
}
