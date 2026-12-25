use music_comp_mt::oth::{DyadSpace, HeldDyadError, PcDyad};
use music_comp_mt::quintal::enumerate_all;
use std::collections::{BTreeMap, VecDeque};

fn dyad(pcs: [u8; 2]) -> PcDyad {
    PcDyad::new(pcs).unwrap()
}

// Compare complete chord sets. A move replaces one pitch class by an adjacent
// chromatic class, with the other three held fixed.
fn adjacent(a: [u8; 4], b: [u8; 4]) -> bool {
    let gone: Vec<_> = a.into_iter().filter(|p| !b.contains(p)).collect();
    let added: Vec<_> = b.into_iter().filter(|p| !a.contains(p)).collect();
    gone.len() == 1 && added.len() == 1 && matches!(gone[0].abs_diff(added[0]), 1 | 11)
}

fn distances(adj: &[Vec<usize>], source: usize, removed: Option<usize>) -> Vec<Option<usize>> {
    let mut dist = vec![None; adj.len()];
    if removed == Some(source) {
        return dist;
    }
    dist[source] = Some(0);
    let mut queue = VecDeque::from([source]);
    while let Some(v) = queue.pop_front() {
        for &w in &adj[v] {
            if Some(w) != removed && dist[w].is_none() {
                dist[w] = dist[v].map(|d| d + 1);
                queue.push_back(w);
            }
        }
    }
    dist
}

fn routes(pred: &[Vec<usize>], source: usize, target: usize) -> Vec<Vec<usize>> {
    if source == target {
        return vec![vec![source]];
    }
    let mut result = Vec::new();
    for &p in &pred[target] {
        for mut path in routes(pred, source, p) {
            path.push(target);
            result.push(path);
        }
    }
    result
}

#[test]
fn all_held_views_match_chord_moves_and_deletions() {
    let space = DyadSpace::default();
    let mut chords = BTreeMap::new();
    for chord in enumerate_all() {
        let [a, b, c, d] = chord.pcs();
        let x = dyad([a, c]);
        let y = dyad([b, d]);
        assert!(chords.insert((x.min(y), x.max(y)), chord.pcs()).is_none());
    }
    assert_eq!(chords.len(), 228);
    let mut vertex_count = 0;
    let mut edge_count = 0;
    let mut pair_count = 0;
    for &held in space.dyads() {
        let view = space.holding(held);
        let chord_for = |p: PcDyad| chords.get(&(held.min(p), held.max(p))).copied();
        let partners: Vec<_> = space
            .dyads()
            .iter()
            .copied()
            .filter(|&p| chord_for(p).is_some())
            .collect();
        assert_eq!(view.held(), held);
        assert_eq!(view.partners(), partners);
        vertex_count += partners.len();
        let adj: Vec<Vec<_>> = partners
            .iter()
            .map(|&a| {
                partners
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &b)| {
                        adjacent(chord_for(a).unwrap(), chord_for(b).unwrap()).then_some(i)
                    })
                    .collect()
            })
            .collect();
        edge_count += adj.iter().map(Vec::len).sum::<usize>() / 2;
        let invalid: Vec<_> = space
            .dyads()
            .iter()
            .copied()
            .filter(|p| !partners.contains(p))
            .collect();
        assert_eq!(
            view.neighbours(invalid[0]),
            Err(HeldDyadError::NotPartner(invalid[0]))
        );
        assert_eq!(
            view.shortest_paths(invalid[0], invalid[1]),
            Err(HeldDyadError::NotPartner(invalid[0]))
        );
        assert_eq!(
            view.separators_between(invalid[0], invalid[1]),
            Err(HeldDyadError::NotPartner(invalid[0]))
        );
        for (a, &start) in partners.iter().enumerate() {
            assert_eq!(
                view.shortest_paths(start, invalid[0]),
                Err(HeldDyadError::NotPartner(invalid[0]))
            );
            assert_eq!(
                view.separators_between(start, invalid[0]),
                Err(HeldDyadError::NotPartner(invalid[0]))
            );
            assert_eq!(
                view.neighbours(start).unwrap(),
                adj[a].iter().map(|&i| partners[i]).collect::<Vec<_>>()
            );
            let dist = distances(&adj, a, None);
            // BFS visits neighbours in ascending order. Record each predecessor
            // when its source is processed, as required by the provider order.
            let mut pred = vec![Vec::new(); partners.len()];
            let mut queue = VecDeque::from([a]);
            let mut seen = vec![false; partners.len()];
            seen[a] = true;
            while let Some(v) = queue.pop_front() {
                for &w in &adj[v] {
                    if dist[w] == dist[v].map(|d| d + 1) {
                        pred[w].push(v);
                    }
                    if !seen[w] {
                        seen[w] = true;
                        queue.push_back(w);
                    }
                }
            }
            for (b, &finish) in partners.iter().enumerate() {
                pair_count += 1;
                if dist[b].is_none() {
                    assert_eq!(
                        view.shortest_paths(start, finish),
                        Err(HeldDyadError::Unreachable)
                    );
                    assert_eq!(
                        view.separators_between(start, finish),
                        Err(HeldDyadError::Unreachable)
                    );
                    continue;
                }
                let expected: Vec<Vec<_>> = routes(&pred, a, b)
                    .into_iter()
                    .map(|p| p.into_iter().map(|i| partners[i]).collect())
                    .collect();
                assert_eq!(
                    view.shortest_paths(start, finish).unwrap(),
                    expected,
                    "{held:?} {start:?} {finish:?}"
                );
                let cuts: Vec<_> = (0..partners.len())
                    .filter(|&v| v != a && v != b && distances(&adj, a, Some(v))[b].is_none())
                    .map(|v| partners[v])
                    .collect();
                assert_eq!(view.separators_between(start, finish).unwrap(), cuts);
            }
        }
    }
    assert_eq!((vertex_count, edge_count, pair_count), (456, 600, 7044));
}

#[test]
fn held_cg_has_eight_routes_and_one_internal_separator() {
    let space = DyadSpace::default();
    let cg = dyad([0, 7]);
    let view = space.holding(cg);
    let start = dyad([2, 9]);
    let finish = dyad([11, 6]);
    let paths = view.shortest_paths(start, finish).unwrap();
    assert_eq!(paths.len(), 8);
    assert!(paths.iter().all(|p| p.len() == 7));
    assert_eq!(
        view.separators_between(start, finish).unwrap(),
        [dyad([5, 10])]
    );
    for path in paths {
        for partner in path {
            let chord = space.chord(cg, partner).unwrap();
            assert!(cg.pcs().into_iter().all(|pc| chord.pcs().contains(&pc)));
        }
    }
}
