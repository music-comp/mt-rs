//! Independent directed-walk count and the I9 reversal on the shortest routes.
use std::{collections::BTreeMap, env, fs};
type Chord = [u8; 4];
fn invert(c: Chord) -> Chord {
    let mut d = c.map(|x| (21 - x) % 12);
    d.sort_unstable();
    d
}
fn rises(a: &Chord, b: &Chord) -> bool {
    let mut left = a.iter().filter(|k| !b.contains(k));
    let Some(x) = left.next() else { return false };
    left.next().is_none() && b.iter().any(|y| !a.contains(y) && *y == (*x + 1) % 12)
}
fn mirror([a, b, c, d]: Chord) -> Chord {
    [105 - b, 105 - a, 129 - c, 141 - d]
}
fn set(p: Chord) -> Chord {
    let mut pc = p.map(|x| x % 12);
    pc.sort_unstable();
    pc
}
fn main() {
    let chords: Vec<Chord> = fs::read_to_string(env::args_os().nth(1).unwrap())
        .unwrap()
        .lines()
        .map(|l| {
            l.split_whitespace()
                .take(4)
                .map(|n| n.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    let mut edges = Vec::new();
    for (i, a) in chords.iter().enumerate() {
        assert!(chords.contains(&invert(*a)));
        for (j, b) in chords.iter().enumerate() {
            if rises(a, b) {
                assert!(rises(&invert(*b), &invert(*a)));
                edges.push((i, j));
            }
        }
    }
    assert_eq!((chords.len(), edges.len()), (228, 600));
    let start = [48, 55, 62, 69];
    let end = [50, 57, 67, 72];
    assert_eq!(mirror(start), end);
    assert_eq!(mirror(end), start);
    let origin = chords.iter().position(|&c| c == set(start)).unwrap();
    let mut totals = vec![0u128; 228];
    totals[origin] = 1;
    let mut checkpoints = vec![];
    for length in 1..=48 {
        let mut next = vec![0u128; 228];
        for &(i, j) in &edges {
            next[j] += totals[i];
        }
        totals = next;
        if length % 12 == 0 {
            checkpoints.push(totals[origin]);
        }
    }
    println!("Closed ascending walks at 12, 24, 36 and 48 edges {checkpoints:?}");
    let mut paths = vec![vec![start]];
    for _ in 0..12 {
        let mut next = Vec::new();
        for past in paths {
            let p = *past.last().unwrap();
            for k in 0..4 {
                if p[k] == end[k] {
                    continue;
                }
                let mut q = p;
                q[k] += 1;
                if chords.binary_search(&set(q)).is_ok() {
                    let mut path = past.clone();
                    path.push(q);
                    next.push(path);
                }
            }
        }
        paths = next;
    }
    assert_eq!(paths.len() as u128, checkpoints[0]);
    paths.sort_unstable();
    let mut halves = BTreeMap::<Chord, usize>::new();
    for path in &paths {
        assert_eq!(path.last(), Some(&end));
        let image = path.iter().rev().copied().map(mirror).collect::<Vec<_>>();
        assert!(paths.binary_search(&image).is_ok());
        assert_ne!(path[6], image[6]);
        *halves.entry(path[6]).or_default() += 1;
    }
    for (&p, &n) in &halves {
        let m = mirror(p);
        assert_eq!(halves[&m], n);
        if p < m {
            println!("{p:?} <-> {m:?}   {n} each");
        }
    }
    println!("{} distinct pairs, no fixed route", paths.len() / 2);
}
