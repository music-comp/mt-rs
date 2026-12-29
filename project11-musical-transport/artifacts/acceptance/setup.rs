use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};
type R<T> = Result<T, Box<dyn Error>>;
fn copy(a: &Path, b: &Path) -> R<()> {
    fs::create_dir_all(b.parent().ok_or("parent")?)?;
    fs::copy(a, b)?;
    Ok(())
}
fn main() -> R<()> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() != 5 {
        return Err("usage: setup SCRATCH PLAN PROVIDER_FIXTURE_DIR LIBRARY_DIR".into());
    }
    let base = PathBuf::from(&args[1]);
    let plan = PathBuf::from(&args[2]);
    let fixtures = PathBuf::from(&args[3]);
    let library = PathBuf::from(&args[4]).canonicalize()?;
    let mut arcs = fs::read_dir(&plan)?
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().starts_with("arc"))
        .map(|e| e.path())
        .collect::<Vec<_>>();
    arcs.sort();
    if arcs.len() != 6 {
        return Err("expected six arcs".into());
    }
    let crate_dir = base.join("client");
    fs::create_dir_all(&crate_dir)?;
    let library = library.to_str().ok_or("non-UTF8 library path")?;
    let escaped = library.replace('\\', "\\\\").replace('"', "\\\"");
    fs::write(
        crate_dir.join("Cargo.toml"),
        format!(
            "[package]\nname = \"project11-replay\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nmusic-comp-mt = {{ path = \"{escaped}\" }}\n"
        ),
    )?;
    for (i, arc) in arcs.iter().enumerate() {
        let n = i + 1;
        let art = arc.join("artifacts");
        let slice = fs::read_dir(arc)?
            .filter_map(Result::ok)
            .find(|e| e.file_name().to_string_lossy().starts_with("slice01"))
            .ok_or("slice")?
            .path()
            .join("artifacts");
        let name = format!("arc{n}slice");
        let dest = crate_dir.join("src/bin").join(&name);
        copy(
            &slice.join(if n <= 3 { "oracle.rs" } else { "main.rs" }),
            &dest.join("main.rs"),
        )?;
        if n == 1 {
            copy(&slice.join("direct.rs"), &dest.join("direct.rs"))?;
        }
        if n >= 4 {
            copy(&slice.join("oracle.rs"), &dest.join("oracle.rs"))?;
        }
        copy(
            &slice.join("oracle.txt"),
            &base.join(format!("expected/{name}.txt")),
        )?;
        let name = format!("arc{n}review");
        let dest = crate_dir.join("src/bin").join(&name);
        let source = if n <= 4 {
            art.join("composition.rs")
        } else {
            art.join("composition/main.rs")
        };
        fs::create_dir_all(&dest)?;
        let mut text = fs::read_to_string(source)?;
        if n == 4 {
            let line = text
                .lines()
                .find(|l| l.contains("/examples/four_returns/walk.txt"))
                .ok_or("missing original fixture path")?;
            let literal = line.trim().trim_end_matches(',');
            text = text.replace(
                literal,
                "concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/src/bin/arc4review/walk.txt\")",
            );
            copy(&fixtures.join("walk.txt"), &dest.join("walk.txt"))?;
        }
        fs::write(dest.join("main.rs"), text)?;
        if n == 5 {
            for f in [
                "returns.rs",
                "four_returns_catalogue.txt",
                "four_returns_walk.txt",
            ] {
                copy(&art.join("composition").join(f), &dest.join(f))?;
            }
        }
        if n == 6 {
            for f in ["checks.rs", "four_returns_walk.txt"] {
                copy(&art.join("composition").join(f), &dest.join(f))?;
            }
        }
        copy(
            &art.join("composition.txt"),
            &base.join(format!("expected/{name}.txt")),
        )?;
    }
    Ok(())
}
