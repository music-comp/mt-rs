use music_comp_mt::{
    quartal::quartal_root,
    quintal::{PcChord, StackKind, quintal_root},
};
use std::collections::{BTreeMap, VecDeque};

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
pub fn normalized(p: [i64; 4]) -> [i64; 4] {
    let n = i128::from(p[0]).div_euclid(12) * 12;
    p.map(|v| i64::try_from(i128::from(v) - n).unwrap())
}
pub fn scalar(mut p: [i64; 4], chord: PcChord, amount: i64) -> [i64; 4] {
    for _ in 0..amount.unsigned_abs() {
        p = p.map(|mut n| {
            loop {
                n += amount.signum();
                if chord.pcs().contains(&(n.rem_euclid(12) as u8)) {
                    return n;
                }
            }
        });
    }
    p
}
pub fn representative(chord: PcChord, family: StackKind, successor: usize) -> [i64; 4] {
    let p = match family {
        StackKind::Quintal => quintal_root(&chord, 3).unwrap().pitches().map(i64::from),
        StackKind::Quartal => quartal_root(&chord, 3).unwrap().pitches().map(i64::from),
    };
    normalized(scalar(p, chord, successor as i64))
}
pub fn sign(a: PcChord, b: PcChord) -> Option<i64> {
    let from: Vec<_> = a
        .pcs()
        .into_iter()
        .filter(|n| !b.pcs().contains(n))
        .collect();
    let to: Vec<_> = b
        .pcs()
        .into_iter()
        .filter(|n| !a.pcs().contains(n))
        .collect();
    if from.len() != 1 || to.len() != 1 {
        return None;
    }
    match (to[0] + 12 - from[0]) % 12 {
        1 => Some(1),
        11 => Some(-1),
        _ => None,
    }
}
pub fn common(p: [i64; 4], a: PcChord, b: PcChord) -> [i64; 4] {
    let mut out = p;
    let i = p
        .iter()
        .position(|n| !b.pcs().contains(&(n.rem_euclid(12) as u8)))
        .unwrap();
    out[i] += sign(a, b).unwrap();
    out
}
pub fn play(mut p: [i64; 4], route: &[PcChord]) -> Vec<[i64; 4]> {
    let mut out = vec![p];
    for pair in route.windows(2) {
        p = common(p, pair[0], pair[1]);
        out.push(p)
    }
    out
}
#[derive(Debug, Clone, Copy)]
pub struct Policy {
    pub direction: i64,
    pub bounds: Option<(i64, i64)>,
    pub finite: bool,
    pub fixed: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Found(Vec<(usize, [i64; 4])>),
    Unreachable,
    Limit,
}
pub struct Model {
    pub chords: Vec<PcChord>,
    pub graph: Vec<Vec<usize>>,
}
impl Model {
    pub fn new(chords: &[PcChord]) -> Self {
        let graph = chords
            .iter()
            .map(|&a| {
                chords
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &b)| sign(a, b).map(|_| i))
                    .collect()
            })
            .collect::<Vec<Vec<_>>>();
        assert_eq!(graph.iter().map(Vec::len).sum::<usize>(), 1200);
        Self {
            chords: chords.to_vec(),
            graph,
        }
    }
    pub fn index(&self, p: [i64; 4]) -> usize {
        self.chords
            .iter()
            .position(|c| {
                c.pcs()
                    .iter()
                    .all(|&pc| p.iter().any(|n| n.rem_euclid(12) == i64::from(pc)))
            })
            .unwrap()
    }
    pub fn next(
        &self,
        state: (usize, [i64; 4]),
        target: usize,
        family: StackKind,
        policy: Policy,
    ) -> Option<(usize, [i64; 4])> {
        let (source, p) = state;
        let step = sign(self.chords[source], self.chords[target]).unwrap();
        if policy.direction != 0 && step != policy.direction {
            return None;
        }
        let mut q = if policy.fixed {
            let rank = (0..4)
                .find(|&r| representative(self.chords[source], family, r) == normalized(p))
                .unwrap();
            let offset = i128::from(p[0]).div_euclid(12) * 12;
            let normalized = representative(self.chords[target], family, rank);
            let mut next = [0; 4];
            for i in 0..4 {
                next[i] = i64::try_from(i128::from(normalized[i]) + offset).ok()?
            }
            next
        } else {
            let mut next = p;
            let i = p
                .iter()
                .position(|n| {
                    !self.chords[target]
                        .pcs()
                        .contains(&(n.rem_euclid(12) as u8))
                })
                .unwrap();
            next[i] = next[i].checked_add(step)?;
            next
        };
        if policy.finite {
            q = normalized(q)
        }
        if policy
            .bounds
            .is_some_and(|(lo, hi)| q.iter().any(|&n| n < lo || n > hi))
        {
            return None;
        }
        Some((target, q))
    }
    pub fn search(
        &self,
        start: [i64; 4],
        goal: [i64; 4],
        family: StackKind,
        policy: Policy,
        limit: usize,
    ) -> Answer {
        let (start, goal) = if policy.finite {
            (normalized(start), normalized(goal))
        } else {
            (start, goal)
        };
        let first = (self.index(start), start);
        let last = (self.index(goal), goal);
        if limit == 0 {
            return Answer::Limit;
        }
        if first == last {
            return Answer::Found(vec![first]);
        }
        let mut nodes = vec![(first, None)];
        let mut ids = BTreeMap::from([(first, 0)]);
        let mut queue = VecDeque::from([0]);
        while let Some(id) = queue.pop_front() {
            let state = nodes[id].0;
            for &to in &self.graph[state.0] {
                let Some(next) = self.next(state, to, family, policy) else {
                    continue;
                };
                if ids.contains_key(&next) {
                    continue;
                }
                if nodes.len() == limit {
                    return Answer::Limit;
                }
                let index = nodes.len();
                ids.insert(next, index);
                nodes.push((next, Some(id)));
                if next == last {
                    let mut result = vec![];
                    let mut current = Some(index);
                    while let Some(i) = current {
                        result.push(nodes[i].0);
                        current = nodes[i].1
                    }
                    result.reverse();
                    return Answer::Found(result);
                }
                queue.push_back(index);
            }
        }
        Answer::Unreachable
    }
    pub fn domain(
        &self,
        start: [i64; 4],
        family: StackKind,
        policy: Policy,
    ) -> Vec<([i64; 4], usize, u64)> {
        let start = if policy.finite {
            normalized(start)
        } else {
            start
        };
        let key = (self.index(start), start);
        let mut ids = BTreeMap::from([(key, 0)]);
        let mut nodes = vec![(key, 0usize, 1u64)];
        let mut queue = VecDeque::from([0]);
        while let Some(id) = queue.pop_front() {
            let (state, distance, ways) = nodes[id];
            for &target in &self.graph[state.0] {
                let Some(next) = self.next(state, target, family, policy) else {
                    continue;
                };
                if let Some(&i) = ids.get(&next) {
                    if nodes[i].1 == distance + 1 {
                        nodes[i].2 = nodes[i].2.saturating_add(ways)
                    }
                    continue;
                }
                let index = nodes.len();
                ids.insert(next, index);
                nodes.push((next, distance + 1, ways));
                queue.push_back(index);
            }
        }
        nodes.into_iter().map(|((_, p), d, w)| (p, d, w)).collect()
    }
}
