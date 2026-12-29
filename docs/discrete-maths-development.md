# Checking the mathematics dependency

## Run the release branch

Use Rust 1.91 or later and Git. In a new checkout, verify the dependency
before running the workspace tests.

```sh
git clone --branch release/0.9.x https://github.com/music-comp/mt-rs.git
cd mt-rs
cargo tree --locked -i music-comp-discrete-maths
cargo test --locked --workspace --all-features
```

The tree should show one copy of `music-comp-discrete-maths`. The library
depends on it directly and the CLI uses it through the library. You can
now run the [examples](examples.md) and [field manual](skills/library/SKILL.md)
commands from the workspace root.

If the tree shows a Git revision or local path, check your Cargo configuration
for an old `[patch.crates-io]` entry. A fresh checkout uses crates.io.
Keep any unrelated settings when removing a local override.

## Registry handoff

When updating discrete-maths, review the library requirement in
[crates/mt/Cargo.toml](../crates/mt/Cargo.toml) and the corresponding
[lockfile](../Cargo.lock) changes. Compare the resolved version and checksum
with [the published crate](https://crates.io/crates/music-comp-discrete-maths).
Check that Cargo reports a registry source for that package.

```sh
cargo metadata --locked --format-version 1
cargo fetch --locked
cargo run --locked -p music-comp-mt --example periodic_harmonics
cargo run --locked -p music-comp-mt --example pure_fifths
cargo run --locked -p music-comp-mt --example two_routes_to_e
```

The studies check tuning grids, the drift of a chain of fifths and two
routes to the same pitch class. Repeat the
[release checks](skills/library/guides/12-maintenance-and-release.md)
and verify a fresh application before publishing the library and then the CLI.
