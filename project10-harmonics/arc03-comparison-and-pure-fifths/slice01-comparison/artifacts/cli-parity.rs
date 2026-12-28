//! Byte-for-byte status/stdout/stderr comparison against accepted M2 installation.
use std::{env,path::Path,process::Command};
fn main() {
    let a:Vec<_>=env::args().collect();
    let base=Path::new(&a[1]);let candidate=Path::new(&a[2]);
    let mut cases:Vec<Vec<String>>=vec![
        vec!["--version"],vec!["--help"],vec!["oth","--help"],
        vec!["scale","C major"],vec!["chord","C"],
        vec!["oth","identify","C3","G3","D4","A4"],
        vec!["oth","identify","--midi","50","57","67","72"],
        vec!["oth","identify","--dyads","E","B","C","G"],
        vec!["oth","export"],
        vec!["oth","geodesic-distribution","--from","C,G,D,A","--format","json"],
        vec!["harmonics","--help"],vec!["harmonics"],
        vec!["harmonics","A"],vec!["harmonics","A2junk"],
        vec!["harmonics","A2","--frequency","110"],
        vec!["harmonics","--frequency","NaN"],
        vec!["harmonics","--frequency","0"],
        vec!["harmonics","--frequency","1.7976931348623157e308","--max-partial","2"],
        vec!["harmonics","A2","--max-partial","0"],
        vec!["harmonics","A2","--max-partial","65537"],
        vec!["harmonics","A2","--temperament","other"],
        vec!["harmonics","A2","--format","other"],
    ].into_iter().map(|c|c.into_iter().map(str::to_owned).collect()).collect();
    for format in ["table","md","json"] {
        for args in [
            vec!["C2"],vec!["A2"],
            vec!["A4","--reference-pitch","415","--with-midi"],
            vec!["A3","--reference-pitch","415"],
            vec!["--frequency","256","--max-partial","1"],
            vec!["--frequency","110","--reference-pitch","415"],
            vec!["B#3","--max-partial","7"],
            vec!["C-2","--max-partial","1"],
            vec!["C11","--max-partial","1"],
        ] {
            let mut c=vec!["harmonics".to_owned()];
            c.extend(args.into_iter().map(str::to_owned));
            c.extend(["--format".to_owned(),format.to_owned()]);cases.push(c);
        }
    }
    for args in &cases {
        let old=Command::new(base).args(args).output().unwrap();
        let new=Command::new(candidate).args(args).output().unwrap();
        assert_eq!(old,new,"command changed: {args:?}");
        println!("unchanged {args:?}: status {}, stdout {}, stderr {}",new.status,new.stdout.len(),new.stderr.len());
    }
    println!("Sol03 installed CLI parity passed: {} complete process outputs",cases.len());
}
