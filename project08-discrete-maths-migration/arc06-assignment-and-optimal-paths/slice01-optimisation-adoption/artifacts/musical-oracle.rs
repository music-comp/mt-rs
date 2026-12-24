use music_comp_mt::{
    harmonize::{harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput},
    quartal::{quartal_inversion_cycle, quartal_root},
    quintal::{inversion_cycle, l1_distance, quintal_root, BaseSpace, VoicedChord},
    voice_leading::min_voiced_chord_l1,
};
fn candidates(target: u8, scope: DualityScope) -> Vec<[u8; 4]> {
    let mut out = Vec::new();
    for pc in BaseSpace::new().chords() {
        if !pc.pcs().contains(&(target % 12)) {
            continue;
        }
        let mut cycles: Vec<Vec<[u8; 4]>> = Vec::new();
        if matches!(scope, DualityScope::QuintalOnly | DualityScope::Both) {
            cycles.push(
                inversion_cycle(&quintal_root(pc, 3).unwrap())
                    .unwrap()
                    .iter()
                    .map(|v| v.pitches())
                    .collect(),
            );
        }
        if matches!(scope, DualityScope::QuartalOnly | DualityScope::Both) {
            cycles.push(
                quartal_inversion_cycle(&quartal_root(pc, 3).unwrap())
                    .unwrap()
                    .iter()
                    .map(|v| v.pitches())
                    .collect(),
            );
        }
        for cycle in cycles {
            if let Some(p) = cycle.into_iter().find(|p| p[3] % 12 == target % 12) {
                let shifted = p.map(|x| i16::from(x) + i16::from(target) - i16::from(p[3]));
                if shifted.iter().all(|&x| (0..=127).contains(&x)) {
                    out.push(shifted.map(|x| x as u8));
                }
            }
        }
    }
    out
}
fn options(scope: DualityScope, k: usize) -> HarmonizeOptions {
    HarmonizeOptions {
        duality: scope,
        k,
        melody_octave: 4,
        top_voice_offset: 0,
    }
}
fn cost(a: [u8; 4], b: [u8; 4]) -> u64 {
    (0..4)
        .map(|i| (i64::from(a[i]) - i64::from(b[i])).unsigned_abs())
        .sum()
}
fn permutations(a: [u8; 4], b: [u8; 4]) -> u64 {
    let mut best = u64::MAX;
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                for l in 0..4 {
                    let p = [i, j, k, l];
                    if (0..4).any(|x| (x + 1..4).any(|y| p[x] == p[y])) {
                        continue;
                    }
                    let total = (0..4)
                        .map(|x| (i64::from(a[x]) - i64::from(b[p[x]])).unsigned_abs())
                        .sum();
                    best = best.min(total);
                }
            }
        }
    }
    best
}
fn main() {
    let scopes = [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ];
    let mut singleton_cases = 0;
    for scope in scopes {
        for target in 0..=127u8 {
            let expected = candidates(target, scope);
            let actual = harmonize_melody(
                MelodyInput::Pitches(vec![target]),
                options(scope, usize::MAX),
            );
            if expected.is_empty() {
                assert!(actual.is_err());
            } else {
                let actual = actual.unwrap();
                assert_eq!(
                    actual
                        .iter()
                        .map(|p| {
                            assert_eq!(p.total_movement(), 0);
                            p.chords()[0].pitches()
                        })
                        .collect::<Vec<_>>(),
                    expected
                );
            }
            singleton_cases += 1;
        }
    }
    let mut complete_paths = 0;
    for scope in scopes {
        let layers: Vec<_> = [60, 64, 67]
            .into_iter()
            .map(|t| candidates(t, scope))
            .collect();
        let mut ranked = Vec::new();
        for (i, &a) in layers[0].iter().enumerate() {
            for (j, &b) in layers[1].iter().enumerate() {
                for (k, &d) in layers[2].iter().enumerate() {
                    ranked.push((cost(a, b) + cost(b, d), [k, j, i]));
                }
            }
        }
        ranked.sort_unstable();
        complete_paths += ranked.len();
        for requested in [0, 1, 25] {
            let actual = harmonize_melody(
                MelodyInput::Pitches(vec![60, 64, 67]),
                options(scope, requested),
            )
            .unwrap();
            assert_eq!(actual.len(), requested);
            for (path, (total, reverse)) in actual.iter().zip(&ranked) {
                assert_eq!(path.total_movement(), *total);
                assert_eq!(
                    path.chords()
                        .iter()
                        .map(|v| v.pitches())
                        .collect::<Vec<_>>(),
                    vec![
                        layers[0][reverse[2]],
                        layers[1][reverse[1]],
                        layers[2][reverse[0]]
                    ]
                );
                assert_eq!(
                    path.per_step_movements()
                        .iter()
                        .map(|&x| u64::from(x))
                        .sum::<u64>(),
                    *total
                );
            }
        }
    }
    let pitches = [0, 1, 11, 12, 60, 61, 126, 127];
    let mut tuples = Vec::new();
    for i in 0..8 {
        for j in i + 1..8 {
            for k in j + 1..8 {
                for l in k + 1..8 {
                    tuples.push([pitches[i], pitches[j], pitches[k], pitches[l]]);
                }
            }
        }
    }
    let mut assignment_pairs = 0;
    for &a in &tuples {
        for &b in &tuples {
            let expected = permutations(a, b);
            let ac = VoicedChord::new(a).unwrap();
            let bc = VoicedChord::new(b).unwrap();
            assert_eq!(u64::from(l1_distance(&ac, &bc)), expected);
            assert_eq!(u64::from(min_voiced_chord_l1(&ac, &bc)), expected);
            assignment_pairs += 1;
        }
    }
    println!("PASS {singleton_cases} complete candidate lists; {complete_paths} complete musical paths; {assignment_pairs} all-24-permutation MIDI pairs");
}
