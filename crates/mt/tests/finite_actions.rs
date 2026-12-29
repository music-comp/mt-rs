use music_comp_mt::quintal::{self, Orbit, PcChord};
use music_comp_mt::set_class::PitchClassSet;
use std::collections::{BTreeMap, BTreeSet};

fn image(points: &[u8], n: u8, reflect: bool) -> Vec<u8> {
    let mut result: Vec<_> = points
        .iter()
        .map(|&p| {
            let p = i16::from(p);
            let n = i16::from(n);
            (if reflect { n - p } else { n + p }).rem_euclid(12) as u8
        })
        .collect();
    result.sort_unstable();
    result.dedup();
    result
}

fn normal(points: &[u8]) -> Vec<u8> {
    (0..points.len())
        .map(|i| {
            let rotated: Vec<_> = points[i..].iter().chain(&points[..i]).copied().collect();
            let offsets: Vec<_> = rotated
                .iter()
                .map(|&p| (p + 12 - rotated[0]) % 12)
                .collect();
            ((offsets[offsets.len() - 1], offsets, rotated[0]), rotated)
        })
        .min_by(|a, b| a.0.cmp(&b.0))
        .map_or_else(Vec::new, |(_, v)| v)
}

fn zero_normal(points: &[u8]) -> Vec<u8> {
    let ordered = normal(points);
    ordered
        .iter()
        .map(|&p| (p + 12 - ordered[0]) % 12)
        .collect()
}

#[test]
fn every_pitch_set_and_action_matches_independent_arithmetic() {
    let mut primes = BTreeSet::new();
    for mask in 0..4096_u16 {
        let points: Vec<_> = (0..12).filter(|p| mask & (1 << p) != 0).collect();
        let set = PitchClassSet::new(&points);
        assert_eq!(set.normal_form(), normal(&points));
        let mut all = Vec::new();
        for n in 0..12 {
            for reflect in [false, true] {
                let expected = image(&points, n, reflect);
                let actual = if reflect {
                    set.invert(n)
                } else {
                    set.transpose(n)
                };
                assert_eq!(actual.normal_form(), normal(&expected));
                all.push(zero_normal(&expected));
            }
        }
        let prime = all.into_iter().min().unwrap();
        assert_eq!(set.prime_form(), prime);
        primes.insert(prime);
        let mut counts = [0; 6];
        for (i, &a) in points.iter().enumerate() {
            for &b in &points[i + 1..] {
                let d = b - a;
                counts[usize::from(d.min(12 - d) - 1)] += 1;
            }
        }
        assert_eq!(set.interval_vector(), counts);
    }
    assert_eq!(primes.len(), 224);
    let set = PitchClassSet::new(&[0, 2, 7, 255]);
    for n in 0..=u8::MAX {
        let points = [0, 2, 3, 7];
        assert_eq!(
            set.transpose(n),
            PitchClassSet::new(&image(&points, n, false))
        );
        assert_eq!(set.invert(n), PitchClassSet::new(&image(&points, n, true)));
    }
}

#[test]
fn tetrachord_actions_orbits_and_graph_match_independent_masks() {
    let mut tetrachords = Vec::new();
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    tetrachords.push(PcChord::new([a, b, c, d]).unwrap());
                }
            }
        }
    }
    assert_eq!(tetrachords.len(), 495);
    let legal: Vec<_> = tetrachords
        .iter()
        .copied()
        .filter(PcChord::is_legal)
        .collect();
    assert_eq!(legal.len(), 228);
    assert_eq!(quintal::enumerate_all(), legal);
    let mut named = BTreeMap::new();
    for &orbit in Orbit::all() {
        let [a, b, c] = orbit.representative().intervals();
        let representative = [0, a % 12, (a + b) % 12, (a + b + c) % 12];
        for n in 0..12 {
            for reflect in [false, true] {
                let points: [u8; 4] = image(&representative, n, reflect).try_into().unwrap();
                named.entry(points).or_insert(orbit);
            }
        }
    }
    for chord in &tetrachords {
        assert_eq!(
            quintal::classify_orbit(chord),
            named.get(&chord.pcs()).copied()
        );
        let points = chord.pcs();
        let mut expected = BTreeSet::new();
        for n in 0..12 {
            for reflect in [false, true] {
                let result = image(&points, n, reflect);
                let actual = if reflect {
                    quintal::invert_transpose(chord, n)
                } else {
                    quintal::transpose(chord, n)
                };
                assert_eq!(actual.pcs().as_slice(), result);
                expected.insert(actual);
            }
        }
        assert_eq!(
            quintal::orbit(chord),
            expected.into_iter().collect::<Vec<_>>()
        );
    }
    for a in &tetrachords {
        for b in &tetrachords {
            let ap = a.pcs();
            let bp = b.pcs();
            let removed: Vec<_> = ap.iter().filter(|p| !bp.contains(p)).collect();
            let added: Vec<_> = bp.iter().filter(|p| !ap.contains(p)).collect();
            let expected = a.is_legal()
                && b.is_legal()
                && removed.len() == 1
                && added.len() == 1
                && matches!(
                    (i16::from(*removed[0]) - i16::from(*added[0])).rem_euclid(12),
                    1 | 11
                );
            assert_eq!(quintal::is_adjacent(a, b), expected, "{ap:?} {bp:?}");
        }
    }
}

