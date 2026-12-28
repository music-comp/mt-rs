# Arc04 · Local package verification

28 December 2026 · aarch64-apple-darwin · Coordinator’s record

## Pair and provenance

mt-rs `04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8`, tree `718a95f4b1798438be65b445f02c50cdef921e11`, follows `d5015f2db839213179fa506d898fb026d529c8d8`. The [UAT pair](../../artifacts/uat-0.2.0/pair.md) uses discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`, staged archive SHA-256 `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`. The local parent Cargo override selects this single provider. The library manifest requests 0.2.0. The local mt version still reads 0.8.0.

| Archive SHA-256 | Stable 1.101.0 | Rust 1.91.0 |
|---|---|---|
| music-comp-mt | `efdafc4ebd08b93459ccd2a548cdb2a4acc86a0f5f414c970dcfbc7db4aff145` | `30d81dc35f9469fe20b7db17e72d2a8f4fb4bff3a74bfa7171d43ee6cee89be6` |
| music-comp-mt-cli | `755f9fa28ce2b7226c38a1244439242ffddd9e5d8d97e76b535ce652e5e6764b` | `cc289305507dfb668066271b669c175dbda2bfa455c0fcbd2430dcd4b68e03b6` |

The complete extracted trees match across compilers, 196 files in the library and 12 in the CLI. The [independent comparison](../slice01-harmonic-connection/artifacts/package-inspection.txt) covers all 190 shipped source, example and test files, the README and manifests. The public example embeds the pitches it needs. No external music file is required for execution.

## Verification chain

Follow [Arc01’s replay](../../arc01-hear-a-symmetry/artifacts/replay.md#verification-chain) on this pair with clean detached source copies, separate output directories and the Arc03 installed CLI as baseline. The consumer replay creates both packages locally, extracts and tests them separately with the staged dependency, checks the inverse tree and metadata and installs the packaged CLI. Run `cargo run --locked --offline --example harmonic_connection` along with `musical_actions`, `registered_motion` and `voicing_space` from each extracted library.

| Check | Result per compiler |
|---|---|
| Clean workspace | Format, locked all-target all-feature Clippy and docs with warnings denied |
| Debug and release all features | 1,174 tests each |
| Library subsets | 109 no defaults, 114 MIDI, 112 serde |
| External README consumer | 32 doctests, bringing the package run to 2,715 executions before the probes |
| CLI | All nine installed comparisons matched the Arc03 baseline, including OTH identification, graph output and export. The archived checker retains its original Arc02 label. |
| Acoustics | 736 comparison rows, all 128 MIDI round trips, named/raw input, JSON, table, Markdown, errors and both harmonics examples in debug and release |

Two unused-function warnings came from the archived Project10 external JSON checker. Product Clippy and docs ran with warnings denied. The [independent full matrix](../slice01-harmonic-connection/artifacts/matrix.txt) repeats some of the same tests under different configurations. It passed 11,180 test executions on each compiler. Count executions separately from unique tests.

The [Arc01 coverage setup](../../arc01-hear-a-symmetry/artifacts/replay.md#coverage-of-the-two-workspace-members) with cargo-llvm-cov 0.9.4 yielded 96.82% line coverage across the workspace (9,393 lines, 299 missed) and 96.96% in `oth/harmonic_connection.rs` (296 lines, nine missed). Only the staged provider path was excluded. Recheck the stock job after registry adoption. These results describe local UAT.

## Reproduce the musical evidence

Use the [study setup](README.md#replay). Copy [main.rs](../slice01-harmonic-connection/artifacts/main.rs) and its [oracle module](../slice01-harmonic-connection/artifacts/oracle.rs) together into `listen/src/bin/audit/`. Copy [composition.rs](composition.rs) into `listen/src/bin/`. Run the following in the parent directory.

```console
cargo run --offline --release --manifest-path listen/Cargo.toml --bin audit
cargo run --offline --release --manifest-path listen/Cargo.toml --bin composition -- music-comp-discrete-maths-0.2.0/examples/four_returns/catalogue.txt
```

The coordinator changed the fresh client’s machine-specific catalogue path to a command-line argument, then replayed both archived clients against the stable extraction. The [slice output](../slice01-harmonic-connection/artifacts/oracle.txt) and [fresh review output](composition.txt) each matched both original package runs. The [study](notes.txt), [boundary count](seam.txt), MIDI and stereo preview were identical on both compilers. The MIDI SHA-256 is `4eabe99d6d3e46a21ad6d198a6799e3abcd9c369839a4c6998329a6ce39144de`. The 51-second WAV gave `5a4490fa5a1c1a91e4e5405cb52da2ff2d5e728498209abc1ec29c7126947f19` on this host. Synthesis can round differently elsewhere. The Rust renderer regenerates the preview from the verified score.

## Cross-check the historical representatives

Copy [representatives.rs](representatives.rs) to the client’s `src/bin/`. Pass the unmodified [catalogue](https://github.com/music-comp/discrete-maths/blob/7d2507691a6cfa6af33d0adceab5d98521df3576/examples/four_returns/catalogue.txt) from the staged provider to the program. The client uses only the public mt-rs API.

```console
cargo run --offline --release --manifest-path listen/Cargo.toml --bin representatives -- music-comp-discrete-maths-0.2.0/examples/four_returns/catalogue.txt
```

The [output](representatives.txt) matched on both extracted libraries. Each build also passed Clippy with warnings denied. See [why the counts differ](six-steps.md#why-four-returns-counted-290-edges) and the [independent provenance record](provenance.txt).
