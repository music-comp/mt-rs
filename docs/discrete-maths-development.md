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
