//! Re-run the retained public composition probe under each optional feature set.
use std::{env,fs,path::{Path,PathBuf},process::Command};
fn execute(root:&Path,target:&Path,patch:&str,args:&[&str]) {
    let mut command=Command::new("cargo");
    command.current_dir(root).env("CARGO_NET_OFFLINE","true").env("CARGO_TARGET_DIR",target);
    command.args(["--config",patch]).args(args);
    println!("RUN {command:?}");
    assert!(command.status().unwrap().success(),"{command:?}");
}
fn main() {
    let args:Vec<_>=env::args_os().collect();
    let out=PathBuf::from(&args[1]).canonicalize().unwrap();
    let mt=PathBuf::from(&args[2]).canonicalize().unwrap();
    let dm=PathBuf::from(&args[3]).canonicalize().unwrap();
    let probe=PathBuf::from(&args[4]).canonicalize().unwrap();
    let patch=format!("patch.crates-io.music-comp-discrete-maths.path={dm:?}");
    for (name,features) in [("none",""),("midi","\"midi\""),("serde","\"serde\""),("both","\"midi\",\"serde\"")] {
        let root=out.join(format!("features-{name}"));
        assert!(!root.exists());
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("Cargo.toml"),format!("[package]\nname=\"gate-{name}\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[dependencies]\nmusic-comp-mt={{path={mt:?},default-features=false,features=[{features}]}}\n")).unwrap();
        fs::copy(&probe,root.join("src/main.rs")).unwrap();
        execute(&root,&out.join("target"),&patch,&["generate-lockfile"]);
        execute(&root,&out.join("target"),&patch,&["run","--locked"]);
        execute(&root,&out.join("target"),&patch,&["run","--release","--locked"]);
    }
    println!("independent packaged feature clients passed: no defaults, midi, serde, both; debug and release");
}
