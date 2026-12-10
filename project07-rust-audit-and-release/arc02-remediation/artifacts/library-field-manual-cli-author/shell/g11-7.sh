# G11-7 — prospective / UNRUN; finite validation/output repair requires planned12
set -eu
cargo run --release -p music-comp-mt --example harmonize_melody -- \
  --sort=functional --export-midi harmonizations.mid
