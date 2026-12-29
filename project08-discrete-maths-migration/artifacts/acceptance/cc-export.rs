use std::{env, fs};
fn main() {
    let root = env::args().nth(1).unwrap();
    let mut normalized = Vec::new();
    for (v, version) in [
        ("reference", "0.7.3"),
        ("previous", "0.8.0"),
        ("current", "0.9.0"),
    ] {
        let data = fs::read_to_string(format!("{root}/{v}/export.txt")).unwrap();
        let needle = format!("\"version\": \"{version}\"");
        assert_eq!(data.matches(&needle).count(), 1);
        normalized.push(data.replacen(&needle, "\"version\": \"<release>\"", 1));
    }
    for d in &normalized[1..] {
        assert_eq!(d, &normalized[0]);
    }
    println!("PASS export identical after normalizing only release version metadata");
}
