# Arc05 · Local package verification

28 December 2026 · aarch64-apple-darwin · Coordinator’s record

## Pair and provenance

mt-rs `5bdc38433090e2375f3b4682b96a2e8eb004b6fe`, tree `4a6c9b161eab8f877456e00318733cc32049b88f`, follows `04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8`. The [UAT pair](../../artifacts/uat-0.2.0/pair.md) uses discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`, staged archive SHA-256 `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`. A parent Cargo override selects that [single provider](../slice01-harmonic-returns/artifacts/metadata-inspection.txt). The library manifest requests 0.2.0. Both mt packages still carry the local version 0.8.0.

| Archive SHA-256 | Stable 1.101.0 | Rust 1.91.0 |
|---|---|---|
| music-comp-mt | `2760e901cb778f11539287e4b9a19a8156a36ee9ca0cea99ab05782f35fd0625` | `57979e172b6f60f6e46ea52892d2187aaf71d74cfa7a221a63955c33ab363181` |
| music-comp-mt-cli | `54e1aae327027bb08e195bddbbd4d0b4338dde4ee4a68467300f97b4954651f7` | `9f99d90b017514fd272dfe338e5170c556eb11e1ba2c128ed42d39bb6b5b1e86` |

After local dependency resolution the extracted trees match across compilers, 199 files in the library and 12 in the CLI. Before that override each CLI archive records the registry source and the checksum of its own compiler’s mt archive. The first `cargo tree -i music-comp-discrete-maths` with the local mt patch removes those two lines from the temporary CLI lockfile. Both original checksums match the library hashes above. See the [archive comparison](provenance.txt). The [independent comparison](../slice01-harmonic-returns/artifacts/package-inspection.txt) covers all 193 library source, example and test files, the README and manifests. The shipped example needs no external musical data.

## Verification chain

Follow [Arc01’s replay](../../arc01-hear-a-symmetry/artifacts/replay.md#verification-chain) on this pair with clean detached source copies, separate targets and Arc04’s installed CLI as baseline. Package locally, extract and test the library and CLI separately with the staged dependency, check metadata and the inverse tree, then install the packaged CLI. In each extracted library run `cargo run --locked --offline --example harmonic_return` and repeat with `musical_actions`, `registered_motion`, `voicing_space` and `harmonic_connection`.

| Check | Result per compiler |
|---|---|
| Clean workspace | Format, all-target all-feature Clippy and docs with warnings denied |
| Debug and release all features | 1,178 tests each |
| Library subsets | 109 no defaults, 114 MIDI, 112 serde |
| External README consumer | 33 doctests, bringing the package run to 2,724 executions before the probes |
| Installed CLI | All nine comparisons matched Arc04 including OTH identification, graph output and export. The archived checker still prints its Arc02 label. |
| Acoustics | 736 comparison rows, all 128 MIDI round trips, named and raw input, JSON, table, Markdown, errors and both harmonics examples in debug and release |

Two unused-function warnings came from the archived Project10 external JSON checker. Product Clippy and docs ran with warnings denied. The [independent matrix](../slice01-harmonic-returns/artifacts/matrix.txt) runs several of these tests again. See the [audit](matrix-audit.txt) for the checks by configuration. Execution totals count repeated tests.

The [Arc01 coverage setup](../../arc01-hear-a-symmetry/artifacts/replay.md#coverage-of-the-two-workspace-members) with cargo-llvm-cov 0.9.4 measured 96.77% line coverage across the workspace (9,620 lines, 311 missed) and 94.71% in `oth/harmonic_return.rs` (227 lines, 12 missed). Only the staged provider path was excluded. Recheck the stock job after registry adoption. These results describe local UAT.

## Reproduce the musical evidence

Start with the [study setup](README.md#replay). Copy [main.rs](../slice01-harmonic-returns/artifacts/main.rs) and [oracle.rs](../slice01-harmonic-returns/artifacts/oracle.rs) together into `listen/src/bin/audit/`. Copy the [assembled client](composition/main.rs), [returns module](composition/returns.rs), [catalogue](composition/four_returns_catalogue.txt) and [walk](composition/four_returns_walk.txt) together into `listen/src/bin/composition/`. The last two inputs are byte-identical copies from Duncan McGreggor and Sofie’s [Four Returns](https://github.com/music-comp/discrete-maths/tree/7d2507691a6cfa6af33d0adceab5d98521df3576/examples/four_returns). Run from the parent directory.

```console
cargo run --offline --release --manifest-path listen/Cargo.toml --bin audit
cargo run --offline --release --manifest-path listen/Cargo.toml --bin composition
```

Both reviewers ran against both actual extractions. The coordinator reran the archived clients against the stable extraction and matched [slice output](../slice01-harmonic-returns/artifacts/oracle.txt) and [assembled output](composition.txt) to each pair of original runs. They use different root pairs and walk lengths. Compare the 11,936 state cases in each, allowing their counts of intermediate stops to differ.

The [census](census.txt), [score](notes.txt), [audio checks](audio.txt), MIDI and stereo preview matched byte for byte across the two builds. MIDI SHA-256 was `03985a8c8f12fc7caf7af93c39c74c89b7ca950c9182e320a740d860e3377853`. The 51-second WAV gave `7bf8e26b2c0e77b643f966caf30977720ad653b3cec5c908cbf740455c4167df` on this host. The Rust renderer regenerates the preview. Floating-point synthesis may round differently elsewhere.
