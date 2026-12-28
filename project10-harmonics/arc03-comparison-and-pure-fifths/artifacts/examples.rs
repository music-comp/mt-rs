//! Run and independently parse the examples from the actual unpacked library.
//! Usage: examples REPLAY_ROOT
use std::{env, fs, path::PathBuf, process::Command};

fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a:.15} != {b:.15}");
}

fn periodic(text: &str) {
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    for (line, (target, selected, label, period)) in lines
        .iter()
        .zip([(76.0_f64, 75.0_f64, "fifth", -1), (180.0, 200.0, "root", 1)])
    {
        let cells: Vec<_> = line.split(", ").collect();
        assert_eq!(cells.len(), 2);
        let values: Vec<_> = cells[0].split_whitespace().collect();
        assert_eq!(values[1], "Hz");
        assert_eq!(values[2], "->");
        assert_eq!(values[4], "Hz");
        assert_eq!(values[0].parse::<f64>().unwrap(), target);
        assert_eq!(values[3].parse::<f64>().unwrap(), selected);
        let (registration,residual)=cells[1].split_once(" (").unwrap();
        assert_eq!(registration, format!("{label} period {period}"));
        let cents: f64 = residual
            .strip_suffix(" cents)")
            .unwrap()
            .parse()
            .unwrap();
        close(cents, 1200.0 * (target / selected).log2(), 0.000000501);
    }
}

fn fifths(text: &str) {
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 5);
    let c3 = 440.0 * 2_f64.powf(-21.0 / 12.0);
    for (step, (line, (n, ratio, note))) in lines
        .iter()
        .take(4)
        .zip([
            (1, "1/1", "C3"),
            (3, "3/2", "G3"),
            (9, "9/4", "D4"),
            (27, "27/8", "A4"),
        ])
        .enumerate()
    {
        let cells: Vec<_> = line.split(", ").collect();
        assert_eq!(cells.len(), 6);
        assert_eq!(
            cells[0].split_whitespace().collect::<Vec<_>>(),
            ["partial", &n.to_string()]
        );
        assert_eq!(cells[1], format!("octave shift {:+}", -(step as i32)));
        assert_eq!(cells[2], ratio);
        assert_eq!(cells[3], note);
        let frequency: f64 = cells[4].strip_suffix(" Hz").unwrap().parse().unwrap();
        let cents: f64 = cells[5].strip_suffix(" cents").unwrap().parse().unwrap();
        close(
            frequency,
            c3 * (n as f64) / 2_f64.powi(step as i32),
            0.000000501,
        );
        close(
            cents,
            step as f64 * 1200.0 * (1.5_f64.log2() - 7.0 / 12.0),
            0.000000501,
        );
    }
    assert_eq!(
        lines[4],
        "27/16 is the octave-reduced A3; 27/8 retains the rising stack at A4."
    );
}

fn main() {
    let root = PathBuf::from(env::args().nth(1).expect("replay root"))
        .canonicalize()
        .unwrap();
    let pkg = root.join("dist/music-comp-mt-0.8.0");
    for release in [false, true] {
        for name in ["periodic_harmonics", "pure_fifths"] {
            let mut command = Command::new("cargo");
            command
                .current_dir(&pkg)
                .env("CARGO_TARGET_DIR", root.join("target"))
                .args(["run", "--locked", "--offline", "--example", name]);
            if release {
                command.arg("--release");
            }
            let output = command.output().unwrap();
            assert!(
                output.status.success(),
                "{command:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let text = String::from_utf8(output.stdout).unwrap();
            if name == "periodic_harmonics" {
                periodic(&text);
            } else {
                fifths(&text);
            }
            let profile = if release { "release" } else { "debug" };
            fs::write(root.join(format!("{name}-{profile}.txt")), &text).unwrap();
            println!("independently parsed packaged {name} ({profile}) passed:\n{text}");
        }
    }
}
