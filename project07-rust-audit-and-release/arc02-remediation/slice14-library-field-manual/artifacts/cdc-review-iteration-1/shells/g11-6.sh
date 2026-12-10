# G11-6 — complete exercise
set -eu
cargo run --release -p music-comp-mt --locked --example geodesic -- \
  --start-orbit Q777 --start-pitch C3 --end-orbit Q777 --end-pitch C3
cargo run --release -p music-comp-mt --locked --example geodesic -- \
  --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3 \
  --allow-inversions --list-all --duration half --bpm 120
