set -e
source_root=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x
consumer=/private/tmp/mt-rs-slice14-cc03-target/g12-parent-workspace/scratch/consumer
manifest="$consumer/Cargo.toml"
target="$consumer/target"
mkdir -p "$consumer/src"
cat > "$manifest" <<EOF
[package]
name = "mt-rs-maintenance-check"
version = "0.0.0"
edition = "2021"
publish = false

[workspace]

[dependencies]
music-comp-mt = { path = "$source_root/crates/mt", default-features = false }
EOF
cat > "$consumer/src/main.rs" <<'EOF'
use std::error::Error;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};

fn main() -> Result<(), Box<dyn Error>> {
    let chord = Chord::new(Pitch::from(G), Quality::Minor, Number::Triad);
    let notes = chord.notes()?;
    assert_eq!(notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(),
        ["G", "Bb", "D"]);
    Ok(())
}
EOF
cd "$consumer"
cargo +1.100.1 generate-lockfile --offline --manifest-path "$manifest"
CARGO_TARGET_DIR="$target" cargo +1.100.1 run --offline --locked --manifest-path "$manifest"
