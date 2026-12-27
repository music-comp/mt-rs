# Checking the published mathematics dependency

mt-rs 0.8.0 uses [music-comp-discrete-maths 0.1.0](https://crates.io/crates/music-comp-discrete-maths/0.1.0) from crates.io. The [source tag](https://github.com/music-comp/discrete-maths/tree/0.1.0) points to `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae`. The workspace lockfile records the registry source and SHA-256 checksum.

## Verify a checkout

Use a clean Cargo home or remove any temporary `[patch.crates-io]` entry from your development configuration. Check the workspace root, its ancestors and the Cargo home for overrides. CI and ordinary builds now use the same published dependency.

```text
cargo fetch --locked
cargo tree --locked -i music-comp-discrete-maths
cargo test --locked --workspace --all-features
```

The tree should show `music-comp-discrete-maths v0.1.0` without a local checkout path. Use `cargo metadata --locked --format-version 1` to inspect its registry source. The CLI depends on the library, which in turn depends on discrete-maths.

For packaging, external consumer checks and the minimum supported Rust version, see the [release guide](skills/library/guides/12-maintenance-and-release.md).

## Staged harmonic-series development

The new harmonic-series API needs the locally reviewed D1 operations.
They are absent from the published 0.1.0 crate even though the candidate
has the same version. Ordinary registry builds of this development branch
cannot compile the new API. The released 0.8.0 library and CLI continue to
use the published dependency. No registry configuration or lockfile in
the working checkout needs to change.

For a disposable rehearsal, create a new directory outside both checkouts.
Obtain local repositories containing the harmonic-series branch and the
discrete-maths commit `a5914c38efcb53fa9af9e041984ba71f25ebdd3f`.
Substitute their absolute paths for the two example paths below. Run these
commands from the new directory.

```sh
git clone --no-hardlinks /path/to/discrete-maths provider-source
git -C provider-source checkout --detach a5914c38efcb53fa9af9e041984ba71f25ebdd3f
cargo package --locked --manifest-path provider-source/Cargo.toml --target-dir provider-target
shasum -a 256 provider-target/package/music-comp-discrete-maths-0.1.0.crate
tar -xzf provider-target/package/music-comp-discrete-maths-0.1.0.crate
git clone --no-hardlinks --branch feature/harmonics /path/to/mt-rs workspace
mkdir .cargo
```

Create `.cargo/config.toml` in this directory with the following contents.
Cargo resolves the path relative to the directory containing `.cargo`.

```toml
[patch.crates-io]
music-comp-discrete-maths = { path = "music-comp-discrete-maths-0.1.0" }
```

Run the following commands from the cloned workspace.

```sh
cd workspace
cargo tree -i music-comp-discrete-maths
cargo metadata --locked --format-version 1
cargo test --locked -p music-comp-mt --test harmonics
```

The reviewed archive has SHA-256
`36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea`.
Packaging toolchain differences can affect archive bytes. Check the
unpacked `.cargo_vcs_info.json` for the pinned commit and the tree output
for the temporary provider path. Metadata must contain one resolved
`music-comp-discrete-maths` package at that path. The first tree command
updates only the disposable lockfile. Run further Cargo commands from
`workspace` so they see the same temporary patch.

This patch is for local development and review. The new API cannot be
built from the published dependency until a compatible provider release
is available and the consumer dependency is updated and verified. Keep
the patch out of shipped manifests and personal Cargo configuration.
