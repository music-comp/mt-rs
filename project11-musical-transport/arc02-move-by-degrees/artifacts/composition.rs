//! Fresh Arc02 assembled-package review; imports only music_comp_mt.
use music_comp_mt::{
    oth::{ChordAction, DyadSequence, DyadSpace, PcDyad},
    quintal::{VoicedChord, inversion_cycle, t_minus1, t1},
    scale::{
        DegreeError, RegisteredMove, RegisteredScale, RegisteredScaleError as E,
        VoiceMotionError as V, chromatic_shift,
    },
};

fn member(pcs: &[u8], pitch: i64) -> bool {
    pcs.contains(&(pitch.rem_euclid(12) as u8))
}

// Deliberately step adjacent physical semitones: no rank/index arithmetic from
// the implementation/provider is used in this reference calculation.
fn adjacent(pcs: &[u8], mut pitch: i64, steps: i64) -> i64 {
    let sign = steps.signum();
    for _ in 0..steps.unsigned_abs() {
        loop {
            pitch += sign;
            if member(pcs, pitch) {
                break;
            }
        }
    }
    pitch
}

fn carry(before: i64, after: i64) -> i128 {
    i128::from(after.div_euclid(12)) - i128::from(before.div_euclid(12))
}

fn degree(pcs: &[u8], origin: i64, pitch: i64) -> i64 {
    let sign = (pitch - origin).signum();
    let (mut current, mut count) = (origin, 0);
    while current != pitch {
        current = adjacent(pcs, current, sign);
        count += sign;
    }
    count
}

fn coordinates(moves: &[RegisteredMove]) -> Vec<i64> {
    moves.iter().map(|m| m.coordinate).collect()
}

fn composition() -> Result<(), Box<dyn std::error::Error>> {
    let space = DyadSpace::new();
    let cg = PcDyad::new([0, 7])?;
    let eb = PcDyad::new([4, 11])?;
    let links = space.connectors(&DyadSequence::new([cg, eb]), [0, 1])?;
    assert_eq!(links.len(), 7);
    let pure: Vec<_> = links
        .iter()
        .filter(|link| link.lineage.pure_count() == 2)
        .collect();
    assert_eq!(pure.len(), 1);
    let da = PcDyad::new(pure[0].lineage.shared)?;
    let chord = space.chord(cg, da).ok_or("missing chord")?;
    let stack = pure[0].lineage.parents[0].stack();
    assert_eq!(stack.to_pc_chord(), chord);
    assert_eq!(
        ChordAction::stabilizer(chord),
        [ChordAction::transpose(0), ChordAction::invert(9)]
    );
    let entered = stack.pitch_classes_in_stack_order();
    let voices = std::array::from_fn(|i| 48 + entered[i] + 12 * u8::from(i >= 2));
    let root = VoicedChord::new(voices)?;
    assert_eq!(root.pitches(), [48, 55, 62, 69]);
    let scale = RegisteredScale::new(chord.pcs(), i64::from(voices[0]))?;
    let start = voices.map(i64::from);
    let chromatic: Vec<_> = start
        .iter()
        .map(|&p| chromatic_shift(p, 1).unwrap().coordinate)
        .collect();
    assert_eq!(chromatic, [49, 56, 63, 70]);
    let scalar = scale.shift_chord(&root, 1)?;
    assert_eq!(scalar.pitches(), [50, 57, 67, 72]);
    assert_eq!(scale.shift_chord(&scalar, -1)?, root);
    assert_eq!(scale.shift_chord(&root, 4)?.pitches(), [60, 67, 74, 81]);
    assert_eq!(t1(&root)?, scalar);
    assert_eq!(t_minus1(&scalar)?, root);
    let inversions = inversion_cycle(&root)?;
    for (i, inversion) in inversions.iter().enumerate() {
        assert_eq!(scale.shift_chord(&root, i as i64)?, *inversion);
    }
    let target = RegisteredScale::new([1, 4, 6, 10], 52)?;
    let intermediate = RegisteredScale::new([0, 3, 5, 8], 39)?;
    let first = scale.map_voices(&intermediate, &start, -3, None)?;
    let second = intermediate.map_voices(&target, &coordinates(&first), 5, None)?;
    let direct = scale.map_voices(&target, &start, 2, None)?;
    assert_eq!(coordinates(&second), coordinates(&direct));
    assert_eq!(
        coordinates(&target.map_voices(&scale, &coordinates(&direct), -2, None)?),
        start
    );
    let raised = RegisteredScale::new(target.pitch_classes(), target.origin() + 12)?;
    assert_eq!(
        coordinates(&scale.map_voices(&raised, &start, 2, None)?),
        coordinates(&direct)
            .iter()
            .map(|p| p + 12)
            .collect::<Vec<_>>()
    );
    println!("Arc01 actual connector -> chord -> ordered voices -> scalar/aligned motion PASS");
    Ok(())
}

