use std::{
    fs,
    path::PathBuf,
    process::{Command, ExitCode},
};
fn main() -> ExitCode {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() != 4 {
        eprintln!("usage: run SCRATCH TARGET_DIR LABEL");
        return ExitCode::FAILURE;
    }
    let root = PathBuf::from(&args[1]);
    let target = PathBuf::from(&args[2]);
    let label = &args[3];
    let out = root.join(label);
    fs::create_dir_all(&out).expect("output directory");
    let mut failures = 0;
    for n in 1..=6 {
        for kind in ["slice", "review"] {
            let name = format!("arc{n}{kind}");
            let mut command = Command::new(target.join("release").join(&name));
            if name == "arc4review" {
                command.arg(root.join("client/src/bin/arc5review/four_returns_catalogue.txt"));
            }
            match command.output() {
                Ok(o) => {
                    fs::write(out.join(format!("{name}.stdout")), &o.stdout).expect("write stdout");
                    fs::write(out.join(format!("{name}.stderr")), &o.stderr).expect("write stderr");
                    let expected = fs::read(root.join("expected").join(format!("{name}.txt")))
                        .expect("expected");
                    let equal = o.stdout == expected;
                    println!("{name}: exit={} byte_match={equal}", o.status);
                    if !o.status.success() || !equal {
                        failures += 1;
                    }
                }
                Err(e) => {
                    println!("{name}: {e}");
                    failures += 1;
                }
            }
        }
    }
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
