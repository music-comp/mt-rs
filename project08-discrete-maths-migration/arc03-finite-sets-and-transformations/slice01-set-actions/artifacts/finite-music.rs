//! Arc03. Run against an unmodified release and each migration pair.
//! Expected values use bit masks and literal recipes, independently of provider APIs.
use music_comp_mt::{
    analysis::{roman_numeral, secondary_dominant},
    chord::{Chord, Number, Quality},
    harmony::{common_tones, compatible_scales, diatonic_sevenths, diatonic_triads, pivot_chords},
    neo_riemannian::{
        transform, transform_chain,
        NROperation::{L, P, R},
    },
    note::{NoteLetter, Pitch},
    quintal::{self as q, PcChord},
    scale::{
        Mode::{self, *},
        Scale,
    },
    set_class::PitchClassSet,
};
use std::{
    collections::BTreeSet,
    io::{self, BufWriter, Write},
};
fn pcs(mask: u16) -> Vec<u8> {
    (0..12).filter(|&i| mask & (1 << i) != 0).collect()
}
fn mask(values: impl IntoIterator<Item = u8>) -> u16 {
    values.into_iter().fold(0, |m, p| m | (1 << p))
}
fn action(m: u16, shift: u8, sign: i16) -> u16 {
    mask(
        pcs(m)
            .into_iter()
            .map(|x| (i16::from(shift) + sign * i16::from(x)).rem_euclid(12) as u8),
    )
}
fn order(m: u16) -> (Vec<u8>, Vec<u8>) {
    let Some((_, shape, root)) = pcs(m)
        .into_iter()
        .map(|r| {
            let offsets = pcs(action(m, 12 - r, 1));
            (*offsets.last().unwrap(), offsets, r)
        })
        .min()
    else {
        return (vec![], vec![]);
    };
    (shape.iter().map(|x| (x + root) % 12).collect(), shape)
}
fn modes() -> [(Mode, &'static [u8]); 14] {
    [
        (Ionian, &[0, 2, 4, 5, 7, 9, 11]),
        (Dorian, &[0, 2, 3, 5, 7, 9, 10]),
        (Phrygian, &[0, 1, 3, 5, 7, 8, 10]),
        (Lydian, &[0, 2, 4, 6, 7, 9, 11]),
        (Mixolydian, &[0, 2, 4, 5, 7, 9, 10]),
        (Aeolian, &[0, 2, 3, 5, 7, 8, 10]),
        (Locrian, &[0, 1, 3, 5, 6, 8, 10]),
        (HarmonicMinor, &[0, 2, 3, 5, 7, 8, 11]),
        (MelodicMinor, &[0, 2, 3, 5, 7, 9, 11]),
        (PentatonicMajor, &[0, 2, 4, 7, 9]),
        (PentatonicMinor, &[0, 3, 5, 7, 10]),
        (Blues, &[0, 3, 5, 6, 7, 10]),
        (Chromatic, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        (WholeTone, &[0, 2, 4, 6, 8, 10]),
    ]
}
fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut templates = Vec::new();
    for root in 0..12 {
        for (mode, p) in modes() {
            templates.push((
                p.len(),
                mask(p.iter().map(|&x| (x + root) % 12)),
                (Pitch::from_u8(root), mode),
            ));
        }
    }
    templates.sort_by_key(|t| t.0);
    let mut classes = BTreeSet::new();
    let mut quartets = 0;
    let mut identified = 0;
    for m in 0..4096u16 {
        let points = pcs(m);
        let input = points
            .iter()
            .copied()
            .map(Pitch::from_u8)
            .collect::<Vec<_>>();
        let set = PitchClassSet::new(&points);
        assert_eq!(set.len(), points.len());
        let mut noisy = points.clone();
        noisy.extend(points.iter().map(|x| x + 240));
        noisy.reverse();
        assert_eq!(set, PitchClassSet::new(&noisy));
        let (normal, shape) = order(m);
        let prime = shape.min(order(action(m, 0, -1)).1);
        assert_eq!(set.normal_form(), normal);
        assert_eq!(set.prime_form(), prime);
        classes.insert(prime.clone());
        let mut hist = [0; 6];
        for k in 1..=6 {
            let matches = (m & action(m, k, 1)).count_ones() as u8;
            hist[usize::from(k - 1)] = if k == 6 { matches / 2 } else { matches };
        }
        assert_eq!(set.interval_vector(), hist);
        for n in (0..12).chain([12, 127, 254, 255]) {
            assert_eq!(set.transpose(n), PitchClassSet::new(&pcs(action(m, n, 1))));
            assert_eq!(set.invert(n), PitchClassSet::new(&pcs(action(m, n, -1))));
        }
        let parents = Scale::identify(&input);
        let expected = templates
            .iter()
            .filter(|t| m != 0 && t.1 & m == m)
            .map(|t| t.2)
            .collect::<Vec<_>>();
        assert_eq!(parents, expected, "scale target {m}");
        writeln!(
            out,
            "set {m} {normal:?} {prime:?} {hist:?} {:?} {parents:?}",
            set.forte_number()
        )?;
        if points.len() == 4 {
            quartets += 1;
            let arr: [u8; 4] = points.try_into().unwrap();
            let c = PcChord::new(arr).unwrap();
            let images: BTreeSet<_> = (0..12)
                .flat_map(|n| [action(m, n, 1), action(m, n, -1)])
                .map(pcs)
                .collect();
            assert_eq!(
                q::orbit(&c)
                    .iter()
                    .map(|x| x.pcs().to_vec())
                    .collect::<Vec<_>>(),
                images.into_iter().collect::<Vec<_>>()
            );
            for n in (0..12).chain([255]) {
                assert_eq!(q::transpose(&c, n).pcs().as_slice(), pcs(action(m, n, 1)));
                assert_eq!(
                    q::invert_transpose(&c, n).pcs().as_slice(),
                    pcs(action(m, n, -1))
                );
            }
            let label = q::classify_orbit(&c);
            identified += usize::from(label.is_some());
            let parents = q::parent_scales(&arr).unwrap();
            for parent in &parents {
                assert_eq!(mask(parent.pcs().iter().copied()) & m, m);
            }
            let mut reversed = arr;
            reversed.reverse();
            assert_eq!(q::parent_scales(&reversed).unwrap(), parents);
            writeln!(out, "quartet {m} {label:?} {parents:?}")?;
        }
    }
    assert_eq!((classes.len(), quartets, identified), (224, 495, 228));
    for o in q::Orbit::all() {
        let result = q::orbit_modes(o);
        let mut first = Vec::new();
        let mut seen = BTreeSet::new();
        let mut steps = q::orbit_step_sequence(o);
        for i in 0..4 {
            if seen.insert(steps) {
                first.push(i);
            }
            steps.rotate_left(1);
        }
        assert_eq!(
            result
                .modes()
                .iter()
                .map(|x| x.rotation())
                .collect::<Vec<_>>(),
            first
        );
        writeln!(out, "modes {o:?} {result:?}")?;
    }
    for target in [[0, 0, 1, 2], [12, 0, 7, 7], [255, 254, 2, 0], [3, 4, 15, 3]] {
        writeln!(
            out,
            "invalid {target:?} {:?}",
            q::parent_scales(&target).unwrap_err()
        )?;
    }
    for root in 0..12 {
        let p = Pitch::from_u8(root);
        for quality in [Quality::Major, Quality::Minor] {
            let triad = Chord::new(p, quality, Number::Triad);
            for op in [P, L, R] {
                let t = transform(&triad, op).unwrap();
                assert_eq!(transform(&t, op).unwrap(), triad);
                assert_eq!(
                    common_tones(
                        &triad
                            .pitch_classes_in_chord_order()
                            .into_iter()
                            .map(Pitch::from_u8)
                            .collect::<Vec<_>>(),
                        &t.pitch_classes_in_chord_order()
                            .into_iter()
                            .map(Pitch::from_u8)
                            .collect::<Vec<_>>()
                    )
                    .len(),
                    2
                );
                writeln!(out, "plr {root} {quality:?} {op:?} {t:?}")?;
            }
            writeln!(
                out,
                "chain {:?} {:?}",
                transform_chain(&triad, &[P, L, R, R, L, P]),
                compatible_scales(&triad)
            )?;
        }
        for (mode, _) in modes() {
            let triads = diatonic_triads(p, mode);
            let sevenths = diatonic_sevenths(p, mode);
            let labels = (0..12)
                .map(|n| {
                    let c = Chord::new(Pitch::from_u8(n), Quality::Major, Number::Triad);
                    (roman_numeral(p, mode, &c), secondary_dominant(p, mode, &c))
                })
                .collect::<Vec<_>>();
            writeln!(
                out,
                "key {root} {mode:?} {triads:?} {sevenths:?} {labels:?} {:?}",
                pivot_chords(p, mode, Pitch::from_u8((root + 7) % 12), Ionian)
            )?;
        }
    }
    let bad = Chord::new(Pitch::from_u8(0), Quality::Major, Number::Seventh);
    assert!(transform_chain(&bad, &[]).is_ok());
    assert!(transform_chain(&bad, &[P]).is_err());
    for n in 0..20736u32 {
        let tones = [1, 12, 144, 1728].map(|k| Pitch::from_u8(((n / k) % 12) as u8));
        writeln!(out, "chord {n} {:?}", Chord::identify(&tones))?;
    }
    let enharmonic = [
        Pitch::new(NoteLetter::B, 1),
        Pitch::from_u8(0),
        Pitch::new(NoteLetter::D, -1),
    ];
    assert_eq!(
        common_tones(&enharmonic, &[Pitch::from_u8(0)]),
        enharmonic[..2]
    );
    writeln!(
        out,
        "enharmonic {:?} {:?}",
        Scale::identify(&enharmonic),
        Chord::identify(&enharmonic)
    )?;
    out.flush()
}
