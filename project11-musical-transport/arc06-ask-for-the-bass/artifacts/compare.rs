//! Compare the packaged example stdout to the independent MIDI analysis.
use std::{env, fs};
type Pitches = [u8; 4];
fn notes(text: &str) -> Pitches {
    text.split_once('[')
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .map(|x| x.trim().parse().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}
fn main() {
    let args = env::args_os()
        .skip(1)
        .map(|p| fs::read_to_string(p).unwrap())
        .collect::<Vec<_>>();
    let score: Vec<_> = args[1]
        .lines()
        .filter(|line| line.contains(".."))
        .map(|line| {
            (
                line.trim()
                    .split_once("..")
                    .unwrap()
                    .0
                    .parse::<usize>()
                    .unwrap(),
                notes(line),
            )
        })
        .collect();
    let reference: Vec<_> = args[2].lines().skip(1).map(notes).collect();
    let mut phrase = None;
    let mut performed = Vec::new();
    let mut replay = Vec::new();
    let mut lengths = vec![];
    for line in args[0].lines() {
        if let Some(s) = line.strip_prefix("Phrase ") {
            phrase = Some(s.split_once(':').unwrap().0.parse::<usize>().unwrap());
        }
        if let Some(s) = line.trim().strip_prefix("beat ") {
            let i = phrase.unwrap() - 1;
            let beat = s
                .split_once(':')
                .unwrap()
                .0
                .trim()
                .parse::<usize>()
                .unwrap();
            performed.push(([0, 17, 36][i] + beat, notes(line)));
        }
        if line.starts_with("Reference ") && !line.starts_with("Reference lap") {
            replay.push(notes(line));
        }
        if line.starts_with("Returned shortest ") {
            let path: Vec<Pitches> = line
                .split_once("[[")
                .unwrap()
                .1
                .trim_end_matches(']')
                .split("], [")
                .map(|v| notes(&format!("[{v}]")))
                .collect();
            lengths.push(path.len() - 1);
            println!(
                "{}-edge search equals the corresponding Four Returns prefix: {}",
                path.len() - 1,
                reference[..path.len()] == path
            );
            for w in path.windows(2) {
                assert!(w[1].iter().zip(w[0]).all(|(&x, y)| x >= y));
                assert_eq!(w[1].iter().zip(w[0]).map(|(&x, y)| x - y).sum::<u8>(), 1);
            }
            assert_eq!(path[0], reference[0]);
            assert_eq!(path.last().unwrap(), &reference[path.len() - 1]);
        }
    }
    assert_eq!(lengths, [12, 48]);
    assert_eq!(replay.len(), 49);
    assert_eq!(replay, reference);
    assert_eq!(performed.len(), 40);
    assert_eq!(performed, score);
    println!("49 reference tuples and 40 printed stops with onset times match");
}
