//! Supplement a completed consumer replay with public feature clients and JSON.
//! Usage: m-extra REPLAY_ROOT PROBE_DIRECTORY [BASELINE_BINARY]
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn run(mut command: Command) -> std::process::Output {
    println!("RUN {command:?}");
    let result = command.output().unwrap();
    print!("{}", String::from_utf8_lossy(&result.stdout));
    eprint!("{}", String::from_utf8_lossy(&result.stderr));
    assert!(result.status.success(), "{command:?}");
    result
}
fn cargo(client: &Path, root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new("cargo");
    command
        .current_dir(client)
        .args(args)
        .env("CARGO_TARGET_DIR", root.join("target"))
        .env("CARGO_NET_OFFLINE", "true");
    command
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    let root = PathBuf::from(&args[1]).canonicalize().unwrap();
    let own = PathBuf::from(&args[2]).canonicalize().unwrap();
    let mt = root
        .join("dist/music-comp-mt-0.8.0")
        .canonicalize()
        .unwrap();
    for (slug, features, json_enabled) in [
        ("none", vec![], false),
        ("midi", vec!["midi"], false),
        ("serde", vec!["serde"], true),
        ("both", vec!["midi", "serde"], true),
    ] {
        let client = root.join(format!("independent-{slug}"));
        assert!(!client.exists());
        fs::create_dir_all(client.join("src/bin")).unwrap();
        fs::write(client.join("Cargo.toml"), format!("[package]\nname=\"independent-{slug}\"\nversion=\"0.0.0\"\nedition=\"2021\"\n[dependencies]\nmusic-comp-mt={{path={mt:?},default-features=false,features={features:?}}}\n{}", if json_enabled {"serde_json=\"1.0.157\"\n"} else {""})).unwrap();
        fs::copy(own.join("m-probe.rs"), client.join("src/main.rs")).unwrap();
        if json_enabled {
            fs::copy(own.join("m-json.rs"), client.join("src/bin/json.rs")).unwrap();
        }
        run(cargo(&client, &root, &["generate-lockfile"]));
        run(cargo(
            &client,
            &root,
            &["tree", "--locked", "-e", "features"],
        ));
        let selection = run(cargo(
            &client,
            &root,
            &[
                "tree", "--locked", "--prefix", "none", "--depth", "1", "--format", "{p}|{f}",
            ],
        ));
        let text = String::from_utf8(selection.stdout).unwrap();
        let selected = text
            .lines()
            .find(|line| line.starts_with("music-comp-mt v"))
            .unwrap();
        assert!(selected.contains(mt.to_str().unwrap()));
        let mut actual = selected
            .split('|')
            .nth(1)
            .unwrap()
            .split(',')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        actual.sort_unstable();
        let mut expected = features.clone();
        expected.sort_unstable();
        assert_eq!(actual, expected, "isolated feature selection for {slug}");
        run(cargo(
            &client,
            &root,
            &["run", "--locked", "--bin", &format!("independent-{slug}")],
        ));
        if json_enabled {
            run(cargo(&client, &root, &["run", "--locked", "--bin", "json"]));
        }
    }
    if let Some(baseline) = args.get(3) {
        let installed = root.join("installed/bin/mt");
        for arguments in [
            vec!["--version"],
            vec!["--help"],
            vec!["oth", "identify", "D3", "A3", "G4", "C5"],
            vec!["oth", "identify", "--midi", "50,57,67,72"],
            vec!["oth", "identify", "--midi", "0,4,7,11"],
            vec!["oth", "name", "C<5>/G"],
        ] {
            let old = Command::new(baseline).args(&arguments).output().unwrap();
            let new = Command::new(&installed).args(&arguments).output().unwrap();
            assert_eq!(new.status.code(), old.status.code());
            assert_eq!(new.stdout, old.stdout, "stdout {arguments:?}");
            assert_eq!(new.stderr, old.stderr, "stderr {arguments:?}");
            assert!(new.status.success());
            println!("Baseline command byte identity: {arguments:?}");
        }
    }
    println!("Independent M2 supplementary clients passed");
}
