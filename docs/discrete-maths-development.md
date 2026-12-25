# Developing against the discrete-maths candidate

The library depends on `music-comp-discrete-maths` 0.1.0. For this development
candidate, use provider commit `5be77b7b7c152044044c8aa820a12455f922ac6e`.
The adopter identity is the local commit containing this document. Record it
with `git rev-parse HEAD` from the adopter checkout. The checked-in lock
contains a path-resolved development dependency. A registry release lock and
unpatched package verification remain release work.

## Scoped source checks

From a clean adopter checkout, set `provider` to the absolute path of a clean
provider checkout at the revision above. The subshell creates a private Cargo
home, configuration, and target directory. Cargo's mutable registry and Git
caches stay private, including during nested Cargo invocations. The initial
fetch requires registry access. The scratch directory is retained for inspection
and can be removed after the checks. Run additional source commands inside
the same subshell after the configuration step.

~~~sh
(
    set -eu
    provider=/absolute/path/to/discrete-maths
    test "$(git -C "$provider" rev-parse HEAD)" = 5be77b7b7c152044044c8aa820a12455f922ac6e
    test -z "$(git -C "$provider" status --porcelain)"
    test -z "$(git status --porcelain)"
    test ! -e .cargo/config && test ! -e .cargo/config.toml
    rustup run 1.91.0 rustc --version
    rustup run 1.91.0 cargo --version
    rustup run 1.91.0 cargo fmt --version
    rustup run 1.91.0 cargo clippy --version
    printf 'Adopter: '
    git rev-parse HEAD
    scratch=$(mktemp -d)
    printf 'Scratch: %s\n' "$scratch"
    mkdir "$scratch/cargo-home"
    cat > "$scratch/cargo-home/config.toml" <<EOF_CONFIG
[patch.crates-io]
music-comp-discrete-maths = { path = "$provider" }
EOF_CONFIG
    export CARGO_HOME="$scratch/cargo-home"
    export CARGO_TARGET_DIR="$scratch/target"
    cargo fetch --locked
    cargo metadata --locked --format-version 1 > "$scratch/metadata.json"
    cargo tree --locked -p music-comp-mt --edges normal
    cargo fmt --all -- --check
    cargo test --workspace --all-features --locked
    make lint
    make docs
    make coverage-check
    cargo +1.91.0 test --workspace --all-features --locked
)
~~~

Install the selected toolchains and their required components before running
these checks. The coverage target also requires `cargo-llvm-cov` and the selected
toolchain's LLVM tools. The commands do not change the default toolchain.
Inspect `metadata.json` in the printed scratch directory. The provider package
ID and `manifest_path` must resolve to the selected checkout. Check the normal
tree and lock as well. Parent-directory Cargo configuration can still affect
resolution, so use a clean checkout outside other Cargo workspaces and inspect
the effective metadata.

## Unpatched package check

Run the native gate from the adopter checkout in the original shell. The
subshell has ended, so its Cargo home and target exports no longer apply.
Account for any pre-existing user Cargo configuration when interpreting the result.

~~~sh
make package-check
~~~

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
