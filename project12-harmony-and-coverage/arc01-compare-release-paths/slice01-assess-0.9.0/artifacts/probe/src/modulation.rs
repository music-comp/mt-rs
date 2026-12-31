//! Compare the major-scale covers in Agustín-Aquino and Mazzola §§2 and 5.
//! A candidate key has to contain each selected chord as one of its degrees.
use music_comp_mt::{
    harmony::{diatonic_sevenths, diatonic_triads, DiatonicChord},
    note::Pitch,
    scale::Mode,
};
use std::collections::BTreeSet;
type Set = BTreeSet<u8>;

fn cover(root: u8, make: fn(Pitch, Mode) -> Vec<DiatonicChord>) -> Vec<Set> {
    make(Pitch::from_u8(root), Mode::Ionian)
        .into_iter()
        .map(|d| d.chord.pitch_classes_in_chord_order().into_iter().collect())
        .collect()
}

pub(super) fn check() {
    println!("G. Major-key identification by complete degree sets, degrees numbered 1 to 7");
    for (size, make) in [
        (3, diatonic_triads as fn(Pitch, Mode) -> Vec<DiatonicChord>),
        (4, diatonic_sevenths),
    ] {
        let keys: Vec<_> = (0..12).map(|i| cover(i, make)).collect();
        let mut reference = None;
        for key in &keys {
            assert_eq!(key.len(), 7);
            assert!(key.iter().all(|degree| degree.len() == size));
            let selected = |mask: u8| (0..7).filter(move |i| mask & (1 << i) != 0);
            let mut minimal = Vec::<u8>::new();
            for mask in 1..128 {
                // Skip supersets once a smaller witness has been found.
                if minimal.iter().any(|&m| m & !mask == 0) {
                    continue;
                }
                if keys
                    .iter()
                    .filter(|k| selected(mask).all(|i| k.contains(&key[i])))
                    .count()
                    == 1
                {
                    minimal.push(mask);
                }
            }
            let result: Vec<Vec<_>> = minimal
                .into_iter()
                .map(|m| selected(m).map(|i| i + 1).collect())
                .collect();
            assert_eq!(reference.get_or_insert(result.clone()), &result);
        }
        println!(
            "{size} pitch classes, same minimal subsets in all 12 keys: {:?}",
            reference.unwrap()
        );
        if size == 4 {
            let c = &keys[0];
            let edges = (0..7)
                .flat_map(|i| (i + 1..7).map(move |j| (i, j)))
                .filter(|&(i, j)| !c[i].is_disjoint(&c[j]))
                .count();
            let q: Set = c[4].union(&keys[6][4]).copied().collect();
            let target: Set = c.iter().flatten().copied().collect();
            let m: Set = q.intersection(&target).copied().collect();
            let mut stabilizers = 0;
            for shift in 0..12 {
                for sign in [1, 11] {
                    let act = |p: &u8| (shift + sign * p) % 12;
                    if m.iter().map(act).collect::<Set>() == m {
                        stabilizers += 1;
                    }
                }
            }
            assert_eq!(stabilizers, 1);
            assert_eq!(m, c[4]);
            assert_eq!(edges, 21);
            println!("C: {edges} intersecting pairs, T6 V7 orbit union {q:?}, target intersection {m:?}, T/I stabilizer size {stabilizers}");
        }
    }
}
