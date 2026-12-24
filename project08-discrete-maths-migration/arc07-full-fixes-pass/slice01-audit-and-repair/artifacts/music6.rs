//! Public musical comparison for Arc06. Run against each exported library.
use music_comp_mt::{
    harmonize::{harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput},
    note::{Note, NoteLetter, Pitch},
    quintal::{l1_distance, VoicedChord},
    voice_leading::{min_voiced_chord_l1, minimal_movement},
};
use std::io::{self, BufWriter, Write};
fn optimum(a: &[i16], b: &[i16], used: u32) -> u64 {
    if let Some((x, rest)) = a.split_first() {
        b.iter()
            .enumerate()
            .filter(|(j, _)| used & (1 << j) == 0)
            .map(|(j, y)| u64::from(x.abs_diff(*y)) + optimum(rest, b, used | (1 << j)))
            .min()
            .unwrap()
    } else {
        0
    }
}
fn main() -> io::Result<()> {
    let mut w = BufWriter::new(io::stdout().lock());
    let pool = [
        Note::new(Pitch::new(NoteLetter::B, 1), 3),
        Note::new(Pitch::new(NoteLetter::C, 0), 4),
        Note::new(Pitch::new(NoteLetter::C, -128), 0),
        Note::new(Pitch::new(NoteLetter::B, 127), 255),
    ];
    let mut pairs = 0;
    for n in 0..=3 {
        let notes: Vec<Vec<_>> = (0..4usize.pow(n))
            .map(|mask| {
                (0..n)
                    .map(|i| pool[(mask >> (i * 2)) & 3].clone())
                    .collect()
            })
            .collect();
        for from in &notes {
            for to in &notes {
                let result = minimal_movement(from, to).unwrap();
                let sound =
                    |xs: &[Note]| xs.iter().map(Note::absolute_semitones).collect::<Vec<_>>();
                let a = sound(from);
                let b = sound(to);
                let rank = |xs: &[i16], i: usize| {
                    (0..xs.len()).filter(|&j| (xs[j], j) < (xs[i], i)).count()
                };
                assert_eq!(result.total_distance, optimum(&a, &b, 0));
                assert_eq!(result.movements.len(), n as usize);
                for (i, m) in result.movements.iter().enumerate() {
                    let j = (0..b.len()).find(|&j| rank(&b, j) == rank(&a, i)).unwrap();
                    assert_eq!(m.from, from[i]);
                    assert_eq!(m.to, to[j]);
                    assert_eq!(m.semitones, b[j] - a[i]);
                }
                writeln!(w, "{result:?}")?;
                pairs += 1;
            }
        }
    }
    assert_eq!(pairs, 4369);
    writeln!(w, "{:?}", minimal_movement(&pool, &pool[..3]))?;
    let mut quads = Vec::new();
    for a in 0..6 {
        for b in 6..=8 {
            for c in 6..=8 {
                for d in 6..=8 {
                    let p = [a, a + b, a + b + c, a + b + c + d];
                    if let Ok(q) = VoicedChord::new(p) {
                        quads.push(q);
                    }
                }
            }
        }
    }
    for a in &quads {
        for b in &quads {
            let expected = optimum(&a.pitches().map(i16::from), &b.pitches().map(i16::from), 0);
            assert_eq!(u64::from(l1_distance(a, b)), expected);
            assert_eq!(u64::from(min_voiced_chord_l1(a, b)), expected);
            writeln!(w, "{expected}")?;
        }
    }
    let mut cases = 0;
    let mut routes = 0;
    for scope in [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ] {
        for k in [0, 1, 5, 13] {
            for input in [
                MelodyInput::PitchClasses(vec![0, 4, 7]),
                MelodyInput::PitchClasses(vec![0, 0, 0]),
                MelodyInput::Pitches(vec![60, 62, 60, 62]),
                MelodyInput::Pitches(vec![127]),
                MelodyInput::Pitches(vec![0]),
                MelodyInput::Pitches(vec![14]),
                MelodyInput::Pitches(vec![255]),
                MelodyInput::PitchClasses(vec![0, 12]),
                MelodyInput::PitchClasses(vec![]),
            ] {
                let result = harmonize_melody(
                    input,
                    HarmonizeOptions {
                        duality: scope,
                        k,
                        ..Default::default()
                    },
                );
                if let Ok(paths) = &result {
                    assert!(paths.len() <= k);
                    assert!(paths
                        .windows(2)
                        .all(|p| p[0].total_movement() <= p[1].total_movement()));
                    for path in paths {
                        let steps: Vec<_> = path
                            .chords()
                            .windows(2)
                            .map(|p| l1_distance(&p[0], &p[1]))
                            .collect();
                        assert_eq!(steps, path.per_step_movements());
                        assert_eq!(
                            steps.iter().copied().map(u64::from).sum::<u64>(),
                            path.total_movement()
                        );
                        routes += 1;
                    }
                }
                writeln!(w, "{result:?}")?;
                cases += 1;
            }
        }
    }
    w.flush()?;
    eprintln!(
        "PASS {pairs} assignments, {} physical pairs, {cases} melody cases and {routes} paths",
        quads.len() * quads.len()
    );
    Ok(())
}
