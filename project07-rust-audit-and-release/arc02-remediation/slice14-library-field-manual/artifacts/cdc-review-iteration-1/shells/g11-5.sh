# G11-5 — complete exercise
set -eu
example_dir=$(mktemp -d)
printf 'Q777\n' > "$example_dir/orbits.txt"
cargo run --release -p music-comp-mt --locked --example orbit_progression -- \
  --input "$example_dir/orbits.txt" --root-pitch A7 --inversion 0 \
  --duration quarter --bpm 120 --export-midi "$example_dir/orbit-a7.mid"
printf 'MIDI destination: %s\n' "$example_dir/orbit-a7.mid"
