//! Rust 2024. Run in the mt workspace with the captured llvm-cov log,
//! llvm-cov-target directory and toolchain llvm-cov executable as arguments.
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    let args: Vec<_> = env::args_os().collect();
    let dir = PathBuf::from(&args[2]);
    let log = fs::read_to_string(&args[1]).unwrap();
    assert!(!log.contains("test result: FAILED"));
    let mut command = Command::new(&args[3]);
    command.arg("report").arg(dir.join("debug/mt")).arg(format!(
        "-instr-profile={}",
        dir.join("workspace.profdata").display()
    ));
    let mut count = 0;
    for run in log
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("Running "))
    {
        let path = run.rsplit_once(" (").unwrap().1.strip_suffix(')').unwrap();
        assert!(PathBuf::from(path).starts_with(&dir));
        command.arg("-object").arg(path);
        count += 1;
    }
    assert!(count >= 2);
    eprintln!("Included {count} executed suites and mt");
    let out = command
        .args(["-sources", "crates/mt/src", "crates/mt-cli/src"])
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success());
    let report = String::from_utf8(out.stdout).unwrap();
    print!("{report}");
    assert!(report.contains("chord_action.rs") && report.contains("cli.rs"));
    let rows = report.lines().find(|row| row.starts_with("TOTAL")).unwrap();
    let columns = rows.split_whitespace().collect::<Vec<_>>();
    let lines = columns[7].parse::<usize>().unwrap();
    let missed = columns[8].parse::<usize>().unwrap();
    assert!(lines > 5500 && missed * 10 <= lines);
}
