#!/usr/bin/env bash
# Run with Bash, a stable Rust toolchain and the discrete-maths planning worktree.
# Git exports supply the pinned code. Only a fresh temporary directory is written.
set -euo pipefail
if [[ $# != 1 ]]; then
  echo "usage: bash replay.sh DISCRETE_MATHS_PLANNING_WORKTREE" >&2
  exit 2
fi
here=$(cd "$(dirname "$0")" && pwd -P)
project=$(cd "$here/../../.." && pwd -P)
dm=$(cd "$1" && pwd -P)
reference=2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef
provider=e715c3c16e17875d72904c168fbb3c36b88381e6
candidate=974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c
work=$(mktemp -d)
work=$(cd "$work" && pwd -P)
echo "Replaying $reference and $candidate with $provider under $work"
mkdir "$work"/{dm,reference,candidate,home}
git -C "$dm" archive "$provider" | tar -xf - -C "$work/dm"
git -C "$project/.." archive "$reference" | tar -xf - -C "$work/reference"
git -C "$project/.." archive "$candidate" | tar -xf - -C "$work/candidate"
grep -Fq "ref: $provider" "$work/candidate/.github/actions/discrete-maths/action.yml"
if [[ -d "${CARGO_HOME:-$HOME/.cargo}/registry" ]]; then
  ln -s "${CARGO_HOME:-$HOME/.cargo}/registry" "$work/home/registry"
fi
export CARGO_HOME="$work/home"
coordinates="$project/arc02-coordinates-and-intervals/slice03-harmonizer-and-composition/artifacts"
sets="$project/arc03-finite-sets-and-transformations"
clients=(
  "$dm/project01-extract-general-maths/arc01-cyclic-structure/artifacts/parity.rs"
  "$project/arc01-cyclic-baseline/slice02-dyad-integration/artifacts/compare-dyads.rs"
  "$coordinates"/{coordinates,spelling,voices}.rs
  "$sets/slice01-set-actions/artifacts"/{finite-music,exchange}.rs
  "$sets/slice02-identification-and-harmony/artifacts/pivots.rs"
  "$here/../../slice01-stack-identities/artifacts/stack-check.rs"
  "$here/all-voices.rs"
)
cd "$work"
for side in reference candidate; do
  if [[ $side = candidate ]]; then
    printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "%s/dm" }\n' "$work" > "$CARGO_HOME/config.toml"
  fi
  export CARGO_TARGET_DIR="$work/$side-target"
  (cd "$side" && cargo build --locked --release -p music-comp-mt && cargo build --locked --release -p music-comp-mt-cli)
  d="$CARGO_TARGET_DIR/release"
  records=0
  for source in "${clients[@]}"; do
    name=$(basename "$source" .rs)
    rustc --edition 2021 -O -L "dependency=$d/deps" --extern "music_comp_mt=$d/libmusic_comp_mt.rlib" "$source" -o "$side-$name"
    "./$side-$name" > "$side-$name.txt"
    if [[ $side = candidate ]]; then cmp "reference-$name.txt" "$side-$name.txt"; fi
    if [[ $name = all-voices ]]; then
      cat "$side-$name.txt"
    else
      records=$((records + $(wc -l < "$side-$name.txt")))
    fi
  done
  test "$records" -eq 162663
  echo "$side $records rows"
  {
    "$d/mt" oth identify D3 A3 G4 C5
    "$d/mt" oth identify D3 A3 C4 G4
    "$d/mt" oth identify D A G C
    "$d/mt" oth identify C G Db Ab
    "$d/mt" oth identify C3 G3 D4 A4
    "$d/mt" oth identify --dyads C G B 'F#'
    "$d/mt" oth identify --dyads E B C G
    "$d/mt" oth identify E B C G
  } > "$side-cli.txt"
done
cmp reference-cli.txt candidate-cli.txt
echo "PASS source transcripts, exhaustive MIDI inputs and eight CLI calls"
