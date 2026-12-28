# Arc03 · Local package verification

28 December 2026 · aarch64-apple-darwin · Coordinator’s record

## Identified pair

The [staged UAT environment](../../artifacts/uat-0.2.0/pair.md) supplies the stable extraction of discrete-maths 0.2.0 at `7d2507691a6cfa6af33d0adceab5d98521df3576`, SHA-256 `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`. mt-rs at `d5015f2db839213179fa506d898fb026d529c8d8`, tree `407d412545e27ff2fdb51c5b825c76302576e4ce`, directly follows `f97ecc4ea15c2dd42a04fb4216e6299572131034`. The five changed files are the OTH implementation and its exports, one integration test, one example and the README.

| Archive SHA-256 | Stable 1.101.0 | Rust 1.91.0 |
|---|---|---|
| music-comp-mt 0.8.0 | `888239a23bda7b3b27b342ab50a4b6b44c441e972174b474ade448efbbc6ac54` | `e40382fa52b425c94da7084a521037987db6992869dc65147807e0a7bea07afb` |
| music-comp-mt-cli 0.8.0 | `53f6e22e663112cf508e035ff846a5e69a27c057876ff6acfb4022357d6d87fc` | `f155e7bb1911d15d3f092b7d850f728842a26b3057245ea2ff0856e790677a05` |

Both compiler runs yielded identical extracted contents, 193 library and 12 CLI files. The staged provider remains external to the shipped manifests. These versions are local development builds. This procedure separately extracts and tests the packages because the staged dependency is unpublished.

## Results

Follow [Arc01’s replay](../../arc01-hear-a-symmetry/artifacts/replay.md#verification-chain) using this source, a fresh output for each compiler, and the previous Arc02 installed CLI for comparison. Run `cargo run --locked --offline --example voicing_space` plus `registered_motion` and `musical_actions` from each extracted library. Both runs passed.

| Check | Result per compiler |
|---|---|
| Clean source | Formatting, locked Clippy across all targets and features, warning-denied documentation |
| Workspace all features | 1,172 debug and 1,172 release |
| Library feature subsets | 109 no defaults, 114 MIDI, 112 serde |
| External README consumer | 31 doctests, bringing the package rehearsal to 2,710 executions before custom probes |
| Independent [CDC matrix](../slice01-voicing-space/artifacts/matrix.txt) | 11,160 test executions per toolchain across default, no defaults, MIDI, serde and combined builds, both profiles. Some repeat the rehearsal’s tests. |
| Legacy CLI | All nine installed binary comparisons matched Arc02, including OTH identification, export and graph data |
| Acoustics | 736 reference rows, all 128 MIDI round trips, output formats and error paths, harmonic comparisons and both existing examples in debug and release |

Two unused helpers in the archived Project10 JSON checker still emit warnings. The product crates passed warnings-as-errors. Following [Arc01’s local coverage setup](../../arc01-hear-a-symmetry/artifacts/replay.md#coverage-of-the-two-workspace-members), cargo-llvm-cov 0.9.4 reported 96.79% workspace lines (9,075 total, 291 missed) and 96.96% in `oth/voicing_space.rs` (230 total, 7 missed). Only the staged dependency path was excluded. Keep the stock coverage job for registry adoption.

## Independent clients and study

Use the [study setup](README.md#replay) with each extracted package. The [slice client](../slice01-voicing-space/artifacts/oracle.rs) and [fresh reviewer](composition.rs) can each be placed under `listen/src/bin` and run with `cargo run --offline --release --manifest-path listen/Cargo.toml --bin NAME`. Both use Rust 2024 and import only mt-rs. The coordinator replayed both formatted clients on the stable archive and reproduced [the slice output](../slice01-voicing-space/artifacts/oracle.txt) and [the composition result](composition.txt).

The [population](population.txt), [dyad check](pairs.txt), [study score](notes.txt), MIDI and WAV were identical across toolchains. The MIDI SHA-256 is `0f7fefcb78915b2ad6d2e15ae13f50b0148fd5a9e8dc165f4e550aba14b63c05`. The stereo preview SHA-256 on this host is `0bbb6d87c1c7ce63aa3cd137b628eb486f7e96c47a55b976f3aae5eb956154c6`. Use the saved Rust sources to regenerate the preview. Other hosts may round floating-point synthesis differently.
