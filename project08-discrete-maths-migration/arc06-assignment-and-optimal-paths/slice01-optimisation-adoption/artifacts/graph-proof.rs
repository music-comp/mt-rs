//! Standalone public comparison. Compile against the selected music_comp_mt rlib.
//! Output includes path order, label order, score bits and every distance/count pair.
use music_comp_mt::{
    quartal::{quartal_neighbors, quartal_orbits_by_betweenness, quartal_saddle_chords},
    quintal::*,
};
use std::io::{self, BufWriter, Write};
fn main() -> io::Result<()> {
    let mut w = BufWriter::new(io::stdout().lock());
    let g = BaseSpace::new();
    let n = g.len();
    assert_eq!(n, 228);
    let xs = g.chords();
    // Build the pitch sets independently by growing legal stacks in every key.
    let mut sets = std::collections::BTreeSet::new();
    for root in 0u8..12 {
        for a in 6..=8 {
            for b in 6..=8 {
                for c in 6..=8 {
                    let mut x = [
                        root,
                        (root + a) % 12,
                        (root + a + b) % 12,
                        (root + a + b + c) % 12,
                    ];
                    x.sort_unstable();
                    if x.windows(2).all(|pair| pair[0] != pair[1]) {
                        sets.insert(x);
                    }
                }
            }
        }
    }
    let raw: Vec<_> = sets.into_iter().collect();
    assert_eq!(raw, xs.iter().map(|x| x.pcs()).collect::<Vec<_>>());
    let mut rows = vec![Vec::new(); n];
    for (i, x) in raw.iter().enumerate() {
        for voice in 0..4 {
            for delta in [1, 11] {
                let mut y = *x;
                y[voice] = (y[voice] + delta) % 12;
                y.sort_unstable();
                if let Ok(j) = raw.binary_search(&y) {
                    rows[i].push(j);
                }
            }
        }
        rows[i].sort_unstable();
        assert_eq!(rows[i], g.neighbors(&xs[i]).unwrap());
    }
    // Read only the orbit names from mt. Count intermediate choices at each
    // connector directly, with k*(k-1) ordered pairs of distinct ridge neighbours.
    let labels: Vec<_> = xs.iter().map(|x| classify_orbit(x).unwrap()).collect();
    let ridge = |i: usize| matches!(labels[i], Orbit::Q777 | Orbit::Q787 | Orbit::Q686);
    let mut totals = (0, 0, 0);
    for (i, row) in rows.iter().enumerate() {
        let k = row.iter().filter(|&&x| ridge(x)).count();
        let walks = k * k - k;
        if ridge(i) {
            assert_eq!(k, 0);
            totals.0 += 1;
        }
        totals.1 += walks;
        if labels[i] == Orbit::Q786 {
            totals.2 += walks;
        }
    }
    assert_eq!(totals, (30, 384, 288));
    assert!(g.is_connected() && xs.windows(2).all(|x| x[0] < x[1]));
    assert_eq!(diameter(&g), 8);
    assert_eq!(center(&g).len(), 54);
    writeln!(w, "{g:?} {:?} {:?}", center(&g), g.degree_distribution())?;
    let mut distances = vec![vec![n; n]; n];
    let mut edges = 0;
    for (i, a) in xs.iter().enumerate() {
        let row = g.neighbors(a).unwrap();
        assert!(row.windows(2).all(|x| x[0] < x[1]));
        assert_eq!(g.degree(a), Some(row.len()));
        assert_eq!(
            quartal_neighbors(a, &g),
            row.iter()
                .map(|&j| (
                    xs[j],
                    music_comp_mt::quartal::pc_chord_quartal_intervals(&xs[j])
                ))
                .collect::<Vec<_>>()
        );
        edges += row.len();
        distances[i][i] = 0;
        for &j in row {
            assert!(g.neighbors(&xs[j]).unwrap().contains(&i));
            distances[i][j] = 1;
        }
    }
    assert_eq!(edges, 1200);
    // Unweighted transitive distance closure, independent of the provider.
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                distances[i][j] = distances[i][j].min(distances[i][k] + distances[k][j]);
            }
        }
    }
    let mut bc = vec![0.0; n];
    let mut total = 0usize;
    let mut max = 0;
    for (i, a) in xs.iter().enumerate() {
        // Reconstruct counts per distance shell, using only the closure and raw rows.
        let mut expected = vec![0usize; n];
        expected[i] = 1;
        for level in 1..=8 {
            for j in 0..n {
                if distances[i][j] == level {
                    expected[j] = rows[j]
                        .iter()
                        .filter(|&&k| distances[i][k] + 1 == level)
                        .map(|&k| expected[k])
                        .sum();
                }
            }
        }
        let ds = all_distances_from(&g, a);
        let both = distances_and_geodesic_counts(&g, a).unwrap();
        assert_eq!(both.distances, ds);
        assert_eq!(eccentricity(&g, a), ds.values().max().copied());
        writeln!(w, "{i} {:?}", geodesic_distribution(&g, a).unwrap())?;
        for (j, b) in xs.iter().enumerate() {
            let d = distances[i][j];
            assert_eq!(distance(&g, a, b), Some(d as u8));
            assert_eq!(ds[b] as usize, d);
            let paths = geodesics(&g, a, b);
            let count = paths.len();
            assert_eq!(count, expected[j]);
            total += count;
            max = max.max(count);
            assert!(count > 0);
            assert_eq!(count, count_geodesics(&g, a, b));
            assert_eq!(count as u64, both.geodesic_counts[b]);
            let mut through = vec![0usize; n];
            writeln!(w, "{i} {j} {d} {count}")?;
            let mut distinct = std::collections::BTreeSet::new();
            for path in paths {
                assert_eq!(path.len(), d + 1);
                assert_eq!(path[0], *a);
                assert_eq!(path[d], *b);
                let ids: Vec<_> = path
                    .iter()
                    .map(|x| g.chord_index(x).unwrap() as u8)
                    .collect();
                assert!(ids
                    .windows(2)
                    .all(|z| distances[z[0] as usize][z[1] as usize] == 1));
                for &v in ids.iter().skip(1).take(d.saturating_sub(1)) {
                    through[v as usize] += 1;
                }
                w.write_all(&ids)?;
                assert!(distinct.insert(ids));
            }
            let interior: Vec<_> = (0..n).filter(|&v| through[v] > 0).map(|v| xs[v]).collect();
            assert_eq!(passing_chords(&g, a, b), interior);
            for v in 0..n {
                bc[v] += through[v] as f64 / count as f64;
            }
        }
    }
    assert_eq!((total, max), (2101092, 1136));
    let scores = betweenness_centrality(&g);
    for (i, a) in xs.iter().enumerate() {
        assert!((scores[a] - bc[i] / ((n - 1) * (n - 2)) as f64).abs() < 1e-12);
        writeln!(w, "{} {}", i, scores[a].to_bits())?;
    }
    let mut saddles = saddle_chords(&g);
    saddles.sort();
    let mut qs = quartal_saddle_chords(&g);
    qs.sort_by_key(|(p, _)| *p);
    writeln!(
        w,
        "{saddles:?} {qs:?} {:?}",
        quartal_orbits_by_betweenness(&g)
    )?;
    let missing = PcChord::new([0, 1, 2, 3]).unwrap();
    assert_eq!(g.chord_index(&missing), None);
    assert!(distance(&g, &xs[0], &missing).is_none());
    assert_eq!(count_geodesics(&g, &missing, &missing), 0);
    assert!(geodesics(&g, &missing, &xs[0]).is_empty());
    assert!(passing_chords(&g, &xs[0], &missing).is_empty());
    assert!(geodesic_distribution(&g, &missing).is_none());
    w.flush()?;
    eprintln!("PASS {n} vertices, 600 edges, 51984 pairs, {total} paths, max {max}, scores and missing endpoints");
    Ok(())
}
