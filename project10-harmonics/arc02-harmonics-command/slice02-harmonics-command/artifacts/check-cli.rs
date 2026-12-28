//! External command check for the harmonics contract. Pass an installed mt.
use serde_json::{Value, json};
use std::{
    env,
    process::{Command, Output},
};
fn run(args: &[&str]) -> Output {
    Command::new(env::args_os().nth(1).unwrap())
        .args(args)
        .output()
        .unwrap()
}
fn output(args: &[&str]) -> String {
    let result = run(args);
    assert!(
        result.status.success() && result.stderr.is_empty(),
        "{args:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
fn json_series(args: &[&str]) -> Value {
    let mut a = vec!["harmonics", "--format", "json"];
    a.extend_from_slice(args);
    serde_json::from_str(&output(&a)).unwrap()
}
fn number(x: &Value) -> f64 {
    x.as_f64().unwrap()
}
fn close(actual: f64, expected: f64, eps: f64) {
    assert!((actual - expected).abs() <= eps, "{actual} vs {expected}");
}
fn project(x: f64, reference: f64) -> (i32, &'static str, i32, f64, f64) {
    let index = (12. * (x / reference).log2()).round() as i32;
    let y = reference * 2f64.powf(index as f64 / 12.);
    let midi = index + 69;
    let name = [
        "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B",
    ][midi.rem_euclid(12) as usize];
    (
        midi,
        name,
        midi.div_euclid(12) - 1,
        y,
        1200. * (x / y).log2(),
    )
}
fn main() {
    let basic = json_series(&["A2", "--max-partial", "1"]);
    assert_eq!(
        basic,
        json!({
        "metadata":{"schema_version":1,"fundamental":{"name":"A","octave":2,"frequency_hz":110.0},"tuning":{"reference_note":"A4","reference_frequency_hz":440.0,"temperament":"12-edo"},"max_partial":1,"midi_included":true},
        "series":[{"partial":1,"frequency_hz":110.0,"reduced_ratio":{"numerator":1,"denominator":1},"note":{"name":"A","octave":2,"frequency_hz":110.0},"midi":{"number":45,"name":"A2","deviation_cents":0.0},"deviation_cents":0.0}]
        })
    );
    assert_eq!(
        basic,
        json_series(&[
            "A2",
            "--max-partial",
            "1",
            "--reference-pitch",
            "440",
            "--temperament",
            "12-edo",
            "--with-midi"
        ])
    );
    let mut count = 0;
    for (base, ref_hz, force) in [
        (110., 440., false),
        (256., 415., false),
        (415., 415., true),
        (8.0, 432., true),
        (17.35, 440., false),
        (123.4567, 448., true),
    ] {
        let a = base.to_string();
        let b = ref_hz.to_string();
        let mut args = vec![
            "--frequency",
            &a,
            "--reference-pitch",
            &b,
            "--max-partial",
            "2048",
        ];
        if force {
            args.push("--with-midi");
        }
        let v = json_series(&args);
        let enabled = ref_hz == 440. || force;
        assert_eq!(v["metadata"]["fundamental"], json!({"frequency_hz":base}));
        assert_eq!(v["metadata"]["midi_included"], enabled);
        let rows = v["series"].as_array().unwrap();
        assert_eq!(rows.len(), 2048);
        for (i, row) in rows.iter().enumerate() {
            let n = i + 1;
            let x = n as f64 * base;
            assert_eq!(row["partial"], n);
            close(number(&row["frequency_hz"]), x, 1e-12 * x);
            let numerator = n >> n.trailing_zeros();
            let denominator = 1usize << numerator.ilog2();
            assert_eq!(
                row["reduced_ratio"],
                json!({"numerator":numerator,"denominator":denominator})
            );
            let (_, note, octave, y, cents) = project(x, ref_hz);
            assert_eq!(row["note"]["name"], note);
            assert_eq!(row["note"]["octave"], octave);
            close(number(&row["note"]["frequency_hz"]), y, 1e-12 * y);
            close(number(&row["deviation_cents"]), cents, 1e-8);
            let (key, name, register, _, error) = project(x, 440.);
            if !enabled {
                assert!(row.get("midi").is_none());
            } else if !(0..128).contains(&key) {
                assert_eq!(row.get("midi"), Some(&Value::Null));
            } else {
                assert_eq!(row["midi"]["number"], key);
                assert_eq!(row["midi"]["name"], format!("{name}{register}"));
                close(number(&row["midi"]["deviation_cents"]), error, 1e-8);
            }
            count += 1;
        }
    }
    for (root, ref_hz, expected) in [
        ("A2", "415", 103.75),
        ("A3", "415", 207.5),
        ("B#3", "440", 261.625565300599),
        ("C♭4", "440", 246.941650628062),
        ("A-1", "440", 13.75),
    ] {
        let v = json_series(&[root, "--reference-pitch", ref_hz]);
        close(
            number(&v["metadata"]["fundamental"]["frequency_hz"]),
            expected,
            1e-9,
        );
        assert_eq!(v["series"].as_array().unwrap().len(), 16);
    }
    for bad in [
        &[][..],
        &["C"],
        &["A4", "--frequency", "110"],
        &["B4junk"],
        &["B--4"],
        &["--frequency", "NaN"],
        &["A2", "--max-partial", "65537"],
        &["A2", "--max-partial", "0"],
        &["--frequency", "1.79e308"],
        &["A4", "--reference-pitch", "0"],
        &["C4", "--temperament", "19-edo"],
    ] {
        let mut a = vec!["harmonics"];
        a.extend_from_slice(bad);
        let r = run(&a);
        assert!(
            !r.status.success() && r.stdout.is_empty() && !r.stderr.is_empty(),
            "{a:?}"
        );
    }
    let text = output(&["harmonics", "C2"]);
    assert!(text.contains("-48.68") && text.contains("+40.53") && !text.contains("-0.00"));
    let md = output(&[
        "harmonics",
        "--frequency",
        "256",
        "--max-partial",
        "1",
        "--format",
        "md",
        "--reference-pitch",
        "415",
    ]);
    assert!(md.contains('|') && !md.contains("MIDI"));
    println!(
        "{count} physical and tuned rows, three MIDI states, signed registers, spelling, exact v1 schema, failures and both text formats passed."
    );
    println!("{}", output(&["harmonics", "A2", "--max-partial", "7"]));
    println!(
        "{}",
        output(&[
            "harmonics",
            "A4",
            "--reference-pitch",
            "415",
            "--max-partial",
            "1",
            "--with-midi",
            "--format",
            "json"
        ])
    );
}
