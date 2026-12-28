//! Verify extracted package provenance and all relevant tracked product inputs.
use std::{env,fs,path::{Path,PathBuf},process::Command};
fn output(dir:&Path,args:&[&str])->String {
    let o=Command::new("git").current_dir(dir).args(args).output().unwrap();
    assert!(o.status.success());
    String::from_utf8(o.stdout).unwrap().trim().to_owned()
}
fn files(root:&Path)->Vec<PathBuf> {
    let mut out=Vec::new();
    for item in fs::read_dir(root).unwrap() {
        let item=item.unwrap();
        if item.file_type().unwrap().is_dir() {
            out.extend(files(&item.path()));
        } else { out.push(item.path()); }
    }
    out.sort();out
}
fn main() {
    let a:Vec<_>=env::args().collect();
    let source=Path::new(&a[1]);
    let pkg=Path::new(&a[2]);
    let prefix=a.get(3).map(String::as_str).unwrap_or("");
    let product=source.join(prefix);
    let pin=output(source,&["rev-parse","HEAD"]);
    let vcs=fs::read_to_string(pkg.join(".cargo_vcs_info.json")).unwrap();
    assert!(vcs.contains(&pin),"package VCS pin mismatch: {vcs}");
    if prefix.is_empty() { assert!(!vcs.contains("\"dirty\": true"),"unexpected dirty provider metadata"); }
    let mut count=0;
    for file in output(source,&["ls-files"]).lines() {
        let Ok(rel)=Path::new(file).strip_prefix(prefix) else {continue};
        let name=rel.to_string_lossy();
        if ["src/","tests/","examples/"].iter().any(|s|name.starts_with(s)) || ["README.md","LICENSE","LICENSE-MIT","LICENSE-APACHE"].contains(&name.as_ref()) {
            assert!(pkg.join(rel).exists(),"missing package input {rel:?}");
            assert_eq!(fs::read(source.join(file)).unwrap(),fs::read(pkg.join(rel)).unwrap(),"package drift {rel:?}");
            count+=1;
        }
    }
    assert_eq!(fs::read(product.join("Cargo.toml")).unwrap(),fs::read(pkg.join("Cargo.toml.orig")).unwrap());
    // Workspace README is inherited by both mt crates.
    assert_eq!(fs::read(source.join("README.md")).unwrap(),fs::read(pkg.join("README.md")).unwrap());
    println!("verified pin {pin}, tree {}, {count} tracked product files, manifest and README at {}",output(source,&["rev-parse","HEAD^{tree}"]),pkg.display());
    if let Some(other)=a.get(4) {
        let other=Path::new(other);
        let one=files(pkg);
        let two=files(other);
        let rels:Vec<_>=one.iter().map(|p|p.strip_prefix(pkg).unwrap()).collect();
        let others:Vec<_>=two.iter().map(|p|p.strip_prefix(other).unwrap()).collect();
        assert_eq!(rels,others);
        for rel in &rels { assert_eq!(fs::read(pkg.join(rel)).unwrap(),fs::read(other.join(rel)).unwrap(),"cross-compiler package differs {rel:?}"); }
        println!("all {} extracted files match between compiler packages",rels.len());
    }
}
