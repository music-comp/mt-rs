//! Portable prior-CLI comparison. Usage: legacy-cli BASELINE_BINARY CANDIDATE_BINARY
use std::{env,process::Command};
fn main() {
    let args=env::args().collect::<Vec<_>>();
    let cases:&[&[&str]]=&[
        &["--version"],&["--help"],&["scale","C major"],&["chord","C"],
        &["oth","identify","C3","G3","D4","A4"],
        &["oth","identify","--midi","50","57","67","72"],
        &["oth","identify","--dyads","E","B","C","G"],
        &["oth","export"],
        &["oth","geodesic-distribution","--from","C,G,D,A","--format","json"],
    ];
    for argv in cases {
        let old=Command::new(&args[1]).args(*argv).output().unwrap();
        let new=Command::new(&args[2]).args(*argv).output().unwrap();
        assert!(old.status.success(),"baseline {argv:?}");
        assert_eq!(old.status,new.status);
        assert_eq!(old.stderr,new.stderr);
        if *argv==["--help"] {
            let text=String::from_utf8(new.stdout.clone()).unwrap();
            assert_eq!(text.lines().filter(|line|line.trim_start().starts_with("harmonics ")).count(),1);
            let retained=text.lines().filter(|line|!line.trim_start().starts_with("harmonics ")).collect::<Vec<_>>().join("\n")+"\n";
            // Clap widens existing command columns to the new longest command.
            let original=String::from_utf8(old.stdout.clone()).unwrap();
            assert_eq!(original.split_whitespace().collect::<Vec<_>>(),retained.split_whitespace().collect::<Vec<_>>(),"help has an unapproved content change");
        } else {assert_eq!(old.stdout,new.stdout,"{argv:?}");}
        println!("Arc01 installed CLI parity {argv:?}: {} stdout bytes",new.stdout.len());
    }
}
