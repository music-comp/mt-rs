# Project11 Arc01 CC return

## Proposed outcome

Implementation and local checks are complete. Propose S1–S5 for independent acceptance. The compatibility matrix supports S6. Packaging and independent composition remain with the coordinator and reviewers.

## Files for integration

- `crates/mt/src/oth/chord_action.rs` adds the musical actions and typed raw-input errors.
- `crates/mt/src/oth/mod.rs` exports the public types.
- `crates/mt/tests/musical_actions.rs` checks direct arithmetic, all catalogue transporters and slot relabelling.
- `crates/mt/examples/musical_actions.rs` derives the connector and both readings from the public API.

No manifest, CLI, dependency or existing error behaviour changes were made. The local logs and this report are evidence only and should remain outside the source integration.

## Design choices

`ChordAction` accepts every validated `PcChord`, including non-OTH sets. Its separate catalogue exposes the 228 legal OTH chords. The provider validates and caches the action on all 495 four-class sets. The existing quintal transposition and inversion functions handle set conversion. Entered order remains intact, and inversion switches quintal and quartal stack kinds without re-rooting. Signed offsets are normalized before arithmetic.

`SlotPermutation` maps old positions to new positions and uses the provider group and finite action on the three pairings. Results have deterministic lexical order. The formal pairing is 01|23. This action does not alter pitch classes or specify sounding register.

## Verification

Stable Rust 1.101.0 and Rust 1.91.0 both passed the following checks with the offline 0.2.0 override. The corresponding logs are in the disposable export.

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `cargo test --locked --workspace --all-features`
- `cargo test --locked -p music-comp-mt --no-default-features`
- `cargo test --locked -p music-comp-mt --features midi`
- `cargo test --locked -p music-comp-mt --features serde`
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps`
- `cargo test --locked --release --workspace --all-features`

The stable focused test and `cargo run --locked -p music-comp-mt --example musical_actions` also passed. The tests cover 51,984 legal ordered pairs, 14 orbits, 5,472 witnesses and multiplicities 47,592 / 3,456 / 864 / 72 for zero / one / two / four witnesses. The slot checks cover all 24 permutations, all pairing transporters, the eight-element formal stabilizer, four-element kernel and six-element image. The example derives C⟨5⟩ and shows T0 and I9, with I9 changing CGDA to ADGC.

## Finding and correction

The first selector counted two pure parents without checking their relationship to the supplied dyads. A focused test exposed C♯–G♯ as the first such connector. The corrected selector requires a pure parent containing each original dyad. The resulting D–A connector passes the test and example. No further implementation correction was needed.

## Review boundary

The coordinator owns canonical integration, package verification and commits. Sol owns independent slice review. No Git or remote writes were performed. No independent acceptance is claimed here.
