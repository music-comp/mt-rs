use std::{
    error::Error,
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
type Res<T> = Result<T, Box<dyn Error>>;
fn execute(mut cmd: Command, out: &Path, err: &Path) -> Res<()> {
    let desc = format!("{cmd:?}");
    let status = cmd
        .stdout(Stdio::from(File::create(out)?))
        .stderr(Stdio::from(File::create(err)?))
        .status()?;
    if !status.success() {
        return Err(format!("{desc}: {status}; see {}", err.display()).into());
    }
    Ok(())
}
fn main() -> Res<()> {
    let root = PathBuf::from(
        std::env::var_os("CDC_REPLAY_ROOT")
            .unwrap_or_else(|| "/private/tmp/cdc-paired-acceptance-0MGTLX".into()),
    );
    let plan=PathBuf::from(std::env::var_os("CDC_MT_PROJECT").unwrap_or_else(|| "/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project08-discrete-maths-migration".into()));
    let probes = [
        (
            "dyads",
            "arc01-cyclic-baseline/slice02-dyad-integration/artifacts/compare-dyads.rs",
        ),
        (
            "coordinates",
            "arc02-coordinates-and-intervals/slice03-harmonizer-and-composition/artifacts/coordinates.rs",
        ),
        (
            "spelling",
            "arc02-coordinates-and-intervals/slice03-harmonizer-and-composition/artifacts/spelling.rs",
        ),
        (
            "finite",
            "arc03-finite-sets-and-transformations/slice01-set-actions/artifacts/finite-music.rs",
        ),
        (
            "actions",
            "arc03-finite-sets-and-transformations/slice02-identification-and-harmony/artifacts/actions.rs",
        ),
        (
            "stacks",
            "arc04-ordered-stacks-and-voicings/slice01-stack-identities/artifacts/stack-check.rs",
        ),
        (
            "musical",
            "arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/musical-oracle.rs",
        ),
        (
            "graph",
            "arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/graph-proof.rs",
        ),
        (
            "music6",
            "arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/music6.rs",
        ),
        (
            "wire",
            "arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/wire.rs",
        ),
    ];
    for v in ["reference", "mt08", "mt09"] {
        let outdir = root.join(format!("replay-{v}"));
        fs::create_dir_all(&outdir)?;
        let target = root.join(format!("replay-target-{v}/release"));
        let deps = target.join("deps");
        let json = fs::read_dir(&deps)?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .find(|p| {
                p.file_name().is_some_and(|n| {
                    n.to_string_lossy().starts_with("libserde_json-")
                        && n.to_string_lossy().ends_with(".rlib")
                })
            })
            .ok_or("serde_json rlib missing")?;
        let mathdeps = root.join(if v == "mt09" {
            "client02/target/release/deps"
        } else {
            "client01/target/release/deps"
        });
        let math = fs::read_dir(&mathdeps)?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .find(|p| {
                p.file_name().is_some_and(|n| {
                    n.to_string_lossy()
                        .starts_with("libmusic_comp_discrete_maths-")
                        && n.to_string_lossy().ends_with(".rlib")
                })
            })
            .ok_or("math rlib missing")?;
        for (name, source) in probes {
            let mut cmd = Command::new("rustc");
            cmd.args(["+1.95.0", "--edition=2021", "-O", "-Dwarnings", "-L"])
                .arg(format!("dependency={}", deps.display()))
                .arg("-L")
                .arg(format!("dependency={}", mathdeps.display()))
                .arg("--extern")
                .arg(format!("music_comp_discrete_maths={}", math.display()))
                .arg("--extern")
                .arg(format!(
                    "music_comp_mt={}",
                    target.join("libmusic_comp_mt.rlib").display()
                ))
                .arg("--extern")
                .arg(format!("serde_json={}", json.display()))
                .arg(plan.join(source))
                .arg("-o")
                .arg(outdir.join(name));
            execute(
                cmd,
                &outdir.join(format!("{name}-compile.txt")),
                &outdir.join(format!("{name}-compile.err")),
            )?;
            execute(
                Command::new(outdir.join(name)),
                &outdir.join(format!("{name}.out")),
                &outdir.join(format!("{name}.err")),
            )?;
            let bytes = fs::read(outdir.join(format!("{name}.out")))?;
            if v != "reference" {
                let expected = fs::read(root.join(format!("replay-reference/{name}.out")))?;
                if bytes != expected {
                    return Err(format!("mismatch: {v} {name}").into());
                }
            }
            println!("{v}\t{name}\tPASS\t{} bytes", bytes.len());
        }
    }
    Ok(())
}
