//! Portable prior-CLI comparison, adapted from Arc02 independent review.
//! Arc03's Arc02 baseline already includes harmonics, so help must match exactly.
//! Usage: legacy-cli BASELINE_BINARY CANDIDATE_BINARY
use std::{env, process::Command};
fn main() {
    let args = env::args().collect::<Vec<_>>();
    let cases: &[&[&str]] = &[
        &["--version"],
        &["--help"],
        &["scale", "C major"],
        &["chord", "C"],
        &["oth", "identify", "C3", "G3", "D4", "A4"],
        &["oth", "identify", "--midi", "50", "57", "67", "72"],
        &["oth", "identify", "--dyads", "E", "B", "C", "G"],
        &["oth", "export"],
        &[
            "oth",
            "geodesic-distribution",
            "--from",
            "C,G,D,A",
            "--format",
            "json",
        ],
    ];
    for argv in cases {
        let old = Command::new(&args[1]).args(*argv).output().unwrap();
        let new = Command::new(&args[2]).args(*argv).output().unwrap();
        assert!(old.status.success(), "baseline {argv:?}");
        assert_eq!(old.status, new.status);
        assert_eq!(old.stderr, new.stderr);
        assert_eq!(old.stdout, new.stdout, "{argv:?}");
        println!(
            "Arc02 installed CLI parity {argv:?}: {} stdout bytes",
            new.stdout.len()
        );
    }
}
