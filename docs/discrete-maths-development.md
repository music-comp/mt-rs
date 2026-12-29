# Checking the mathematics dependency

## Staged harmonic development

The library requests `music-comp-discrete-maths = "0.2.0"`. For local development
before registry publication, package the reviewed provider and pass its extracted
path to Cargo on the command line. The historical UAT checkout and its overrides
remain available for earlier evidence.

| Candidate property | Value |
|---|---|
| Local discrete-maths release/0.2.x commit | `39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b` |
| Git tree | `28160b55101ee472dcef97c00a85d118a9209842` |
| Rust 1.95.0 archive SHA-256 | `45903683665bab2d6f9980df79b2c55404eac1d16a8df15f4e79f40d64b57cab` |

Start in an empty directory outside the source checkouts. Substitute the local
repository paths below. The commands require Rust 1.95.0 and the relevant
Cargo dependencies to be available.

```sh
git clone --no-hardlinks --branch release/0.2.x /path/to/discrete-maths provider-source
git -C provider-source checkout --detach 39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b
cargo +1.95.0 package --locked --manifest-path provider-source/Cargo.toml --target-dir provider-target
shasum -a 256 provider-target/package/music-comp-discrete-maths-0.2.0.crate
tar -xzf provider-target/package/music-comp-discrete-maths-0.2.0.crate
cat music-comp-discrete-maths-0.2.0/.cargo_vcs_info.json
git clone --no-hardlinks --branch release/0.9.x /path/to/mt-rs workspace
```

Check the digest and recorded commit. Other Cargo versions may produce different
archive bytes. From `workspace`, use the absolute path of the extracted package
in the following commands. This override applies only to the invocation.

```sh
cargo tree --locked --config 'patch.crates-io.music-comp-discrete-maths.path="/absolute/path/music-comp-discrete-maths-0.2.0"' -i music-comp-discrete-maths
cargo test --locked --config 'patch.crates-io.music-comp-discrete-maths.path="/absolute/path/music-comp-discrete-maths-0.2.0"' --workspace --all-features
cargo run --locked --config 'patch.crates-io.music-comp-discrete-maths.path="/absolute/path/music-comp-discrete-maths-0.2.0"' -p music-comp-mt --example periodic_harmonics
cargo run --locked --config 'patch.crates-io.music-comp-discrete-maths.path="/absolute/path/music-comp-discrete-maths-0.2.0"' -p music-comp-mt --example pure_fifths
cargo run --locked --config 'patch.crates-io.music-comp-discrete-maths.path="/absolute/path/music-comp-discrete-maths-0.2.0"' -p music-comp-mt --example two_routes_to_e
```

Confirm that the tree contains one maths package at the extracted path. If the
provider changes, package the new revision and recheck its identity and tests.
Keep overrides out of the shipped manifests and shared Cargo configuration.

## Registry handoff

The released mt-rs 0.8.0 used [discrete-maths 0.1.0](https://crates.io/crates/music-comp-discrete-maths/0.1.0). The two mt-rs manifests still carry their previous versions during UAT.

After separate authorisation to publish discrete-maths, verify the public 0.2.0
checksum. In a clean mt-rs checkout without Cargo overrides, resolve the
registry dependency and review the lockfile change.

```sh
cargo tree -i music-comp-discrete-maths
cargo metadata --locked --format-version 1
cargo fetch --locked
cargo test --locked --workspace --all-features
```

Require one 0.2.0 package with a crates.io source and the verified checksum.
Retire the feature-only CI patch, repeat the [release checks](skills/library/guides/12-maintenance-and-release.md)
and verify clean installs. Once separately approved, publish the mt-rs library
before its CLI.
