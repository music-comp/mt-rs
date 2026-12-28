# Checking the mathematics dependency

The local `uat/discrete-maths-0.2.0` branch starts at the reviewed harmonics commit `6f99e5e01ee041ab087848878579f2e09ae17cd0`. It tests both mt-rs crates against the same unpublished maths package. Keep this branch local until its provider is available to CI.

## Staged harmonic development

The library manifest requests `music-comp-discrete-maths = "0.2.0"`. The staged lock entry deliberately lacks a registry source and checksum. Only the UAT directory supplies a Cargo override. The older `.github/harmonics.toml` is specific to `feature/harmonics` and selects an earlier provider.

| Candidate property | Value |
|---|---|
| Local discrete-maths release/0.2.x commit | `7d2507691a6cfa6af33d0adceab5d98521df3576` |
| Git tree | `3672b6170f17bfc718697ec7142c0e0a8a2d97ee` |
| Stable Rust 1.101.0 archive SHA-256 | `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd` |

The existing UAT checkout is ready to use. To recreate it, start in an empty parent directory outside your source checkouts. Use local repositories that contain the candidate and this UAT branch. The placeholders below refer to their absolute paths.

```text
git clone --no-hardlinks --branch release/0.2.x /path/to/discrete-maths provider-source
git -C provider-source checkout --detach 7d2507691a6cfa6af33d0adceab5d98521df3576
cargo package --locked --manifest-path provider-source/Cargo.toml --target-dir provider-target
shasum -a 256 provider-target/package/music-comp-discrete-maths-0.2.0.crate
tar -xzf provider-target/package/music-comp-discrete-maths-0.2.0.crate
cat music-comp-discrete-maths-0.2.0/.cargo_vcs_info.json
git clone --no-hardlinks --branch uat/discrete-maths-0.2.0 /path/to/mt-rs workspace
mkdir .cargo
```

Check the archive digest and recorded commit. Packaging with another Cargo version can change the archive bytes. Place the following in `.cargo/config.toml` in this dedicated parent, alongside `workspace` and the unpacked crate. Keep personal Cargo settings and shipped manifests free of overrides.

```toml
[patch.crates-io]
music-comp-discrete-maths = { path = "music-comp-discrete-maths-0.2.0" }
```

From `workspace`, confirm that Cargo resolves exactly one maths package at that unpacked path and that the CLI reaches it through the library.

```text
cargo tree --locked -i music-comp-discrete-maths
cargo metadata --locked --format-version 1
cargo test --locked --workspace --all-features
cargo test --locked --release --workspace --all-features
cargo run --locked -p music-comp-mt --example periodic_harmonics
cargo run --locked -p music-comp-mt --example pure_fifths
cargo run --locked -p music-comp-mt-cli --bin mt -- harmonics A2 --max-partial 7
```

If UAT finds a provider defect, add a regression to discrete-maths, rebuild from the corrected commit and record the new tree and archive digest. Replace the staged input with a fresh extraction. Recheck resolution before repeating the tests.

## Registry handoff

The released mt-rs 0.8.0 used [discrete-maths 0.1.0](https://crates.io/crates/music-comp-discrete-maths/0.1.0). The two mt-rs manifests still carry their previous versions during UAT.

After UAT acceptance and separate authorisation to publish discrete-maths, verify the public 0.2.0 checksum. In a clean mt-rs checkout outside the UAT parent, with no Cargo overrides, resolve the registry dependency and review the lockfile change.

```text
cargo tree -i music-comp-discrete-maths
cargo metadata --locked --format-version 1
cargo fetch --locked
cargo test --locked --workspace --all-features
```

Require one 0.2.0 package with a crates.io source and the verified checksum. Retire the feature-only CI patch, repeat the [release checks](skills/library/guides/12-maintenance-and-release.md) and verify clean installs. Once separately approved, publish the mt-rs library before its CLI.
