# Registered motion · Local package rehearsal

28 December 2026 · aarch64-apple-darwin · Coordinator’s run

## Candidate identity

Start from mt-rs `a0a13716a61a310be2a3034e6c497c905abc8948` on `uat/discrete-maths-0.2.0`. The five-file increment is `f97ecc4ea15c2dd42a04fb4216e6299572131034`, tree `ec8e64327e1b22e2e875d69f9a6a6138a520350b`. No changes to the manifests, lockfile, CLI, legacy fibre functions or provider.

The [UAT parent](../../artifacts/uat-0.2.0/pair.md) stages the stable extraction of music-comp-discrete-maths 0.2.0, `7d2507691a6cfa6af33d0adceab5d98521df3576`. The SHA-256 of its archive is `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`. Both consumer compilers used that same dependency. Source checkout and installed consumer checks use explicit configuration outside the shipped manifests.

| Archive SHA-256 | Stable 1.101.0 | Minimum 1.91.0 |
|---|---|---|
| music-comp-mt 0.8.0 | `b6003a152bdd339d773898fafbf0aabd7e231031f2d035d3ec93cf792e9d4732` | `eb464aea0b53fd00e12a1742782d393f2bbbf5d6de3fb834a852fe9c24a095d8` |
| music-comp-mt-cli 0.8.0 | `dca4e2fb6a95b14a2b9a1173002f2ec59e1b580e7a5eee78dcdc1eba3f42364a` | `83e3e2ad8219802476899e6f043ca977e5d0b370341fa9d451325361ad89285c` |

The extracted trees matched byte for byte across compilers, 190 library files and 12 CLI files. These are local package rehearsals for unpublished sources. The version numbers are unchanged. The harness uses separate extraction and checking in place of Cargo’s registry verification.

## Coordinator checks

Repeat [the Arc01 process](../../arc01-hear-a-symmetry/artifacts/replay.md#verification-chain) with this candidate and two fresh outputs, using the previous Arc01 installed binaries as the legacy comparison baseline. Execute both `musical_actions` and `registered_motion` from each extracted library using `cargo run --locked --offline --example NAME`. All checks below passed.

| Check | Per compiler |
|---|---|
| Formatting, locked Clippy, warning-denied docs | Clean detached source, all workspace features and all lint targets |
| All-feature workspace | 1,168 in debug and 1,168 in release |
| Additional library tests | 109 no defaults, 114 MIDI, 112 serde |
| Extracted README | 30 doctests, bringing the rehearsal to 2,701 executions before external probes and the separate CDC matrix |
| Acoustic continuity | 736 reference rows, 128 MIDI round trips, table, JSON, Markdown, failed inputs, both harmonics examples in debug and release |
| Installed CLI | Nine matches with Arc01 including help, scales, chords, OTH, export and graph data |
| Arc02 example | [49,56,63,70] semitone, [50,57,67,72] degree, [60,67,74,81] octave, [60,65,75,80] aligned result |

Two unused functions in Project10’s independent historical JSON checker still emit warnings. The actual product crates passed warnings-as-errors. Use the [Arc01 coverage instructions](../../arc01-hear-a-symmetry/artifacts/replay.md#coverage-of-the-two-workspace-members) with cargo-llvm-cov 0.9.4 and the same exclusion of the staged provider only. Stable measured 96.79% of 8,845 workspace lines, with 284 missed, against 90% required. The new scale module reached 95.45% (84/88). Run the unadjusted hosted job once the provider is resolved through the registry.

## Extra alignment sweep

[all-alignments.rs](all-alignments.rs) examines all ordered pairs of nonempty twelve-tone subsets. It picks one registered origin per collection, varies the starting pitch class and octave, then lists the members in a twelve-semitone window starting at that origin. Pairing those ordered lists gives an independent zero-offset expectation. Each matched note is tested forwards, backwards and with a raised target origin. Each compatible pair also checks a signed whole-period move. Incompatible pairs must reject even the empty tuple.

The sum of squared binomial coefficients for sizes 1 through 12 is C(24,12) − 1. Both [runs](alignments.txt) gave 2,704,155 compatible pairs and 16,224,936 member images. The remaining 14,064,870 pairs failed with the expected cardinality error. This exhausts collection pairs for the stated policy. It samples origins and offsets. The two other reviewers vary those separately.

## Client replay and study

Use the [study instructions](README.md#replay) for the score, MIDI and extra sweep. Use [the slice oracle](../slice01-registered-motion/artifacts/oracle.rs) and [the independent composition client](composition.rs) in the same Rust 2024 client as separate `src/bin` files named `oracle.rs` and `composition.rs`. Each depends only on the unpacked mt crate. The separately [recorded slice](../slice01-registered-motion/artifacts/oracle.txt) and [composition](composition.txt) outputs give the comparison targets.

The score, decoded MIDI and stereo PCM outputs matched across compilers. The MIDI SHA-256 is `28072b920ffef80dc5cc100955c1b806b548fba6791d1d799332bfb9ea2f9967`. The local preview WAV SHA-256 is `a645790b9e89eb222710b0c9be6c718cdad0f3b927c78fddf3e578b87c39195d`. The preview is regenerable from the Rust sources. Floating-point synthesis may differ on another host.
