#!/usr/bin/env bash
# Rebuild the 0.7.3 reference and the requested pair in a new temporary directory.
# Arguments are two repository paths, an exact mt-rs revision and optionally
# the successful staging directory produced for that same pair.
set -euo pipefail
if [[ $# -lt 3 || $# -gt 4 ]]; then
  echo "usage: $0 DISCRETE_MATHS_REPO MT_REPO MT_COMMIT [STAGE_DIR]" >&2
  exit 2
fi
probes=$(cd "$(dirname "$0")" && pwd -P)
dm=$(cd "$1" && pwd -P)
mt=$(cd "$2" && pwd -P)
candidate=$(git -C "$mt" rev-parse --verify "$3^{commit}")
provider=b6241fabca5f9e50694f16feadda222c49e129ab
reference=2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef
scratch=$(mktemp -d)
scratch=$(cd "$scratch" && pwd -P)
echo "Replay $candidate with $provider in $scratch"
if [[ $# = 4 ]]; then stage=$(cd "$4" && pwd -P); fi
mkdir "$scratch"/{provider,reference,candidate,home}
git -C "$dm" archive "$provider" | tar -xf - -C "$scratch/provider"
git -C "$mt" archive "$reference" | tar -xf - -C "$scratch/reference"
git -C "$mt" archive "$candidate" | tar -xf - -C "$scratch/candidate"
grep -Fq "ref: $provider" "$scratch/candidate/.github/actions/discrete-maths/action.yml"
if [[ -d "${CARGO_HOME:-$HOME/.cargo}/registry" ]]; then
  ln -s "${CARGO_HOME:-$HOME/.cargo}/registry" "$scratch/home/registry"
fi
export CARGO_HOME="$scratch/home"
cd "$scratch"
observe() {
  local side=$1 d=$2 lib=$3 probe
  for probe in finite-music exchange; do
    rustc --edition 2021 -D warnings -L "dependency=$d/deps" \
      --extern "music_comp_mt=$lib" "$probes/$probe.rs" -o "$side-$probe"
    "./$side-$probe" > "$side-$probe.txt"
  done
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
  for probe in finite-music exchange cli; do
    if [[ $side != reference ]]; then cmp "reference-$probe.txt" "$side-$probe.txt"; fi
    shasum -a 256 "$side-$probe.txt"
  done
}
for side in reference candidate; do
  export CARGO_TARGET_DIR="$scratch/$side-target"
  if [[ $side = candidate ]]; then
    printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "%s/provider" }\n' "$scratch" > "$CARGO_HOME/config.toml"
  fi
  (cd "$side" && cargo build --locked -p music-comp-mt && cargo build --locked -p music-comp-mt-cli)
  observe "$side" "$CARGO_TARGET_DIR/debug" "$CARGO_TARGET_DIR/debug/libmusic_comp_mt.rlib"
done
if [[ $# = 4 ]]; then
  grep -Fxq 'exit 0' "$stage/status"
  d="$stage/client-target/debug"
  lib=$(python3 - "$d" <<'PY'
import json, sys
from pathlib import Path
d = Path(sys.argv[1])
entry, = [p for p in (d/'.fingerprint').glob('music-comp-mt-*/lib-music_comp_mt.json')
          if json.loads(json.loads(p.read_text())['features']) == ['default']]
print(d/'deps'/('libmusic_comp_mt-'+entry.parent.name.split('-')[-1]+'.rlib'))
PY
)
  observe staged "$d" "$lib"
fi
echo PASS