#[test]
fn declared_representatives_and_modes_keep_first_rotation() {
    for &orbit in Orbit::all() {
        let [a, b, c] = orbit.representative().intervals();
        let mut p = 0;
        let mut points = vec![p];
        for step in [a, b, c] {
            p = (p + step) % 12;
            points.push(p);
        }
        let chord = PcChord::new(points.try_into().unwrap()).unwrap();
        assert_eq!(quintal::classify_orbit(&chord), Some(orbit));
        let sorted = chord.pcs();
        let mut steps = [0; 4];
        for i in 0..4 {
            steps[i] = (sorted[(i + 1) % 4] + 12 - sorted[i]) % 12;
        }
        assert_eq!(quintal::orbit_step_sequence(&orbit), steps);
        let mut seen = Vec::new();
        let mut indices = Vec::new();
        for index in 0..4 {
            let mut rotated = steps;
            rotated.rotate_left(index);
            if !seen.contains(&rotated) {
                seen.push(rotated);
                indices.push(index as u8);
            }
        }
        let modes = quintal::orbit_modes(&orbit);
        assert_eq!(
            modes
                .modes()
                .iter()
                .map(|mode| mode.rotation())
                .collect::<Vec<_>>(),
            indices
        );
    }
}

#[test]
fn catalogue_statistics_match_every_graph_vertex_and_preserve_groups() {
    let space = quintal::BaseSpace::new();
    let grouped = quintal::classify_all(space.chords());
    assert_eq!(grouped.len(), 14);
    for (&orbit, chords) in &grouped {
        assert_eq!(orbit.size(), chords.len());
        for chord in chords {
            assert_eq!(space.degree(chord), Some(orbit.degree()));
            for n in 0..12 {
                assert_eq!(
                    quintal::classify_orbit(&quintal::transpose(chord, n)),
                    Some(orbit)
                );
                assert_eq!(
                    quintal::classify_orbit(&quintal::invert_transpose(chord, n)),
                    Some(orbit)
                );
            }
        }
    }
    let a = PcChord::new([0, 2, 7, 9]).unwrap();
    let b = PcChord::new([0, 1, 2, 3]).unwrap();
    let c = PcChord::new([1, 3, 8, 10]).unwrap();
    assert_eq!(
        quintal::classify_all(&[c, b, a, c])[&Orbit::Q777],
        [c, a, c]
    );
    assert_eq!(quintal::invert_transpose(&a, 9), a);
    assert_eq!(
        [0_i16, 7, 2, 9].map(|p| (9 - p).rem_euclid(12)),
        [9, 2, 7, 0]
    );
}

#[test]
fn a_guarded_partial_musical_chain_stops_after_success() {
    use music_comp_discrete_maths::finite::try_chain;
    use music_comp_mt::chord::{Chord, Number, Quality};
    use music_comp_mt::neo_riemannian::{transform, NROperation};
    use music_comp_mt::note::{NoteLetter, Pitch};

    let initial = Chord::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad);
    let mut calls = 0;
    let failure = try_chain(
        initial,
        [NROperation::P, NROperation::R, NROperation::L],
        |chord, op| {
            calls += 1;
            if chord.quality() == Quality::Minor {
                Err("minor excluded by this caller")
            } else {
                transform(chord, op).map_err(|_| "invalid chord")
            }
        },
    )
    .unwrap_err();
    assert_eq!(
        (failure.index, failure.error, calls),
        (1, "minor excluded by this caller", 2)
    );
}
