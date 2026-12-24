#!/usr/bin/env bash
# Usage: bash replay.sh /path/to/discrete-maths /path/to/mt-rs
# Requires Git, tar, Python 3, Rust stable, Cargo, shasum and the local commits below.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
dm=$(cd "$1" && pwd)
mt=$(cd "$2" && pwd)
work=$(mktemp -d)
echo "Retaining comparison files in $work"
cd "$work"
export CARGO_HOME="$work/cargo"
mkdir "$CARGO_HOME"
if test -n "${REPLAY_CACHE:-}"; then
  mkdir -p "$CARGO_HOME/registry"
  cp -R "$REPLAY_CACHE/registry/index" "$REPLAY_CACHE/registry/cache" "$CARGO_HOME/registry/"
  export CARGO_NET_OFFLINE=true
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
  (cd mt && cargo +stable build --locked --release --all-features -p music-comp-mt --lib --example geodesic --example orbit_progression --example harmonize_melody)
  dir="$CARGO_TARGET_DIR/release"
  rustc +stable --edition 2021 -O -Dwarnings -L "dependency=$dir/deps" \
    --extern "music_comp_mt=$dir/libmusic_comp_mt.rlib" "$here/graph-proof.rs" -o graph-proof
  rustc +stable --edition 2021 -O -Dwarnings -L "dependency=$dir/deps" \
    --extern "music_comp_mt=$dir/libmusic_comp_mt.rlib" "$here/music6.rs" -o compare-music
  ./compare-music > music.txt
  rustc +stable --edition 2021 -O -Dwarnings -L "dependency=$dir/deps" --extern "music_comp_mt=$dir/libmusic_comp_mt.rlib" "$here/musical-oracle.rs" -o musical-oracle
  ./musical-oracle
  shasum -a 256 music.txt
  bash "$here/perform.sh" "$dir/examples"
  python3 "$here/events.py"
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
run_pair previous 62ab685055a23771f5e443b04b2fdffa5b18e513 201904aa3839ca167e4ec9439985611cf7d9b29a
run_pair candidate 2f32bf25ec4bca03190626ffd6351d9b56ad703f e0481968d9b093d381e169a0305c89e002a05259
for f in music.txt graph.bin wire.txt return.mid return.txt functional.mid functional.txt melody.mid melody.txt; do
  cmp "reference/$f" "previous/$f"
  cmp "reference/$f" "candidate/$f"
done
for f in return.mid functional.mid melody.mid; do cmp "candidate/$f" "$here/$f";done
echo "PASS. Both pairs match the 0.7.3 graph, wire, assignment, harmonisation and performance fixtures."
