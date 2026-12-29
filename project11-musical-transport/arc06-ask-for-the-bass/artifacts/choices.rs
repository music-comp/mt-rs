//! Count every shortest common-tone ascent without constructing the routes.
//! Supply the original Four Returns catalogue.txt as the first argument.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
type Quartet = [u8; 4];
fn set(v: Quartet) -> Quartet {
    let mut c = v.map(|k| k % 12);
    c.sort_unstable();
    c
}
fn counts(
    catalogue: &BTreeSet<Quartet>,
    from: Quartet,
    to: Quartet,
) -> Vec<BTreeMap<Quartet, u128>> {
    let mut levels = vec![BTreeMap::from([(from, 1u128)])];
    let steps: usize = from.iter().zip(to).map(|(x, y)| usize::from(y - x)).sum();
    for _ in 0..steps {
        let mut next = BTreeMap::new();
        for (&at, &n) in levels.last().unwrap() {
            for part in 0..4 {
                if at[part] == to[part] {
                    continue;
                }
                let mut new = at;
                new[part] += 1;
                if catalogue.contains(&set(new)) {
                    *next.entry(new).or_default() += n;
                }
            }
        }
        levels.push(next);
    }
    assert_eq!(levels.last().unwrap().len(), 1);
    levels
}
fn main() {
    let catalogue: BTreeSet<Quartet> = fs::read_to_string(env::args_os().nth(1).unwrap())
        .unwrap()
        .lines()
        .map(|l| {
            l.split_whitespace()
                .take(4)
                .map(|x| x.parse::<u8>().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!(catalogue.len(), 228);
    let start = [48, 55, 62, 69];
    let goal = [50, 57, 67, 72];
    let first = counts(&catalogue, start, goal);
    let mut mid = BTreeMap::new();
    for (&v, &ways_in) in &first[6] {
        let out = counts(&catalogue, v, goal);
        let ways_out = out.last().unwrap()[&goal];
        mid.insert(v, ways_in * ways_out);
    }
    assert_eq!(mid.values().sum::<u128>(), first[12][&goal]);
    println!(
        "Shortest successor paths {} via {} halfway tuples",
        first[12][&goal],
        mid.len()
    );
    for (v, n) in mid {
        println!("{v:?} {n}");
    }
    for (laps, end) in (1..).zip([goal, [55, 60, 69, 74], [57, 62, 72, 79], [60, 67, 74, 81]]) {
        let all = counts(&catalogue, start, end);
        let one_lap = first[12][&goal];
        println!(
            "{} edges, {} total, {} through all prescribed lap seams",
            all.len() - 1,
            all.last().unwrap()[&end],
            one_lap.pow(laps)
        );
    }
}
