# G11-8 — prospective / UNRUN; run from the repository root
set -eu
cargo run --release -p music-comp-mt --example distance_matrix > chord-distances.csv
cargo run --release -p music-comp-mt --example farthest
cargo run --release -p music-comp-mt --example oth_ridge_verify
