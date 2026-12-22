//! Compile with rustc --edition 2021 and the chosen music_comp_mt rlib.
//! Independent recipe, order and unit-motion oracles plus a comparison transcript.
use music_comp_mt::{
    note::Pitch,
    oth::{JazzStyle, OthSymbol},
    quartal as q4,
    quintal::{
        self as q, PcChord, PcStack, QuintalError,
        StackKind::{Quartal, Quintal},
        VoicedChord,
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, BufWriter, Write},
};
type Word = [u8; 4];

fn advance(p: Word, dir: i16) -> Result<Word, QuintalError> {
    let mut bits = 0u16;
    for x in p {
        bits |= 1 << (x % 12);
    }
    if bits.count_ones() != 4 {
        return Err(QuintalError::DuplicatePitchClasses);
    }
    let mut out = p;
    for (i, x) in p.into_iter().enumerate() {
        let mut y = i16::from(x) + dir;
        while bits & (1 << y.rem_euclid(12)) == 0 {
            y += dir;
        }
        if !(0..=127).contains(&y) {
            return Err(QuintalError::MidiPitchOutOfRange { voice: i, pitch: y });
        }
        out[i] = y as u8;
    }
    out.sort();
    Ok(out)
}
fn physical(p: Word, w: &mut impl Write) -> io::Result<()> {
    let v = VoicedChord::new(p).unwrap();
    let a = q::t1(&v).map(|v| v.pitches());
    let b = q::t_minus1(&v).map(|v| v.pitches());
    assert_eq!(a, advance(p, 1));
    assert_eq!(b, advance(p, -1));
    let expected = std::array::from_fn(|i| p[i + 1] - p[i]);
    assert_eq!(v.adjacent_intervals_upward(), expected);
    assert_eq!(
        v.signed_intervals_descending(),
        std::array::from_fn(|i| -i16::from(expected[2 - i]))
    );
    let four = q4::QuartalVoicedChord::from_voiced(v);
    assert_eq!(
        q4::t_quartal(&four).ok().map(|v| v.pitches()),
        b.as_ref().ok().copied()
    );
    assert_eq!(
        q4::t_quartal_reverse(&four).ok().map(|v| v.pitches()),
        a.as_ref().ok().copied()
    );
    writeln!(
        w,
        "lift {p:?} {a:?} {b:?} {:?} {:?} {:?} {:?}",
        q::inversion_cycle(&v),
        q4::quartal_inversion_cycle(&four),
        q4::t_quartal_reversal_equivalence(&four),
        OthSymbol::try_from(v)
    )
}
fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut catalog = BTreeMap::<Word, [BTreeSet<Word>; 2]>::new();
    let mut names = BTreeSet::new();
    let mut symbol_count = 0;
    for (family, (kind, k)) in [(Quintal, 6u8), (Quartal, 4)].into_iter().enumerate() {
        for root in 0..12 {
            for i in 0..27 {
                let steps = [k + i / 9, k + i / 3 % 3, k + i % 3];
                let mut p = [root; 4];
                for j in 0..3 {
                    p[j + 1] = (p[j] + steps[j]) % 12;
                }
                let mut set = p;
                set.sort();
                let s = PcStack::from_intervals(kind, root, steps);
                let ok = set.windows(2).all(|w| w[0] != w[1]);
                assert_eq!(s.is_ok(), ok);
                assert_eq!(s, PcStack::new(kind, p));
                if family == 1 {
                    assert_eq!(q4::from_stacked_fourths(root, &steps).is_ok(), ok);
                }
                writeln!(out, "recipe {kind:?} {root} {steps:?} {s:?}")?;
                let Ok(s) = s else { continue };
                assert_eq!(s.pitch_classes_in_stack_order(), p);
                assert_eq!(s.intervals_upward_mod12(), steps);
                assert_eq!(s.dual().dual(), s);
                assert_eq!(
                    s.dual().pitch_classes_in_stack_order(),
                    [p[3], p[2], p[1], p[0]]
                );
                assert_eq!(
                    s.dual().intervals_upward_mod12(),
                    [12 - steps[2], 12 - steps[1], 12 - steps[0]]
                );
                catalog.entry(set).or_default()[family].insert(p);
                for bass in p {
                    let name = OthSymbol::from(s).with_bass(bass).unwrap();
                    assert_eq!(name.ascii().parse::<OthSymbol>().unwrap(), name);
                    assert_eq!(name.to_string().parse::<OthSymbol>().unwrap(), name);
                    symbol_count += 1;
                    names.insert(name.ascii());
                    let v = name.voicing(3).unwrap();
                    assert_eq!(v.pitches()[0], 48 + bass);
                    assert!(name.check_spacing(v).is_ok());
                    let shifted = VoicedChord::new(v.pitches().map(|x| x + 12)).unwrap();
                    assert!(name.check_spacing(shifted).is_ok());
                    let mut altered = v.pitches();
                    altered[3] += 12;
                    assert!(name
                        .check_spacing(VoicedChord::new(altered).unwrap())
                        .is_err());
                    let mut cursor = [48 + root; 4];
                    for j in 0..3 {
                        cursor[j + 1] = cursor[j] + steps[j];
                    }
                    for _ in 0..name.inversion() {
                        cursor = advance(cursor, if family == 0 { 1 } else { -1 }).unwrap();
                    }
                    let delta = i16::from(v.pitches()[0]) - i16::from(cursor[0]);
                    assert_eq!(delta % 12, 0);
                    assert_eq!(
                        v.pitches().map(i16::from),
                        cursor.map(|x| i16::from(x) + delta)
                    );
                    let trial = [i8::MIN, -2, -1, 0, 3, 7, 8, 9, 10, i8::MAX]
                        .map(|oct| name.voicing(oct).map(|c| c.pitches()));
                    writeln!(
                        out,
                        "name {name} {} {} {} {} {} {} {trial:?} {:?}",
                        name.ascii(),
                        name.interval_name(),
                        name.inversion(),
                        name.jazz(),
                        name.jazz_with(JazzStyle::PreserveRoot),
                        name.jazz_with(JazzStyle::BassAsRoot),
                        OthSymbol::try_from(v)
                    )?;
                }
            }
        }
    }
    assert_eq!(
        (catalog.len(), symbol_count, names.len()),
        (228, 2016, 2016)
    );
    let mut doubles = 0;
    let mut divergences = 0;
    let mut orders = 0;
    let mut accepted = 0;
    for mask in (0u16..4096).filter(|x| x.count_ones() == 4) {
        let set: Word = (0..12)
            .filter(|x| mask & (1 << x) != 0)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let pc = PcChord::new(set).unwrap();
        let entry = catalog.get(&set);
        assert_eq!(pc.is_legal(), entry.is_some());
        for (family, selected) in [pc.quintal_stack(), pc.quartal_stack()]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                selected.map(|s| s.pitch_classes_in_stack_order()),
                entry.map(|list| *list[family].first().unwrap())
            );
        }
        let q5 = [-128, -2, -1, 0, 3, 7, 8, 9, 10, 127]
            .map(|oct| q::quintal_root(&pc, oct).map(|c| c.pitches()));
        let q4 = [-128, -2, -1, 0, 3, 7, 8, 9, 10, 127]
            .map(|oct| q4::quartal_root(&pc, oct).map(|c| c.pitches()));
        writeln!(out, "roots {set:?} {q5:?} {q4:?}")?;
        for octave in [0, 4, 9] {
            physical(set.map(|x| 12 * octave + x), &mut out)?;
        }
        physical(
            std::array::from_fn(|i| set[3 - i] + 12 * (i as u8 + 2)),
            &mut out,
        )?;
        let Some(families) = entry else { continue };
        assert_eq!(families[0].len(), families[1].len());
        doubles += usize::from(families[0].len() == 2);
        assert_eq!(
            pc.quartal_stack_from_quintal(),
            pc.quintal_stack().map(|s| s.dual())
        );
        divergences += usize::from(pc.quartal_stack() != pc.quartal_stack_from_quintal());
        let mut expected = BTreeSet::new();
        for family in families {
            for word in family {
                for n in 0..4 {
                    expected.insert(
                        word.map(|x| set[(set.iter().position(|&y| x == y).unwrap() + n) % 4]),
                    );
                }
            }
        }
        assert_eq!(expected.len(), 8);
        for a in set {
            for b in set {
                for c in set {
                    for d in set {
                        let order = [a, b, c, d];
                        let mut check = order;
                        check.sort();
                        if check != set {
                            continue;
                        }
                        let result = OthSymbol::from_pitch_order(order.map(Pitch::from_u8));
                        assert_eq!(result.is_ok(), expected.contains(&order));
                        orders += 1;
                        accepted += usize::from(result.is_ok());
                        writeln!(out, "order {order:?} {result:?}")?;
                    }
                }
            }
        }
    }
    assert_eq!(
        (doubles, divergences, orders, accepted),
        (24, 13, 5472, 1824)
    );
    for x in 0u8..=255 {
        assert_eq!(q4::quintal_to_quartal_interval(x), (12 - x % 12) % 12);
        let g = q::IntervalStructure(x, x.wrapping_add(1), 255 - x);
        let dual = q4::quintal_to_quartal_structure(&g);
        assert_eq!(
            q4::quartal_to_quintal_structure(&dual).intervals(),
            g.intervals().map(|v| v % 12)
        );
        writeln!(
            out,
            "byte {x} {dual:?} {:?} {:?}",
            PcStack::from_intervals(Quintal, 0, [7, x, 7]),
            q4::from_stacked_fourths_voiced(x, &[5, 6, 4])
        )?;
    }
    for p in [
        [0, 1, 2, 127],
        [0, 12, 13, 25],
        [0, 1, 12, 13],
        [48, 55, 62, 69],
        [1, 2, 3, 4],
        [120, 121, 122, 127],
        [0, 11, 22, 33],
    ] {
        physical(p, &mut out)?;
    }
    eprintln!("PASS 648 recipes, 504 legal, 2016 names, 495 quartets, 24 double, 13 divergent, 5472 orders, 1824 accepted, 1987 physical cases");
    Ok(())
}
