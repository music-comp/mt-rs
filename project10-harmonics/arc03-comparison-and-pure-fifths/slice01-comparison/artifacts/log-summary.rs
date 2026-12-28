//! Count actual successful native test executions without estimating from source.
use std::{env,fs};
fn main() {
    for path in env::args().skip(1) {
        let text=fs::read_to_string(&path).unwrap();
        assert!(!text.contains("test result: FAILED"),"failure in {path}");
        let counts:Vec<usize>=text.lines().filter(|line|line.starts_with("test result: ok. "))
            .map(|line|line.split_whitespace().nth(3).unwrap().parse().unwrap()).collect();
        println!("{path}: {} successful suite summaries; {} native test executions",counts.len(),counts.iter().sum::<usize>());
        for line in text.lines().filter(|l|l.starts_with("effective ")||l.starts_with("source ")||l.starts_with("OK ")) {println!("{line}");}
    }
}
