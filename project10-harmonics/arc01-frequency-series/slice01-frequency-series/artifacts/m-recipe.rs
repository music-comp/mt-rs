//! Execute the documented direct-tool recipe through Rust, retaining its
//! relative Cargo patch and explicit branch selection in a fresh directory.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn run(root: &Path, tool: &str, args: &[&str]) -> Vec<u8> {
    let mut cmd = Command::new(tool);
    cmd.current_dir(root)
        .args(args)
        .env("CARGO_NET_OFFLINE", "true");
    println!("RUN {cmd:?}");
    let result = cmd.output().unwrap();
    assert!(
        result.status.success(),
        "{cmd:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    if tool != "cargo" || args.first() != Some(&"metadata") {
        print!("{}", String::from_utf8_lossy(&result.stdout));
    }
    result.stdout
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let root = PathBuf::from(&args[1]);
    assert!(root.is_absolute() && !root.exists());
    fs::create_dir(&root).unwrap();
    let d_repo = PathBuf::from(&args[2]).canonicalize().unwrap();
    let m_repo = PathBuf::from(&args[3]).canonicalize().unwrap();
    let expected_m = &args[4];
    run(&root, "rustc", &["--version"]);
    run(&root, "cargo", &["--version"]);
    run(
        &root,
        "git",
        &[
            "clone",
            "--no-hardlinks",
            d_repo.to_str().unwrap(),
            "provider-source",
        ],
    );
    run(
        &root,
        "git",
        &[
            "-C",
            "provider-source",
            "checkout",
            "--detach",
            "a5914c38efcb53fa9af9e041984ba71f25ebdd3f",
        ],
    );
    run(
        &root,
        "cargo",
        &[
            "package",
            "--locked",
            "--manifest-path",
            "provider-source/Cargo.toml",
            "--target-dir",
            "provider-target",
        ],
    );
    let archive = "provider-target/package/music-comp-discrete-maths-0.1.0.crate";
    run(&root, "shasum", &["-a", "256", archive]);
    run(&root, "tar", &["-xzf", archive]);
    run(
        &root,
        "git",
        &[
            "clone",
            "--no-hardlinks",
            "--branch",
            "feature/harmonics",
            m_repo.to_str().unwrap(),
            "workspace",
        ],
    );
    let pin = run(&root, "git", &["-C", "workspace", "rev-parse", "HEAD"]);
    assert_eq!(String::from_utf8(pin).unwrap().trim(), expected_m);
    fs::create_dir(root.join(".cargo")).unwrap();
    fs::write(root.join(".cargo/config.toml"), "[patch.crates-io]\nmusic-comp-discrete-maths = { path = \"music-comp-discrete-maths-0.1.0\" }\n").unwrap();
    let workspace = root.join("workspace");
    run(
        &workspace,
        "cargo",
        &["tree", "-i", "music-comp-discrete-maths"],
    );
    let metadata = run(
        &workspace,
        "cargo",
        &["metadata", "--locked", "--format-version", "1"],
    );
    fs::write(root.join("metadata.json"), &metadata).unwrap();
    let meta: serde_json::Value = serde_json::from_slice(&metadata).unwrap();
    let provider = root
        .join("music-comp-discrete-maths-0.1.0")
        .canonicalize()
        .unwrap();
    let selected = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["name"] == "music-comp-discrete-maths")
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 1);
    assert!(selected[0]["source"].is_null());
    assert_eq!(
        selected[0]["manifest_path"],
        provider.join("Cargo.toml").to_str().unwrap()
    );
    let vcs: serde_json::Value =
        serde_json::from_slice(&fs::read(provider.join(".cargo_vcs_info.json")).unwrap()).unwrap();
    assert_eq!(
        vcs["git"]["sha1"],
        "a5914c38efcb53fa9af9e041984ba71f25ebdd3f"
    );
    run(
        &workspace,
        "cargo",
        &[
            "test",
            "--locked",
            "-p",
            "music-comp-mt",
            "--test",
            "harmonics",
        ],
    );
    println!("OK documented relative-patch development recipe at {expected_m}");
}
