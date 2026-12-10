# G11-6 — prospective / UNRUN; zero-edge physical checks require planned12
set -eu
cargo run --release -p music-comp-mt --example geodesic -- \
  --start-orbit Q777 --start-pitch C3 --end-orbit Q777 --end-pitch C3
cargo run --release -p music-comp-mt --example geodesic -- \
  --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3 \
  --allow-inversions --list-all --duration half --bpm 120
