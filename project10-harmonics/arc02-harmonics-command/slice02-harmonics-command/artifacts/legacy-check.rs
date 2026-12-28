//! Compare the two installed commands, then run the public series under each
//! feature combination in a disposable workspace prepared by replay.rs.
//! Pass the baseline and candidate consumer output directories.
use std::{env, path::Path, process::Command};
fn main() {
    let args: Vec<_> = env::args().collect();
    let base = Path::new(&args[1]);
    let new = Path::new(&args[2]);
    let cases: &[&[&str]] = &[
        &["oth", "--help"],
        &["scale", "C major"],
        &["chord", "C"],
        &["oth", "identify", "C3", "G3", "D4", "A4"],
        &["oth", "identify", "--midi", "50", "57", "67", "72"],
        &["oth", "identify", "--dyads", "E", "B", "C", "G"],
        &["oth", "identify", "--midi", "50,57,67,72"],
        &["oth", "name", "C<5>/G"],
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
        let run = |out: &Path| {
            Command::new(out.join("installed/bin/mt"))
                .args(*argv)
                .output()
                .unwrap()
        };
        let reference = run(base);
        assert!(
            reference.status.success(),
            "{argv:?}: {}",
            String::from_utf8_lossy(&reference.stderr)
        );
        let got = run(new);
        assert!(got == reference, "{argv:?} changed");
        println!("{argv:?} reproduced {} bytes", got.stdout.len());
    }
    for features in ["default", "", "midi", "serde", "midi,serde"] {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(new.join("source"))
            .env("CARGO_TARGET_DIR", new.join("target"))
            .args(["test", "--offline", "--locked", "-p", "music-comp-mt"]);
        if features != "default" {
            cmd.arg("--no-default-features");
        }
        if !features.is_empty() && features != "default" {
            cmd.args(["--features", features]);
        }
        println!("RUN {cmd:?}");
        assert!(cmd.status().unwrap().success());
    }
}
