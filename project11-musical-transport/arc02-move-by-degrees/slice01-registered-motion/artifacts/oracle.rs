use music_comp_mt::{
    oth::{ChordAction, DyadSequence, DyadSpace, PcDyad},
    quintal::{VoicedChord, inversion_cycle, t_minus1, t1},
    scale::{
        DegreeError as D, RegisteredScale, RegisteredScaleError as E, VoiceMotionError as V,
        chromatic_shift,
    },
};

fn adjacent(pcs: &[u8], mut x: i64, steps: i64) -> i64 {
    for _ in 0..steps.unsigned_abs() {
        loop {
            x += steps.signum();
            if pcs.contains(&(x.rem_euclid(12) as u8)) {
                break;
            }
        }
    }
    x
}

fn degree_distance(pcs: &[u8], origin: i64, x: i64) -> i64 {
    let mut current = origin;
    let mut count = 0;
    while current != x {
        let sign = (x - current).signum();
        current = adjacent(pcs, current, sign);
        count += sign;
    }
    count
}

fn coords(moves: Vec<music_comp_mt::scale::RegisteredMove>) -> Vec<i64> {
    moves.into_iter().map(|m| m.coordinate).collect()
}

fn collections() {
    let mut shifts = 0usize;
    let mut mappings = 0usize;
    let mut legacy = 0usize;
    for mask in 1_u16..4096 {
        let pcs: Vec<u8> = (0..12).filter(|p| mask & (1 << p) != 0).collect();
        let origin = i64::from(pcs[pcs.len() / 2]) - 12;
        let s = RegisteredScale::new(pcs.iter().rev().copied(), origin).unwrap();
        assert_eq!(s.origin(), origin);
        assert_eq!(s.pitch_classes(), pcs);
        let mut target: Vec<u8> = pcs.iter().map(|p| (p + 5) % 12).collect();
        target.sort();
        let target_origin = i64::from(target[target.len() / 3]) + 12;
        let t = RegisteredScale::new(target.iter().copied(), target_origin).unwrap();
        let raised = RegisteredScale::new(target.iter().copied(), target_origin + 12).unwrap();
        let third: Vec<u8> = (0..pcs.len() as u8).collect();
        let u = RegisteredScale::new(third.iter().copied(), -24).unwrap();
        for &pc in &pcs {
            for octave in -2..=2 {
                let x = i64::from(pc) + octave * 12;
                for offset in -16..=16 {
                    let expected = adjacent(&pcs, x, offset);
                    let got = s.shift(x, offset).unwrap();
                    assert_eq!(
                        got.coordinate, expected,
                        "mask {mask} x {x} offset {offset}"
                    );
                    assert_eq!(
                        got.carry,
                        i128::from(expected.div_euclid(12) - x.div_euclid(12))
                    );
                    assert_eq!(s.shift(got.coordinate, -offset).unwrap().coordinate, x);
                    shifts += 1;
                }
                for offset in [-7, -1, 0, 1, 7] {
                    let relative = degree_distance(&pcs, origin, x);
                    let expected = adjacent(&target, target_origin, relative + offset);
                    let got = s.map_to(&t, x, offset).unwrap();
                    assert_eq!(got.coordinate, expected);
                    assert_eq!(
                        got.carry,
                        i128::from(expected.div_euclid(12) - x.div_euclid(12))
                    );
                    assert_eq!(t.map_to(&s, got.coordinate, -offset).unwrap().coordinate, x);
                    assert_eq!(
                        s.map_to(&raised, x, offset).unwrap().coordinate,
                        expected + 12
                    );
                    let composed = t.map_to(&u, got.coordinate, 3).unwrap();
                    assert_eq!(
                        composed.coordinate,
                        s.map_to(&u, x, offset + 3).unwrap().coordinate
                    );
                    // Carry composes additively; the direct move starts at x.
                    let direct = s.map_to(&u, x, offset + 3).unwrap();
                    assert_eq!(direct.carry, got.carry + composed.carry);
                    mappings += 1;
                }
            }
        }
        let voices = [origin + 24, origin - 12, origin, origin, origin + 12];
        let got = s.shift_voices(&voices, 1, None).unwrap();
        assert_eq!(coords(got), voices.map(|x| adjacent(&pcs, x, 1)));
        for x in -12_i64..=12 {
            if !pcs.contains(&(x.rem_euclid(12) as u8)) {
                assert_eq!(s.shift(x, 0), Err(E::Degree(D::NonMember(x))));
            }
        }
        if pcs.len() == 4 {
            let pitches = [pcs[0] + 24, pcs[1] + 36, pcs[2] + 48, pcs[3] + 60];
            let chord = VoicedChord::new(pitches).unwrap();
            assert_eq!(s.shift_chord(&chord, 1).unwrap(), t1(&chord).unwrap());
            assert_eq!(
                s.shift_chord(&chord, -1).unwrap(),
                t_minus1(&chord).unwrap()
            );
            let cycle = inversion_cycle(&chord).unwrap();
            for (i, old) in cycle.into_iter().enumerate() {
                assert_eq!(old, s.shift_chord(&chord, i as i64).unwrap());
            }
            legacy += 1;
        }
    }
    println!(
        "all 4095 collections: {shifts} adjacent-step shifts, {mappings} anchored maps, {legacy} legacy chords"
    );
}

