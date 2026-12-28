use std::process::{Command, Output};

use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions};
use serde_json::{json, Value};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mt"))
        .arg("harmonics")
        .args(args)
        .output()
        .unwrap()
}

fn success(args: &[&str]) -> String {
    let output = run(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout).unwrap()
}

fn json_output(args: &[&str]) -> Value {
    serde_json::from_str(&success(args)).unwrap()
}

#[test]
fn table_and_markdown_snapshots() {
    assert_eq!(
        success(&["A2", "--max-partial", "3"]),
        concat!(
            "Partial  Frequency (Hz)  Note  MIDI  Cents\n",
            "      1         110.000  A     A2     0.00\n",
            "      2         220.000  A     A3     0.00\n",
            "      3         330.000  E     E4    +1.96\n",
        )
    );
    assert_eq!(
        success(&["A2", "--max-partial", "3", "--format", "md"]),
        concat!(
            "| Partial | Frequency (Hz) | Note | MIDI | Cents |\n",
            "| ---: | ---: | :--- | :--- | ---: |\n",
            "| 1 | 110.000 | A | A2 | 0.00 |\n",
            "| 2 | 220.000 | A | A3 | 0.00 |\n",
            "| 3 | 330.000 | E | E4 | +1.96 |\n",
        )
    );
    assert_eq!(
        success(&["C2", "--max-partial", "16"]),
        concat!(
            "Partial  Frequency (Hz)  Note  MIDI  Cents\n",
            "      1          65.406  C     C2     0.00\n",
            "      2         130.813  C     C3     0.00\n",
            "      3         196.219  G     G3    +1.96\n",
            "      4         261.626  C     C4     0.00\n",
            "      5         327.032  E     E4   -13.69\n",
            "      6         392.438  G     G4    +1.96\n",
            "      7         457.845  A♯    A♯4  -31.17\n",
            "      8         523.251  C     C5     0.00\n",
            "      9         588.658  D     D5    +3.91\n",
            "     10         654.064  E     E5   -13.69\n",
            "     11         719.470  F♯    F♯5  -48.68\n",
            "     12         784.877  G     G5    +1.96\n",
            "     13         850.283  G♯    G♯5  +40.53\n",
            "     14         915.689  A♯    A♯5  -31.17\n",
            "     15         981.096  B     B5   -11.73\n",
            "     16        1046.502  C     C6     0.00\n",
        )
    );
    assert_eq!(
        success(&["C2", "--max-partial", "16", "--format", "md"]),
        concat!(
            "| Partial | Frequency (Hz) | Note | MIDI | Cents |\n",
            "| ---: | ---: | :--- | :--- | ---: |\n",
            "| 1 | 65.406 | C | C2 | 0.00 |\n",
            "| 2 | 130.813 | C | C3 | 0.00 |\n",
            "| 3 | 196.219 | G | G3 | +1.96 |\n",
            "| 4 | 261.626 | C | C4 | 0.00 |\n",
            "| 5 | 327.032 | E | E4 | -13.69 |\n",
            "| 6 | 392.438 | G | G4 | +1.96 |\n",
            "| 7 | 457.845 | A♯ | A♯4 | -31.17 |\n",
            "| 8 | 523.251 | C | C5 | 0.00 |\n",
            "| 9 | 588.658 | D | D5 | +3.91 |\n",
            "| 10 | 654.064 | E | E5 | -13.69 |\n",
            "| 11 | 719.470 | F♯ | F♯5 | -48.68 |\n",
            "| 12 | 784.877 | G | G5 | +1.96 |\n",
            "| 13 | 850.283 | G♯ | G♯5 | +40.53 |\n",
            "| 14 | 915.689 | A♯ | A♯5 | -31.17 |\n",
            "| 15 | 981.096 | B | B5 | -11.73 |\n",
            "| 16 | 1046.502 | C | C6 | 0.00 |\n",
        )
    );
    assert_eq!(success(&["--frequency", "256", "--max-partial", "1", "--format", "md"]),
        "| Partial | Frequency (Hz) | Note | MIDI | Cents |\n| ---: | ---: | :--- | :--- | ---: |\n| 1 | 256.000 | C | C4 | -37.63 |\n");
    let disabled = success(&[
        "A4",
        "--reference-pitch",
        "415",
        "--max-partial",
        "1",
        "--format",
        "md",
    ]);
    assert_eq!(disabled, "| Partial | Frequency (Hz) | Note | Cents |\n| ---: | ---: | :--- | ---: |\n| 1 | 415.000 | A | 0.00 |\n");
    assert!(success(&["C-2", "--max-partial", "1"]).contains("—"));
    let near = (440.0_f64 * 2.0_f64.powf(-0.001 / 1200.0)).to_string();
    let rounded = success(&["--frequency", &near, "--max-partial", "1"]);
    assert!(rounded.ends_with("  0.00\n"));
    assert!(!rounded.contains("-0.00"));
}

