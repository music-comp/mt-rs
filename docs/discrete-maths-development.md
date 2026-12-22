# Developing against the discrete-maths candidate

The library depends on `music-comp-discrete-maths` 0.1.0. For this development
candidate, use provider commit `cf645966426b5dd5fd81d038263c5b50729db2e5`.
The adopter identity is the local commit containing this document. Record it
with `git rev-parse HEAD` from the adopter checkout. The checked-in lock
contains a path-resolved development dependency. A registry release lock and
unpatched package verification remain release work.

From the clean adopter checkout, with a separate clean provider checkout at
the exact revision above, run the following in a shell. Adjust the two paths
to the actual checkouts. The scratch configuration applies only to these
commands and is never committed or installed globally.

```sh
set -eu
provider=/absolute/path/to/discrete-maths
adopter=$(pwd)
test "$(git -C "$provider" rev-parse HEAD)" = cf645966426b5dd5fd81d038263c5b50729db2e5
test -z "$(git -C "$provider" status --porcelain)"
scratch=$(mktemp -d)
original_cargo=$(command -v cargo)
cat > "$scratch/patch.toml" <<EOF_PATCH
[patch.crates-io]
music-comp-discrete-maths = { path = "$provider" }
EOF_PATCH
cargo --config "$scratch/patch.toml" metadata --locked --format-version 1 > "$scratch/metadata.json"
cargo --config "$scratch/patch.toml" tree --locked -p music-comp-mt --edges normal
cargo --config "$scratch/patch.toml" test --workspace --all-features --locked
```

Check the provider's `manifest_path` and package ID in the metadata before
using the result. The dependency tree must contain the intended local
provider. For native Make targets, use a temporary Cargo wrapper and an isolated
Cargo home. Nested Cargo processes launched by Clippy and llvm-cov need the
patch in that home as well. The isolated home shares only the existing
download caches. This example handles the selected stable toolchain and the
exact minimum compiler.

```sh
original_home=${CARGO_HOME:-"$HOME/.cargo"}
mkdir "$scratch/bin" "$scratch/cargo-home"
cp "$scratch/patch.toml" "$scratch/cargo-home/config.toml"
for cache in registry git; do
    if [ -d "$original_home/$cache" ]; then
        ln -s "$original_home/$cache" "$scratch/cargo-home/$cache"
    fi
done
cat > "$scratch/bin/cargo" <<EOF_WRAPPER
#!/bin/sh
set -eu
if [ "\${1-}" = "+1.91.0" ]; then
    shift
    exec "$original_cargo" +1.91.0 --config "$scratch/patch.toml" "\$@"
fi
exec "$original_cargo" --config "$scratch/patch.toml" "\$@"
EOF_WRAPPER
chmod +x "$scratch/bin/cargo"
export CARGO_HOME="$scratch/cargo-home"
PATH="$scratch/bin:$PATH" CARGO_TARGET_DIR="$scratch/lint" make lint
PATH="$scratch/bin:$PATH" CARGO_TARGET_DIR="$scratch/docs" make docs
PATH="$scratch/bin:$PATH" CARGO_TARGET_DIR="$scratch/coverage" make coverage-check
PATH="$scratch/bin:$PATH" cargo +1.91.0 test --workspace --all-features --locked
```

The wrapper and patch are for source development only. Run the unpatched
`make package-check` separately when verifying release readiness. Registry
availability and the final staged package proof require their own checks.
