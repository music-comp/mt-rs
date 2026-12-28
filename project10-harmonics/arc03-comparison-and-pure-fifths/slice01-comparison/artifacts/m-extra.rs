//! Full library feature matrix and packaged examples, keeping extra lockfiles disposable.
use std::{env,fs,path::{Path,PathBuf},process::Command};
fn copy_tree(from:&Path,to:&Path) {
    fs::create_dir_all(to).unwrap();
    for item in fs::read_dir(from).unwrap() {
        let item=item.unwrap();let path=to.join(item.file_name());
        if item.file_type().unwrap().is_dir() {copy_tree(&item.path(),&path);} else {fs::copy(item.path(),path).unwrap();}
    }
}
fn main() {
    let a:Vec<_>=env::args().collect();
    let root=PathBuf::from(&a[1]).canonicalize().unwrap();
    let provider=PathBuf::from(&a[2]).canonicalize().unwrap();
    let cargo=|dir:&Path,args:&[&str]| {
        let mut c=Command::new("cargo");
        c.current_dir(dir).env("CARGO_NET_OFFLINE","true").env("CARGO_TARGET_DIR",root.join("target")).env("RUSTDOCFLAGS","-D warnings")
            .args(["--config",&format!("patch.crates-io.music-comp-discrete-maths.path={provider:?}")]).args(args);
        println!("RUN {c:?}");assert!(c.status().unwrap().success(),"{c:?}");
    };
    let feature_sets: &[&str]=if a.get(3).is_some_and(|s|s=="examples-only") {&[]} else {&["default","","midi","serde","midi,serde"]};
    for &features in feature_sets {
        let mut args=vec!["test","--locked","-p","music-comp-mt"];
        if features!="default" {args.push("--no-default-features");}
        if !features.is_empty() && features!="default" {args.extend(["--features",features]);}
        cargo(&root.join("source"),&args);
    }
    let examples=root.join("packaged-examples");assert!(!examples.exists());
    copy_tree(&root.join("dist/music-comp-mt-0.8.0"),&examples);
    cargo(&examples,&["generate-lockfile"]);
    for name in ["periodic_harmonics","pure_fifths"] {
        cargo(&examples,&["run","--locked","--example",name]);
    }
    println!("Sol03 {} additional feature configurations and both extracted-package examples passed",feature_sets.len());
}
