//! Independent installed-command contract. Usage: c-probe /absolute/path/to/mt
use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions, MAX_PARTIALS};
use serde_json::Value;
use std::{
    env,
    io::{ErrorKind, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::Path,
    process::{Command, Output, Stdio},
};

fn success(binary: &Path, arguments: &[&str]) -> Output {
    let output = Command::new(binary).args(arguments).output().unwrap();
    assert!(
        output.status.success(),
        "{arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty(), "success stderr {arguments:?}");
    output
}
fn text(binary: &Path, arguments: &[&str]) -> String {
    String::from_utf8(success(binary, arguments).stdout).unwrap()
}
fn options(reference_pitch: f64, with_midi: bool, max_partial: u32) -> HarmonicOptions {
    HarmonicOptions {
        reference_pitch,
        with_midi,
        max_partial,
    }
}
fn json(binary: &Path, arguments: &[&str], expected: HarmonicAnalysis) {
    let mut arguments = arguments.to_vec();
    arguments.extend(["--format", "json"]);
    let output = success(binary, &arguments);
    let parsed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        parsed,
        serde_json::to_value(expected).unwrap(),
        "JSON/library boundary {arguments:?}"
    );
    assert_eq!(parsed.as_object().unwrap().len(), 2);
    assert_eq!(parsed["metadata"]["schema_version"], 1);
}
fn json_contract(binary: &Path) {
    for (name, reference, midi, count) in [
        ("A2", 440.0, false, 1),
        ("A2", 440.0, false, 7),
        ("C2", 440.0, false, 13),
        ("A4", 415.0, true, 1),
        ("C-2", 440.0, false, 1),
        ("B#3", 440.0, false, 1),
        ("C♭4", 440.0, false, 1),
        ("F♯-1", 440.0, false, 1),
    ] {
        let reference_text = reference.to_string();
        let count_text = count.to_string();
        let mut args = vec![
            "harmonics",
            name,
            "--reference-pitch",
            &reference_text,
            "--max-partial",
            &count_text,
        ];
        if midi {
            args.push("--with-midi");
        }
        json(
            binary,
            &args,
            HarmonicAnalysis::from_note(name, options(reference, midi, count)).unwrap(),
        );
    }
    for (hz, reference, midi) in [
        (256.0, 440.0, false),
        (110.0, 415.0, false),
        (110.0, 415.0, true),
        (110.00000000000003, 440.0, false),
    ] {
        let frequency_text = hz.to_string();
        let reference_text = reference.to_string();
        let mut args = vec![
            "harmonics",
            "--frequency",
            &frequency_text,
            "--reference-pitch",
            &reference_text,
            "--max-partial",
            "3",
        ];
        if midi {
            args.push("--with-midi");
        }
        json(
            binary,
            &args,
            HarmonicAnalysis::from_frequency(hz, options(reference, midi, 3)).unwrap(),
        );
    }
    println!("S2 pass: installed JSON is exactly the public semantic result across 12 cases, with precise float parsing");
}
fn rows<'a>(output: &'a str) -> Vec<Vec<&'a str>> {
    output
        .lines()
        .skip(1)
        .map(|line| line.split_whitespace().collect())
        .collect()
}
fn markdown<'a>(output: &'a str) -> Vec<Vec<&'a str>> {
    let lines = output.lines().collect::<Vec<_>>();
    assert!(lines.len() >= 3);
    let split = |line: &'a str| {
        line.strip_prefix('|')
            .unwrap()
            .strip_suffix('|')
            .unwrap()
            .split('|')
            .map(str::trim)
            .collect::<Vec<_>>()
    };
    let headings = split(lines[0]);
    assert_eq!(headings[0], "Partial");
    assert_eq!(headings[1], "Frequency (Hz)");
    let separators = split(lines[1]);
    assert_eq!(separators.len(), headings.len());
    for separator in separators {
        assert!(separator.chars().filter(|c| *c == '-').count() >= 3);
        assert!(separator.chars().all(|c| c == '-' || c == ':'));
    }
    lines.into_iter().skip(2).map(split).collect()
}
fn text_contract(binary: &Path) {
    let a2 = text(binary, &["harmonics", "A2", "--max-partial", "3"]);
    assert_eq!(a2, "Partial  Frequency (Hz)  Note  MIDI  Cents\n      1         110.000  A     A2     0.00\n      2         220.000  A     A3     0.00\n      3         330.000  E     E4    +1.96\n");
    let c2 = text(binary, &["harmonics", "C2", "--max-partial", "13"]);
    let expected = vec![
        vec!["1", "65.406", "C", "C2", "0.00"],
        vec!["2", "130.813", "C", "C3", "0.00"],
        vec!["3", "196.219", "G", "G3", "+1.96"],
        vec!["4", "261.626", "C", "C4", "0.00"],
        vec!["5", "327.032", "E", "E4", "-13.69"],
        vec!["6", "392.438", "G", "G4", "+1.96"],
        vec!["7", "457.845", "A♯", "A♯4", "-31.17"],
        vec!["8", "523.251", "C", "C5", "0.00"],
        vec!["9", "588.658", "D", "D5", "+3.91"],
        vec!["10", "654.064", "E", "E5", "-13.69"],
        vec!["11", "719.470", "F♯", "F♯5", "-48.68"],
        vec!["12", "784.877", "G", "G5", "+1.96"],
        vec!["13", "850.283", "G♯", "G♯5", "+40.53"],
    ];
    assert_eq!(rows(&c2), expected);
    let md = text(
        binary,
        &["harmonics", "C2", "--max-partial", "13", "--format", "md"],
    );
    assert_eq!(markdown(&md), expected);
    let disabled = text(
        binary,
        &[
            "harmonics",
            "A4",
            "--reference-pitch",
            "415",
            "--max-partial",
            "1",
        ],
    );
    assert!(!disabled.lines().next().unwrap().contains("MIDI"));
    assert_eq!(rows(&disabled), vec![vec!["1", "415.000", "A", "0.00"]]);
    let disabled_md = text(
        binary,
        &[
            "harmonics",
            "A4",
            "--reference-pitch",
            "415",
            "--max-partial",
            "1",
            "--format",
            "md",
        ],
    );
    assert!(!disabled_md.lines().next().unwrap().contains("MIDI"));
    assert_eq!(
        markdown(&disabled_md),
        vec![vec!["1", "415.000", "A", "0.00"]]
    );
    let unavailable = text(binary, &["harmonics", "C-2", "--max-partial", "1"]);
    assert_eq!(
        rows(&unavailable),
        vec![vec!["1", "4.088", "C", "—", "0.00"]]
    );
    let forced = text(
        binary,
        &[
            "harmonics",
            "A4",
            "--reference-pitch",
            "415",
            "--with-midi",
            "--max-partial",
            "1",
        ],
    );
    assert_eq!(
        rows(&forced),
        vec![vec!["1", "415.000", "A", "G♯4", "0.00"]]
    );
    for (cents, expected) in [
        (-0.004, "0.00"),
        (0.004, "0.00"),
        (-0.006, "-0.01"),
        (0.006, "+0.01"),
    ] {
        let hz = (440.0 * 2_f64.powf(cents / 1200.0)).to_string();
        for format in ["table", "md"] {
            let output = text(
                binary,
                &[
                    "harmonics",
                    "--frequency",
                    &hz,
                    "--max-partial",
                    "1",
                    "--format",
                    format,
                ],
            );
            assert!(!output.contains("-0.00") && !output.contains("+0.00"));
            let actual = if format == "table" {
                rows(&output)
            } else {
                markdown(&output)
            };
            assert_eq!(actual[0].last(), Some(&expected));
        }
    }
    println!("S3 pass: exact A2 table, C2 through partial13, real Markdown, MIDI policies and sign after rounding");
}
fn input_contract(binary: &Path) {
    let help = text(binary, &["harmonics", "--help"]);
    for flag in [
        "--frequency",
        "--max-partial",
        "--reference-pitch",
        "--temperament",
        "--with-midi",
        "--format",
        "12-edo",
        "16",
        "440",
    ] {
        assert!(help.contains(flag), "missing help {flag}");
    }
    assert!(text(binary, &["--help"]).contains("harmonics"));
    let default = text(binary, &["harmonics", "A2"]);
    let explicit = text(
        binary,
        &[
            "harmonics",
            "A2",
            "--max-partial",
            "16",
            "--reference-pitch",
            "440",
            "--temperament",
            "12-edo",
            "--format",
            "table",
        ],
    );
    assert_eq!(default, explicit);
    assert_eq!(default, text(binary, &["harmonics", "A2", "--with-midi"]));
    for arguments in [
        vec!["harmonics"],
        vec!["harmonics", "A2", "--frequency", "110"],
        vec!["harmonics", "A2", "A3"],
        vec!["harmonics", "A"],
        vec!["harmonics", "A2junk"],
        vec!["harmonics", "C32767"],
        vec!["harmonics", "C-32768"],
        vec!["harmonics", "A2", "--format", "csv"],
        vec!["harmonics", "A2", "--temperament", "31-edo"],
        vec!["harmonics", "A2", "--max-partial", "0"],
        vec!["harmonics", "A2", "--max-partial", "65537"],
        vec!["harmonics", "A2", "--max-partial", "4294967296"],
        vec![
            "harmonics",
            "--frequency",
            "1.7976931348623157e308",
            "--max-partial",
            "2",
        ],
        vec!["harmonics", "A2", "--unknown"],
    ] {
        failure(binary, &arguments);
    }
    for bad in ["0", "-0", "-1", "NaN", "inf", "-inf", "1e309", "garbage"] {
        failure(binary, &["harmonics", "--frequency", bad]);
        failure(binary, &["harmonics", "A2", "--reference-pitch", bad]);
    }
    let count = MAX_PARTIALS.to_string();
    let maximum = text(binary, &["harmonics", "A2", "--max-partial", &count]);
    assert_eq!(maximum.lines().count(), MAX_PARTIALS as usize + 1);
    assert_eq!(
        maximum
            .lines()
            .last()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>(),
        vec!["65536", "7208960.000", "A", "—", "0.00"]
    );
    println!("S1 pass: help/defaults, exact input exclusivity, malformed values, upper count and no truncation");
}
fn failure(binary: &Path, arguments: &[&str]) {
    let output = Command::new(binary).args(arguments).output().unwrap();
    assert!(!output.status.success(), "accepted invalid {arguments:?}");
    assert!(output.stdout.is_empty(), "failure stdout {arguments:?}");
    assert!(
        !output.stderr.is_empty(),
        "failure missing diagnostic {arguments:?}"
    );
    assert!(!String::from_utf8_lossy(&output.stderr).contains("panicked"));
}
fn streams(binary: &Path) {
    // A full nonblocking socket forces real WouldBlock. Rust stdout can mask
    // EBADF, so a read-only file descriptor is not a valid failure witness.
    for format in ["table", "md", "json"] {
        let (mut writer, reader) = UnixStream::pair().unwrap();
        writer.set_nonblocking(true).unwrap();
        loop {
            match writer.write(&[0; 4096]) {
                Ok(0) => panic!("socket unexpectedly accepted zero bytes"),
                Ok(_) => continue,
                Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                Err(error) => panic!("socket fill: {error}"),
            }
        }
        let failed = Command::new(binary)
            .args([
                "harmonics",
                "A2",
                "--max-partial",
                "2048",
                "--format",
                format,
            ])
            .stdout(Stdio::from(OwnedFd::from(writer)))
            .output()
            .unwrap();
        drop(reader);
        assert_eq!(failed.status.code(), Some(1), "WouldBlock format {format}");
        assert!(String::from_utf8_lossy(&failed.stderr).contains("output failed"));
    }
    let mut child = Command::new(binary)
        .args(["harmonics", "A2", "--max-partial", "65536"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let broken = child.wait_with_output().unwrap();
    assert!(
        broken.status.success(),
        "broken pipe status {:?}",
        broken.status
    );
    assert!(
        broken.stderr.is_empty(),
        "broken pipe stderr {}",
        String::from_utf8_lossy(&broken.stderr)
    );
    println!("S4 pass: real non-broken stdout failure and quiet broken pipe");
}
fn main() {
    let binary = env::args().nth(1).unwrap();
    let binary = Path::new(&binary);
    input_contract(binary);
    json_contract(binary);
    text_contract(binary);
    streams(binary);
    println!("Independent installed harmonics CLI oracle passed");
}
