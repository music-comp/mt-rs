# Slice02 · Integrated evidence

**31 December 2026.** CC supplied the boundary study and public tests against `fccdcf6d`. The coordinator integrated them at `a1f49957bfe28f40a1404d5abdafc0efb839fd08` on `feature/one-key-two-names`, clarified the table and example index and documented the distinction between written range and MIDI on RegisteredNote. This second change affects documentation, the example and its tests. The executable library is the one verified in [Slice01](../../slice01-read-and-compare/cdc-verification.md).

## Run the integrated study

Use the source root at the revision above. The final command also requires the planning checkout. The [client](client/src/main.rs) is CC’s downstream check with a relocatable manifest pointing at the extracted crate. Its only direct dependency is that crate. The consumer verifies [the complete sequence](client-output.txt) and checks invalid inputs separately.

```text
cargo run --offline --locked -p music-comp-mt --example one_key_two_names
cargo package --offline --locked -p music-comp-mt
cargo run --offline --locked --manifest-path target/package/music-comp-mt-0.9.0/Cargo.toml --example one_key_two_names
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc01-one-key-two-names/slice02-find-the-boundary/artifacts/client/Cargo.toml
```

The [lesson output](lesson.txt) matched across checkout, package and Rust 1.91.0. The extracted package recorded the source SHA above and matched the source README and example byte for byte. The [release check](../../slice01-read-and-compare/artifacts/release-check/README.md) passed with default features and MIDI, including the extended glyph comparison. The fresh client resolved one registry music-comp-discrete-maths 0.2.0 through the extracted mt-rs. No provider upgrade or release took place.

## Additional integration checks

All the following passed. The workspace runs included 78 library doctests each. Six focused tests passed on 1.91.0. Separate temporary build directories kept the package, consumer and minimum-toolchain checks isolated.

```text
cargo fmt --all --check
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
cargo doc --offline --locked --workspace --all-features --no-deps
cargo test --offline --locked --workspace --all-features
cargo test --offline --locked --workspace
cargo +1.91.0 test --offline --locked -p music-comp-mt --all-features --test one_key_two_names
cargo +1.91.0 run --offline --locked -p music-comp-mt --example one_key_two_names
```

The coordinator checked all local study links and the existing release-branch README destinations against the local Git objects. These checks establish local reachability. The new lesson is available in this checkout and in its locally extracted package.
