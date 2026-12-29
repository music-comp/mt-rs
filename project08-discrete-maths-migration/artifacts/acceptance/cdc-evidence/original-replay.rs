use std::{
    error::Error,
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
type Res<T> = Result<T, Box<dyn Error>>;
fn run(mut cmd: Command, out: &Path, err: &Path, success: bool) -> Res<()> {
    let desc = format!("{cmd:?}");
    let status = cmd
        .stdout(Stdio::from(File::create(out)?))
        .stderr(Stdio::from(File::create(err)?))
        .status()?;
    if status.success() != success {
        return Err(format!("unexpected status {status}: {desc}").into());
    }
    Ok(())
}
fn compile(source: &Path, output: &Path, deps: &Path, extra: &[(&str, PathBuf)]) -> Res<Command> {
    let mut c = Command::new("rustc");
    c.args(["+1.95.0", "--edition=2021", "-O", "-Dwarnings", "-L"])
        .arg(format!("dependency={}", deps.display()));
    for (name, path) in extra {
        c.arg("--extern").arg(format!("{name}={}", path.display()));
    }
    c.arg(source).arg("-o").arg(output);
    Ok(c)
}
fn main() -> Res<()> {
    let root = PathBuf::from(
        std::env::var_os("CDC_REPLAY_ROOT")
            .unwrap_or_else(|| "/private/tmp/cdc-paired-acceptance-0MGTLX".into()),
    );
    let archive = PathBuf::from(std::env::var_os("CDC_DM_ARTIFACTS").unwrap_or_else(|| {
        "/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/planning/artifacts".into()
    }));
    let renderer = root.join("cc-four-returns");
    let src = root.join("cc-four-returns.rs");
    let mut c = Command::new("rustc");
    c.args(["+1.95.0", "--edition=2024", "-O", "-Dwarnings"])
        .arg(src)
        .arg("-o")
        .arg(&renderer);
    run(
        c,
        &root.join("evidence/renderer-compile.txt"),
        &root.join("evidence/renderer-compile.err"),
        true,
    )?;
    let expectedwalk = fs::read(archive.join("four-returns/walk.txt"))?;
    let expectedmidi = fs::read(archive.join("four-returns/Four-returns.mid"))?;
    for v in ["reference", "mt08", "mt09"] {
        let out = root.join(format!("original-{v}"));
        fs::create_dir_all(out.join("check/src"))?;
        let target = root.join(format!("replay-target-{v}/release"));
        let deps = target.join("deps");
        let lib = target.join("libmusic_comp_mt.rlib");
        let extra = [("music_comp_mt", lib)];
        for (name, source) in [
            ("harmony", archive.join("check-harmony.rs")),
            ("transport", archive.join("four-returns/transport.rs")),
        ] {
            let c = compile(&source, &out.join(name), &deps, &extra)?;
            run(
                c,
                &out.join(format!("{name}-compile.txt")),
                &out.join(format!("{name}-compile.err")),
                true,
            )?;
            run(
                Command::new(out.join(name)),
                &out.join(format!("{name}.txt")),
                &out.join(format!("{name}.err")),
                true,
            )?;
        }
        let walk = fs::read(out.join("transport.txt"))?;
        assert_eq!(walk, expectedwalk);
        fs::write(out.join("walk.txt"), walk)?;
        let mut c = Command::new(&renderer);
        c.arg(out.join("walk.txt"))
            .arg(out.join("Four-returns.mid"));
        run(c, &out.join("render.txt"), &out.join("render.err"), true)?;
        assert_eq!(fs::read(out.join("Four-returns.mid"))?, expectedmidi);
        let midly = fs::read_dir(&deps)?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .find(|p| {
                p.file_name().is_some_and(|n| {
                    n.to_string_lossy().starts_with("libmidly-")
                        && n.to_string_lossy().ends_with(".rlib")
                })
            })
            .ok_or("midly missing")?;
        fs::copy(
            archive.join("four-returns/check/src/main.rs"),
            out.join("check/src/main.rs"),
        )?;
        let compilecheck = |name: &str| -> Res<()> {
            let c = compile(
                &out.join("check/src/main.rs"),
                &out.join(name),
                &deps,
                &[("midly", midly.clone())],
            )?;
            run(
                c,
                &out.join(format!("{name}-compile.txt")),
                &out.join(format!("{name}-compile.err")),
                true,
            )
        };
        compilecheck("strict")?;
        run(
            Command::new(out.join("strict")),
            &out.join("strict.txt"),
            &out.join("strict.err"),
            true,
        )?;
        println!(
            "{v}: harmony,9600 checks,49 rows,698 MIDI bytes and strict four-voice52attacks PASS"
        );
        if v == "mt09" {
            for control in ["pitch", "onset", "cutoff"] {
                let mut bytes = expectedmidi.clone();
                match control {
                    "pitch" => {
                        let i = bytes
                            .windows(3)
                            .position(|w| w == [0x90, 48, 78])
                            .ok_or("note missing")?;
                        bytes[i + 1] = 49;
                    }
                    "onset" => {
                        let i = bytes
                            .windows(3)
                            .position(|w| w == [0x90, 48, 78])
                            .ok_or("note missing")?;
                        assert_eq!(bytes[i - 1], 0);
                        bytes[i - 1] = 1;
                    }
                    _ => {
                        let i = bytes.len() - 4;
                        assert_eq!(&bytes[i..], &[0, 255, 47, 0]);
                        bytes[i] = 1;
                    }
                }
                fs::write(out.join("Four-returns.mid"), bytes)?;
                let name = format!("negative-{control}");
                compilecheck(&name)?;
                run(
                    Command::new(out.join(&name)),
                    &out.join(format!("{name}.txt")),
                    &out.join(format!("{name}.err")),
                    false,
                )?;
                println!("negative control {control}: rejected");
            }
            fs::write(out.join("Four-returns.mid"), &expectedmidi)?;
        }
    }
    Ok(())
}