fn errors_and_extremes() {
    assert_eq!(RegisteredScale::new([], 0), Err(E::Degree(D::Empty)));
    assert_eq!(RegisteredScale::new([0, 12], 0), Err(E::PitchClass(12)));
    assert_eq!(RegisteredScale::new([0, 0], 0), Err(E::Duplicate(0)));
    assert_eq!(
        RegisteredScale::new([0, 7], 1),
        Err(E::Degree(D::InvalidOrigin(1)))
    );
    let s = RegisteredScale::new([0, 2, 7, 9], 0).unwrap();
    let one = RegisteredScale::new([0], 0).unwrap();
    assert_eq!(s.map_to(&one, 1, 0), Err(E::Degree(D::SizeMismatch)));
    assert_eq!(
        s.map_voices(&one, &[], 0, Some(4..=3)),
        Err(E::Voices(V::Map(D::SizeMismatch)))
    );
    assert_eq!(
        s.shift_voices(&[], 0, Some(4..=3)),
        Err(E::Voices(V::InvalidBounds))
    );
    assert!(s.shift_voices(&[], i64::MAX, None).unwrap().is_empty());
    assert_eq!(
        s.shift_voices(&[9, 1], 1, Some(0..=11)),
        Err(E::Voices(V::OutOfBounds {
            index: 0,
            coordinate: 12,
            output: true
        }))
    );
    assert_eq!(
        s.shift_voices(&[1, -3], 1, Some(0..=11)),
        Err(E::Voices(V::Voice {
            index: 0,
            error: D::NonMember(1)
        }))
    );
    assert_eq!(
        s.shift_voices(&[-1, 1], 0, Some(0..=11)),
        Err(E::Voices(V::OutOfBounds {
            index: 0,
            coordinate: -1,
            output: false
        }))
    );
    assert_eq!(
        coords(s.shift_voices(&[0, 9], 0, Some(0..=9)).unwrap()),
        [0, 9]
    );
    assert_eq!(coords(s.shift_voices(&[0], 0, Some(0..=11)).unwrap()), [0]);
    assert!(s.played_steps(&[0], &[-1, 1], Some(0..=11)).is_err());
    assert!(s.played_steps(&[1], &[], None).is_err());
    assert!(s.played_steps(&[], &[], Some(4..=3)).is_err());
    let stops = s.played_steps(&[9, 0, 0], &[1, -2, 1], None).unwrap();
    assert_eq!(
        stops.iter().cloned().map(coords).collect::<Vec<_>>(),
        [vec![12, 2, 2], vec![7, -3, -3], vec![9, 0, 0]]
    );
    let chromatic = RegisteredScale::new(0..12, 0).unwrap();
    for x in [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX] {
        for offset in [i64::MIN, -13, -1, 0, 1, 13, i64::MAX] {
            let expected = x.checked_add(offset);
            let degree = chromatic.shift(x, offset);
            let semitone = chromatic_shift(x, offset);
            assert_eq!(degree, semitone);
            match expected {
                Some(y) => {
                    let m = degree.unwrap();
                    assert_eq!(m.coordinate, y);
                    assert_eq!(
                        m.carry,
                        i128::from(y.div_euclid(12)) - i128::from(x.div_euclid(12))
                    );
                }
                None => assert_eq!(degree, Err(E::Degree(D::Overflow))),
            }
        }
    }
    for offset in [i64::MIN, i64::MAX] {
        assert_eq!(one.shift(0, offset), Err(E::Degree(D::Overflow)));
    }
    let low = RegisteredScale::new([0], i64::MIN + 8).unwrap();
    let high = RegisteredScale::new([0], i64::MAX - 7).unwrap();
    assert_eq!(
        low.map_to(&high, i64::MIN + 8, 0).unwrap().coordinate,
        i64::MAX - 7
    );
    assert_eq!(
        high.map_to(&low, i64::MAX - 7, 0).unwrap().coordinate,
        i64::MIN + 8
    );
    assert_eq!(
        low.map_to(&high, i64::MIN + 8, 1),
        Err(E::Degree(D::Overflow))
    );
    println!(
        "typed construction/alignment/order/bounds/played-stop/overflow and signed-extreme checks passed"
    );
}

fn compose_musical_journey() {
    let space = DyadSpace::new();
    let cg = PcDyad::new([0, 7]).unwrap();
    let eb = PcDyad::new([4, 11]).unwrap();
    let links = space
        .connectors(&DyadSequence::new([cg, eb]), [0, 1])
        .unwrap();
    assert_eq!(links.len(), 7);
    let selected: Vec<_> = links
        .iter()
        .filter(|link| link.lineage.pure_count() == 2)
        .collect();
    assert_eq!(selected.len(), 1);
    let da = PcDyad::new(selected[0].lineage.shared).unwrap();
    let chord = space.chord(cg, da).unwrap();
    let stack = selected[0].lineage.parents[0].stack();
    assert_eq!(stack.to_pc_chord(), chord);
    assert_eq!(ChordAction::invert(9).apply_chord(chord), chord);
    let entered = stack.pitch_classes_in_stack_order();
    let mut previous = -1_i64;
    let voices = entered.map(|pc| {
        let mut pitch = 48 + i64::from(pc);
        while pitch <= previous {
            pitch += 12;
        }
        previous = pitch;
        pitch
    });
    assert_eq!(voices, [48, 55, 62, 69]);
    let scale = RegisteredScale::new(chord.pcs(), voices[0]).unwrap();
    assert_eq!(
        voices.map(|x| chromatic_shift(x, 1).unwrap().coordinate),
        [49, 56, 63, 70]
    );
    let next = coords(scale.shift_voices(&voices, 1, None).unwrap());
    assert_eq!(next, [50, 57, 67, 72]);
    assert_eq!(coords(scale.shift_voices(&next, -1, None).unwrap()), voices);
    assert_eq!(
        coords(scale.shift_voices(&voices, 4, None).unwrap()),
        [60, 67, 74, 81]
    );
    println!(
        "Arc01 actual connector -> selected stack -> registered voices -> chromatic/scalar/inverse/octave composition passed"
    );
}

fn main() {
    collections();
    errors_and_extremes();
    compose_musical_journey();
}