#[test]
fn json_matches_the_library_and_schema() {
    let one = json_output(&["A2", "--max-partial", "1", "--format", "json"]);
    assert_eq!(
        one,
        json!({
            "metadata": {"schema_version":1,"fundamental":{"name":"A","octave":2,"frequency_hz":110.0},
            "tuning":{"reference_note":"A4","reference_frequency_hz":440.0,"temperament":"12-edo"},
            "max_partial":1,"midi_included":true},
            "series":[{"partial":1,"frequency_hz":110.0,"reduced_ratio":{"numerator":1,"denominator":1},
            "note":{"name":"A","octave":2,"frequency_hz":110.0},
            "midi":{"number":45,"name":"A2","deviation_cents":0.0},"deviation_cents":0.0}]
        })
    );
    let options = HarmonicOptions {
        max_partial: 16,
        reference_pitch: 415.0,
        with_midi: true,
    };
    let expected =
        serde_json::to_string_pretty(&HarmonicAnalysis::from_frequency(110.0, options).unwrap())
            .unwrap();
    assert_eq!(
        success(&[
            "--frequency",
            "110",
            "--reference-pitch",
            "415",
            "--with-midi",
            "--format",
            "json"
        ]),
        format!("{expected}\n")
    );
    let forced = json_output(&[
        "A4",
        "--reference-pitch",
        "415",
        "--with-midi",
        "--max-partial",
        "1",
        "--format",
        "json",
    ]);
    assert_eq!(forced["series"][0]["midi"]["number"], 68);
    assert_eq!(forced["series"][0]["midi"]["name"], "G♯4");
    let cents = forced["series"][0]["midi"]["deviation_cents"]
        .as_f64()
        .unwrap();
    assert!((cents + 1.270624748447).abs() < 1e-8);
    let disabled = json_output(&[
        "C♭4",
        "--reference-pitch",
        "415",
        "--max-partial",
        "1",
        "--format",
        "json",
    ]);
    assert_eq!(disabled["metadata"]["fundamental"]["name"], "C♭");
    assert!(disabled["series"][0].get("midi").is_none());
    let outside = json_output(&["C-2", "--max-partial", "1", "--format", "json"]);
    assert!(outside["series"][0].get("midi").unwrap().is_null());
    for (name, hz) in [("A2", 103.75), ("A3", 207.5)] {
        let data = json_output(&[
            name,
            "--reference-pitch",
            "415",
            "--max-partial",
            "1",
            "--format",
            "json",
        ]);
        assert_eq!(data["metadata"]["fundamental"]["frequency_hz"], hz);
    }
}

#[test]
fn invalid_requests_and_upper_bound() {
    for args in [
        vec![],
        vec!["A"],
        vec!["H4"],
        vec!["A4", "B4"],
        vec!["A4", "--frequency", "440"],
        vec!["--frequency", "0"],
        vec!["--frequency", "NaN"],
        vec!["--frequency", "inf"],
        vec!["A4", "--reference-pitch", "0"],
        vec!["A4", "--temperament", "just"],
        vec!["A4", "--format", "xml"],
        vec!["A4", "--max-partial", "0"],
        vec!["A4", "--max-partial", "65537"],
        vec!["--frequency", "1e308", "--max-partial", "2"],
    ] {
        let output = run(&args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
    let large = success(&["A2", "--max-partial", "65536"]);
    assert_eq!(large.lines().count(), 65537);
    assert!(success(&["--help"]).contains("--reference-pitch"));
}

#[cfg(unix)]
#[test]
fn output_failure_and_broken_pipe() {
    use std::process::Stdio;

    let mut child = Command::new(env!("CARGO_BIN_EXE_mt"))
        .args(["harmonics", "A2", "--max-partial", "65536"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let closed = child.wait_with_output().unwrap();
    assert!(closed.status.success());
    assert!(closed.stderr.is_empty());
}
