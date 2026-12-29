use std::process::Command;
fn main() {
    let args: &[&[&str]] = &[
        &["scale", "C major"],
        &["chord", "C"],
        &["oth", "identify", "C3", "G3", "D4", "A4"],
        &["oth", "identify", "--midi", "50", "57", "67", "72"],
        &["oth", "identify", "--dyads", "E", "B", "C", "G"],
        &["oth", "export"],
        &[
            "oth",
            "geodesic-distribution",
            "--from",
            "C,G,D,A",
            "--format",
            "json",
        ],
        &["scale", "invalid-scale"],
        &["chord", "invalid-chord"],
    ];
    let root = std::env::args().nth(1).unwrap();
    let mut matches = 0;
    for a in args {
        let outputs = ["reference", "previous", "current"].map(|v| {
            Command::new(format!("{root}/{v}/bin/mt"))
                .args(*a)
                .output()
                .unwrap()
        });
        let equal = outputs[1..].iter().all(|o| {
            o.status.code() == outputs[0].status.code()
                && o.stdout == outputs[0].stdout
                && o.stderr == outputs[0].stderr
        });
        if equal {
            matches += 1;
        }
        println!(
            "{a:?}: equal={equal} status={:?} sizes={:?}",
            outputs.each_ref().map(|o| o.status.code()),
            outputs.each_ref().map(|o| (o.stdout.len(), o.stderr.len()))
        );
    }
    println!("{matches}/{} identical", args.len());
}
