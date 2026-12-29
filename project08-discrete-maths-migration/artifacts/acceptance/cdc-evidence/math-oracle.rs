use dm::{
    cyclic::{self, HalfTurn},
    finite::CyclicSet,
    graph::Graph,
    optimisation::{self, rank_assignment, top_k_layered_paths},
};
use std::collections::{BTreeMap, BTreeSet};
fn require(b: bool, context: &str) {
    assert!(b, "{context}");
}
fn all_paths(
    adj: &[Vec<usize>],
    v: usize,
    t: usize,
    path: &mut Vec<usize>,
    out: &mut Vec<Vec<usize>>,
) {
    if v == t {
        out.push(path.clone());
        return;
    }
    for &w in &adj[v] {
        if !path.contains(&w) {
            path.push(w);
            all_paths(adj, w, t, path, out);
            path.pop();
        }
    }
}
fn graphs() {
    let n = 5;
    let pairs: Vec<_> = (0..n)
        .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
        .collect();
    let mut observed = 0;
    for mask in 0..1usize << pairs.len() {
        let edges: Vec<_> = pairs
            .iter()
            .enumerate()
            .filter_map(|(i, &e)| ((mask >> i) & 1 == 1).then_some(e))
            .collect();
        let mut adj = vec![vec![]; n];
        for &(a, b) in &edges {
            adj[a].push(b);
            adj[b].push(a);
        }
        let g = Graph::new(n, &edges).unwrap();
        assert_eq!(g.edges().collect::<Vec<_>>(), edges);
        let mut between = vec![0.; n];
        let mut ecc = vec![0; n];
        for s in 0..n {
            let dc = g.distances_and_counts_from(s).unwrap();
            for t in 0..n {
                let mut paths = Vec::new();
                all_paths(&adj, s, t, &mut vec![s], &mut paths);
                let min = paths.iter().map(Vec::len).min();
                paths.retain(|p| Some(p.len()) == min);
                paths.sort();
                let distance = min.map(|x| x - 1);
                assert_eq!(g.distance(s, t).unwrap(), distance);
                assert_eq!(dc.distances[t], distance);
                assert_eq!(dc.counts[t], paths.len() as u64);
                let mut actual = g.shortest_paths(s, t).unwrap();
                actual.sort();
                assert_eq!(actual, paths);
                let passing: Vec<_> = (0..n)
                    .filter(|&v| v != s && v != t && paths.iter().any(|p| p.contains(&v)))
                    .collect();
                assert_eq!(g.passing_points(s, t).unwrap(), passing);
                if let Some(d) = distance {
                    ecc[s] = ecc[s].max(d);
                }
                if s < t && !paths.is_empty() {
                    for v in 0..n {
                        if v != s && v != t {
                            between[v] += paths.iter().filter(|p| p.contains(&v)).count() as f64
                                / paths.len() as f64;
                        }
                    }
                }
                observed += 1;
            }
        }
        assert_eq!(g.diameter(), *ecc.iter().max().unwrap());
        let min = *ecc.iter().min().unwrap();
        assert_eq!(
            g.center(),
            (0..n).filter(|&i| ecc[i] == min).collect::<Vec<_>>()
        );
        for (a, b) in g.betweenness_centrality().unwrap().iter().zip(between) {
            require((a - b / 6.).abs() < 1e-12, "centrality");
        }
    }
    require(Graph::new(2, &[(0, 0)]).is_err(), "self loop rejected");
    require(Graph::new(2, &[(0, 2)]).is_err(), "out of range rejected");
    let duplicate = Graph::new(2, &[(1, 0), (0, 1), (1, 0)]).unwrap();
    assert_eq!(duplicate.edge_count(), 1);
    println!(
        "PASS 1024 fresh five-vertex graphs, {observed} ordered pairs including disconnected paths/counts/passing points/centrality"
    );
}
fn finite() {
    let mut cases = 0;
    let shifts = [i64::MIN, -999, -19, -1, 0, 1, 19, 999, i64::MAX];
    for period in 1u32..=9 {
        for mask in 0..1u32 << period {
            let points: Vec<_> = (0..period).filter(|p| (mask >> p) & 1 == 1).collect();
            let set = CyclicSet::new(period, points.clone()).unwrap();
            let mut counts = BTreeMap::new();
            for i in 0..points.len() {
                for j in i + 1..points.len() {
                    let d = points[j] - points[i];
                    *counts.entry(d.min(period - d)).or_insert(0u64) += 1;
                }
            }
            assert_eq!(set.interval_class_counts(), counts);
            let mut orbit = BTreeSet::new();
            for shift in 0..period {
                for reflect in [false, true] {
                    let mut image: Vec<_> = points
                        .iter()
                        .map(|&p| {
                            ((if reflect { -(p as i64) } else { p as i64 }) + shift as i64)
                                .rem_euclid(period as i64) as u32
                        })
                        .collect();
                    image.sort();
                    orbit.insert(image);
                }
            }
            assert_eq!(
                set.orbit()
                    .iter()
                    .map(|s| s.points().to_vec())
                    .collect::<Vec<_>>(),
                orbit.into_iter().collect::<Vec<_>>()
            );
            for shift in shifts {
                for reflect in [false, true] {
                    let image = if reflect {
                        set.reflected(shift)
                    } else {
                        set.translated(shift)
                    };
                    let mut expected: Vec<_> = points
                        .iter()
                        .map(|&p| {
                            ((if reflect { -(p as i128) } else { p as i128 }) + shift as i128)
                                .rem_euclid(period as i128) as u32
                        })
                        .collect();
                    expected.sort();
                    assert_eq!(image.points(), expected);
                }
            }
            // A direct scan of each cut by its numerical span and ordered offsets.
            let normal = if points.is_empty() {
                vec![]
            } else {
                let start = *points
                    .iter()
                    .min_by_key(|&&root| {
                        let mut ds: Vec<_> = points
                            .iter()
                            .map(|&p| (p + period - root) % period)
                            .collect();
                        ds.sort();
                        (*ds.last().unwrap(), ds, root)
                    })
                    .unwrap();
                let mut ps = points.clone();
                ps.sort_by_key(|p| (p + period - start) % period);
                ps
            };
            assert_eq!(set.normal_order(), normal);
            cases += 1;
        }
    }
    for p in [1u32, 2, 7, 12, 31, u32::MAX] {
        for s in [0, p / 2, p - 1] {
            for d in shifts {
                let (q, r) = cyclic::translate_with_carry(p, s, d).unwrap();
                assert_eq!(
                    i128::from(q) * i128::from(p) + i128::from(r),
                    i128::from(s) + i128::from(d)
                );
                require(r < p, "canonical residue");
            }
        }
    }
    for p in 1..=31 {
        for a in 0..p {
            for b in 0..p {
                let distance = (b + p - a) % p;
                assert_eq!(cyclic::forward_distance(p, a, b).unwrap(), distance);
                assert_eq!(
                    cyclic::forward_gap(p, a, b).unwrap(),
                    if distance == 0 { p } else { distance }
                );
                for tie in [HalfTurn::Positive, HalfTurn::Negative] {
                    let actual = cyclic::centred_distance(p, a, b, tie).unwrap();
                    require(
                        actual.unsigned_abs() <= u64::from(p / 2),
                        "centred distance magnitude",
                    );
                }
            }
        }
    }
    println!(
        "PASS {cases} finite subsets over periods 1..9, extreme signed actions/carry, circle distances periods 1..31"
    );
}
fn permutations(n: usize) -> Vec<Vec<usize>> {
    fn visit(n: usize, p: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if p.len() == n {
            out.push(p.clone());
            return;
        }
        for i in 0..n {
            if !p.contains(&i) {
                p.push(i);
                visit(n, p, out);
                p.pop();
            }
        }
    }
    let mut out = vec![];
    visit(n, &mut vec![], &mut out);
    out
}
fn assignments() {
    let choices: [i64; 5] = [-5, -1, 0, 2, 9];
    let vectors: Vec<_> = (0..125usize)
        .map(|i| vec![choices[i % 5], choices[i / 5 % 5], choices[i / 25 % 5]])
        .collect();
    let perms = permutations(3);
    let mut count = 0;
    for a in &vectors {
        for b in &vectors {
            let best = perms
                .iter()
                .map(|p| {
                    a.iter()
                        .zip(p)
                        .map(|(&x, &j)| x.abs_diff(b[j]))
                        .sum::<u64>()
                })
                .min()
                .unwrap();
            let actual = rank_assignment(a, b).unwrap();
            assert_eq!(actual.total_cost(), best);
            let cost: u64 = a
                .iter()
                .zip(actual.target_indices())
                .map(|(&x, &j)| x.abs_diff(b[j]))
                .sum();
            assert_eq!(cost, best);
            count += 1;
        }
    }
    assert_eq!(
        optimisation::positional_l1(&[i64::MIN], &[i64::MAX]).unwrap(),
        u64::MAX
    );
    require(
        optimisation::positional_l1(&[i64::MIN, 0], &[i64::MAX, 1]).is_err(),
        "checked L1 overflow",
    );
    require(rank_assignment(&[0], &[]).is_err(), "length checked");
    println!(
        "PASS {count} exhaustive length-three assignment pairs with independent six-permutation optimum and extremes"
    );
}
fn ranked() {
    let paths: Vec<Vec<usize>> = (0..8)
        .map(|i| vec![i & 1, (i >> 1) & 1, (i >> 2) & 1])
        .collect();
    let mut cases = 0;
    for code in 0..6561usize {
        let mut rest = code;
        let mut edges = [None; 8];
        for e in &mut edges {
            *e = match rest % 3 {
                0 => None,
                1 => Some(0u64),
                _ => Some(3),
            };
            rest /= 3;
        }
        let mut expected: Vec<_> = paths
            .iter()
            .filter_map(|p| {
                let a = edges[p[0] * 2 + p[1]]?;
                let b = edges[4 + p[1] * 2 + p[2]]?;
                Some((a + b, p.clone(), vec![a, b]))
            })
            .collect();
        expected.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.iter().rev().cmp(b.1.iter().rev()))
        });
        for k in 0..10 {
            let actual = top_k_layered_paths(&[2, 2, 2], k, |layer, a, b| {
                edges[(layer - 1) * 4 + a * 2 + b]
            })
            .unwrap();
            let tuples: Vec<_> = actual
                .iter()
                .map(|p| {
                    (
                        p.total_cost(),
                        p.indices().to_vec(),
                        p.edge_costs().to_vec(),
                    )
                })
                .collect();
            assert_eq!(tuples, expected.iter().take(k).cloned().collect::<Vec<_>>());
            cases += 1;
        }
    }
    require(
        top_k_layered_paths(&[1, 1, 1], 1, |layer, _, _| {
            Some(if layer == 1 { u64::MAX } else { 1 })
        })
        .is_err(),
        "layered overflow",
    );
    assert!(
        top_k_layered_paths(&[1, 0, 1], 1, |_, _, _| Some(0))
            .unwrap()
            .is_empty()
    );
    println!(
        "PASS {cases} exhaustive tiny top-k graphs with absent edges and cost ties; empty-layer and overflow controls"
    );
}
fn main() {
    graphs();
    finite();
    assignments();
    ranked();
}
