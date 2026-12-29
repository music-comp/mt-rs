use music_comp_mt::{
    quartal::quartal_root,
    quintal::{PcChord, StackKind, quintal_root},
};

// Derived from the pre-Arc04 root constructors and semitone walking. This
// module never uses HarmonicConnection or the provider's coordinate engine.
pub fn adjacent(mut pitch: i64, pcs: [u8; 4], sign: i64) -> i64 {
    loop {
        pitch = pitch.checked_add(sign).unwrap();
        if pcs.contains(&(pitch.rem_euclid(12) as u8)) {
            return pitch;
        }
    }
}

pub fn scalar(mut pitches: [i64; 4], pcs: [u8; 4], amount: i64) -> [i64; 4] {
    for _ in 0..amount.unsigned_abs() {
        pitches = pitches.map(|p| adjacent(p, pcs, amount.signum()));
    }
    pitches
}

pub fn normalized(pitches: [i64; 4]) -> [i64; 4] {
    let octave = pitches[0].div_euclid(12) * 12;
    pitches.map(|p| p - octave)
}

pub fn representative(chord: PcChord, family: StackKind, successor: usize) -> [i64; 4] {
    let root = match family {
        StackKind::Quintal => quintal_root(&chord, 3).unwrap().pitches().map(i64::from),
        StackKind::Quartal => quartal_root(&chord, 3).unwrap().pitches().map(i64::from),
    };
    normalized(scalar(root, chord.pcs(), successor as i64))
}

pub fn native_rank(family: StackKind, successor: usize) -> u8 {
    if family == StackKind::Quintal {
        successor as u8
    } else {
        ((4 - successor) % 4) as u8
    }
}

pub fn common_tone(pitches: [i64; 4], source: PcChord, target: PcChord) -> [i64; 4] {
    let from: Vec<_> = source
        .pcs()
        .into_iter()
        .filter(|p| !target.pcs().contains(p))
        .collect();
    let to: Vec<_> = target
        .pcs()
        .into_iter()
        .filter(|p| !source.pcs().contains(p))
        .collect();
    assert_eq!((from.len(), to.len()), (1, 1));
    let delta = match (to[0] + 12 - from[0]) % 12 {
        1 => 1,
        11 => -1,
        other => panic!("non-edge difference {other}"),
    };
    let mut moved = pitches;
    let slot = pitches
        .iter()
        .position(|p| p.rem_euclid(12) == i64::from(from[0]))
        .unwrap();
    moved[slot] = moved[slot].checked_add(delta).unwrap();
    assert_eq!(
        moved.iter().zip(pitches).filter(|(a, b)| **a != *b).count(),
        1
    );
    moved
}

pub fn is_edge(source: PcChord, target: PcChord) -> bool {
    let from: Vec<_> = source
        .pcs()
        .into_iter()
        .filter(|p| !target.pcs().contains(p))
        .collect();
    let to: Vec<_> = target
        .pcs()
        .into_iter()
        .filter(|p| !source.pcs().contains(p))
        .collect();
    from.len() == 1 && to.len() == 1 && [1, 11].contains(&((to[0] + 12 - from[0]) % 12))
}

// Attributed route: staged discrete-maths 0.2.0, examples/four_returns/walk.txt,
// preserved original Four Returns study. These are base chords, not replacement
// arrivals: expected sounding motion is computed slot by slot above.
pub const ROUTE: [[u8; 4]; 13] = [
    [0, 2, 7, 9],
    [0, 2, 7, 10],
    [0, 2, 8, 10],
    [0, 3, 8, 10],
    [0, 3, 8, 11],
    [0, 4, 8, 11],
    [0, 5, 8, 11],
    [0, 6, 8, 11],
    [1, 6, 8, 11],
    [0, 1, 6, 8],
    [0, 1, 6, 9],
    [0, 1, 7, 9],
    [0, 2, 7, 9],
];

pub fn play(mut pitches: [i64; 4], route: &[PcChord]) -> Vec<[i64; 4]> {
    let mut trace = vec![pitches];
    for pair in route.windows(2) {
        pitches = common_tone(pitches, pair[0], pair[1]);
        trace.push(pitches);
    }
    trace
}

