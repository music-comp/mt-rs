# G11-7 — complete exercise
set -eu
cargo run --release -p music-comp-mt --locked --example harmonize_melody -- \
  --sort=functional --export-midi harmonizations.mid
