//! Independent finite check of Fiore et al., Example 3.2, on 0.9.0 chords.
use music_comp_mt::{
    chord::{Chord, Number, Quality},
    neo_riemannian::{transform, NROperation},
    note::Pitch,
    oth::ChordAction,
};
use std::collections::BTreeMap;

fn segment(ch: &Chord) -> Vec<u8> {
    let mut pcs = ch.pitch_classes_in_chord_order();
    if matches!(ch.quality(), Quality::Minor | Quality::HalfDiminished) {
        pcs.reverse();
    }
    pcs
}

fn extend([w, x, y]: [u8; 3]) -> [u8; 4] {
    [w, x, y, (2 * y + 12 - x) % 12]
}

pub(super) fn check() {
    use Quality::{Dominant, HalfDiminished, Major, Minor};
    let mut domain = BTreeMap::new();
    for r in 0..12 {
        for (kind, target, root) in [(Major, Dominant, r), (Minor, HalfDiminished, (r + 9) % 12)] {
            let triad = Chord::new(Pitch::from_u8(r), kind, Number::Triad);
            let seventh = Chord::new(Pitch::from_u8(root), target, Number::Seventh);
            let a: [u8; 3] = segment(&triad).try_into().unwrap();
            let b: [u8; 4] = segment(&seventh).try_into().unwrap();
            assert_eq!(extend(a), b);
            assert!(domain.insert(a, b).is_none());
            for op in [NROperation::P, NROperation::L, NROperation::R] {
                assert!(transform(&seventh, op).is_err());
                let moved = transform(&triad, op).unwrap();
                let back = transform(&moved, op).unwrap();
                assert_eq!(segment(&back), a);
            }
        }
    }
    assert_eq!(domain.len(), 24);
    let mut checks = 0;
    for (a, b) in &domain {
        for action in ChordAction::all() {
            let n = action.offset();
            let moved = a.map(|p| {
                if action.is_inversion() {
                    (n + 12 - p) % 12
                } else {
                    (n + p) % 12
                }
            });
            assert_eq!(domain[&moved], action.apply_order(*b).unwrap());
            checks += 1;
        }
    }
    assert_eq!(checks, 576);
    println!("F. Fiore et al. Example 3.2, reference calculation");
    println!(
        "24 extensions, {checks} T/I comparisons, 72 triad involutions and 72 seventh rejections"
    );
    println!(
        "C major -> {:?}, C minor -> {:?}",
        domain[&[0, 4, 7]],
        domain[&[7, 3, 0]]
    );
}
