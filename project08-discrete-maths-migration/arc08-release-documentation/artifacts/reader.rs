//! Run README and guide Rust blocks literally, using extracted local packages.
//! reader EMPTY_DIR DM_PACKAGE MT_SOURCE MT_PACKAGE
use std::{env, fs, path::Path, process::Command};

fn programs(root: &Path, name: &str, package: &Path, source: &Path, provider: &Path) {
    let client = root.join(name);
    fs::create_dir_all(client.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"reader-{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\n{name} = {{ path = {package:?} }}\n\n[patch.crates-io]\nmusic-comp-discrete-maths = {{ path = {provider:?} }}\n"
    );
    fs::write(client.join("Cargo.toml"), manifest).unwrap();
    let run = |code: &str| {
        fs::write(client.join("src/main.rs"), code).unwrap();
        let output = Command::new("cargo")
            .args(["run", "--offline", "--quiet"])
            .current_dir(&client)
            .env("CARGO_TARGET_DIR", root.join("target"))
            .env("RUSTFLAGS", "-D warnings")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{code}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    for doc in [
        "README.md",
        "docs/getting-started.md",
        "docs/advanced-studies.md",
    ] {
        let text = fs::read_to_string(source.join(doc)).unwrap();
        let mut count = 0;
        for block in text.split("```rust\n").skip(1) {
            let code = block.split_once("\n```").unwrap().0;
            let stdout = run(code);
            count += 1;
            if doc == "docs/getting-started.md" {
                let expected = text
                    .split_once("```text\n")
                    .unwrap()
                    .1
                    .split_once("\n```")
                    .unwrap()
                    .0;
                assert_eq!(stdout.trim_end(), expected);
                if name == "music-comp-mt" {
                    let third = run(&code
                        .replace("series[6]", "series[2]")
                        .replace("seventh", "partial"));
                    assert_eq!(
                        third.trim_end(),
                        "Partial 3: 330 Hz\nRatio 3/2\nE4 +1.96 cents"
                    );
                } else {
                    let down = run(&code.replace("12, position, 3", "12, position, -3"));
                    assert!(down.starts_with("position 9, register 3\n"));
                    assert!(down.ends_with("position 0, register 3\n"));
                }
            }
        }
        let expected = match (name, doc) {
            ("music-comp-mt", "docs/advanced-studies.md") => 18,
            (_, "docs/advanced-studies.md") => 12,
            _ => 1,
        };
        assert_eq!(count, expected);
        println!("{name} {doc} passed {count}");
    }
}
fn main() {
    let args: Vec<_> = env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .collect();
    let [out, dm, source, mt] = args.as_slice() else {
        panic!("reader EMPTY_DIR DM_PACKAGE MT_SOURCE MT_PACKAGE")
    };
    fs::create_dir(out).unwrap();
    programs(out, "music-comp-discrete-maths", dm, dm, dm);
    programs(out, "music-comp-mt", mt, source, dm);
}
