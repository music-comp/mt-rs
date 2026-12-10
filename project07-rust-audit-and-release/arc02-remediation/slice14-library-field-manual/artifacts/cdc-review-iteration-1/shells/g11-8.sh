# G11-8 — complete exercise
set -eu
cargo run --release -p music-comp-mt --locked --example distance_matrix > chord-distances.csv
cargo run --release -p music-comp-mt --locked --example farthest
cargo run --release -p music-comp-mt --locked --example oth_ridge_verify
