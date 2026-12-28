use serde_json::Value;
use std::process::Command;

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}
fn check_frequency(actual: f64, expected: f64) {
    near(actual, expected, expected.abs() * 1e-12);
}
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
fn main() {
    let binary = std::env::args_os()
        .nth(1)
        .expect("provide the mt executable path");
    let names = [
        "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B",
    ];
    for (input, reference, root, named) in [
        ("A2", 440.0_f64, 110.0_f64, true),
        ("A2", 415.0, 103.75, true),
        ("110", 440.0, 110.0, false),
        ("110", 415.0, 110.0, false),
        ("A4", 415.0, 415.0, true),
    ] {
        let reference_arg = reference.to_string();
        let mut command = Command::new(&binary);
        command.arg("harmonics");
        if named {
            command.arg(input);
        } else {
            command.args(["--frequency", input]);
        }
        command.args([
            "--max-partial",
            "7",
            "--reference-pitch",
            &reference_arg,
            "--with-midi",
            "--format",
            "json",
        ]);
        let output = command.output().expect("run CLI");
        assert!(output.status.success(), "{:?}", output.stderr);
        let json: Value = serde_json::from_slice(&output.stdout).expect("parse CLI JSON");
        check_frequency(
            json["metadata"]["fundamental"]["frequency_hz"]
                .as_f64()
                .unwrap(),
            root,
        );
        let rows = json["series"].as_array().unwrap();
        assert_eq!(rows.len(), 7);
        for (index, row) in rows.iter().enumerate() {
            let partial = index as u64 + 1;
            assert_eq!(row["partial"].as_u64().unwrap(), partial);
            let frequency = root * partial as f64;
            check_frequency(row["frequency_hz"].as_f64().unwrap(), frequency);
            let note_position = 69.0 + 12.0 * (frequency / reference).log2();
            let selected = note_position.round() as i32;
            let selected_hz = reference * 2.0_f64.powf((selected as f64 - 69.0) / 12.0);
            let selected_name = names[selected.rem_euclid(12) as usize];
            assert_eq!(row["note"]["name"].as_str().unwrap(), selected_name);
            assert_eq!(
                row["note"]["octave"].as_i64().unwrap(),
                i64::from(selected.div_euclid(12) - 1)
            );
            check_frequency(row["note"]["frequency_hz"].as_f64().unwrap(), selected_hz);
            near(
                row["deviation_cents"].as_f64().unwrap(),
                1200.0 * (frequency / selected_hz).log2(),
                1e-8,
            );
            let midi = (69.0 + 12.0 * (frequency / 440.0).log2()).round() as i32;
            let midi_hz = 440.0 * 2.0_f64.powf((midi as f64 - 69.0) / 12.0);
            assert_eq!(row["midi"]["number"].as_i64().unwrap(), i64::from(midi));
            assert_eq!(
                row["midi"]["name"].as_str().unwrap(),
                format!(
                    "{}{}",
                    names[midi.rem_euclid(12) as usize],
                    midi.div_euclid(12) - 1
                )
            );
            near(
                row["midi"]["deviation_cents"].as_f64().unwrap(),
                1200.0 * (frequency / midi_hz).log2(),
                1e-8,
            );
            let divisor = gcd(partial, 1 << partial.ilog2());
            assert_eq!(
                row["reduced_ratio"]["numerator"].as_u64().unwrap(),
                partial / divisor
            );
            assert_eq!(
                row["reduced_ratio"]["denominator"].as_u64().unwrap(),
                (1 << partial.ilog2()) / divisor
            );
        }
        let seventh = &rows[6];
        println!("{input}, A4={reference}: partial 7 {:.3} Hz, selected {}{}, {:+.6} cents, MIDI {} ({:+.6} cents)",
            seventh["frequency_hz"].as_f64().unwrap(), seventh["note"]["name"].as_str().unwrap(),
            seventh["note"]["octave"], seventh["deviation_cents"].as_f64().unwrap(),
            seventh["midi"]["name"].as_str().unwrap(), seventh["midi"]["deviation_cents"].as_f64().unwrap());
    }
    let c3 = 440.0 * 2.0_f64.powf((48.0 - 69.0) / 12.0);
    let final_a = c3 * 27.0 / 8.0;
    near(final_a, 441.493141, 0.0000005);
}
