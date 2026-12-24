# Developing against the discrete-maths candidate

The library depends on `music-comp-discrete-maths` 0.1.0. For this development
candidate, use provider commit `62ab685055a23771f5e443b04b2fdffa5b18e513`.
The adopter identity is the local commit containing this document. Record it
with `git rev-parse HEAD` from the adopter checkout. The checked-in lock
contains a path-resolved development dependency. A registry release lock and
unpatched package verification remain release work.

## Patched source checks

From the clean adopter checkout, adjust the provider path below to the separate
clean provider checkout. The subshell confines the temporary Cargo home and
target to these checks. Its configuration reaches nested Cargo invocations
from Clippy and llvm-cov. Only existing download caches are linked.

```sh
(
    set -eu
    provider=/absolute/path/to/discrete-maths
    test "$(git -C "$provider" rev-parse HEAD)" = 62ab685055a23771f5e443b04b2fdffa5b18e513
    test -z "$(git -C "$provider" status --porcelain)"
    test -z "$(git status --porcelain)"
    printf 'Adopter: '
    git rev-parse HEAD
    original_home=${CARGO_HOME:-"$HOME/.cargo"}
    scratch=$(mktemp -d)
    printf 'Scratch: %s\n' "$scratch"
    mkdir "$scratch/cargo-home"
    for cache in registry git; do
        if [ -d "$original_home/$cache" ]; then
            ln -s "$original_home/$cache" "$scratch/cargo-home/$cache"
        fi
    done
    cat > "$scratch/cargo-home/config.toml" <<EOF_CONFIG
[patch.crates-io]
music-comp-discrete-maths = { path = "$provider" }
EOF_CONFIG
    export CARGO_HOME="$scratch/cargo-home"
    export CARGO_TARGET_DIR="$scratch/target"
    cargo metadata --locked --format-version 1 > "$scratch/metadata.json"
    cargo tree --locked -p music-comp-mt --edges normal
    cargo fmt --all -- --check
    cargo test --workspace --all-features --locked
    make lint
    make docs
    make coverage-check
    cargo +1.91.0 test --workspace --all-features --locked
)
```

Inspect `metadata.json` in the printed scratch directory. The provider's
package ID and `manifest_path` must resolve to the selected checkout. These
checks establish the local source pair and its development lock.

## Unpatched package check

Run the native gate from the adopter checkout in the original shell. The
subshell has ended, so its Cargo home and target exports no longer apply.
Any pre-existing user Cargo configuration still applies and must be accounted
for when interpreting the result.

```sh
make package-check
```

This native check can fail until the provider is available in the registry.
The final staged proof uses a disposable Git archive of each exact revision.
Add the provider as a workspace member and give mt its versioned local path
only in the stage. Keep the source lock unchanged and run `make package-check`
with normal registry access and no Cargo patch. Inspect all three archives,
then use a fresh client with explicit paths and temporary patches to the
extracted packages. Confirm both manifest paths in Cargo metadata and the
normal dependency tree. The CLI also needs patches to the extracted mt and
provider, since a published mt with the same version can shadow the candidate.
Compare the D-bass identification and mode/verification outputs with the source
CLI. Staging establishes package composition, not registry publication.
