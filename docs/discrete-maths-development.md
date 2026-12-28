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

The harmonic-series and logarithmic APIs on `feature/harmonics` require the reviewed D2 candidate. Those APIs are absent from the published 0.1.0 crate despite its identical version. Ordinary registry builds of this development branch cannot compile the new API. Feature CI uses `.github/harmonics.toml` to select the unpublished provider commit. That configuration is reserved for the feature branch and does not establish a registry release.

For a disposable rehearsal, use local repositories containing both feature branches. Substitute their absolute paths below and run from a new directory outside both checkouts.

```sh
git clone --no-hardlinks --branch feature/acoustics /path/to/discrete-maths provider-source
git -C provider-source checkout --detach a9aa43126ba695fe7c2289e331c64f2a5840ec24
cargo package --locked --manifest-path provider-source/Cargo.toml --target-dir provider-target
shasum -a 256 provider-target/package/music-comp-discrete-maths-0.1.0.crate
tar -xzf provider-target/package/music-comp-discrete-maths-0.1.0.crate
git clone --no-hardlinks --branch feature/harmonics /path/to/mt-rs workspace
mkdir .cargo
```

Create `.cargo/config.toml` in the new directory with this content. Cargo resolves the path relative to the directory containing `.cargo`.

```toml
[patch.crates-io]
music-comp-discrete-maths = { path = "music-comp-discrete-maths-0.1.0" }
```

Run these commands from the cloned workspace.

```sh
cd workspace
cargo tree -i music-comp-discrete-maths
cargo metadata --locked --format-version 1
cargo test --locked -p music-comp-mt --test harmonics_comparison
cargo run --locked -p music-comp-mt-cli --bin mt -- harmonics A2 --max-partial 7
```

The reviewed stable archive has SHA-256 `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`. Packaging toolchain differences can affect archive bytes. Check the unpacked `.cargo_vcs_info.json` for the pinned commit and the tree output for the temporary provider path. Metadata must contain one resolved `music-comp-discrete-maths` package at that path. The first tree command updates only the disposable lockfile. Run further Cargo commands from `workspace` so they see the same temporary patch.

Keep the patch out of shipped manifests and personal Cargo configuration. Release preparation still requires the provider to be published first, followed by a verified registry resolution and the ordinary release checks.