fn exhaustive() -> Result<(), Box<dyn std::error::Error>> {
    let mut cases = 0_u64;
    for mask in 1_u16..4096 {
        let pcs: Vec<u8> = (0..12).filter(|i| mask & (1 << i) != 0).collect();
        let origin = i64::from(*pcs.last().unwrap()) - 24;
        let scale = RegisteredScale::new(pcs.iter().rev().copied(), origin)?;
        assert_eq!(scale.pitch_classes(), pcs);
        for pitch in -25_i64..=25 {
            if !member(&pcs, pitch) {
                continue;
            }
            for steps in [-25, -13, -5, -1, 0, 1, 5, 13, 25] {
                let expected = adjacent(&pcs, pitch, steps);
                let got = scale.shift(pitch, steps)?;
                assert_eq!(
                    (got.coordinate, got.carry),
                    (expected, carry(pitch, expected)),
                    "mask={mask} pitch={pitch} steps={steps}"
                );
                assert_eq!(scale.shift(got.coordinate, -steps)?.coordinate, pitch);
                cases += 1;
            }
        }
    }
    println!("4095 collections: {cases} independent adjacent-motion/carry/inverse cases PASS");
    let collections = [
        vec![0],
        vec![1, 7],
        vec![0, 2, 7, 9],
        vec![1, 4, 6, 10],
        vec![0, 3, 6, 9],
        (0..12).collect(),
    ];
    let mut maps = 0;
    for a in &collections {
        for b in &collections {
            if a.len() != b.len() {
                continue;
            }
            for &ao in a {
                for &bo in b {
                    let ao = i64::from(ao) - 12;
                    let bo = i64::from(bo) + 12;
                    let src = RegisteredScale::new(a.iter().copied(), ao)?;
                    let dst = RegisteredScale::new(b.iter().copied(), bo)?;
                    for p in -24..=36 {
                        if !member(a, p) {
                            continue;
                        }
                        for k in [-9, -1, 0, 1, 9] {
                            let expected = adjacent(b, bo, degree(a, ao, p) + k);
                            let got = src.map_to(&dst, p, k)?;
                            assert_eq!((got.coordinate, got.carry), (expected, carry(p, expected)));
                            assert_eq!(dst.map_to(&src, got.coordinate, -k)?.coordinate, p);
                            maps += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{maps} independent origin/alignment/reversal cases PASS");
    Ok(())
}

fn failures_and_register() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        RegisteredScale::new([], 0),
        Err(E::Degree(DegreeError::Empty))
    );
    assert_eq!(RegisteredScale::new([0, 12], 0), Err(E::PitchClass(12)));
    assert_eq!(RegisteredScale::new([0, 0], 0), Err(E::Duplicate(0)));
    assert_eq!(
        RegisteredScale::new([0, 2], -1),
        Err(E::Degree(DegreeError::InvalidOrigin(-1)))
    );
    let scale = RegisteredScale::new([0, 2, 7, 9], 0)?;
    let one = RegisteredScale::new([0], 0)?;
    assert_eq!(
        scale.map_voices(&one, &[], 0, None),
        Err(E::Voices(V::Map(DegreeError::SizeMismatch)))
    );
    assert_eq!(
        scale.shift_voices(&[], 0, Some(1..=0)),
        Err(E::Voices(V::InvalidBounds))
    );
    assert_eq!(scale.shift(1, 0), Err(E::Degree(DegreeError::NonMember(1))));
    assert_eq!(
        scale.shift_voices(&[0, 1, 4], 1, None),
        Err(E::Voices(V::Voice {
            index: 1,
            error: DegreeError::NonMember(1)
        }))
    );
    assert_eq!(
        scale.shift_voices(&[0, 2], -1, Some(0..=127)),
        Err(E::Voices(V::OutOfBounds {
            index: 0,
            coordinate: -3,
            output: true
        }))
    );
    assert_eq!(
        scale.shift_voices(&[-3, 0], 1, Some(0..=127)),
        Err(E::Voices(V::OutOfBounds {
            index: 0,
            coordinate: -3,
            output: false
        }))
    );
    assert_eq!(
        coordinates(&scale.shift_voices(&[69, 48, 48, -3], 1, None)?),
        [72, 50, 50, 0]
    );
    assert!(scale.shift_voices(&[], i64::MAX, None)?.is_empty());
    let start = [48, 55, 62, 69];
    assert_eq!(
        coordinates(&scale.shift_voices(&start, 0, Some(48..=69))?),
        start
    );
    assert_eq!(
        scale.played_steps(&start, &[4, -4], Some(48..=69)),
        Err(E::Voices(V::OutOfBounds {
            index: 2,
            coordinate: 74,
            output: true
        }))
    );
    let played = scale.played_steps(&[0], &[1, 1, -2], None)?;
    assert_eq!(
        played.iter().map(|v| v[0].coordinate).collect::<Vec<_>>(),
        [2, 7, 0]
    );
    assert_eq!(
        scale.played_steps(&[1], &[], None),
        Err(E::Voices(V::Voice {
            index: 0,
            error: DegreeError::NonMember(1)
        }))
    );
    let chromatic = RegisteredScale::new(0..12, 0)?;
    for (p, k) in [
        (i64::MAX, 1),
        (i64::MIN, -1),
        (i64::MAX, i64::MAX),
        (i64::MIN, i64::MIN),
    ] {
        assert_eq!(chromatic.shift(p, k), Err(E::Degree(DegreeError::Overflow)));
        assert_eq!(chromatic_shift(p, k), Err(E::Degree(DegreeError::Overflow)));
    }
    for (p, k) in [
        (i64::MIN, i64::MAX),
        (i64::MAX, i64::MIN),
        (i64::MIN, 0),
        (i64::MAX, 0),
    ] {
        let expected = p.checked_add(k).unwrap();
        assert_eq!(
            chromatic.shift(p, k)?,
            RegisteredMove {
                coordinate: expected,
                carry: carry(p, expected)
            }
        );
        assert_eq!(chromatic_shift(p, k)?, chromatic.shift(p, k)?);
    }
    assert_eq!(
        one.shift(0, i64::MAX),
        Err(E::Degree(DegreeError::Overflow))
    );
    assert_eq!(
        one.shift(0, i64::MIN),
        Err(E::Degree(DegreeError::Overflow))
    );
    assert_eq!(
        scale.shift_chord(&VoicedChord::new([117, 120, 122, 127])?, 1),
        Err(E::Voices(V::OutOfBounds {
            index: 3,
            coordinate: 129,
            output: true
        }))
    );
    println!(
        "errors, first slot, voice multiplicity/order, bounds, played stops, i64 extremes PASS"
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    composition()?;
    exhaustive()?;
    failures_and_register()?;
    println!("Fresh assembled Arc02 client PASS");
    Ok(())
}