use std::collections::{BTreeSet, VecDeque};

// Independent set-difference catalogue graph, BFS and cycle walks. No provider
// graph or production return/connection operation is used in this model.
#[derive(Debug)]
pub struct Tree {
    pub root: usize,
    pub parent: Vec<Option<usize>>,
    pub edges: BTreeSet<(usize, usize)>,
    pub chords: Vec<(usize, usize)>,
}
pub fn graph(chords: &[PcChord]) -> Vec<Vec<usize>> {
    let mut graph = vec![vec![]; chords.len()];
    for (a, &source) in chords.iter().enumerate() {
        for (b, &target) in chords.iter().enumerate() {
            if is_edge(source, target) {
                graph[a].push(b);
            }
        }
    }
    graph
}
pub fn tree(graph: &[Vec<usize>], root: usize) -> Tree {
    let mut parent = vec![None; graph.len()];
    let mut visited = vec![false; graph.len()];
    let mut queue = VecDeque::from([root]);
    visited[root] = true;
    let mut edges = BTreeSet::new();
    while let Some(a) = queue.pop_front() {
        for &b in &graph[a] {
            if !visited[b] {
                visited[b] = true;
                parent[b] = Some(a);
                edges.insert((a.min(b), a.max(b)));
                queue.push_back(b);
            }
        }
    }
    assert!(visited.iter().all(|b| *b));
    assert_eq!(edges.len(), graph.len() - 1);
    let mut chords = vec![];
    for (a, neighbors) in graph.iter().enumerate() {
        for &b in neighbors {
            if a < b && !edges.contains(&(a, b)) {
                chords.push((a, b));
            }
        }
    }
    Tree {
        root,
        parent,
        edges,
        chords,
    }
}
impl Tree {
    pub fn stem(&self, mut vertex: usize) -> Vec<usize> {
        let mut path = vec![vertex];
        while let Some(p) = self.parent[vertex] {
            path.push(p);
            vertex = p;
        }
        path.reverse();
        assert_eq!(path[0], self.root);
        path
    }
    pub fn walk(&self, index: usize) -> Vec<usize> {
        let (a, b) = self.chords[index];
        let mut path = self.stem(a);
        let mut tail = self.stem(b);
        tail.reverse();
        path.extend(tail);
        assert_eq!(path.first(), path.last());
        path
    }
}
pub fn signed_step(source: PcChord, target: PcChord) -> i64 {
    assert!(is_edge(source, target));
    let a = source
        .pcs()
        .into_iter()
        .find(|p| !target.pcs().contains(p))
        .unwrap();
    let b = target
        .pcs()
        .into_iter()
        .find(|p| !source.pcs().contains(p))
        .unwrap();
    if (b + 12 - a) % 12 == 1 { 1 } else { -1 }
}
pub fn signed_sum(route: &[PcChord]) -> i64 {
    route.windows(2).map(|p| signed_step(p[0], p[1])).sum()
}
pub fn rank_of(chord: PcChord, family: StackKind, pitches: [i64; 4]) -> usize {
    let target = normalized(pitches);
    (0..4)
        .find(|&r| representative(chord, family, r) == target)
        .unwrap()
}
pub fn perm_compose(after: [usize; 8], before: [usize; 8]) -> [usize; 8] {
    std::array::from_fn(|i| after[before[i]])
}
pub fn perm_inverse(map: [usize; 8]) -> [usize; 8] {
    let mut inverse = [0; 8];
    for (i, j) in map.into_iter().enumerate() {
        inverse[j] = i;
    }
    inverse
}
pub fn rotation(k: usize) -> [usize; 8] {
    std::array::from_fn(|i| (i / 4) * 4 + (i % 4 + k) % 4)
}
pub fn closure(generators: &BTreeSet<[usize; 8]>) -> BTreeSet<[usize; 8]> {
    let mut group = BTreeSet::from([rotation(0)]);
    loop {
        let prior = group.len();
        for a in group.clone() {
            for &b in generators {
                group.insert(perm_compose(a, b));
            }
        }
        if prior == group.len() {
            return group;
        }
    }
}
