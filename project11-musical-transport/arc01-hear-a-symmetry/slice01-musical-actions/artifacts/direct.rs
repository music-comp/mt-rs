use std::collections::BTreeSet;

pub fn permutations() -> Vec<[usize; 4]> {
    let mut out = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let p = [a, b, c, d];
                    if (0..4).all(|i| (i + 1..4).all(|j| p[i] != p[j])) {
                        out.push(p);
                    }
                }
            }
        }
    }
    out
}

pub fn all_sets() -> Vec<[u8; 4]> {
    let mut out = Vec::new();
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    out.push([a, b, c, d]);
                }
            }
        }
    }
    out
}

pub fn catalogue() -> Vec<[u8; 4]> {
    let permutations = permutations();
    all_sets()
        .into_iter()
        .filter(|set| {
            permutations.iter().any(|p| {
                let order = p.map(|i| set[i]);
                order
                    .windows(2)
                    .all(|w| (6..=8).contains(&((w[1] + 12 - w[0]) % 12)))
            })
        })
        .collect()
}

pub fn order(map: usize, order: [u8; 4]) -> [u8; 4] {
    let n = (map % 12) as u8;
    order.map(|x| {
        if map < 12 {
            (x + n) % 12
        } else {
            (n + 12 - x) % 12
        }
    })
}

pub fn set(map: usize, pcs: [u8; 4]) -> [u8; 4] {
    let mut image = order(map, pcs);
    image.sort();
    image
}

pub fn witnesses(from: [u8; 4], to: [u8; 4]) -> Vec<usize> {
    (0..24).filter(|&m| set(m, from) == to).collect()
}

pub fn pairing(mut pairs: [[usize; 2]; 2]) -> [[usize; 2]; 2] {
    pairs[0].sort();
    pairs[1].sort();
    pairs.sort();
    pairs
}

pub const PAIRINGS: [[[usize; 2]; 2]; 3] = [[[0, 1], [2, 3]], [[0, 2], [1, 3]], [[0, 3], [1, 2]]];

pub fn pair_image(p: [usize; 4], pairs: [[usize; 2]; 2]) -> [[usize; 2]; 2] {
    pairing(pairs.map(|pair| pair.map(|i| p[i])))
}

pub fn verify_reference() {
    let sets = catalogue();
    assert_eq!(sets.len(), 228);
    assert_eq!(all_sets().len(), 495);
    let mut count = [0; 25];
    let mut witness_total = 0;
    let mut orbit_reps = BTreeSet::new();
    for &a in &sets {
        orbit_reps.insert((0..24).map(|m| set(m, a)).min().unwrap());
        for &b in &sets {
            let n = witnesses(a, b).len();
            count[n] += 1;
            witness_total += n;
        }
    }
    assert_eq!(
        (count[0], count[1], count[2], count[4]),
        (47_592, 3_456, 864, 72)
    );
    assert_eq!(count.iter().sum::<usize>(), 51_984);
    assert_eq!(witness_total, 5_472);
    assert_eq!(orbit_reps.len(), 14);
    assert_eq!(witnesses([0, 2, 7, 9], [0, 2, 7, 9]), [0, 21]);
    let perms = permutations();
    assert_eq!(perms.len(), 24);
    let stabilizer = perms
        .iter()
        .filter(|&&p| pair_image(p, PAIRINGS[0]) == PAIRINGS[0])
        .count();
    let kernel = perms
        .iter()
        .filter(|&&p| PAIRINGS.iter().all(|&x| pair_image(p, x) == x))
        .count();
    let images: BTreeSet<_> = perms
        .iter()
        .map(|&p| PAIRINGS.map(|x| pair_image(p, x)))
        .collect();
    assert_eq!((stabilizer, kernel, images.len()), (8, 4, 6));
    println!("direct reference passed 495 sets, 228 OTH sets, 51984 pairs, 5472 witnesses, 14 orbits, multiplicities 47592/3456/864/72, S4 24/8/4/6");
}

#[allow(dead_code)]
fn main() {
    verify_reference();
}
