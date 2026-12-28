# Checking the mathematics dependency

The released mt-rs 0.8.0 uses [music-comp-discrete-maths 0.1.0](https://crates.io/crates/music-comp-discrete-maths/0.1.0) from crates.io. Its [source tag](https://github.com/music-comp/discrete-maths/tree/0.1.0) points to `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae`. The workspace lockfile records the registry source and SHA-256 checksum.

## Verify a release checkout

Use a clean Cargo home or remove temporary `[patch.crates-io]` entries from your development configuration. Check the workspace root, its ancestors and the Cargo home for overrides.

```text
cargo fetch --locked
cargo tree --locked -i music-comp-discrete-maths
cargo test --locked --workspace --all-features
```

For a registry-backed release, the tree should show `music-comp-discrete-maths v0.1.0` without a local checkout path. Use `cargo metadata --locked --format-version 1` to inspect its registry source. The CLI depends on the library, which in turn depends on discrete-maths.

For packaging, external consumer checks and the minimum supported Rust version, see the [release guide](skills/library/guides/12-maintenance-and-release.md). The release procedure requires a compatible published provider and a verified registry checksum.

## Staged harmonic development

The harmonic APIs on `feature/harmonics` require the reviewed D3 candidate.
The published 0.1.0 crate lacks these APIs despite its identical version.
Feature CI uses `.github/harmonics.toml` for the unpublished provider.
The exact source revision is `7b48ba9fde71018741b0deab995296160a6f10f1`,
with tree `b3ac1cdd15d6807ac83e3f13660fab5f6977fa82`.
The reviewed stable archive SHA-256 is
`d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff`.

For a disposable rehearsal, create a new directory outside both source checkouts.
Clone both feature branches into that directory.
Substitute local repository paths below.

```sh
git clone --no-hardlinks --branch feature/acoustics /path/to/discrete-maths provider-source
git -C provider-source checkout --detach 7b48ba9fde71018741b0deab995296160a6f10f1
cargo package --locked --manifest-path provider-source/Cargo.toml --target-dir provider-target
shasum -a 256 provider-target/package/music-comp-discrete-maths-0.1.0.crate
tar -xzf provider-target/package/music-comp-discrete-maths-0.1.0.crate
git clone --no-hardlinks --branch feature/harmonics /path/to/mt-rs workspace
mkdir .cargo
```

Create `.cargo/config.toml` in the new directory with the following content.

```toml
[patch.crates-io]
music-comp-discrete-maths = { path = "music-comp-discrete-maths-0.1.0" }
```

Run from the cloned workspace. The first tree command updates only its
disposable lockfile. Inspect the tree and metadata for one provider at the
unpacked path. Check the archive's `.cargo_vcs_info.json` for the pinned
revision. Packaging toolchain differences can affect archive bytes.

```sh
cd workspace
cargo tree -i music-comp-discrete-maths
cargo metadata --locked --format-version 1
cargo test --locked -p music-comp-mt --test periodic_harmonics
cargo run --locked -p music-comp-mt --example periodic_harmonics
cargo run --locked -p music-comp-mt --example pure_fifths
cargo run --locked -p music-comp-mt-cli --bin mt -- harmonics A2 --max-partial 7
```

Keep patches out of shipped manifests and personal Cargo configuration.
Release preparation requires the provider to be published first, followed by
verified registry resolution and the ordinary release checks.
