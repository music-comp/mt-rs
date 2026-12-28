//! Portable checker runner. Usage: m-run REPLAY_ROOT CHECKER_RS ORACLE_RS UNPACKED_DM
use std::{env,fs,path::PathBuf,process::Command};
fn run(command:&mut Command) {
    println!("RUN {command:?}");
    assert!(command.status().unwrap().success(),"{command:?}");
}
fn main() {
    let args=env::args().collect::<Vec<_>>();
    let root=PathBuf::from(&args[1]).canonicalize().unwrap();
    let checker=fs::read_to_string(&args[2]).unwrap();
    let oracle=fs::read_to_string(&args[3]).unwrap();
    let provider=PathBuf::from(&args[4]).canonicalize().unwrap();
    let library=root.join("dist/music-comp-mt-0.8.0");
    let client=root.join("independent-json");
    assert!(!client.exists());
    fs::create_dir_all(client.join("src")).unwrap();
    fs::write(client.join("Cargo.toml"),format!("[package]\nname=\"pair02-json-model\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[dependencies]\nmusic-comp-mt={{path={library:?},features=[\"midi\",\"serde\"]}}\nserde_json={{version=\"1.0.157\",features=[\"float_roundtrip\"]}}\n[patch.crates-io]\nmusic-comp-discrete-maths={{path={provider:?}}}\n")).unwrap();
    assert_eq!(checker.matches("include!(\"../../d-oracle.rs\");").count(),1);
    fs::write(client.join("src/main.rs"),checker.replacen("include!(\"../../d-oracle.rs\");",&oracle,1)).unwrap();
    for args in [vec!["generate-lockfile"],vec!["tree","--locked"],vec!["run","--locked","--",root.join("installed/bin/mt").to_str().unwrap()]] {
        run(Command::new("cargo").current_dir(&client).env("CARGO_NET_OFFLINE","true").env("CARGO_TARGET_DIR",root.join("target")).args(args));
    }
    println!("pair02 installed CLI and public model composition check complete");
}
