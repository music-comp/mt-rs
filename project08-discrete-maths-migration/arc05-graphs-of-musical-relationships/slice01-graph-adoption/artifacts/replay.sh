#!/usr/bin/env bash
# Usage: bash replay.sh /path/to/discrete-maths /path/to/mt-rs
# Requires Git, tar, Rust stable, Cargo, shasum and the local commits below.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
dm=$(cd "$1" && pwd)
mt=$(cd "$2" && pwd)
work=$(mktemp -d)
echo "Retaining comparison files in $work"
cd "$work"
export CARGO_HOME="$work/cargo"
mkdir "$CARGO_HOME"
if test -d "$HOME/.cargo/registry"; then
  ln -s "$HOME/.cargo/registry" "$CARGO_HOME/registry"
fi
run_pair() (
  label=$1
  provider=$2
  consumer=$3
  mkdir -p "$label/mt" "$label/dm"
  cd "$label"
  git -C "$mt" archive "$consumer" | tar -xf - -C mt
  if test "$provider" != none; then
    git -C "$dm" archive "$provider" | tar -xf - -C dm
    mkdir -p mt/.cargo
    printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "%s/dm" }\n' "$PWD" > mt/.cargo/config.toml
  fi
  export CARGO_TARGET_DIR="$PWD/target"
  (cd mt && cargo +stable build --locked --release --all-features -p music-comp-mt --lib --example geodesic)
  dir="$CARGO_TARGET_DIR/release"
  rustc +stable --edition 2021 -O -Dwarnings -L "dependency=$dir/deps" \
    --extern "music_comp_mt=$dir/libmusic_comp_mt.rlib" "$here/graph-proof.rs" -o graph-proof
  ./graph-proof > graph.bin
  shasum -a 256 graph.bin
  json=("$dir"/deps/libserde_json-*.rlib)
  test "${#json[@]}" = 1
  rustc +stable --edition 2021 -O -Dwarnings -L "dependency=$dir/deps" \
    --extern "music_comp_mt=$dir/libmusic_comp_mt.rlib" --extern "serde_json=${json[0]}" \
    "$here/wire.rs" -o wire
  ./wire > wire.txt
  shasum -a 256 wire.txt
  args=(--start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3)
  "$dir/examples/geodesic" "${args[@]}" --list-all > paths.txt
  "$dir/examples/geodesic" "${args[@]}" --export-midi fixed.mid > fixed.txt
  "$dir/examples/geodesic" "${args[@]}" --allow-inversions --export-midi route.mid > picked.txt
  # The CLI finishes its list with a blank line. Restore that final separator.
  { cat "$here/paths.txt"; printf '\n'; } | cmp - paths.txt
  for f in fixed.mid fixed.txt route.mid picked.txt; do cmp "$here/$f" "$f"; done
)
run_pair reference none 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef
run_pair previous e715c3c16e17875d72904c168fbb3c36b88381e6 974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c
run_pair candidate 8e6cd5266a6b7bc0298403eef1754bc609b44ad7 24226d8cda266404ed5bc38cf1ba947bc31a769c
cmp reference/graph.bin previous/graph.bin
cmp reference/graph.bin candidate/graph.bin
cmp reference/wire.txt previous/wire.txt
cmp reference/wire.txt candidate/wire.txt
echo "PASS. Both pairs match the 0.7.3 transcript and musical fixtures."
