# Arc04 CC return

The isolated source is frozen for independent review. No Git or remote actions were taken.

## Source

- `crates/mt/src/oth/harmonic_connection.rs` implements the finite connection, reusable registered view, route joins and comparisons.
- `crates/mt/src/oth/voicing_space.rs` exposes internal projection lookups.
- `crates/mt/src/quintal/base_space.rs` exposes the canonical graph internally.
- `crates/mt/src/oth/mod.rs` exports the public types.
- `crates/mt/tests/harmonic_connection.rs` checks all directed representatives and public route behaviour.
- `crates/mt/examples/harmonic_connection.rs` plays the attributed Four Returns route.
- `README.md` demonstrates a reversible common-tone edge.

## Criteria

- MT11-07 uses the provider's checked Connection over the existing graph and projection. The public integration test checks 9,600 directed cases per rule, both families, physical semitone motion, fixed native rank, reverse transport, and shifted registers. Fixed-index playback requires an explicit NormalizedBass policy.
- MT11-08 compares at the destination, checks forward and inverse application and shifted arrivals, and rejects unequal endpoints and invalid joins.
- MT11-09 uses IntegerConnection with per-rank offsets derived from ordered physical motion. The tests check rank-dependent carry, identity, reversed routes, bounds, intermediate MIDI failure, and four laps returning one octave higher.
- MT11-14 uses the staged provider for graph, projection, finite permutations and integer transport. No dependency changes were made.
- MT11-15 and MT11-16 receive focused compatibility checks here. Full matrix, package and project integration checks remain with the coordinator and CDC.

## Checks

From the isolated export with the parent Cargo configuration, `cargo fmt --all`, `cargo test --locked --offline -p music-comp-mt --test harmonic_connection`, `cargo run --locked --offline -p music-comp-mt --example harmonic_connection`, and `cargo clippy --locked --offline -p music-comp-mt --all-targets -- -D warnings` passed. The example produced F [48,56,65,71], B [47,53,60,68], and the fourth return [60,67,74,81].

The example uses the first lap's registered pitches from the staged provider's `examples/four_returns/walk.txt` as chord route input. The two families share the provider's eight-state projection. Fixed-index register preservation refers to the common octave coordinate of the normalized bass.
