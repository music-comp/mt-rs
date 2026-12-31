# Registered intervals in the integrated package

**31 December 2026.** Source `feature/written-intervals` at `af185874dadddce95e4d4b82b4dcd4afa5db6117`. The two accepted arcs remain on `release/0.10.x` at `a1f49957`. No package version or dependency changed.

## From the implementation to the checked revision

The [CC handoff](cc-handoff.md), [row walk](cc-ledger.md), [findings](findings.md) and [test record](results.txt) concern the candidate in an isolated working copy of `a1f49957`. In that handoff, the proposed ledger refers to the row walk here. The coordinator installed the source at `31ba6ba6`, reused the existing provider-backed pitch-class reduction, clarified the API contracts and doctests, added both C♭ recipe directions and printed both chromatic complements next to the written inversions. The legacy Interval display still renders both tritones as T. The [lesson](lesson.txt) prints quality and number separately.

CDC identified a remaining local negation in the old downward note operation. The coordinator corrected it in `af185874`. Provider differences from the unsigned count to zero give the descending displacement. Both directions now pass one signed displacement to the same placement code. Sound uses provider integration and pitch class uses cyclic translation. A zero move still preserves the note. The targeted raw-count oracle shares the provider and can share its errors. Literal musical fixtures and the [0.9.0 comparison](release-check/README.md) check different claims.

## Reproduce from the source root

The following passed on the corrected revision. Temporary target directories and quiet flags are omitted. Stable was Rust 1.95.0. Each workspace configuration included 80 passing library doctests.

```text
cargo fmt --all --check
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
cargo doc --offline --locked --workspace --all-features --no-deps
cargo test --offline --locked --workspace
cargo test --offline --locked --workspace --all-features
cargo test --offline --locked -p music-comp-mt --features midi --test written_intervals
cargo test --offline --locked -p music-comp-mt --features serde --test written_intervals
cargo +1.91.0 test --offline --locked -p music-comp-mt --all-features --test written_intervals
cargo +1.91.0 run --offline --locked -p music-comp-mt --example turn_an_interval_upside_down
cargo run --offline --locked -p music-comp-mt --example turn_an_interval_upside_down
cargo package --offline --locked -p music-comp-mt
cargo run --offline --locked --manifest-path target/package/music-comp-mt-0.9.0/Cargo.toml --example turn_an_interval_upside_down
```

The default, midi, serde and combined stable runs, the minimum-toolchain run and the packaged example produced byte-identical [output](lesson.txt). The extracted crate identifies the final commit. The README, lesson and both interval source files matched the checkout. The existing README release links point at files in local Git revision `release/0.9.x`. The new examples index links resolve in development. No remote publication was tested.

## Replay the three clients

After packaging, run the commands below from this artifact directory with the planning checkout in its usual location. Each client uses the extracted library. The [compatibility client](release-check/src/main.rs) also depends on registry 0.9.0. Both modes agree with the registry for every byte count, all ordered pairs of 1,792 pitch spellings and the sampled registered movements. This establishes compatibility only for the specified observations.

```text
cargo run --offline --locked --manifest-path release-check/Cargo.toml
cargo run --offline --locked --all-features --manifest-path release-check/Cargo.toml
cargo run --offline --locked --manifest-path client/Cargo.toml
cargo run --offline --locked --manifest-path composition/Cargo.toml
cargo run --offline --locked --all-features --manifest-path composition/Cargo.toml
```

The [CC client](client/src/main.rs) passed with [these results](client-output.txt). The [separate application](composition/src/main.rs) was prepared before the package was available. Its [review](composition/review.md) records the first compile adjustment, original package and corrected replay. The coordinator made the dependency paths relative and repeated both modes. They matched the reviewer’s [default](composition/default.txt) and [all-feature](composition/all-features.txt) output. The provider remains registry `music-comp-discrete-maths 0.2.0`. These clients need no local provider checkout.
