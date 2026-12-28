//! Portable paired evidence audit. Usage: audit GATE_ROOT D_PIN M_PIN
use serde_json::Value;
use std::{env, fs, path::Path, process::Command};
fn json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn compare(a: &Path, b: &Path) -> usize {
    let mut entries = fs::read_dir(a)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect::<Vec<_>>();
    let mut other = fs::read_dir(b)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect::<Vec<_>>();
    entries.sort();
    other.sort();
    assert_eq!(entries, other, "directory members {a:?}");
    let mut count = 0;
    for name in entries {
        let (x, y) = (a.join(&name), b.join(name));
        if x.is_dir() {
            count += compare(&x, &y)
        } else {
            assert_eq!(fs::read(&x).unwrap(), fs::read(&y).unwrap(), "{x:?}");
            count += 1;
        }
    }
    count
}
fn assert_package(meta: &Value, name: &str, path: &Path) {
    let found = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["name"] == name)
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert!(found[0]["source"].is_null());
    assert_eq!(
        found[0]["manifest_path"],
        path.join("Cargo.toml").to_str().unwrap()
    );
}
fn main() {
    let gate = std::path::PathBuf::from(env::args().nth(1).unwrap())
        .canonicalize()
        .unwrap();
    let provider = gate.join("d-stable-final/dist/music-comp-discrete-maths-0.1.0");
    let d_pin = env::args().nth(2).expect("D3 pin");
    let m_pin = env::args().nth(3).expect("M3 pin");
    for (stable, floor) in [
        (
            "d-stable-final/dist/music-comp-discrete-maths-0.1.0",
            "d-msrv-final/dist/music-comp-discrete-maths-0.1.0",
        ),
        (
            "m-stable/dist/music-comp-mt-0.8.0",
            "m-msrv/dist/music-comp-mt-0.8.0",
        ),
        (
            "m-stable/dist/music-comp-mt-cli-0.8.0",
            "m-msrv/dist/music-comp-mt-cli-0.8.0",
        ),
    ] {
        println!(
            "byte-identical unpacked package pair: {stable}, {} files",
            compare(&gate.join(stable), &gate.join(floor))
        );
    }
    assert_eq!(
        json(&provider.join(".cargo_vcs_info.json"))["git"]["sha1"],
        d_pin
    );
    for name in ["m-stable", "m-msrv"] {
        let root = gate.join(name);
        let library = root.join("dist/music-comp-mt-0.8.0");
        for file in ["source.json", "installed.json"] {
            let metadata = json(&root.join(file));
            assert_package(&metadata, "music-comp-discrete-maths", &provider);
            if file == "installed.json" {
                assert_package(&metadata, "music-comp-mt", &library);
            }
            println!(
                "{name}/{file}: exactly one selected stable D3 provider; staged library resolution checked where installed"
            );
        }
        let source = root.join("source");
        for (package, subpath) in [
            ("music-comp-mt-0.8.0", "crates/mt"),
            ("music-comp-mt-cli-0.8.0", "crates/mt-cli"),
        ] {
            let unpacked = root.join("dist").join(package);
            let vcs = json(&unpacked.join(".cargo_vcs_info.json"));
            assert_eq!(vcs["git"]["sha1"], m_pin);
            assert_eq!(vcs["path_in_vcs"], subpath);
            let list = Command::new("git")
                .current_dir(&source)
                .args([
                    "ls-files",
                    "--",
                    &format!("{subpath}/src"),
                    &format!("{subpath}/tests"),
                    &format!("{subpath}/examples"),
                ])
                .output()
                .unwrap();
            assert!(list.status.success());
            let mut count = 0;
            for file in String::from_utf8(list.stdout).unwrap().lines() {
                let relative = Path::new(file).strip_prefix(subpath).unwrap();
                assert_eq!(
                    fs::read(source.join(file)).unwrap(),
                    fs::read(unpacked.join(relative)).unwrap(),
                    "{name} {file}"
                );
                count += 1;
            }
            assert_eq!(
                fs::read(source.join("README.md")).unwrap(),
                fs::read(unpacked.join("README.md")).unwrap()
            );
            println!(
                "{name}/{package}: VCS pin/subpath, README and {count} source/test/example files match exact source"
            );
            let manifest = fs::read_to_string(unpacked.join("Cargo.toml")).unwrap();
            assert_eq!(
                fs::read(source.join(subpath).join("Cargo.toml")).unwrap(),
                fs::read(unpacked.join("Cargo.toml.orig")).unwrap(),
                "{name}/{package}: original manifest"
            );
            assert!(!manifest.contains("/private/tmp/"));
            let archive = root.join("target/package").join(format!("{package}.crate"));
            let hash = Command::new("shasum")
                .args(["-a", "256"])
                .arg(archive)
                .output()
                .unwrap();
            assert!(hash.status.success());
            print!("{}", String::from_utf8(hash.stdout).unwrap());
        }
        let log = fs::read_to_string(gate.join(format!("{name}.log"))).unwrap();
        assert!(log.contains(&format!("OK consumer {m_pin}")));
        let tests: usize = log
            .lines()
            .filter_map(|line| {
                line.strip_prefix("test result: ok. ")
                    .and_then(|s| s.split_whitespace().next())
                    .and_then(|s| s.parse::<usize>().ok())
            })
            .sum();
        println!("{name}: {tests} test executions in full replay, excluding independent probes");
    }
    let src = gate.join("d-stable-final/source");
    let list = Command::new("git")
        .current_dir(&src)
        .args(["ls-files", "--", "src", "tests"])
        .output()
        .unwrap();
    assert!(list.status.success());
    let mut count = 0;
    for file in String::from_utf8(list.stdout).unwrap().lines() {
        assert_eq!(
            fs::read(src.join(file)).unwrap(),
            fs::read(provider.join(file)).unwrap(),
            "D3 archive/source {file}"
        );
        count += 1;
    }
    let meta_manifest = fs::read_to_string(provider.join("Cargo.toml")).unwrap();
    assert_eq!(fs::read(src.join("Cargo.toml")).unwrap(),fs::read(provider.join("Cargo.toml.orig")).unwrap());
    assert_eq!(fs::read(src.join("README.md")).unwrap(),fs::read(provider.join("README.md")).unwrap());
    assert!(!meta_manifest.contains("music-comp-mt"));
    println!(
        "D3: {count} tracked source/test files match archive; provider has no reverse dependency"
    );
    println!("pair03 provenance/content audit passed");
}
