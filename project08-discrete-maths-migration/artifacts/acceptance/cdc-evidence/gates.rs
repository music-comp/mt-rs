use std::{
    error::Error,
    fs::{self, File},
    path::PathBuf,
    process::{Command, Stdio},
};
type Res<T> = Result<T, Box<dyn Error>>;
fn gate(
    root: &std::path::Path,
    dir: &str,
    tc: &str,
    label: &str,
    args: &[&str],
    flags: bool,
) -> Res<bool> {
    let key = format!("{dir}-{tc}-{label}");
    let log = root.join("evidence").join(format!("{key}.log"));
    let out = File::create(&log)?;
    let err = out.try_clone()?;
    let mut cmd = Command::new("cargo");
    cmd.arg(format!("+{tc}"))
        .args(args)
        .current_dir(root.join(dir))
        .env("CARGO_TARGET_DIR", root.join(format!("target-{dir}-{tc}")))
        .env("CARGO_INCREMENTAL", "0")
        .env("CARGO_PROFILE_TEST_DEBUG", "0")
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err));
    if flags {
        cmd.env("RUSTFLAGS", "-Dwarnings");
    }
    let status = cmd.status()?;
    println!("{key}\t{}\t{}", status.code().unwrap_or(-1), log.display());
    Ok(status.success())
}
fn main() -> Res<()> {
    let root = PathBuf::from(
        std::env::var_os("CDC_REPLAY_ROOT")
            .unwrap_or_else(|| "/private/tmp/cdc-paired-acceptance-0MGTLX".into()),
    );
    let mut failures = Vec::new();
    for dir in ["dm01", "dm02", "mt08", "mt09"] {
        for tc in ["1.95.0", "1.91.0"] {
            let args = if dir.starts_with("dm") {
                vec!["test", "--all-features", "--locked", "--offline"]
            } else {
                vec![
                    "test",
                    "--workspace",
                    "--all-features",
                    "--locked",
                    "--offline",
                ]
            };
            if !gate(&root, dir, tc, "all", &args, true)? {
                failures.push(format!("{dir}-{tc}-all"));
            }
            if dir.starts_with("mt") {
                for (label, features) in [
                    ("default", None),
                    ("minimal", Some("")),
                    ("midi", Some("midi")),
                    ("serde", Some("serde")),
                    ("midi-serde", Some("midi,serde")),
                ] {
                    let mut args = vec!["test", "-p", "music-comp-mt", "--locked", "--offline"];
                    if let Some(features) = features {
                        args.push("--no-default-features");
                        if !features.is_empty() {
                            args.extend(["--features", features]);
                        }
                    }
                    if !gate(&root, dir, tc, label, &args, true)? {
                        failures.push(format!("{dir}-{tc}-{label}"));
                    }
                }
            }
        }
    }
    fs::write(root.join("evidence/gate-failures.txt"), failures.join("\n"))?;
    if !failures.is_empty() {
        return Err(format!("{} failed gates", failures.len()).into());
    }
    Ok(())
}
