//! Portable supplementary installed-CLI verifier.
//! Usage: c-extra REPLAY_ROOT C_PROBE_RS
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn run(mut command: Command) {
    println!("RUN {command:?}");
    assert!(command.status().unwrap().success(), "{command:?}");
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    let root = PathBuf::from(&args[1]).canonicalize().unwrap();
    let probe = Path::new(&args[2]).canonicalize().unwrap();
    let mt = root
        .join("dist/music-comp-mt-0.8.0")
        .canonicalize()
        .unwrap();
    let client = root.join("independent-cli");
    assert!(!client.exists());
    fs::create_dir_all(client.join("src")).unwrap();
    fs::write(client.join("Cargo.toml"),format!("[package]\nname=\"c-probe\"\nversion=\"0.0.0\"\nedition=\"2021\"\n[dependencies]\nmusic-comp-mt={{path={mt:?},features=[\"midi\",\"serde\"]}}\nserde_json={{version=\"1.0.157\",features=[\"float_roundtrip\"]}}\n")).unwrap();
    fs::copy(probe, client.join("src/main.rs")).unwrap();
    let cargo = |arguments: &[&str]| {
        let mut command = Command::new("cargo");
        command
            .current_dir(&client)
            .args(arguments)
            .env("CARGO_NET_OFFLINE", "true")
            .env("CARGO_TARGET_DIR", root.join("target"));
        command
    };
    run(cargo(&["generate-lockfile"]));
    run(cargo(&["tree", "--locked"]));
    let binary = root.join("installed/bin/mt");
    run(cargo(&["run", "--locked", "--", binary.to_str().unwrap()]));
    println!("Independent CLI supplementary verifier passed");
}
