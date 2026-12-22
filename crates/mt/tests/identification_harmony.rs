use music_comp_mt::chord::Chord;
use music_comp_mt::note::{NoteLetter, Pitch};
use music_comp_mt::oth::Dyad;
use music_comp_mt::quintal::{parent_scales, ParentScale, ParentScaleError};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
use strum::IntoEnumIterator;

fn old_identify(pitches: &[Pitch]) -> Vec<Chord> {
    if pitches.len() < 2 {
        return vec![];
    }
    let pcs: Vec<_> = pitches.iter().map(|p| p.as_u8()).collect();
    let mut result = Vec::new();
    for (index, &root) in pitches.iter().enumerate() {
        let mut distances: Vec<_> = pcs
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, &p)| (p + 12 - pcs[index]) % 12)
            .collect();
        distances.sort_unstable();
        let mut previous = 0;
        let steps: Vec<_> = distances
            .into_iter()
            .map(|d| {
                let step = d - previous;
                previous = d;
                step
            })
            .collect();
        if let Ok(mut chord) = Chord::from_interval(root, &steps) {
            let root_chord = Chord::new(root, chord.quality(), chord.number());
            let inversion = root_chord
                .pitch_classes_in_chord_order()
                .iter()
                .position(|&pc| pc == pcs[0])
                .unwrap_or(0);
            chord.set_inversion(inversion as u8);
            result.push(chord);
        }
    }
    result
}

#[test]
fn chord_roots_keep_positions_and_spellings() {
    for a in 0..12 {
        for b in 0..12 {
            for c in 0..12 {
                let pitches = [a, b, c].map(Pitch::from_u8);
                assert_eq!(Chord::identify(&pitches), old_identify(&pitches));
            }
        }
    }
    let enharmonic = [
        Pitch::new(NoteLetter::B, 1),
        Pitch::from_u8(0),
        Pitch::from_u8(4),
        Pitch::from_u8(7),
    ];
    assert_eq!(Chord::identify(&enharmonic), old_identify(&enharmonic));
    assert!(Chord::identify(&[]).is_empty());
}

#[test]
fn scale_search_preserves_legacy_order_for_sparse_and_symmetric_inputs() {
    for mask in [0_u16, 1, 3, 0x91, 0x249, 0x555, 0xaaa, 0xab5, 0xfff] {
        let pitches: Vec<_> = (0..12)
            .filter(|p| mask & (1 << p) != 0)
            .map(Pitch::from_u8)
            .collect();
        let mut expected = Vec::new();
        if mask != 0 {
            for root in 0..12 {
                let tonic = Pitch::from_u8(root);
                for mode in Mode::iter() {
                    if let Ok(scale) = Scale::new(
                        ScaleType::from_mode(mode),
                        tonic,
                        4,
                        Some(mode),
                        Direction::Ascending,
                    ) {
                        let pcs = scale.pitch_classes_in_traversal_order();
                        if pitches.iter().all(|p| pcs.contains(&p.as_u8())) {
                            let cardinality = (0..12).filter(|p| pcs.contains(p)).count();
                            expected.push((tonic, mode, cardinality));
                        }
                    }
                }
            }
            expected.sort_by_key(|x| x.2);
        }
        let expected: Vec<_> = expected.into_iter().map(|(p, m, _)| (p, m)).collect();
        assert_eq!(Scale::identify(&pitches), expected, "mask {mask:x}");
    }
}

#[test]
fn validation_precedence_and_tritone_spelling() {
    assert!(matches!(
        ParentScale::new(ScaleType::Diatonic, 255, vec![]),
        Err(ParentScaleError::RootOutOfRange(255))
    ));
    assert!(matches!(
        ParentScale::new(ScaleType::Diatonic, 0, vec![255]),
        Err(ParentScaleError::WrongCardinality { .. })
    ));
    assert!(parent_scales(&[0, 0, 1, 2]).is_err());
    assert!(parent_scales(&[0, 1, 2, 255]).is_err());
    let c = Pitch::from_u8(0);
    let sharp = Dyad::from_pitch_order([c, Pitch::new(NoteLetter::F, 1)]).unwrap();
    let flat = Dyad::from_pitch_order([c, Pitch::new(NoteLetter::G, -1)]).unwrap();
    assert_eq!(sharp.ascii(), "C[4 #2]");
    assert_eq!(flat.ascii(), "C[5 b2]");
    assert_ne!(sharp, flat);
}
