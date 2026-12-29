# CC · Harmonic returns

Proposed local implementation for Arc05, slice01. The coordinator owns the
canonical record and integration. This report makes no independent acceptance
claim.

## Files

- `crates/mt/src/oth/harmonic_return.rs` supplies checked walks, physical
  return maps, tree and group views, registered playback and local frames.
- `crates/mt/src/oth/harmonic_connection.rs` provides the internal bridge
  and typed errors for rule mismatches and invalid or duplicate labels.
- `crates/mt/src/oth/mod.rs` exports the new musical types.
- `crates/mt/tests/harmonic_return.rs` checks the two roots, both rules and
  families, signed predictions, reverse paths, local frames and the score.
- `crates/mt/examples/harmonic_return.rs` plays the attributed Four Returns
  itinerary, with the README and rustdoc explaining the result.

## Decisions and evidence

MT11-09 retains Arc04 registered traces and explicit fixed-index policy.
Four Returns reaches [50, 57, 67, 72] from [48, 55, 62, 69]; reverse
recovers the opening and four laps raise every pitch by twelve.

MT11-10 uses the provider's CycleBasis, loop_map, holonomy, tree_frames
and reframe. Two preferred roots produce distinct undirected trees.
The test checks all 373 fundamental walks per tree, both rules and all
eight states. The signed semitone sum divided by twelve predicts common-tone
scalar displacement; fixed-index playback preserves the opening. The
computed common-tone group has order four and the fixed-index group order
one. Native quartal ranks count predecessors, so comparisons use successor
coordinates. An order-three relabelling distinguishes the two conjugation
orders. Framed edge images additionally check labels at intermediate chords.

MT11-14 retains the existing provider and its graph machinery. No new
dependency, manifest or CLI change is proposed. MT11-15/16 receive focused
compatibility evidence here; the coordinator and independent reviewer own
the broader compiler, feature and package checks.

## Checks

- `cargo fmt --all -- --check` passed.
- `cargo test --locked --offline -p music-comp-mt --test harmonic_return`
  passed three tests.
- `cargo test --locked --offline -p music-comp-mt --doc` passed 69 tests.
- `cargo clippy --locked --offline -p music-comp-mt --all-targets -- -D warnings`
  passed.
- `cargo run --locked --offline -p music-comp-mt --example harmonic_return`
  produced the four laps and four finite returns.

Corrections during implementation included using native rank ordering for
image arrays, comparing families in successor coordinates, and reversing
routes without repeating the root. Playback and frame construction use
reusable views to avoid rebuilding connections for every query.
