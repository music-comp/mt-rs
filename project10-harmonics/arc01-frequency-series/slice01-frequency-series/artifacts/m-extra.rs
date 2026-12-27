//! Supplement the prescribed replay with isolated feature clients and actual
//! installed-command comparison. Does not modify the owned source worktrees.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn output(mut cmd: Command) -> Output {
    println!("RUN {cmd:?}");
    let result = cmd.output().unwrap();
    assert!(
        result.status.success(),
        "{cmd:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    result
}

fn cargo(dir: &Path, root: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(dir)
        .args(args)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", root.join("target"));
    cmd
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let root = PathBuf::from(&args[1]).canonicalize().unwrap();
    let provider = PathBuf::from(&args[2]).canonicalize().unwrap();
    let probe = PathBuf::from(&args[3]).canonicalize().unwrap();
    let baseline = PathBuf::from(&args[4]).canonicalize().unwrap();
    let mt = root
        .join("dist/music-comp-mt-0.8.0")
        .canonicalize()
        .unwrap();
    for (slug, flags) in [
        ("none", vec![]),
        ("midi", vec!["midi"]),
        ("serde", vec!["serde"]),
        ("both", vec!["midi", "serde"]),
    ] {
        let client = root.join(format!("feature-client-{slug}"));
        assert!(!client.exists());
        fs::create_dir_all(client.join("src")).unwrap();
        fs::write(client.join("Cargo.toml"), format!(
            "[package]\nname=\"feature-client-{slug}\"\nversion=\"0.0.0\"\nedition=\"2021\"\n[dependencies]\nmusic-comp-mt={{path={mt:?},default-features=false,features={flags:?}}}\n"
        )).unwrap();
        fs::copy(&probe, client.join("src/main.rs")).unwrap();
        output(cargo(&client, &root, &["generate-lockfile"]));
        let metadata = output(cargo(
            &client,
            &root,
            &["metadata", "--locked", "--format-version", "1"],
        ));
        fs::write(client.join("metadata.json"), &metadata.stdout).unwrap();
        let meta: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
        for (name, manifest) in [
            ("music-comp-discrete-maths", provider.join("Cargo.toml")),
            ("music-comp-mt", mt.join("Cargo.toml")),
        ] {
            let packages = meta["packages"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| p["name"] == name)
                .collect::<Vec<_>>();
            assert_eq!(packages.len(), 1);
            assert!(packages[0]["source"].is_null());
            assert_eq!(packages[0]["manifest_path"], manifest.to_str().unwrap());
            if name == "music-comp-mt" {
                let node = meta["resolve"]["nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|node| node["id"] == packages[0]["id"])
                    .unwrap();
                let mut features = node["features"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap())
                    .collect::<Vec<_>>();
                features.sort_unstable();
                assert_eq!(features, flags);
                println!("VERIFIED actual library features for {slug}: {features:?}");
            }
        }
        for profile in [
            vec!["run", "--locked"],
            vec!["run", "--locked", "--release"],
        ] {
            let result = output(cargo(&client, &root, &profile));
            print!("{}", String::from_utf8_lossy(&result.stdout));
        }
        let mut tests = vec![
            "test",
            "--locked",
            "-p",
            "music-comp-mt",
            "--test",
            "harmonics",
            "--no-default-features",
        ];
        let joined = flags.join(",");
        if !flags.is_empty() {
            tests.extend(["--features", &joined]);
        }
        let tests = output(cargo(&root.join("source"), &root, &tests));
        print!("{}", String::from_utf8_lossy(&tests.stdout));
    }
    let installed = root.join("installed/bin/mt");
    for args in [
        vec!["--version"],
        vec!["--help"],
        vec!["oth", "identify", "D3", "A3", "G4", "C5"],
        vec!["oth", "identify", "--midi", "50,57,67,72"],
        vec!["oth", "name", "C<5>/G"],
    ] {
        let mut old = Command::new(&baseline);
        old.args(&args);
        let old = output(old);
        let mut new = Command::new(&installed);
        new.args(&args);
        let new = output(new);
        assert_eq!(new.stdout, old.stdout, "installed command {args:?}");
        assert_eq!(new.stderr, old.stderr, "installed command stderr {args:?}");
        println!("VERIFIED installed command unchanged: {args:?}");
    }
    println!(
        "OK M1 additional four-feature packaged clients, metadata, integration tests and installed commands"
    );
}
